use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

const PIKACHU_ART: &[&str] = &[
    "        .                ",
    "    __('  )__            ",
    "   /  * * *  \\          ",
    "  / (^) _ (^) \\         ",
    " |  ===***===  |         ",
    " |   PIKACHU   |         ",
    "  \\    ___    /          ",
    "   \\__/   \\__/           ",
    "     |   |               ",
    "    /|   |\\              ",
    "   / |   | \\             ",
];

const LIGHTNING: &[&[&str]] = &[
    &[
        "  |          ",
        " /|          ",
        "/ |          ",
        "  |          ",
    ],
    &[
        "         |  ",
        "         |\\ ",
        "         | \\",
        "         |  ",
    ],
    &[
        "  |      |  ",
        " /|      |\\ ",
        "/ |      | \\",
        "  |      |  ",
    ],
];

pub struct Pikachu {
    lightning_frame: usize,
    cheek_lit: bool,
}

impl Pikachu {
    pub fn new() -> Self {
        Pikachu { lightning_frame: 0, cheek_lit: false }
    }
}

fn pikachu_color(ch: char) -> Color {
    match ch {
        '*' => Color::Rgb { r: 255, g: 50,  b: 50  },
        '^' => Color::Rgb { r: 20,  g: 20,  b: 20  },
        '=' => Color::Rgb { r: 200, g: 160, b: 0   },
        'P'|'I'|'K'|'A'|'C'|'H'|'U' => Color::Rgb { r: 255, g: 230, b: 50 },
        _ => Color::Rgb { r: 240, g: 200, b: 0 },
    }
}

impl Animation for Pikachu {
    fn name(&self) -> &'static str { "pikachu" }
    fn description(&self) -> &'static str { "Pikachu with animated lightning — PIKA PIKA!" }

    fn update(&mut self, frame: u64, _w: u16, _h: u16, _config: &AnimationConfig) {
        self.lightning_frame = (frame / 6) as usize % LIGHTNING.len();
        self.cheek_lit = (frame / 10) % 2 == 0;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame_buf = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        // Dark background
        for row in 0..h {
            for col in 0..w {
                let v = (row as f64 / h as f64 * 10.0) as u8;
                frame_buf[row][col] = Cell {
                    ch: ' ',
                    fg: Color::Reset,
                    bg: Color::Rgb { r: v / 4, g: v / 4, b: v },
                };
            }
        }

        let art_h = PIKACHU_ART.len();
        let art_w = PIKACHU_ART.iter().map(|l| l.chars().count()).max().unwrap_or(20);
        let start_row = h.saturating_sub(art_h + 6) / 2;
        let start_col = w.saturating_sub(art_w + 16) / 2;

        for (dy, line) in PIKACHU_ART.iter().enumerate() {
            let row = start_row + dy;
            if row >= h { break; }
            for (dx, ch) in line.chars().enumerate() {
                let col = start_col + dx;
                if col >= w || ch == ' ' { continue; }
                let mut color = pikachu_color(ch);
                if ch == '*' && self.cheek_lit {
                    color = Color::Rgb { r: 255, g: 80, b: 80 };
                }
                frame_buf[row][col] = Cell {
                    ch,
                    fg: color,
                    bg: Color::Rgb { r: 5, g: 5, b: 15 },
                };
            }
        }

        // Lightning bolts
        let lightning = LIGHTNING[self.lightning_frame];
        let bolt_col_left = start_col.saturating_sub(6);
        let bolt_col_right = start_col + art_w + 2;

        for (dy, line) in lightning.iter().enumerate() {
            let row = start_row + dy + 2;
            if row >= h { break; }
            for (dx, ch) in line.chars().enumerate() {
                if ch == ' ' { continue; }
                let cl = bolt_col_left + dx;
                if cl < w {
                    frame_buf[row][cl] = Cell {
                        ch,
                        fg: Color::Rgb { r: 255, g: 255, b: 50 },
                        bg: Color::Rgb { r: 5, g: 5, b: 15 },
                    };
                }
                let cr = bolt_col_right + dx;
                if cr < w {
                    frame_buf[row][cr] = Cell {
                        ch,
                        fg: Color::Rgb { r: 255, g: 255, b: 50 },
                        bg: Color::Rgb { r: 5, g: 5, b: 15 },
                    };
                }
            }
        }

        // Pika text
        let text = if self.cheek_lit { "** PIKA PIKA! **" } else { "  Pika pika~    " };
        let text_row = start_row + art_h + 2;
        let text_col = w.saturating_sub(text.chars().count()) / 2;
        if text_row < h {
            for (i, ch) in text.chars().enumerate() {
                let col = text_col + i;
                if col < w {
                    frame_buf[text_row][col] = Cell {
                        ch,
                        fg: if self.cheek_lit {
                            Color::Rgb { r: 255, g: 255, b: 50 }
                        } else {
                            Color::Rgb { r: 200, g: 200, b: 200 }
                        },
                        bg: Color::Rgb { r: 5, g: 5, b: 15 },
                    };
                }
            }
        }

        frame_buf
    }
}
