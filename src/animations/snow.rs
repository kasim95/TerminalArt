use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, Intensity, Wind, new_frame};

const SNOW_CHARS: &[char] = &['*', '+', '.', 'o', '*', '.'];

struct Snowflake {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    ch: char,
    size: u8,
}

pub struct Snow {
    flakes: Vec<Snowflake>,
    ground: Vec<usize>,
}

impl Snow {
    pub fn new() -> Self {
        Snow { flakes: Vec::new(), ground: Vec::new() }
    }

    fn spawn_flake(w: usize, _h: usize, rng: &mut impl Rng, wind: f64) -> Snowflake {
        let size: u8 = rng.gen_range(0..3);
        let vy = match size {
            0 => rng.gen_range(0.05..0.12),
            1 => rng.gen_range(0.12..0.22),
            _ => rng.gen_range(0.22..0.35),
        };
        Snowflake {
            x: rng.gen_range(0.0..w as f64),
            y: rng.gen_range(-5.0..0.0),
            vx: rng.gen_range(-0.03..0.03) + wind * 0.3,
            vy,
            ch: SNOW_CHARS[rng.gen_range(0..SNOW_CHARS.len())],
            size,
        }
    }
}

impl Animation for Snow {
    fn name(&self) -> &'static str { "snow" }
    fn description(&self) -> &'static str { "Snowflakes falling and accumulating on the ground" }

    fn update(&mut self, frame: u64, width: u16, height: u16, config: &AnimationConfig) {
        let w = width as usize;
        let h = height as usize;
        let mut rng = rand::thread_rng();

        if self.ground.len() != w {
            self.ground = vec![0; w];
        }

        let target_flakes: usize = match config.intensity {
            Intensity::Low    => w / 4,
            Intensity::Medium => w / 2,
            Intensity::High   => w,
        };

        let wind_push: f64 = match config.wind {
            Wind::Left  => -0.08,
            Wind::Right =>  0.08,
            Wind::None  =>  0.0,
        };

        while self.flakes.len() < target_flakes {
            self.flakes.push(Self::spawn_flake(w, h, &mut rng, wind_push));
        }

        let mut to_remove: Vec<usize> = Vec::new();
        for (i, flake) in self.flakes.iter_mut().enumerate() {
            flake.x += flake.vx + wind_push + rng.gen_range(-0.01..0.01);
            flake.y += flake.vy;

            if flake.x < 0.0 { flake.x += w as f64; }
            if flake.x >= w as f64 { flake.x -= w as f64; }

            let col = flake.x as usize;
            let ground_y = h.saturating_sub(1 + self.ground.get(col).copied().unwrap_or(0));
            if flake.y >= ground_y as f64 {
                if col < self.ground.len() && self.ground[col] < h.saturating_sub(2) {
                    self.ground[col] += 1;
                }
                to_remove.push(i);
            }
        }

        for i in to_remove.into_iter().rev() {
            if i < self.flakes.len() {
                self.flakes.swap_remove(i);
                self.flakes.push(Self::spawn_flake(w, h, &mut rng, wind_push));
            }
        }

        // Level snow piles
        if frame % 30 == 0 {
            for x in 1..w.saturating_sub(1) {
                let left = self.ground[x - 1];
                let right = self.ground[x + 1];
                let center = self.ground[x];
                if center > left + 2 && self.ground[x - 1] + 1 < h {
                    self.ground[x] -= 1;
                    self.ground[x - 1] += 1;
                }
                if center > right + 2 && self.ground[x + 1] + 1 < h {
                    self.ground[x] -= 1;
                    self.ground[x + 1] += 1;
                }
            }
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        // Night sky
        for row in 0..h {
            let t = row as f64 / h as f64;
            let r = (t * 5.0) as u8;
            let g = (t * 8.0) as u8;
            let b = (15.0 + t * 25.0) as u8;
            for col in 0..w {
                frame[row][col] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r, g, b } };
            }
        }

        // Accumulated snow
        for col in 0..w.min(self.ground.len()) {
            let snow_height = self.ground[col];
            if snow_height == 0 { continue; }
            let start_row = h.saturating_sub(snow_height);
            for row in start_row..h {
                let depth = if snow_height > 0 { (row - start_row) as f64 / snow_height as f64 } else { 0.0 };
                let brightness = (220.0 - depth * 40.0) as u8;
                let ch = if row == start_row { '\u{2584}' } else { ' ' };
                frame[row][col] = Cell {
                    ch,
                    fg: Color::Rgb { r: brightness, g: brightness, b: 255 },
                    bg: Color::Rgb { r: brightness / 2, g: brightness / 2, b: brightness },
                };
            }
        }

        // Falling snowflakes
        for flake in &self.flakes {
            let row = flake.y as i32;
            let col = flake.x as i32;
            if row < 0 || row >= h as i32 || col < 0 || col >= w as i32 { continue; }
            let r = row as usize;
            let c = col as usize;
            let snow_start = h.saturating_sub(self.ground.get(c).copied().unwrap_or(0));
            if r < snow_start {
                let brightness = match flake.size { 0 => 180u8, 1 => 220u8, _ => 255u8 };
                let existing_bg = frame[r][c].bg;
                frame[r][c] = Cell {
                    ch: flake.ch,
                    fg: Color::Rgb { r: brightness, g: brightness, b: 255 },
                    bg: existing_bg,
                };
            }
        }

        frame
    }
}
