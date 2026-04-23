use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Wave {
    freq: f64,
    amp: f64,
    phase: f64,
    phase_speed: f64,
    color: Color,
    label: &'static str,
}

pub struct Oscilloscope {
    waves: Vec<Wave>,
    tick: u64,
}

impl Oscilloscope {
    pub fn new() -> Self {
        Oscilloscope {
            waves: vec![
                Wave { freq: 1.0,  amp: 0.30, phase: 0.0, phase_speed: 0.05,  color: Color::Rgb { r: 0, g: 255, b: 80 },  label: "1Hz" },
                Wave { freq: 2.0,  amp: 0.20, phase: 0.5, phase_speed: 0.08,  color: Color::Rgb { r: 0, g: 180, b: 255 },  label: "2Hz" },
                Wave { freq: 3.0,  amp: 0.15, phase: 1.0, phase_speed: 0.13,  color: Color::Rgb { r: 255, g: 200, b: 0 },   label: "3Hz" },
                Wave { freq: 5.0,  amp: 0.10, phase: 0.2, phase_speed: 0.21,  color: Color::Rgb { r: 255, g: 80, b: 80 },   label: "5Hz" },
            ],
            tick: 0,
        }
    }
}

impl Animation for Oscilloscope {
    fn name(&self) -> &'static str { "oscilloscope" }
    fn description(&self) -> &'static str { "〰️  Oscilloscope — overlapping sine waves on a CRT" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Lissajous patterns!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        self.tick += 1;
        for w in &mut self.waves {
            w.phase += w.phase_speed;
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;

        // background: dark with subtle grid
        for y in 0..h {
            for x in 0..w {
                let grid = if x % 10 == 0 || y % 5 == 0 {
                    Color::Rgb { r: 0, g: 30, b: 10 }
                } else {
                    Color::Rgb { r: 0, g: 10, b: 5 }
                };
                frame[y][x] = Cell { ch: ' ', fg: Color::Reset, bg: grid };
            }
        }

        // border
        let border_fg = Color::Rgb { r: 0, g: 150, b: 50 };
        let put = |frame: &mut Frame, x: usize, y: usize, ch: char, fg: Color| {
            if x < w && y < h {
                frame[y][x] = Cell { ch, fg, bg: Color::Rgb { r: 0, g: 5, b: 2 } };
            }
        };

        // top border
        let title = "─ OSCILLOSCOPE ─";
        let tlen = title.len();
        let ts = w.saturating_sub(tlen) / 2;
        put(&mut frame, 0, 0, '┌', border_fg);
        for x in 1..w.saturating_sub(1) {
            if x >= ts && x < ts + tlen {
                let ch = title.chars().nth(x - ts).unwrap_or('─');
                put(&mut frame, x, 0, ch, border_fg);
            } else {
                put(&mut frame, x, 0, '─', border_fg);
            }
        }
        if w > 1 { put(&mut frame, w - 1, 0, '┐', border_fg); }
        // bottom border
        put(&mut frame, 0, h.saturating_sub(1), '└', border_fg);
        for x in 1..w.saturating_sub(1) {
            put(&mut frame, x, h.saturating_sub(1), '─', border_fg);
        }
        if w > 1 { put(&mut frame, w - 1, h.saturating_sub(1), '┘', border_fg); }
        // side borders
        for y in 1..h.saturating_sub(1) {
            put(&mut frame, 0, y, '│', border_fg);
            if w > 1 { put(&mut frame, w - 1, y, '│', border_fg); }
        }

        // center line
        let mid_y = h / 2;
        for x in 1..w.saturating_sub(1) {
            if frame[mid_y][x].ch == ' ' {
                frame[mid_y][x] = Cell { ch: '─', fg: Color::Rgb { r: 0, g: 60, b: 20 }, bg: Color::Rgb { r: 0, g: 5, b: 2 } };
            }
        }

        // count occupancy for overlap detection
        let mut occupancy = vec![vec![0usize; w]; h];

        // draw waves
        let inner_w = w.saturating_sub(2) as f64;
        let inner_h = h.saturating_sub(2) as f64;
        for wave in &self.waves {
            // compute y positions for each x
            let ys: Vec<i32> = (0..w.saturating_sub(2)).map(|xi| {
                let t = xi as f64 / inner_w * std::f64::consts::TAU * wave.freq;
                let yval = (t + wave.phase).sin() * wave.amp;
                let cy = (mid_y as f64 + yval * inner_h / 2.0).round() as i32;
                cy
            }).collect();

            for xi in 0..ys.len() {
                let cy = ys[xi];
                let x = xi + 1;
                if cy >= 0 && (cy as usize) < h {
                    let y = cy as usize;
                    occupancy[y][x] += 1;
                    let ch = if xi > 0 {
                        let prev = ys[xi - 1];
                        let dy = cy - prev;
                        if dy.abs() <= 1 { '─' } else if dy > 0 { '\\' } else { '/' }
                    } else { '·' };
                    let fg = if occupancy[y][x] > 1 {
                        Color::Rgb { r: 255, g: 255, b: 255 }
                    } else {
                        wave.color
                    };
                    frame[y][x] = Cell { ch, fg, bg: Color::Rgb { r: 0, g: 5, b: 2 } };
                }
                let _ = ys[xi]; // suppress unused warning
            }
        }

        // labels at bottom right
        let label_x = w.saturating_sub(16);
        for (i, wave) in self.waves.iter().enumerate() {
            let ly = h.saturating_sub(self.waves.len() + 1) + i;
            if ly >= h { break; }
            let label = format!("─ {}", wave.label);
            for (j, ch) in label.chars().enumerate() {
                let lx = label_x + j;
                if lx < w {
                    frame[ly][lx] = Cell { ch, fg: wave.color, bg: Color::Rgb { r: 0, g: 5, b: 2 } };
                }
            }
        }

        frame
    }
}
