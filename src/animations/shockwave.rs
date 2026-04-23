use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct ShockWave {
    cx: f64,
    cy: f64,
    radius: f64,
    max_radius: f64,
    intensity: f64,
}

pub struct Shockwave {
    waves: Vec<ShockWave>,
    tick: u64,
    next_wave: u64,
}

impl Shockwave {
    pub fn new() -> Self {
        Shockwave {
            waves: vec![],
            tick: 0,
            next_wave: 20,
        }
    }
}

impl Animation for Shockwave {
    fn name(&self) -> &'static str { "shockwave" }
    fn description(&self) -> &'static str { "💥 Bass drop shockwaves — concentric expanding rings" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Feel the bass!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let mut rng = rand::thread_rng();
        let w = width as f64;
        let h = height as f64;
        self.tick += 1;
        // spawn new wave
        if self.tick >= self.next_wave {
            let cx = rng.gen_range(w * 0.2..w * 0.8);
            let cy = rng.gen_range(h * 0.2..h * 0.8);
            let max_r = (w * 0.6).max(h * 1.2);
            self.waves.push(ShockWave {
                cx, cy,
                radius: 0.0,
                max_radius: max_r,
                intensity: 1.0,
            });
            self.next_wave = self.tick + rng.gen_range(40..80);
        }
        // expand waves
        for wave in &mut self.waves {
            wave.radius += 1.2;
            wave.intensity = (1.0 - wave.radius / wave.max_radius).max(0.0);
        }
        self.waves.retain(|w| w.radius < w.max_radius);
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;

        for row in frame.iter_mut() {
            for cell in row.iter_mut() {
                *cell = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        }

        for wave in &self.waves {
            let t = wave.intensity;
            // color: white/yellow at start, blue/purple at end
            let r = (t * 255.0) as u8;
            let g = (t * 200.0) as u8;
            let b = ((1.0 - t) * 180.0 + t * 50.0) as u8;

            // draw ring at radius (accounting for terminal aspect ratio ~2:1)
            let r_f = wave.radius;
            // sample angles
            let steps = (r_f * std::f64::consts::TAU * 1.5) as usize;
            let steps = steps.max(8).min(2000);
            for i in 0..steps {
                let angle = i as f64 / steps as f64 * std::f64::consts::TAU;
                // terminals are roughly 2x taller per char, so scale x by 2
                let px = (wave.cx + angle.cos() * r_f * 2.0).round() as i32;
                let py = (wave.cy + angle.sin() * r_f).round() as i32;
                if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    let px = px as usize;
                    let py = py as usize;
                    // pick char based on angle
                    let ch = {
                        let cos_a = angle.cos().abs();
                        let sin_a = angle.sin().abs();
                        if cos_a > 0.85 { '-' }
                        else if sin_a > 0.85 { '|' }
                        else if (angle.cos() * angle.sin()) > 0.0 { '\\' }
                        else { '/' }
                    };
                    // blend: brighter wave overwrites dim
                    let existing = &frame[py][px];
                    let should_write = existing.ch == ' ' || t > 0.5;
                    if should_write {
                        frame[py][px] = Cell { ch, fg: Color::Rgb { r, g, b }, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
                    }
                }
            }
        }
        frame
    }
}
