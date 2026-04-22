mod animations;

use clap::{Parser, Subcommand};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute, queue,
    style::{Print, SetBackgroundColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};
use std::time::{Duration, Instant};

use animations::{
    AnimationConfig, AuroraColor, Charset, Frame, Intensity, PetType, TimeOfDay, Wind,
    create_animation, get_registry,
};

#[derive(Parser)]
#[command(
    name = "terminal-art",
    about = "🎨 Beautiful terminal animations for your CLI",
    long_about = "A collection of stunning terminal animations.\n\nUse 'list' to discover all animations, 'info <name>' for details,\nand 'play <name>' to start an animation.\n\nPress 'q' or Ctrl+C to exit any animation.",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all available animations with descriptions
    List,

    /// Show detailed info and usage for a specific animation
    Info {
        /// Name of the animation (use 'list' to see all)
        name: String,
    },

    /// Play an animation
    Play {
        /// Name of the animation to play
        name: String,

        #[arg(short, long, default_value = "30", value_name = "FPS",
              help = "Frames per second — controls animation speed (1-120)")]
        speed: u64,

        #[arg(long, default_value = "medium", value_name = "LEVEL",
              value_parser = ["low", "medium", "high"],
              help = "Intensity level for fireplace and snow [low|medium|high]")]
        intensity: String,

        #[arg(long, default_value = "none", value_name = "DIR",
              value_parser = ["none", "left", "right"],
              help = "Wind direction for fireplace, ocean, snow [none|left|right]")]
        wind: String,

        #[arg(long, default_value = "day", value_name = "TIME",
              value_parser = ["day", "sunset", "night"],
              help = "Time of day for the ocean animation [day|sunset|night]")]
        time: String,

        #[arg(long, help = "Enable stormy weather for the ocean animation")]
        storm: bool,

        #[arg(long, default_value = "cat", value_name = "TYPE",
              value_parser = ["cat", "dog", "bunny"],
              help = "Type of pet to display [cat|dog|bunny]")]
        pet_type: String,

        #[arg(long, default_value = "Pixel", value_name = "NAME",
              help = "Name for your pet (shown in a speech bubble)")]
        pet_name: String,

        #[arg(long, default_value = "katakana", value_name = "SET",
              value_parser = ["ascii", "katakana", "binary", "mixed"],
              help = "Character set for the matrix animation [ascii|katakana|binary|mixed]")]
        charset: String,

        #[arg(long, default_value = "200", value_name = "COUNT",
              help = "Number of stars in the starfield animation")]
        stars: usize,

        #[arg(long, help = "Enable warp speed mode — stars become streaks")]
        warp: bool,

        #[arg(long, default_value = "green", value_name = "COLOR",
              value_parser = ["green", "blue", "purple", "rainbow"],
              help = "Primary color for the aurora animation [green|blue|purple|rainbow]")]
        aurora_color: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::List => cmd_list(),
        Commands::Info { name } => cmd_info(&name),
        Commands::Play {
            name, speed, intensity, wind, time, storm,
            pet_type, pet_name, charset, stars, warp, aurora_color,
        } => {
            let config = AnimationConfig {
                speed: speed.clamp(1, 120),
                intensity: match intensity.as_str() {
                    "low"  => Intensity::Low,
                    "high" => Intensity::High,
                    _      => Intensity::Medium,
                },
                wind: match wind.as_str() {
                    "left"  => Wind::Left,
                    "right" => Wind::Right,
                    _       => Wind::None,
                },
                time_of_day: match time.as_str() {
                    "sunset" => TimeOfDay::Sunset,
                    "night"  => TimeOfDay::Night,
                    _        => TimeOfDay::Day,
                },
                storm,
                pet_type: match pet_type.as_str() {
                    "dog"   => PetType::Dog,
                    "bunny" => PetType::Bunny,
                    _       => PetType::Cat,
                },
                pet_name,
                charset: match charset.as_str() {
                    "ascii"  => Charset::Ascii,
                    "binary" => Charset::Binary,
                    "mixed"  => Charset::Mixed,
                    _        => Charset::Katakana,
                },
                star_count: stars,
                warp,
                aurora_color: match aurora_color.as_str() {
                    "blue"    => AuroraColor::Blue,
                    "purple"  => AuroraColor::Purple,
                    "rainbow" => AuroraColor::Rainbow,
                    _         => AuroraColor::Green,
                },
            };
            cmd_play(&name, config);
        }
    }
}

