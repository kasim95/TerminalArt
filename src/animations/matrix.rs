use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Charset, Frame, new_frame};

const KATAKANA: &[char] = &[
    '\u{30A2}','\u{30A4}','\u{30A6}','\u{30A8}','\u{30AA}',
    '\u{30AB}','\u{30AD}','\u{30AF}','\u{30B1}','\u{30B3}',
    '\u{30B5}','\u{30B7}','\u{30B9}','\u{30BB}','\u{30BD}',
    '\u{30BF}','\u{30C1}','\u{30C4}','\u{30C6}','\u{30C8}',
    '\u{30CA}','\u{30CB}','\u{30CC}','\u{30CD}','\u{30CE}',
    '\u{30CF}','\u{30D2}','\u{30D5}','\u{30D8}','\u{30DB}',
    '\u{30DE}','\u{30DF}','\u{30E0}','\u{30E1}','\u{30E2}',
    '\u{30E4}','\u{30E6}','\u{30E8}','\u{30E9}','\u{30EA}',
    '\u{30EB}','\u{30EC}','\u{30ED}','\u{30EF}','\u{30F3}',
];

const ASCII_CHARS: &[char] = &[
    'A','B','C','D','E','F','G','H','I','J','K','L','M',
    'N','O','P','Q','R','S','T','U','V','W','X','Y','Z',
    '0','1','2','3','4','5','6','7','8','9',
    '@','#','$','%','&','*','!','?','<','>','+','-','=','~',
];

const BINARY: &[char] = &['0', '1'];

struct Column {
    head_y: f64,
    speed: f64,
    length: usize,
    chars: Vec<char>,
    active: bool,
}

pub struct Matrix {
    columns: Vec<Column>,
}

impl Matrix {
    pub fn new() -> Self {
        Matrix { columns: Vec::new() }
    }

    fn random_char(config: &AnimationConfig, rng: &mut impl Rng) -> char {
        let charset: &[char] = match config.charset {
            Charset::Katakana => KATAKANA,
            Charset::Ascii    => ASCII_CHARS,
            Charset::Binary   => BINARY,
            Charset::Mixed    => if rng.gen_bool(0.5) { KATAKANA } else { ASCII_CHARS },
        };
        charset[rng.gen_range(0..charset.len())]
    }
}

impl Animation for Matrix {
    fn name(&self) -> &'static str { "matrix" }
    fn description(&self) -> &'static str { "The Matrix digital rain -- follow the white rabbit" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, config: &AnimationConfig) {
        let w = width as usize;
        let h = height as usize;
        let mut rng = rand::thread_rng();

        if self.columns.len() != w {
            self.columns = (0..w).map(|_| Column {
                head_y: rng.gen_range(-(h as f64)..0.0),
                speed: rng.gen_range(0.3..1.2),
                length: rng.gen_range(5..(h / 2 + 1).max(6)),
                chars: (0..h).map(|_| Self::random_char(config, &mut rng)).collect(),
                active: rng.gen_bool(0.7),
            }).collect();
        }

        for col in &mut self.columns {
            if col.active {
                col.head_y += col.speed;
                if col.head_y > h as f64 + col.length as f64 {
                    col.head_y = rng.gen_range(-(h as f64 * 0.5)..0.0);
                    col.speed = rng.gen_range(0.3..1.2);
                    col.length = rng.gen_range(5..(h / 2 + 1).max(6));
                }
            }
            if rng.gen_bool(0.05) {
                let idx = rng.gen_range(0..col.chars.len());
                col.chars[idx] = Self::random_char(config, &mut rng);
            }
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        for row in 0..h {
            for col in 0..w {
                frame[row][col] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Black };
            }
        }

        for (x, col_data) in self.columns.iter().enumerate() {
            if !col_data.active { continue; }
            let head = col_data.head_y as i32;

            for offset in 0..col_data.length {
                let y = head - offset as i32;
                if y < 0 || y >= h as i32 { continue; }
                let row = y as usize;
                let char_idx = row % col_data.chars.len();
                let ch = col_data.chars[char_idx];

                let (fg, bg) = if offset == 0 {
                    (Color::Rgb { r: 220, g: 255, b: 220 }, Color::Black)
                } else {
                    let brightness = 1.0 - (offset as f64 / col_data.length as f64);
                    let g = (brightness * 200.0) as u8;
                    let r = (brightness * 20.0) as u8;
                    (Color::Rgb { r, g, b: r / 2 }, Color::Black)
                };

                frame[row][x] = Cell { ch, fg, bg };
            }
        }

        frame
    }
}
