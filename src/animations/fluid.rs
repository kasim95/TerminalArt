use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct Fluid {
    vel_x: Vec<Vec<f64>>,
    vel_y: Vec<Vec<f64>>,
    density: Vec<Vec<f64>>,
    tmp_d: Vec<Vec<f64>>,
    tmp_vx: Vec<Vec<f64>>,
    tmp_vy: Vec<Vec<f64>>,
    tick: u64,
    gw: usize,
    gh: usize,
}

impl Fluid {
    pub fn new() -> Self {
        Fluid { vel_x: vec![], vel_y: vec![], density: vec![], tmp_d: vec![], tmp_vx: vec![], tmp_vy: vec![], tick: 0, gw: 0, gh: 0 }
    }

    fn init_grid(&mut self, w: usize, h: usize) {
        self.gw = w; self.gh = h;
        self.vel_x = vec![vec![0.0; w]; h];
        self.vel_y = vec![vec![0.0; w]; h];
        self.density = vec![vec![0.0; w]; h];
        self.tmp_d = vec![vec![0.0; w]; h];
        self.tmp_vx = vec![vec![0.0; w]; h];
        self.tmp_vy = vec![vec![0.0; w]; h];
        let mut rng = rand::thread_rng();
        for tick in 0..20u64 {
            Self::inject_at(&mut self.density, &mut self.vel_x, w, h, tick, &mut rng);
            Self::physics_step(&mut self.density, &mut self.vel_x, &mut self.vel_y, &mut self.tmp_d, &mut self.tmp_vx, &mut self.tmp_vy, w, h, tick);
        }
    }

    fn inject_at(density: &mut Vec<Vec<f64>>, vel_x: &mut Vec<Vec<f64>>, w: usize, h: usize, tick: u64, rng: &mut impl Rng) {
        if h < 2 { return; }
        let cx = w / 2;
        let sy = h - 2;
        let offsets: [i32; 5] = [-4, -2, 0, 2, 4];
        for (i, &off) in offsets.iter().enumerate() {
            let sx = (cx as i32 + off).clamp(0, w as i32 - 1) as usize;
            let d: f64 = rng.gen_range(0.6..1.0);
            density[sy][sx] = (density[sy][sx] + d).min(1.0);
            let dir = if (tick + i as u64) % 2 == 0 { 1.0f64 } else { -1.0f64 };
            vel_x[sy][sx] += dir * 0.3;
        }
    }

