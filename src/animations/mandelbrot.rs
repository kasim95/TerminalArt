use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct Mandelbrot {
    center_x: f64,
    center_y: f64,
    zoom: f64,
    tick: u64,
}

impl Mandelbrot {
    pub fn new() -> Self {
        Mandelbrot {
            center_x: -0.7269,
            center_y: 0.1889,
            zoom: 1.0,
            tick: 0,
        }
    }
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let h = h % 1.0;
    let i = (h * 6.0) as u32;
    let f = h * 6.0 - i as f64;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

impl Animation for Mandelbrot {
    fn name(&self) -> &'static str { "mandelbrot" }
    fn description(&self) -> &'static str { "🌀 Pulsing Mandelbrot zoom into infinite complexity" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. The zoom never ends (until it resets)." }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        self.zoom *= 1.02;
        self.tick += 1;
        if self.zoom > 1e10 {
            self.zoom = 1.0;
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;
        let max_iter = 128u32;
        let scale = 2.5 / self.zoom;
        let breath = (self.tick as f64 * 0.05).sin() * 0.5 + 0.5;
        // char set by depth
        let chars = [' ', '·', '░', '▒', '▓', '█'];
        for y in 0..h {
            for x in 0..w {
                // aspect ratio: terminals are roughly 2:1 char height:width
                let cx = self.center_x + (x as f64 - w as f64 / 2.0) * scale / w as f64;
                let cy = self.center_y + (y as f64 - h as f64 / 2.0) * scale * 2.0 / h as f64;
                let mut zr = 0.0f64;
                let mut zi = 0.0f64;
                let mut iter = 0u32;
                while iter < max_iter && zr * zr + zi * zi < 4.0 {
                    let tmp = zr * zr - zi * zi + cx;
                    zi = 2.0 * zr * zi + cy;
                    zr = tmp;
                    iter += 1;
                }
                if iter == max_iter {
                    frame[y][x] = Cell { ch: '█', fg: Color::Rgb { r: 0, g: 0, b: 0 }, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
                } else {
                    let t = iter as f64 / max_iter as f64;
                    let hue = (t * 3.0 + self.tick as f64 * 0.005) % 1.0;
                    let val = (t * 0.8 + 0.2) * (0.7 + 0.3 * breath);
                    let (r, g, b) = hsv_to_rgb(hue, 0.9, val);
                    let char_idx = (t * chars.len() as f64) as usize;
                    let ch = chars[char_idx.min(chars.len() - 1)];
                    frame[y][x] = Cell { ch, fg: Color::Rgb { r, g, b }, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
                }
            }
        }
        frame
    }
}
