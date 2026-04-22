use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, TimeOfDay, Wind, new_frame};

struct Fish {
    x: f64,
    depth: f64,
    speed: f64,
    dir: i32,
    kind: usize,
}

pub struct Ocean {
    fish: Vec<Fish>,
    boat_x: f64,
    boat_dir: i32,
    time: f64,
    current_tod: TimeOfDay,
    current_storm: bool,
}

impl Ocean {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let fish = (0..6).map(|_| Fish {
            x: rng.gen_range(0.0..1.0),
            depth: rng.gen_range(0.1..0.9),
            speed: rng.gen_range(0.002..0.006),
            dir: if rng.gen_bool(0.5) { 1 } else { -1 },
            kind: rng.gen_range(0..3),
        }).collect();
        Ocean {
            fish,
            boat_x: 0.3,
            boat_dir: 1,
            time: 0.0,
            current_tod: TimeOfDay::Day,
            current_storm: false,
        }
    }

    fn wave_height(x: f64, t: f64, storm: bool) -> f64 {
        let mut h = 0.0f64;
        h += (x * 0.08 + t * 0.6).sin() * 1.8;
        h += (x * 0.13 + t * 1.1 + 1.0).sin() * 1.0;
        h += (x * 0.25 + t * 1.8 + 2.0).sin() * 0.5;
        if storm {
            h += (x * 0.04 + t * 0.4).sin() * 4.0;
            h += (x * 0.35 + t * 2.5).sin() * 1.2;
        }
        h
    }

    fn sky_color(row: f64, total_rows: f64, time: &TimeOfDay) -> Color {
        let t = row / total_rows;
        match time {
            TimeOfDay::Day => {
                let r = lerp(30.0,  135.0, t) as u8;
                let g = lerp(100.0, 180.0, t) as u8;
                let b = lerp(220.0, 240.0, t) as u8;
                Color::Rgb { r, g, b }
            }
            TimeOfDay::Sunset => {
                let r = lerp(20.0, 255.0, t) as u8;
                let g = lerp(10.0, 120.0, t) as u8;
                let b = lerp(60.0,  60.0, t) as u8;
                Color::Rgb { r, g, b }
            }
            TimeOfDay::Night => {
                let v = lerp(5.0, 25.0, t) as u8;
                Color::Rgb { r: 0, g: 0, b: v }
            }
        }
    }

    fn water_color(depth: f64, storm: bool) -> Color {
        if storm {
            let v = lerp(80.0, 20.0, depth) as u8;
            Color::Rgb { r: v / 4, g: v / 2, b: v }
        } else {
            let r = lerp(0.0,   10.0, depth) as u8;
            let g = lerp(120.0, 40.0, depth) as u8;
            let b = lerp(200.0, 80.0, depth) as u8;
            Color::Rgb { r, g, b }
        }
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

impl Animation for Ocean {
    fn name(&self) -> &'static str { "ocean" }
    fn description(&self) -> &'static str { "Ocean waves with fish, a boat, and sky" }

    fn update(&mut self, _frame: u64, width: u16, _height: u16, config: &AnimationConfig) {
        self.time += 0.05;
        self.current_tod = config.time_of_day.clone();
        self.current_storm = config.storm;

        let w = width as f64;
        let wind_push: f64 = match config.wind {
            Wind::Left  => -0.001,
            Wind::Right =>  0.001,
            Wind::None  =>  0.0,
        };

        for fish in &mut self.fish {
            fish.x += fish.speed * fish.dir as f64 + wind_push;
            if fish.x > 1.1 { fish.x = -0.1; }
            if fish.x < -0.1 { fish.x = 1.1; }
        }

        self.boat_x += 0.001 * self.boat_dir as f64 + wind_push * 2.0;
        if self.boat_x > 0.85 { self.boat_dir = -1; }
        if self.boat_x < 0.05 { self.boat_dir =  1; }

        let _ = w;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;
        let t = self.time;
        let storm = self.current_storm;
        let tod = &self.current_tod;

        let sky_rows = (h as f64 * 0.45) as usize;

        // Sky
        for row in 0..sky_rows {
            let sky_bg = Self::sky_color(row as f64, sky_rows as f64, tod);
            for col in 0..w {
                frame[row][col] = Cell { ch: ' ', fg: Color::Reset, bg: sky_bg };
            }
        }

        // Celestial body
        if sky_rows > 3 && w > 10 {
            let sun_row = 2usize;
            let sun_col = w.saturating_sub(8);
            let (ch, color) = match tod {
                TimeOfDay::Night  => ('*', Color::Rgb { r: 240, g: 240, b: 200 }),
                TimeOfDay::Sunset => ('*', Color::Rgb { r: 255, g: 140, b: 0   }),
                TimeOfDay::Day    => ('*', Color::Rgb { r: 255, g: 230, b: 50  }),
            };
            frame[sun_row][sun_col] = Cell {
                ch,
                fg: color,
                bg: Self::sky_color(sun_row as f64, sky_rows as f64, tod),
            };
            if sun_col + 1 < w {
                frame[sun_row][sun_col + 1] = Cell {
                    ch: '*',
                    fg: color,
                    bg: Self::sky_color(sun_row as f64, sky_rows as f64, tod),
                };
            }
        }

        // Stars at night
        if matches!(tod, TimeOfDay::Night) {
            let star_positions = [(3,5),(2,15),(1,25),(4,35),(2,45),(3,55),(1,65),(4,75),(2,85)];
            for &(sr, sc) in &star_positions {
                if sr < sky_rows && sc < w {
                    frame[sr][sc] = Cell {
                        ch: '.',
                        fg: Color::Rgb { r: 200, g: 200, b: 220 },
                        bg: Self::sky_color(sr as f64, sky_rows as f64, tod),
                    };
                }
            }
        }

        // Water and waves
        let wave_amp = (h as f64 * 0.05).max(1.5);

        for col in 0..w {
            let x = col as f64;
            let wave_offset = (Self::wave_height(x, t, storm) * wave_amp / 3.0) as i32;
            let water_start = (sky_rows as i32 + wave_offset).max(0).min(h as i32 - 1) as usize;

            for row in sky_rows..h {
                let depth = (row - sky_rows) as f64 / (h - sky_rows).max(1) as f64;
                let water_color = Self::water_color(depth, storm);
                let ch = if row == water_start {
                    let crest = ['~', '~', '~', '~'];
                    crest[col % 4]
                } else {
                    ' '
                };
                let fg = if row == water_start {
                    Color::Rgb { r: 200, g: 235, b: 255 }
                } else {
                    Color::Reset
                };
                frame[row][col] = Cell { ch, fg, bg: water_color };
            }
        }

        // Fish
        let fish_right = ["><>", "<><", ">o>"];
        let fish_left  = ["<><", "><>", "<o<"];
        for fish in &self.fish {
            let fx = (fish.x * w as f64) as i32;
            let fy_water = (fish.depth * (h - sky_rows) as f64) as usize + sky_rows;
            if fy_water < h {
                let sprite = if fish.dir > 0 { fish_right[fish.kind % 3] } else { fish_left[fish.kind % 3] };
                for (i, ch) in sprite.chars().enumerate() {
                    let cx = (fx + i as i32).max(0) as usize;
                    if cx < w && ch != ' ' {
                        let depth = (fy_water - sky_rows) as f64 / (h - sky_rows).max(1) as f64;
                        frame[fy_water][cx] = Cell {
                            ch,
                            fg: Color::Rgb { r: 255, g: 200, b: 100 },
                            bg: Self::water_color(depth, storm),
                        };
                    }
                }
            }
        }

        // Boat
        let bx = (self.boat_x * w as f64) as usize;
        let boat_row = sky_rows.saturating_sub(1).max(1);
        if bx < w && boat_row < h {
            let sail_chars = ["\\", "|", "/"];
            let hull_chars = ["=", "=", "="];
            // Simple ASCII boat
            let sail_row = boat_row.saturating_sub(1);
            if sail_row < h && bx + 2 < w {
                for (i, ch_str) in sail_chars.iter().enumerate() {
                    let c = bx + i;
                    if c < w {
                        frame[sail_row][c] = Cell {
                            ch: ch_str.chars().next().unwrap(),
                            fg: Color::Rgb { r: 240, g: 240, b: 240 },
                            bg: Self::sky_color(sail_row as f64, sky_rows as f64, tod),
                        };
                    }
                }
            }
            if bx + 3 < w {
                for (i, ch_str) in hull_chars.iter().enumerate() {
                    let c = bx + i;
                    if c < w {
                        let depth_here = 0.0f64;
                        let wc = Self::water_color(depth_here, storm);
                        frame[boat_row][c] = Cell {
                            ch: ch_str.chars().next().unwrap(),
                            fg: Color::Rgb { r: 180, g: 120, b: 60 },
                            bg: wc,
                        };
                    }
                }
            }
        }

        frame
    }
}
