use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct Tesseract {
    angle_xy: f64,
    angle_xz: f64,
    angle_xw: f64,
    angle_yw: f64,
    tick: u64,
}

impl Tesseract {
    pub fn new() -> Self {
        Tesseract {
            angle_xy: 0.0,
            angle_xz: 0.0,
            angle_xw: 0.0,
            angle_yw: 0.0,
            tick: 0,
        }
    }

    // 4D rotation in the xy plane
    fn rot_xy(v: [f64; 4], a: f64) -> [f64; 4] {
        let (s, c) = (a.sin(), a.cos());
        [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2], v[3]]
    }
    fn rot_xz(v: [f64; 4], a: f64) -> [f64; 4] {
        let (s, c) = (a.sin(), a.cos());
        [c * v[0] - s * v[2], v[1], s * v[0] + c * v[2], v[3]]
    }
    fn rot_xw(v: [f64; 4], a: f64) -> [f64; 4] {
        let (s, c) = (a.sin(), a.cos());
        [c * v[0] - s * v[3], v[1], v[2], s * v[0] + c * v[3]]
    }
    fn rot_yw(v: [f64; 4], a: f64) -> [f64; 4] {
        let (s, c) = (a.sin(), a.cos());
        [v[0], c * v[1] - s * v[3], v[2], s * v[1] + c * v[3]]
    }

    fn project_4d_to_3d(v: [f64; 4]) -> [f64; 3] {
        let w_dist = 2.0;
        let d = w_dist - v[3];
        let d = if d.abs() < 0.001 { 0.001 } else { d };
        [v[0] / d, v[1] / d, v[2] / d]
    }

    fn project_3d_to_2d(v: [f64; 3], w: f64, h: f64) -> (f64, f64) {
        let z_dist = 3.0;
        let d = z_dist - v[2];
        let d = if d.abs() < 0.001 { 0.001 } else { d };
        let x = v[0] / d * w * 0.35 + w / 2.0;
        let y = v[1] / d * h * 0.35 + h / 2.0;
        (x, y)
    }

    fn draw_line(frame: &mut Frame, x0: f64, y0: f64, x1: f64, y1: f64, fg: Color, w: usize, h: usize) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = (dx.abs().max(dy.abs()) as usize).max(1).min(500);
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let x = (x0 + t * dx).round() as i32;
            let y = (y0 + t * dy).round() as i32;
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                let ch = if dx.abs() > dy.abs() * 2.0 { '-' }
                    else if dy.abs() > dx.abs() * 2.0 { '|' }
                    else if (dx * dy) > 0.0 { '\\' }
                    else { '/' };
                frame[y as usize][x as usize] = Cell { ch, fg, bg: Color::Rgb { r: 0, g: 0, b: 10 } };
            }
        }
    }
}

impl Animation for Tesseract {
    fn name(&self) -> &'static str { "tesseract" }
    fn description(&self) -> &'static str { "🧊 Rotating wireframe tesseract (4D hypercube)" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. 4D geometry!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        self.angle_xy += 0.013;
        self.angle_xz += 0.017;
        self.angle_xw += 0.007;
        self.angle_yw += 0.011;
        self.tick += 1;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;

        // fill black
        for row in frame.iter_mut() {
            for cell in row.iter_mut() {
                *cell = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 10 } };
            }
        }

        // 16 vertices of tesseract: all (±1, ±1, ±1, ±1)
        let vertices: Vec<[f64; 4]> = (0..16).map(|i| {
            [
                if i & 1 != 0 { 1.0 } else { -1.0 },
                if i & 2 != 0 { 1.0 } else { -1.0 },
                if i & 4 != 0 { 1.0 } else { -1.0 },
                if i & 8 != 0 { 1.0 } else { -1.0 },
            ]
        }).collect();

        // rotate all vertices
        let rotated: Vec<[f64; 4]> = vertices.iter().map(|&v| {
            let v = Self::rot_xy(v, self.angle_xy);
            let v = Self::rot_xz(v, self.angle_xz);
            let v = Self::rot_xw(v, self.angle_xw);
            Self::rot_yw(v, self.angle_yw)
        }).collect();

        // project to 2D
        let projected: Vec<(f64, f64)> = rotated.iter().map(|&v| {
            let v3 = Self::project_4d_to_3d(v);
            Self::project_3d_to_2d(v3, w as f64, h as f64)
        }).collect();

        // 32 edges: vertices that differ in exactly one bit
        for i in 0..16 {
            for j in i + 1..16 {
                if (i ^ j as usize).count_ones() == 1 {
                    // inner cube: all bits in {0..7}, outer: {8..15}
                    let is_inner = i < 8 && j < 8;
                    let is_outer = i >= 8 && j >= 8;
                    let fg = if is_inner {
                        Color::Rgb { r: 0, g: 200, b: 255 }
                    } else if is_outer {
                        Color::Rgb { r: 200, g: 200, b: 200 }
                    } else {
                        Color::Rgb { r: 150, g: 80, b: 200 }
                    };
                    let (x0, y0) = projected[i];
                    let (x1, y1) = projected[j];
                    Self::draw_line(&mut frame, x0, y0, x1, y1, fg, w, h);
                }
            }
        }
        // draw vertices as dots
        for (i, &(px, py)) in projected.iter().enumerate() {
            let x = px.round() as i32;
            let y = py.round() as i32;
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                let fg = if i < 8 {
                    Color::Rgb { r: 0, g: 255, b: 255 }
                } else {
                    Color::Rgb { r: 255, g: 255, b: 255 }
                };
                frame[y as usize][x as usize] = Cell { ch: '+', fg, bg: Color::Rgb { r: 0, g: 0, b: 10 } };
            }
        }
        frame
    }
}