    fn physics_step(
        density: &mut Vec<Vec<f64>>,
        vel_x: &mut Vec<Vec<f64>>,
        vel_y: &mut Vec<Vec<f64>>,
        tmp_d: &mut Vec<Vec<f64>>,
        tmp_vx: &mut Vec<Vec<f64>>,
        tmp_vy: &mut Vec<Vec<f64>>,
        w: usize, h: usize, tick: u64,
    ) {
        let diff = 0.15f64;
        let cx = w / 2;
        let cy = h / 2;
        let obs_r = (w.min(h) as f64) / 8.0;

        for y in 0..h {
            for x in 0..w {
                let d = density[y][x];
                vel_y[y][x] -= 0.08 * d;
                vel_x[y][x] += (tick as f64 * 0.1 + y as f64 * 0.3).sin() * 0.05;
                vel_x[y][x] *= 0.98;
                vel_y[y][x] *= 0.98;
            }
        }

        for y in 0..h {
            for x in 0..w {
                let left = if x > 0 { density[y][x-1] } else { density[y][x] };
                let right = if x+1 < w { density[y][x+1] } else { density[y][x] };
                let up = if y > 0 { density[y-1][x] } else { density[y][x] };
                let down = if y+1 < h { density[y+1][x] } else { density[y][x] };
                tmp_d[y][x] = (density[y][x] + diff * (left + right + up + down - 4.0 * density[y][x])).clamp(0.0, 1.0);
            }
        }

        for y in 0..h {
            for x in 0..w {
                let ox = (x as f64 - vel_x[y][x]).clamp(0.0, w as f64 - 1.001);
                let oy = (y as f64 - vel_y[y][x]).clamp(0.0, h as f64 - 1.001);
                let ix = ox as usize; let iy = oy as usize;
                let fx = ox - ix as f64; let fy = oy - iy as f64;
                let ix1 = (ix+1).min(w-1); let iy1 = (iy+1).min(h-1);
                density[y][x] = (tmp_d[iy][ix]*(1.0-fx)*(1.0-fy) + tmp_d[iy][ix1]*fx*(1.0-fy) + tmp_d[iy1][ix]*(1.0-fx)*fy + tmp_d[iy1][ix1]*fx*fy).clamp(0.0, 1.0);
            }
        }

        for y in 0..h {
            for x in 0..w {
                let ox = (x as f64 - vel_x[y][x]).clamp(0.0, w as f64 - 1.001);
                let oy = (y as f64 - vel_y[y][x]).clamp(0.0, h as f64 - 1.001);
                let ix = ox as usize; let iy = oy as usize;
                let fx = ox - ix as f64; let fy = oy - iy as f64;
                let ix1 = (ix+1).min(w-1); let iy1 = (iy+1).min(h-1);
                tmp_vx[y][x] = vel_x[iy][ix]*(1.0-fx)*(1.0-fy) + vel_x[iy][ix1]*fx*(1.0-fy) + vel_x[iy1][ix]*(1.0-fx)*fy + vel_x[iy1][ix1]*fx*fy;
                tmp_vy[y][x] = vel_y[iy][ix]*(1.0-fx)*(1.0-fy) + vel_y[iy][ix1]*fx*(1.0-fy) + vel_y[iy1][ix]*(1.0-fx)*fy + vel_y[iy1][ix1]*fx*fy;
            }
        }
        for y in 0..h { for x in 0..w { vel_x[y][x] = tmp_vx[y][x]; vel_y[y][x] = tmp_vy[y][x]; } }

        for y in 0..h { for x in 0..w { density[y][x] *= 0.985; } }

        for y in 0..h {
            for x in 0..w {
                let dx = x as f64 - cx as f64;
                let dy = y as f64 - cy as f64;
                if (dx*dx + dy*dy).sqrt() < obs_r {
                    density[y][x] *= 0.7;
                    vel_x[y][x] *= 0.7;
                    vel_y[y][x] *= 0.7;
                }
            }
        }
    }
}

impl Animation for Fluid {
    fn name(&self) -> &'static str { "fluid" }
    fn description(&self) -> &'static str { "💨 ASCII fluid dynamics — smoke rising from heat sources" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Watch the fluid flow!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let w = width as usize; let h = height as usize;
        if self.gw == 0 || self.gw != w || self.gh != h { self.init_grid(w, h); }
        self.tick += 1;
        let mut rng = rand::thread_rng();
        let tick = self.tick;
        Self::inject_at(&mut self.density, &mut self.vel_x, w, h, tick, &mut rng);
        Self::physics_step(&mut self.density, &mut self.vel_x, &mut self.vel_y, &mut self.tmp_d, &mut self.tmp_vx, &mut self.tmp_vy, w, h, tick);
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;
        let chars = [' ', '·', '░', '▒', '▓', '█'];
        for y in 0..h.min(self.gh) {
            for x in 0..w.min(self.gw) {
                let d = self.density[y][x];
                if d < 0.04 { frame[y][x] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 0 } }; continue; }
                let idx = ((d * 5.0) as usize).min(5);
                let ch = chars[idx];
                let fg = if d < 0.2 {
                    Color::Rgb { r: 30, g: 0, b: 50 }
                } else if d < 0.5 {
                    let t = (d - 0.2) / 0.3;
                    Color::Rgb { r: (30.0 + t * 98.0) as u8, g: (t * 128.0) as u8, b: (50.0 + t * 78.0) as u8 }
                } else {
                    let t = ((d - 0.5) / 0.5).min(1.0);
                    Color::Rgb { r: (128.0 + t * 127.0) as u8, g: (128.0 + t * 127.0) as u8, b: (128.0 + t * 72.0) as u8 }
                };
                frame[y][x] = Cell { ch, fg, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
            }
        }
        frame
    }
}