fn cmd_list() {
    let registry = get_registry();
    println!();
    println!("  \x1b[1;36m🎨 Terminal Art — Available Animations\x1b[0m");
    println!("  \x1b[90m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
    for entry in &registry {
        println!("  \x1b[1;33m{:<12}\x1b[0m  {}", entry.name, entry.description);
    }
    println!();
    println!("  \x1b[90mRun 'terminal-art info <name>' for animation-specific arguments.\x1b[0m");
    println!("  \x1b[90mRun 'terminal-art play <name> [OPTIONS]' to start an animation.\x1b[0m");
    println!("  \x1b[90mPress q or Ctrl+C to exit any animation.\x1b[0m");
    println!();
}

fn cmd_info(name: &str) {
    let registry = get_registry();
    if let Some(entry) = registry.iter().find(|e| e.name == name) {
        println!();
        println!("  \x1b[1;36m{}\x1b[0m", entry.description);
        println!("  \x1b[90m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
        println!("  \x1b[1mUsage:\x1b[0m  terminal-art play {} [OPTIONS]", entry.name);
        println!();
        println!("  \x1b[1mAnimation-specific options:\x1b[0m");
        for line in entry.extra_help.lines() {
            println!("  {}", line);
        }
        println!();
        println!("  \x1b[1mGlobal options:\x1b[0m");
        println!("  --speed <FPS>     Frames per second (default: 30)");
        println!();
        println!("  \x1b[90mExample: terminal-art play {} {}\x1b[0m", entry.name,
            match entry.name {
                "fireplace" => "--intensity high --wind right",
                "ocean"     => "--time sunset --storm",
                "pet"       => "--pet-type cat --pet-name Luna",
                "matrix"    => "--charset katakana --speed 20",
                "starfield" => "--stars 300 --warp",
                "snow"      => "--intensity high --wind right",
                "aurora"    => "--aurora-color rainbow",
                _           => "--speed 30",
            });
        println!();
    } else {
        eprintln!("Unknown animation '{}'. Run 'terminal-art list' to see all.", name);
        std::process::exit(1);
    }
}

fn cmd_play(name: &str, config: AnimationConfig) {
    let mut anim = match create_animation(name) {
        Some(a) => a,
        None => {
            eprintln!("Unknown animation '{}'. Run 'terminal-art list' to see all.", name);
            std::process::exit(1);
        }
    };

    if let Err(e) = run_animation(anim.as_mut(), &config) {
        eprintln!("Animation error: {}", e);
        let mut stdout = stdout();
        let _ = execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show);
        let _ = terminal::disable_raw_mode();
        std::process::exit(1);
    }
}

fn run_animation(
    animation: &mut dyn animations::Animation,
    config: &AnimationConfig,
) -> std::io::Result<()> {
    let mut stdout = stdout();

    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    let frame_duration = Duration::from_millis(1000 / config.speed.max(1));
    let mut frame_num = 0u64;
    let mut prev_render: Option<Frame> = None;

    loop {
        let frame_start = Instant::now();
        let (width, height) = terminal::size()?;

        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
                        terminal::disable_raw_mode()?;
                        return Ok(());
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
                        terminal::disable_raw_mode()?;
                        return Ok(());
                    }
                    _ => {}
                },
                Event::Resize(_, _) => {
                    prev_render = None;
                    execute!(stdout, terminal::Clear(ClearType::All))?;
                }
                _ => {}
            }
        }

        animation.update(frame_num, width, height, config);
        let current = animation.render(width, height);

        diff_render(&mut stdout, &current, prev_render.as_ref(), width, height)?;
        stdout.flush()?;

        prev_render = Some(current);
        frame_num += 1;

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
    }
}

fn diff_render(
    stdout: &mut impl Write,
    current: &Frame,
    prev: Option<&Frame>,
    width: u16,
    height: u16,
) -> std::io::Result<()> {
    let w = width as usize;
    let h = height as usize;

    for row in 0..h.min(current.len()) {
        for col in 0..w.min(current[row].len()) {
            let cell = &current[row][col];
            let changed = prev.map_or(true, |p| {
                p.get(row).and_then(|r| r.get(col)).map_or(true, |c| c != cell)
            });
            if changed {
                queue!(
                    stdout,
                    cursor::MoveTo(col as u16, row as u16),
                    SetForegroundColor(cell.fg),
                    SetBackgroundColor(cell.bg),
                    Print(cell.ch)
                )?;
            }
        }
    }
    Ok(())
}
