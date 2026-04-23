use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, PetType, new_frame};

const CAT_WALK1: &[&str] = &[
    " /\\_____/\\ ",
    "(  ^   ^  )",
    " =( Y )=  ",
    "  )   (   ",
    " (_)-(_)  ",
];
const CAT_WALK2: &[&str] = &[
    " /\\_____/\\ ",
    "(  ^   ^  )",
    " =( Y )=  ",
    "  )   (   ",
    " (_)_(_)  ",
];
const CAT_SIT: &[&str] = &[
    " /\\_____/\\ ",
    "(  -   -  )",
    " =( Y )=  ",
    "  (   )   ",
    "  m   m   ",
];
const CAT_YAWN: &[&str] = &[
    " /\\_____/\\ ",
    "(  o   o  )",
    " =( A )=  ",
    "  )   (   ",
    " (_)-(_)  ",
];

const DOG_WALK1: &[&str] = &[
    "  __  ",
    " /oo\\ ",
    "( UU )",
    " \\  / ",
    " /||\\  ",
];
const DOG_WALK2: &[&str] = &[
    "  __  ",
    " /oo\\ ",
    "( UU )",
    " \\  / ",
    " /||\\ ",
];
const DOG_SIT: &[&str] = &[
    "  __  ",
    " /oo\\ ",
    "( UU )",
    " (  ) ",
    "  mm  ",
];
const DOG_YAWN: &[&str] = &[
    "  __  ",
    " /OO\\ ",
    "( AA )",
    " \\  / ",
    " /||\\  ",
];

const BUNNY_WALK1: &[&str] = &[
    " (\\ /) ",
    " ( . .)",
    " c(\")(\") ",
    "        ",
];
const BUNNY_WALK2: &[&str] = &[
    " (\\ /) ",
    " ( ^ ^)",
    " c(\")(\") ",
    "        ",
];
const BUNNY_SIT: &[&str] = &[
    " (\\ /) ",
    " ( - -)",
    " c(\")(\") ",
    "        ",
];
const BUNNY_YAWN: &[&str] = &[
    " (\\ /) ",
    " ( o o)",
    " c(\")(\") ",
    "        ",
];

const PIKA_WALK1: &[&str] = &[
    " /V__V\\ ",
    "(o *  * o)",
    "  ( w )  ",
    "   | |   ",
    "  /   \\  ",
];
const PIKA_WALK2: &[&str] = &[
    " /V__V\\ ",
    "(o *  * o)",
    "  ( w )  ",
    "   | |   ",
    " _/   \\_ ",
];
const PIKA_SIT: &[&str] = &[
    " /V__V\\ ",
    "(o *  * o)",
    "  ( w )  ",
    " (     ) ",
    "  ~~~~~  ",
];
const PIKA_YAWN: &[&str] = &[
    " /V__V\\ ",
    "(O *  * O)",
    "  ( A )  ",
    "   | |   ",
    "  /   \\  ",
];

pub struct Pet {
    x: f64,
    dir: i32,
    anim_frame: usize,
    state: PetState,
    state_timer: u64,
    pet_type: PetType,
    name: String,
    speech: Option<(String, u64)>,
}

#[derive(PartialEq)]
enum PetState { Walking, Sitting, Yawning }

impl Pet {
    pub fn new() -> Self {
        Pet {
            x: 0.3,
            dir: 1,
            anim_frame: 0,
            state: PetState::Walking,
            state_timer: 0,
            pet_type: PetType::Cat,
            name: "Pixel".to_string(),
            speech: None,
        }
    }
}

impl Animation for Pet {
    fn name(&self) -> &'static str { "pet" }
    fn description(&self) -> &'static str { "An adorable ASCII pet that walks, sits, and plays" }

