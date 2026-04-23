use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Ball { x: f64, y: f64, vx: f64, vy: f64 }
struct Block { x: usize, y: usize, alive: bool, color: Color }
struct Paddle { x: f64, width: usize }
struct Particle { x: f64, y: f64, vx: f64, vy: f64, ch: char, color: Color, life: u8 }

pub struct Breakout {
    ball: Ball,
    blocks: Vec<Block>,
    paddle: Paddle,
    particles: Vec<Particle>,
    score: u32,
    lives: u8,
    stage: u32,
    speed_factor: f64,
    bonk_timer: u8,
    clear_timer: u8,
    initialized: bool,
}

impl Breakout {
    pub fn new() -> Self {
        Breakout {
            ball: Ball { x: 40.0, y: 20.0, vx: 0.7, vy: -1.0 },
            blocks: Vec::new(),
            paddle: Paddle { x: 35.0, width: 8 },
            particles: Vec::new(),
            score: 0, lives: 3, stage: 1,
            speed_factor: 1.0, bonk_timer: 0, clear_timer: 0, initialized: false,
        }
    }

    fn init_blocks(width: u16) -> Vec<Block> {
        let w = width as usize;
        let cols = (w / 4).max(1);
        let row_colors = [Color::Red, Color::Yellow, Color::Green, Color::Cyan, Color::Blue];
        let mut blocks = Vec::new();
        for row in 0..5 {
            for col in 0..cols {
                blocks.push(Block { x: col * 4 + 1, y: 3 + row, alive: true, color: row_colors[row] });
            }
        }
        blocks
    }

    fn reset_ball(width: u16, height: u16) -> Ball {
        let mut rng = rand::thread_rng();
        let vx_sign = if rng.gen_bool(0.5) { 1.0f64 } else { -1.0f64 };
        Ball { x: width as f64 / 2.0, y: height as f64 * 2.0 / 3.0, vx: 0.7 * vx_sign, vy: -1.0 }
    }
}

impl Animation for Breakout {
    fn name(&self) -> &'static str { "breakout" }
    fn description(&self) -> &'static str { "🧱 Breakout — autonomous Breakout-style ball game" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Watch it play itself!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        if !self.initialized {
            self.initialized = true;
            self.blocks = Self::init_blocks(width);
            self.ball = Self::reset_ball(width, height);
            let paddle_w = (width as usize / 6).max(4);
            self.paddle = Paddle { x: width as f64 / 2.0 - paddle_w as f64 / 2.0, width: paddle_w };
        }
        let w = width as f64; let h = height as f64;
        let paddle_w = self.paddle.width as f64;
        let paddle_y = height as usize - 3;

        if self.clear_timer > 0 {
            self.clear_timer -= 1;
            if self.clear_timer == 0 {
                self.stage += 1; self.speed_factor *= 1.05;
                self.blocks = Self::init_blocks(width);
                self.ball = Self::reset_ball(width, height);
            }
            return;
        }
        if self.bonk_timer > 0 {
            self.bonk_timer -= 1;
            if self.bonk_timer == 0 {
                if self.lives == 0 { self.score = 0; self.lives = 3; self.stage = 1; self.speed_factor = 1.0; self.blocks = Self::init_blocks(width); }
                self.ball = Self::reset_ball(width, height);
            }
            return;
        }

        self.ball.x += self.ball.vx * self.speed_factor;
        self.ball.y += self.ball.vy * self.speed_factor;
        if self.ball.x < 1.0 || self.ball.x > w - 2.0 { self.ball.vx *= -1.0; self.ball.x = self.ball.x.clamp(1.0, w - 2.0); }
        if self.ball.y < 1.0 { self.ball.vy *= -1.0; self.ball.y = 1.0; }

        let mut rng = rand::thread_rng();
        for block in self.blocks.iter_mut() {
            if !block.alive { continue; }
            let bx = block.x as f64; let by = block.y as f64;
            if self.ball.x >= bx && self.ball.x < bx + 3.0 && (self.ball.y - by).abs() < 1.0 {
                block.alive = false; self.ball.vy *= -1.0; self.score += 10; self.speed_factor += 0.005;
                for _ in 0..rng.gen_range(4..=8) {
                    self.particles.push(Particle {
                        x: bx + 1.5, y: by, vx: rng.gen_range(-1.0f64..1.0f64), vy: rng.gen_range(-1.0f64..0.5f64),
                        ch: '*', color: block.color, life: rng.gen_range(5u8..15u8),
                    });
                }
                break;
            }
        }

        self.paddle.x += (self.ball.x - self.paddle.x - paddle_w / 2.0) * 0.12;
        self.paddle.x = self.paddle.x.clamp(1.0, w - paddle_w - 1.0);

        let paddle_left = self.paddle.x; let paddle_right = self.paddle.x + paddle_w;
        if self.ball.y >= paddle_y as f64 - 1.0 && self.ball.y <= paddle_y as f64 + 0.5 && self.ball.x >= paddle_left && self.ball.x <= paddle_right {
            self.ball.vy = self.ball.vy.abs() * -1.0;
            let hit_pos = (self.ball.x - paddle_left) / paddle_w - 0.5;
            self.ball.vx = (self.ball.vx + hit_pos * 0.5).clamp(-2.5, 2.5);
        }

        if self.ball.y > h { if self.lives > 0 { self.lives -= 1; } self.bonk_timer = 30; }
        if self.blocks.iter().all(|b| !b.alive) { self.clear_timer = 60; }

        for p in self.particles.iter_mut() { p.x += p.vx; p.y += p.vy; if p.life > 0 { p.life -= 1; } }
        self.particles.retain(|p| p.life > 0);
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;
        let bg_color = Color::Rgb { r: 0, g: 0, b: 20 };
        for y in 0..h { for x in 0..w { frame[y][x].bg = bg_color; } }

        let score_str = format!("SCORE: {}  LIVES: {}  STAGE: {}", self.score, self.lives, self.stage);
        for (i, ch) in score_str.chars().enumerate() { if i < w { frame[0][i] = Cell { ch, fg: Color::White, bg: bg_color }; } }

        for block in &self.blocks {
            if !block.alive || block.y >= h { continue; }
            for bx in block.x..block.x + 3 { if bx < w { frame[block.y][bx] = Cell { ch: '█', fg: block.color, bg: bg_color }; } }
        }

        let paddle_y = h.saturating_sub(3);
        for i in 0..self.paddle.width {
            let px = self.paddle.x as usize + i;
            if px < w && paddle_y < h { frame[paddle_y][px] = Cell { ch: '═', fg: Color::Cyan, bg: bg_color }; }
        }

        let bx = self.ball.x as usize; let by = self.ball.y as usize;
        if bx < w && by < h { frame[by][bx] = Cell { ch: 'O', fg: Color::White, bg: bg_color }; }

        for p in &self.particles {
            let px = p.x as i32; let py = p.y as i32;
            if px >= 0 && px < w as i32 && py >= 0 && py < h as i32 {
                frame[py as usize][px as usize] = Cell { ch: p.ch, fg: p.color, bg: bg_color };
            }
        }

        if self.bonk_timer > 0 {
            let bonk = "*** BONK! ***";
            let bx2 = w / 2 - bonk.len() / 2; let by2 = h / 2;
            for (i, ch) in bonk.chars().enumerate() {
                if bx2 + i < w && by2 < h { frame[by2][bx2 + i] = Cell { ch, fg: Color::Yellow, bg: Color::Rgb { r: 80, g: 0, b: 0 } }; }
            }
        }
        frame
    }
}
