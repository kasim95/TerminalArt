use crossterm::style::Color;
use super::{Animation, AnimationConfig, AuroraColor, Cell, Frame, new_frame};

pub struct Aurora {
    time: f64,
    stars: Vec<(usize, usize)>,
    aurora_color: AuroraColor,
}

impl Aurora {
    pub fn new() -> Self {
        Aurora { time: 0.0, stars: Vec::new(), aurora_color: AuroraColor::Green }
    }

    fn aurora_band_color(phase: f64, color: &AuroraColor, intensity: f64) -> Color {
        let i = (intensity * 255.0) as u8;
        match color {
            AuroraColor::Green  => Color::Rgb { r: 0, g: i, b: (i as f64 * 0.3) as u8 },
            AuroraColor::Blue   => Color::Rgb { r: 0, g: (i as f64 * 0.4) as u8, b: i },
            AuroraColor::Purple => Color::Rgb { r: (i as f64 * 0.6) as u8, g: 0, b: i },
            AuroraColor::Rainbow => hsv_to_rgb((phase * 360.0) % 360.0, 1.0, intensity),
        }
    }
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> Color {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match h as u32 {
        0..=59    => (c, x, 0.0),
        60..=119  => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _         => (c, 0.0, x),
    };
    Color::Rgb {
        r: ((r1 + m) * 255.0) as u8,
        g: ((g1 + m) * 255.0) as u8,
        b: ((b1 + m) * 255.0) as u8,
    }
}

impl Animation for Aurora {
    fn name(&self) -> &'static str { "aurora" }
    fn description(&self) -> &'static str { "Aurora borealis -- the northern lights dance overhead" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, config: &AnimationConfig) {
        self.time += 0.02;
        self.aurora_color = config.aurora_color.clone();

        if self.stars.is_empty() {
            let w = width as usize;
            let h = height as usize;
            let sky_rows = h * 3 / 4;
            use rand::Rng;
            let mut rng = rand::thread_rng();
            self.stars = (0..80).map(|_| {
                (rng.gen_range(0..w.max(1)), rng.gen_range(0..sky_rows.max(1)))
            }).collect();
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        // Deep night sky
        for row in 0..h {
            for col in 0..w {
                frame[row][col] = Cell {
                    ch: ' ',
                    fg: Color::Reset,
                    bg: Color::Rgb { r: 0, g: 0, b: 10 },
                };
            }
        }

        // Stars
        let star_chars = ['.', '.', '*', '+'];
        for (i, &(sx, sy)) in self.stars.iter().enumerate() {
            if sy < h && sx < w {
                let twinkle = (self.time * 3.0 + i as f64 * 0.7).sin() * 0.5 + 0.5;
                let brightness = (100.0 + twinkle * 155.0) as u8;
                let ch = star_chars[i % star_chars.len()];
                frame[sy][sx] = Cell {
                    ch,
                    fg: Color::Rgb { r: brightness, g: brightness, b: brightness },
                    bg: Color::Rgb { r: 0, g: 0, b: 10 },
                };
            }
        }

        // Aurora bands
        let aurora_height = h / 2;
        let num_bands = 5;

        for band in 0..num_bands {
            let band_phase = band as f64 * std::f64::consts::TAU / num_bands as f64;
            let base_row = h / 8 + band * (aurora_height / num_bands.max(1));
            let band_height = aurora_height / num_bands.max(1) + 2;

            for col in 0..w {
                let x = col as f64 / w as f64;
                let wave = (x * 6.0 + self.time * 0.8 + band_phase).sin() * 3.0
                    + (x * 3.0 + self.time * 0.5 + band_phase * 0.5).sin() * 2.0
                    + (x * 10.0 + self.time * 1.5).sin() * 1.0;

                let center_row = (base_row as f64 + wave) as i32;

                for dy in 0..band_height {
                    let row = center_row + dy as i32;
                    if row < 0 || row >= h as i32 { continue; }
                    let row = row as usize;

                    let dist = dy as f64 - band_height as f64 / 2.0;
                    let falloff = (-dist * dist / (band_height as f64 * 2.0)).exp();
                    let intensity = falloff * 0.6;

                    if intensity < 0.05 { continue; }

                    let color_phase = x + self.time * 0.1 + band_phase * 0.2;
                    let aurora_fg = Self::aurora_band_color(color_phase, &self.aurora_color, intensity);

                    let ch = if intensity > 0.4 {
                        '\u{2593}'
                    } else if intensity > 0.25 {
                        '\u{2592}'
                    } else if intensity > 0.12 {
                        '\u{2591}'
                    } else {
                        ' '
                    };

                    if ch != ' ' {
                        let existing_bg = frame[row][col].bg;
                        frame[row][col] = Cell { ch, fg: aurora_fg, bg: existing_bg };
                    }
                }
            }
        }

        // Horizon glow
        let horizon = h * 3 / 4;
        if horizon < h {
            for col in 0..w {
                let x = col as f64 / w as f64;
                let glow = (x * 4.0 + self.time * 0.3).sin() * 0.3 + 0.7;
                let g = (glow * 60.0) as u8;
                let b_val = (glow * 30.0) as u8;
                let existing_bg = frame[horizon][col].bg;
                frame[horizon][col] = Cell {
                    ch: '\u{2581}',
                    fg: Color::Rgb { r: 0, g: g, b: b_val },
                    bg: existing_bg,
                };
            }
        }

        frame
    }
}