    fn update(&mut self, frame: u64, width: u16, _height: u16, config: &AnimationConfig) {
        self.pet_type = config.pet_type.clone();
        self.name = config.pet_name.clone();
        let w = width as f64;

        match self.state {
            PetState::Walking => {
                self.x += 0.008 * self.dir as f64;
                if self.x > 0.85 { self.dir = -1; }
                if self.x < 0.05 { self.dir =  1; }

                if frame % 120 == 0 {
                    self.state = PetState::Sitting;
                    self.state_timer = frame + 60;
                    let speech_text = match self.pet_type {
                        PetType::Cat => "Nya~",
                        PetType::Dog => "Woof!",
                        PetType::Bunny => "Squeak!",
                        PetType::Pikachu => "Pika!",
                    };
                    self.speech = Some((speech_text.to_string(), frame + 80));
                } else if frame % 200 == 100 {
                    self.state = PetState::Yawning;
                    self.state_timer = frame + 30;
                }
                if frame % 8 == 0 {
                    self.anim_frame = (self.anim_frame + 1) % 2;
                }
            }
            PetState::Sitting | PetState::Yawning => {
                if frame >= self.state_timer {
                    self.state = PetState::Walking;
                }
            }
        }

        // Expire speech bubble
        if let Some((_, expires)) = &self.speech {
            if frame >= *expires {
                self.speech = None;
            }
        }

        let _ = w;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        // Background gradient
        for row in 0..h {
            for col in 0..w {
                let darkness = lerp(8.0, 15.0, row as f64 / h as f64) as u8;
                frame[row][col] = Cell {
                    ch: ' ',
                    fg: Color::Reset,
                    bg: Color::Rgb { r: darkness / 2, g: darkness / 4, b: darkness },
                };
            }
        }

        // Floor
        if h > 0 {
            let floor_row = h - 1;
            for col in 0..w {
                frame[floor_row][col] = Cell {
                    ch: '\u{2500}',
                    fg: Color::Rgb { r: 80, g: 50, b: 30 },
                    bg: Color::Rgb { r: 40, g: 25, b: 15 },
                };
            }
        }

        // Select sprite based on type and state
        let sprite: &[&str] = match self.pet_type {
            PetType::Cat => match self.state {
                PetState::Walking => if self.anim_frame == 0 { CAT_WALK1 } else { CAT_WALK2 },
                PetState::Sitting => CAT_SIT,
                PetState::Yawning => CAT_YAWN,
            },
            PetType::Dog => match self.state {
                PetState::Walking => if self.anim_frame == 0 { DOG_WALK1 } else { DOG_WALK2 },
                PetState::Sitting => DOG_SIT,
                PetState::Yawning => DOG_YAWN,
            },
            PetType::Bunny => match self.state {
                PetState::Walking => if self.anim_frame == 0 { BUNNY_WALK1 } else { BUNNY_WALK2 },
                PetState::Sitting => BUNNY_SIT,
                PetState::Yawning => BUNNY_YAWN,
            },
            PetType::Pikachu => match self.state {
                PetState::Walking => if self.anim_frame == 0 { PIKA_WALK1 } else { PIKA_WALK2 },
                PetState::Sitting => PIKA_SIT,
                PetState::Yawning => PIKA_YAWN,
            },
        };

        let sprite_h = sprite.len();
        let pet_col = (self.x * w as f64) as usize;
        let pet_row = h.saturating_sub(sprite_h + 2);
        let body_color = match self.pet_type {
            PetType::Pikachu => Color::Rgb { r: 255, g: 220, b: 0 },
            _ => Color::Rgb { r: 220, g: 160, b: 80 },
        };
        let eye_color = match self.pet_type {
            PetType::Pikachu => Color::Rgb { r: 20, g: 20, b: 20 },
            _ => Color::Rgb { r: 100, g: 220, b: 100 },
        };

        for (dy, line) in sprite.iter().enumerate() {
            let row = pet_row + dy;
            if row >= h { continue; }
            for (dx, ch) in line.chars().enumerate() {
                let col = pet_col + dx;
                if col >= w || ch == ' ' { continue; }
                let color = if matches!(self.pet_type, PetType::Pikachu) && ch == '*' {
                    Color::Rgb { r: 255, g: 60, b: 60 }  // Pikachu red cheeks
                } else if matches!(ch, '^'|'o'|'O'|'-'|'.'|'U'|'A') {
                    eye_color
                } else {
                    body_color
                };
                frame[row][col] = Cell { ch, fg: color, bg: Color::Rgb { r: 8, g: 4, b: 12 } };
            }
        }

        // Name label
        let name_row = pet_row.saturating_sub(1);
        let name_str = format!(" {} ", self.name);
        for (i, ch) in name_str.chars().enumerate() {
            let c = pet_col + i;
            if c < w && name_row < h {
                frame[name_row][c] = Cell {
                    ch,
                    fg: Color::Rgb { r: 255, g: 220, b: 100 },
                    bg: Color::Rgb { r: 8, g: 4, b: 12 },
                };
            }
        }

        // Speech bubble
        if let Some((text, _)) = &self.speech {
            let bubble_row = name_row.saturating_sub(2);
            let bubble = format!("( {} )", text);
            for (i, ch) in bubble.chars().enumerate() {
                let c = pet_col + i;
                if c < w && bubble_row < h {
                    frame[bubble_row][c] = Cell {
                        ch,
                        fg: Color::White,
                        bg: Color::Rgb { r: 8, g: 4, b: 12 },
                    };
                }
            }
        }

        frame
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}
