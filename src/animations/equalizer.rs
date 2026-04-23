use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct Equalizer {
    bars: Vec<f64>,
    targets: Vec<f64>,
    peaks: Vec<f64>,
    peak_timers: Vec<f64>,
    tick: u64,
    next_beat: u64,
}

impl Equalizer {
    pub fn new() -> Self {
        let n = 32;
        let mut rng = rand::thread_rng();
        let bars: Vec<f64> = (0..n).map(|_| rng.gen_range(0.1..0.5)).collect();
        let peaks = bars.clone();
        Equalizer {
            targets: bars.clone(),
            bars,
            peaks,
            peak_timers: vec![0.0; n],
            tick: 0,
            next_beat: 50,
        }
    }

    fn bar_color(idx: usize, n: usize) -> Color {
        let t = idx as f64 / n as f64;
        if t < 0.25 {
            Color::Rgb { r: 255, g: (t * 4.0 * 160.0) as u8, b: 0 }
        } else if t < 0.5 {
            let s = (t - 0.25) * 4.0;
            Color::Rgb { r: (255.0 * (1.0 - s)) as u8, g: 200, b: 0 }
        } else if t < 0.75 {
            Color::Rgb { r: 0, g: 200, b: (( t - 0.5) * 4.0 * 255.0) as u8 }
        } else {
            Color::Rgb { r: 0, g: (255.0 * (1.0 - (t - 0.75) * 4.0)) as u8, b: 255 }
        }
    }
}

impl Animation for Equalizer {
    fn name(&self) -> &'static str { "equalizer" }
    fn description(&self) -> &'static str { "🎵 Terminal equalizer spectrum with peak dots" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Feel the beat!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let mut rng = rand::thread_rng();
        let n = self.bars.len();
        self.tick += 1;
        // beat drop
        if self.tick >= self.next_beat {
            for i in 0..n {
                let bass_boost = if i < 5 { 1.0 } else { 0.5 };
                self.targets[i] = rng.gen_range(0.5..1.0) * bass_boost + rng.gen_range(0.0..0.3);
                self.targets[i] = self.targets[i].min(1.0);
            }
            self.next_beat = self.tick + rng.gen_range(40..80);
        } else {
            // random target drift
            for i in 0..n {
                if rng.gen_bool(0.15) {
                    let variance = if i < 5 { 0.4 } else { 0.25 };
                    self.targets[i] = (rng.gen_range(0.05f64..variance + 0.1)).min(1.0);
                }
            }
        }
        // lerp bars toward targets
        for i in 0..n {
            self.bars[i] += (self.targets[i] - self.bars[i]) * 0.3;
            // update peaks
            if self.bars[i] >= self.peaks[i] {
                self.peaks[i] = self.bars[i];
                self.peak_timers[i] = 0.0;
            } else {
                self.peak_timers[i] += 1.0;
                if self.peak_timers[i] > 20.0 {
                    self.peaks[i] -= 0.02;
                    self.peaks[i] = self.peaks[i].max(0.0);
                }
            }
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;

        // background
        for row in frame.iter_mut() {
            for cell in row.iter_mut() {
                *cell = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        }

        // title
        let title = "♪ EQUALIZER ♪";
        let tx = w.saturating_sub(title.len()) / 2;
        for (i, ch) in title.chars().enumerate() {
            if tx + i < w {
                frame[0][tx + i] = Cell { ch, fg: Color::Rgb { r: 0, g: 220, b: 220 }, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        }

        let n = self.bars.len();
        let usable_h = h.saturating_sub(3) as f64;
        let bar_w = (w / n).max(1);
        for i in 0..n {
            let bar_h = (self.bars[i] * usable_h) as usize;
            let peak_h = (self.peaks[i] * usable_h) as usize;
            let fg = Self::bar_color(i, n);
            let base_y = h.saturating_sub(2);
            for row in 0..bar_h {
                let cy = base_y.saturating_sub(row);
                if cy >= h || cy == 0 { continue; }
                for bx in 0..bar_w.saturating_sub(1) {
                    let cx = i * bar_w + bx;
                    if cx < w {
                        frame[cy][cx] = Cell { ch: '█', fg, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
                    }
                }
            }
            // peak dot
            if peak_h > 0 {
                let py = base_y.saturating_sub(peak_h);
                if py < h && py > 0 {
                    for bx in 0..bar_w.saturating_sub(1) {
                        let cx = i * bar_w + bx;
                        if cx < w {
                            frame[py][cx] = Cell { ch: '▀', fg: Color::Rgb { r: 255, g: 255, b: 255 }, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
                        }
                    }
                }
            }
        }
        frame
    }
}
