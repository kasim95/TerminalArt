pub mod fireplace;
pub mod ocean;
pub mod pet;
pub mod pikachu;
pub mod matrix;
pub mod starfield;
pub mod snow;
pub mod aurora;
pub mod dvd;

use crossterm::style::Color;

#[derive(Clone, PartialEq, Debug)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Cell { ch: ' ', fg: Color::Reset, bg: Color::Reset }
    }
}

pub type Frame = Vec<Vec<Cell>>;

pub fn new_frame(width: u16, height: u16) -> Frame {
    vec![vec![Cell::default(); width as usize]; height as usize]
}

#[derive(Clone, Debug)]
pub enum Intensity { Low, Medium, High }

#[derive(Clone, Debug)]
pub enum Wind { None, Left, Right }

#[derive(Clone, Debug)]
pub enum TimeOfDay { Day, Sunset, Night }

#[derive(Clone, Debug)]
pub enum PetType { Cat, Dog, Bunny }

#[derive(Clone, Debug)]
pub enum Charset { Ascii, Katakana, Binary, Mixed }

#[derive(Clone, Debug)]
pub enum AuroraColor { Green, Blue, Purple, Rainbow }

#[derive(Clone, Debug)]
pub struct AnimationConfig {
    pub speed: u64,
    pub intensity: Intensity,
    pub wind: Wind,
    pub time_of_day: TimeOfDay,
    pub storm: bool,
    pub pet_type: PetType,
    pub pet_name: String,
    pub charset: Charset,
    pub star_count: usize,
    pub warp: bool,
    pub aurora_color: AuroraColor,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        AnimationConfig {
            speed: 30,
            intensity: Intensity::Medium,
            wind: Wind::None,
            time_of_day: TimeOfDay::Day,
            storm: false,
            pet_type: PetType::Cat,
            pet_name: "Pixel".to_string(),
            charset: Charset::Katakana,
            star_count: 200,
            warp: false,
            aurora_color: AuroraColor::Green,
        }
    }
}

#[allow(dead_code)]
pub trait Animation {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn extra_help(&self) -> &'static str { "" }
    fn update(&mut self, frame: u64, width: u16, height: u16, config: &AnimationConfig);
    fn render(&self, width: u16, height: u16) -> Frame;
}

pub struct AnimationEntry {
    pub name: &'static str,
    pub description: &'static str,
    pub extra_help: &'static str,
}

pub fn get_registry() -> Vec<AnimationEntry> {
    vec![
        AnimationEntry {
            name: "fireplace",
            description: "🔥 A cozy fireplace with dancing flames",
            extra_help: "  --intensity <low|medium|high>   Fire intensity (default: medium)\n  --wind <left|none|right>        Wind direction (default: none)",
        },
        AnimationEntry {
            name: "ocean",
            description: "🌊 Ocean waves with fish, a boat, and a sun or moon",
            extra_help: "  --time <day|sunset|night>       Time of day (default: day)\n  --storm                         Enable stormy weather",
        },
        AnimationEntry {
            name: "pet",
            description: "🐱 An adorable ASCII pet that walks, sits, and plays",
            extra_help: "  --pet-type <cat|dog|bunny>      Type of pet (default: cat)\n  --pet-name <NAME>               Your pet's name (default: Pixel)",
        },
        AnimationEntry {
            name: "pikachu",
            description: "⚡ Pikachu with animated lightning bolts",
            extra_help: "  No extra arguments. Pika pika!",
        },
        AnimationEntry {
            name: "matrix",
            description: "💻 The Matrix digital rain — follow the white rabbit",
            extra_help: "  --charset <ascii|katakana|binary|mixed>  Character set (default: katakana)",
        },
        AnimationEntry {
            name: "starfield",
            description: "✨ Fly through a 3D starfield at warp speed",
            extra_help: "  --stars <COUNT>   Number of stars (default: 200)\n  --warp            Enable warp speed mode (star streaks)",
        },
        AnimationEntry {
            name: "snow",
            description: "❄️  Snowflakes falling and accumulating on the ground",
            extra_help: "  --intensity <low|medium|high>   Snow density (default: medium)\n  --wind <left|none|right>        Wind direction (default: none)",
        },
        AnimationEntry {
            name: "aurora",
            description: "🌌 Aurora borealis — the northern lights dance",
            extra_help: "  --aurora-color <green|blue|purple|rainbow>  Primary color (default: green)",
        },
        AnimationEntry {
            name: "dvd",
            description: "📀 Classic DVD logo bouncing around the terminal",
            extra_help: "  No extra arguments. Nostalgic!",
        },
    ]
}

pub fn create_animation(name: &str) -> Option<Box<dyn Animation>> {
    match name {
        "fireplace" => Some(Box::new(fireplace::Fireplace::new())),
        "ocean"     => Some(Box::new(ocean::Ocean::new())),
        "pet"       => Some(Box::new(pet::Pet::new())),
        "pikachu"   => Some(Box::new(pikachu::Pikachu::new())),
        "matrix"    => Some(Box::new(matrix::Matrix::new())),
        "starfield" => Some(Box::new(starfield::Starfield::new())),
        "snow"      => Some(Box::new(snow::Snow::new())),
        "aurora"    => Some(Box::new(aurora::Aurora::new())),
        "dvd"       => Some(Box::new(dvd::Dvd::new())),
        _           => None,
    }
}
