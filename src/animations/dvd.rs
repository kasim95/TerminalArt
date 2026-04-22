use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

const DVD_LOGO: &[&str] = &[
    "+---------+",
    "| D V D   |",
    "+---------+",
    " \\       / ",
    "  +-----+  ",
];

const COLORS: &[Color] = &[
    Color::Rgb { r: 255, g: 80,  b: 80  },
    Color::Rgb { r: 80,  g: 255, b: 80  },
    Color::Rgb { r: 80,  g: 80,  b: 255 },
    Color::Rgb { r: 255, g: 255, b: 80  },
    Color::Rgb { r: 255, g: 80,  b: 255 },
    Color::Rgb { r: 80,  g: 255, b: 255 },
    Color::Rgb { r: 255, g: 160, b: 80  },
];

pub struct Dvd {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    color_idx: usize,
    bounces: u64,
}

impl Dvd {
    pub fn new() -> Self {
        Dvd { x: 5.0, y: 3.0, vx: 0.4, vy: 0.2, color_idx: 0, bounces: 0 }
    }

    fn logo_width() -> usize {
        DVD_LOGO.iter().map(|l| l.chars().count()).max().unwrap_or(11)
    }

    fn logo_height() -> usize {
        DVD_LOGO.len()
    }
}

impl Animation for Dvd {
    fn name(&self) -> &'static str { "dvd" }
    fn description(&self) -> &'static str { "Classic DVD logo bouncing around the terminal" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        let w = width as f64;
        let h = height as f64;
        let lw = Self::logo_width() as f64;
        let lh = Self::logo_height() as f64;

        self.x += self.vx;
        self.y += self.vy;

        let mut bounced = false;

        if self.x <= 0.0 {
            self.x = 0.0;
            self.vx = self.vx.abs();
            bounced = true;
        } else if self.x + lw >= w {
            self.x = w - lw;
            self.vx = -self.vx.abs();
            bounced = true;
        }

        if self.y <= 0.0 {
            self.y = 0.0;
            self.vy = self.vy.abs();
            bounced = true;
        } else if self.y + lh >= h {
            self.y = h - lh;
            self.vy = -self.vy.abs();
            bounced = true;
        }

        if bounced {
            self.bounces += 1;
            self.color_idx = (self.color_idx + 1) % COLORS.len();
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        for row in 0..h {
            for col in 0..w {
                frame[row][col] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Black };
            }
        }

        let color = COLORS[self.color_idx];
        let start_col = self.x as usize;
        let start_row = self.y as usize;

        for (dy, line) in DVD_LOGO.iter().enumerate() {
            let row = start_row + dy;
            if row >= h { break; }
            for (dx, ch) in line.chars().enumerate() {
                let col = start_col + dx;
                if col >= w { break; }
                if ch != ' ' {
                    frame[row][col] = Cell { ch, fg: color, bg: Color::Black };
                }
            }
        }

        // Bounce counter
        if h > 1 {
            let msg = format!(" Bounces: {} ", self.bounces);
            let msg_col = w.saturating_sub(msg.len());
            for (i, ch) in msg.chars().enumerate() {
                let col = msg_col + i;
                if col < w {
                    frame[h - 1][col] = Cell {
                        ch,
                        fg: Color::Rgb { r: 80, g: 80, b: 80 },
                        bg: Color::Black,
                    };
                }
            }
        }

        frame
    }
}
