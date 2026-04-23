use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct Noise {
    offset_y: f64,
    tick: u64,
}

impl Noise {
    pub fn new() -> Self {
        Noise { offset_y: 0.0, tick: 0 }
    }

    // Layered sine wave noise approximation (4 octaves)
    fn noise(x: f64, y: f64) -> f64 {
        let mut val = 0.0f64;
        let mut amp = 1.0f64;
        let mut freq = 1.0f64;
        let mut total_amp = 0.0f64;
        for _ in 0..4 {
            val += (x * freq * 0.13 + y * freq * 0.07).sin()
                * (x * freq * 0.07 - y * freq * 0.11).cos()
                * amp;
            total_amp += amp;
            amp *= 0.5;
            freq *= 2.1;
        }
        val / total_amp
    }
}

impl Animation for Noise {
    fn name(&self) -> &'static str { "noise" }
    fn description(&self) -> &'static str { "🏔️  Scrolling noise terrain — mountains, forests, water" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. The terrain scrolls endlessly." }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        self.offset_y += 0.15;
        self.tick += 1;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;
        let chars = [' ', '·', '░', '▒', '▓', '█'];
        for y in 0..h {
            for x in 0..w {
                let nx = x as f64;
                let ny = y as f64 + self.offset_y;
                let val = Self::noise(nx, ny);
                // normalize from [-1,1] to [0,1]
                let t = (val + 1.0) / 2.0;
                let idx = (t * chars.len() as f64) as usize;
                let idx = idx.min(chars.len() - 1);
                let ch = chars[idx];
                let (r, g, b) = if t > 0.8 {
                    // snow/peaks: white
                    let v = (t * 255.0) as u8;
                    (v, v, v)
                } else if t > 0.55 {
                    // forest: green
                    let s = ((t - 0.55) / 0.25 * 180.0) as u8;
                    (20, 100 + s / 2, 20)
                } else if t > 0.35 {
                    // lowland: brown/green
                    (80, 100, 40)
                } else {
                    // water: blue
                    let s = (t / 0.35 * 100.0) as u8;
                    (0, 50 + s / 2, 100 + s)
                };
                frame[y][x] = Cell { ch, fg: Color::Rgb { r, g, b }, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        }
        frame
    }
}
