use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Ring { z: f64, rotation: f64 }
struct Star { x: f64, y: f64, z: f64 }

pub struct Wormhole { rings: Vec<Ring>, stars: Vec<Star>, frame: u64 }

impl Wormhole {
    pub fn new() -> Self {
        use std::f64::consts::PI;
        let rings = (0..50).map(|i| Ring { z: 0.5 + (i as f64 / 50.0) * 19.5, rotation: (i as f64 * 0.13) % (2.0 * PI) }).collect();
        let stars = (0..200).map(|i| {
            let angle = i as f64 * 0.0314;
            Star { x: angle.cos() * 0.8 + (i as f64 * 0.037).sin() * 0.5, y: angle.sin() * 0.8 + (i as f64 * 0.041).cos() * 0.5, z: 0.5 + (i as f64 * 0.097) % 19.5 }
        }).collect();
        Wormhole { rings, stars, frame: 0 }
    }
}

impl Animation for Wormhole {
    fn name(&self) -> &'static str { "wormhole" }
    fn description(&self) -> &'static str { "Wormhole - fly through a space tunnel at warp speed" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Hold on tight!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        use std::f64::consts::PI;
        for ring in self.rings.iter_mut() {
            ring.z -= 0.25; ring.rotation += 0.02;
            if ring.z < 0.2 { ring.z = 18.0 + (self.frame as f64 * 0.07) % 2.0; ring.rotation = (self.frame as f64 * 0.031) % (2.0 * PI); }
        }
        for star in self.stars.iter_mut() {
            star.z -= 0.1;
            if star.z < 0.1 { star.z = 18.0 + (self.frame as f64 * 0.03) % 2.0; star.x = (self.frame as f64 * 0.0137 + star.y * 13.7).sin() * 0.9; star.y = (self.frame as f64 * 0.0193 + star.x * 11.3).cos() * 0.9; }
        }
        self.frame += 1;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;
        use std::f64::consts::PI;
        for y in 0..h { for x in 0..w { frame[y][x] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 0 } }; } }
        let cx_f = width as f64 / 2.0 + (self.frame as f64 * 0.02).sin() * 3.0;
        let cy_f = height as f64 / 2.0;
        let mut sorted: Vec<usize> = (0..self.rings.len()).collect();
        sorted.sort_by(|&a, &b| self.rings[b].z.partial_cmp(&self.rings[a].z).unwrap_or(std::cmp::Ordering::Equal));
        for idx in sorted {
            let ring = &self.rings[idx];
            if ring.z <= 0.0 { continue; }
            for i in 0..32usize {
                let angle = i as f64 * 2.0 * PI / 32.0;
                let sx = cx_f + angle.cos() * (5.0 / ring.z) * (width as f64 * 0.25);
                let sy = cy_f + angle.sin() * (5.0 / ring.z) * (height as f64 * 0.5);
                let sx_i = sx as i32; let sy_i = sy as i32;
                if sx_i < 0 || sx_i >= w as i32 || sy_i < 0 || sy_i >= h as i32 { continue; }
                let na = angle % (2.0 * PI);
                let ch = if ring.z < 1.0 { '+' } else if (na > PI*0.4 && na < PI*0.6) || (na > PI*1.4 && na < PI*1.6) { '|' } else if na < PI*0.15 || (na > PI*0.85 && na < PI*1.15) || na > PI*1.85 { '-' } else { '+' };
                let color = if ring.z > 12.0 { Color::Rgb { r: 0, g: 0, b: 60 } } else if ring.z > 6.0 { Color::Rgb { r: 0, g: 30, b: 140 } } else if ring.z > 3.0 { Color::Rgb { r: 0, g: 100, b: 255 } } else if ring.z > 1.0 { Color::Rgb { r: 50, g: 200, b: 255 } } else { Color::White };
                frame[sy_i as usize][sx_i as usize] = Cell { ch, fg: color, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
            }
        }
        for star in &self.stars {
            if star.z <= 0.0 { continue; }
            let sx = cx_f + (star.x / star.z) * (width as f64 * 0.4);
            let sy = cy_f + (star.y / star.z) * (height as f64 * 0.4);
            let sx_i = sx as i32; let sy_i = sy as i32;
            if sx_i < 0 || sx_i >= w as i32 || sy_i < 0 || sy_i >= h as i32 { continue; }
            let ch = if star.z > 5.0 { '.' } else { '*' };
            let color = if star.z > 5.0 { Color::Rgb { r: 40, g: 40, b: 80 } } else if star.z > 2.0 { Color::Rgb { r: 100, g: 100, b: 150 } } else { Color::White };
            frame[sy_i as usize][sx_i as usize] = Cell { ch, fg: color, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
        }
        frame
    }
}
