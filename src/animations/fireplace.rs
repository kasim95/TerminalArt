use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, Intensity, Wind, new_frame};

pub struct Fireplace {
    buffer: Vec<Vec<u8>>,
}

impl Fireplace {
    pub fn new() -> Self {
        Fireplace { buffer: Vec::new() }
    }

    fn heat_to_cell(heat: u8) -> Cell {
        let (fg, bg, ch) = match heat {
            0..=15    => (Color::Black,                           Color::Black,                           ' '),
            16..=35   => (Color::Rgb { r: 40,  g: 0,   b: 0   }, Color::Black,                           '\u{00B7}'),
            36..=60   => (Color::Rgb { r: 100, g: 0,   b: 0   }, Color::Rgb { r: 20,  g: 0,   b: 0   }, '\u{2591}'),
            61..=85   => (Color::Rgb { r: 180, g: 20,  b: 0   }, Color::Rgb { r: 60,  g: 0,   b: 0   }, '\u{2591}'),
            86..=110  => (Color::Rgb { r: 220, g: 60,  b: 0   }, Color::Rgb { r: 100, g: 10,  b: 0   }, '\u{2592}'),
            111..=135 => (Color::Rgb { r: 255, g: 100, b: 0   }, Color::Rgb { r: 140, g: 30,  b: 0   }, '\u{2592}'),
            136..=165 => (Color::Rgb { r: 255, g: 155, b: 10  }, Color::Rgb { r: 200, g: 60,  b: 0   }, '\u{2593}'),
            166..=195 => (Color::Rgb { r: 255, g: 200, b: 50  }, Color::Rgb { r: 220, g: 100, b: 0   }, '\u{2593}'),
            196..=225 => (Color::Rgb { r: 255, g: 240, b: 120 }, Color::Rgb { r: 255, g: 160, b: 30  }, '\u{2588}'),
            _         => (Color::Rgb { r: 255, g: 255, b: 220 }, Color::Rgb { r: 255, g: 220, b: 100 }, '\u{2588}'),
        };
        Cell { ch, fg, bg }
    }
}

impl Animation for Fireplace {
    fn name(&self) -> &'static str { "fireplace" }
    fn description(&self) -> &'static str { "Fire A cozy fireplace with dancing flames" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, config: &AnimationConfig) {
        let w = width as usize;
        let h = height as usize;
        if self.buffer.len() != h || self.buffer.first().map(|r| r.len()) != Some(w) {
            self.buffer = vec![vec![0u8; w]; h];
        }

        let max_heat: u8 = match config.intensity {
            Intensity::Low    => 180,
            Intensity::Medium => 220,
            Intensity::High   => 255,
        };
        let wind: i32 = match config.wind {
            Wind::Left  => -1,
            Wind::Right =>  1,
            Wind::None  =>  0,
        };

        let mut rng = rand::thread_rng();
        if h > 0 {
            for x in 0..w {
                self.buffer[h - 1][x] = if rng.gen_bool(0.85) {
                    rng.gen_range(max_heat.saturating_sub(40)..=max_heat)
                } else {
                    rng.gen_range(0..=20)
                };
            }
        }

        let cooling: u32 = match config.intensity {
            Intensity::Low    => 4,
            Intensity::Medium => 3,
            Intensity::High   => 2,
        };
        for y in 0..h.saturating_sub(1) {
            for x in 0..w {
                let b0 = self.buffer[y + 1][x] as u32;
                let bl = if x > 0     { self.buffer[y + 1][x - 1] as u32 } else { b0 };
                let br = if x < w - 1 { self.buffer[y + 1][x + 1] as u32 } else { b0 };
                let avg = (b0 + bl + br + b0) / 4;
                let cool = rng.gen_range(0..cooling * 2);
                let dest_x = ((x as i32 + wind).max(0) as usize).min(w - 1);
                self.buffer[y][dest_x] = avg.saturating_sub(cool) as u8;
            }
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        for (y, row) in self.buffer.iter().enumerate().take(height as usize) {
            for (x, &heat) in row.iter().enumerate().take(width as usize) {
                frame[y][x] = Self::heat_to_cell(heat);
            }
        }
        frame
    }
}
