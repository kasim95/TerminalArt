use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Star {
    x: f64,
    y: f64,
    z: f64,
    color_seed: f64,
}

pub struct Starfield {
    stars: Vec<Star>,
}

impl Starfield {
    pub fn new() -> Self {
        Starfield { stars: Vec::new() }
    }

    fn star_char(brightness: f64) -> char {
        match (brightness * 4.0) as u8 {
            0 => '.',
            1 => '+',
            2 => '*',
            3 => 'o',
            _ => 'O',
        }
    }

    fn star_color(brightness: f64, color_seed: f64) -> Color {
        let b = (brightness * 255.0) as u8;
        match (color_seed * 5.0) as u8 {
            0 => Color::Rgb { r: b, g: b, b },
            1 => Color::Rgb { r: b, g: b, b: (b as f64 * 0.6) as u8 },
            2 => Color::Rgb { r: (b as f64 * 0.6) as u8, g: (b as f64 * 0.8) as u8, b },
            3 => Color::Rgb { r: b, g: (b as f64 * 0.5) as u8, b: (b as f64 * 0.5) as u8 },
            _ => Color::Rgb { r: (b as f64 * 0.8) as u8, g: b, b: (b as f64 * 0.8) as u8 },
        }
    }
}

impl Animation for Starfield {
    fn name(&self) -> &'static str { "starfield" }
    fn description(&self) -> &'static str { "Fly through a 3D starfield at warp speed" }

    fn update(&mut self, _frame: u64, _width: u16, _height: u16, config: &AnimationConfig) {
        let target = config.star_count;
        let mut rng = rand::thread_rng();

        while self.stars.len() < target {
            self.stars.push(Star {
                x: rng.gen_range(-1.0..1.0),
                y: rng.gen_range(-1.0..1.0),
                z: rng.gen_range(0.01..1.0),
                color_seed: rng.gen(),
            });
        }
        while self.stars.len() > target {
            self.stars.pop();
        }

        let spd = if config.warp { 0.03 } else { 0.008 };

        for star in &mut self.stars {
            star.z -= spd;
            if star.z <= 0.0 {
                star.x = rng.gen_range(-1.0..1.0);
                star.y = rng.gen_range(-1.0..1.0);
                star.z = 1.0;
                star.color_seed = rng.gen();
            }
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;
        let cx = w as f64 / 2.0;
        let cy = h as f64 / 2.0;
        let scale_x = w as f64 * 0.5;
        let scale_y = h as f64 * 0.5;

        for row in 0..h {
            for col in 0..w {
                frame[row][col] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Black };
            }
        }

        for star in &self.stars {
            let brightness = (1.0 - star.z).powi(2);
            let sx = star.x / star.z * scale_x + cx;
            let sy = star.y / star.z * scale_y + cy;

            let screen_x = sx as i32;
            let screen_y = sy as i32;

            if screen_x < 0 || screen_x >= w as i32 || screen_y < 0 || screen_y >= h as i32 {
                continue;
            }

            let row = screen_y as usize;
            let col = screen_x as usize;
            let ch = Self::star_char(brightness);
            let fg = Self::star_color(brightness, star.color_seed);

            frame[row][col] = Cell { ch, fg, bg: Color::Black };
        }

        frame
    }
}
