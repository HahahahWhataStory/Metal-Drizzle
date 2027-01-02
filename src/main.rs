mod assets;
mod audio;
mod bindings;
mod controllers;
mod data;
mod first_launch;
mod game;
mod gpu;
mod ram;
#[rustfmt::skip]
#[allow(clippy::all, unused_variables)]
mod tables;
mod machine;
mod menu;
#[cfg(test)]
mod parity;
#[cfg(test)]
mod reference;
mod scene;
mod settings;
mod trace;
mod video;
mod window;
use machine::Machine;
use std::path::{Path, PathBuf};
use video::{H, W};

/// Where the commands without a window look for the cartridge image.
const ROM: &str = "../Metal Storm (USA).nes";

fn main() -> std::process::ExitCode {
    if let Err(e) = run() {
        eprintln!("{e}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
fn run() -> Result<(), String> {
    let mut graphics = None;
    let (mut rom, mut data, mut prepare) = (None, None, false);
    let mut args = Vec::new();
    let mut given = std::env::args().skip(1);
    while let Some(arg) = given.next() {
        let (name, value) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => (arg.as_str(), None),
        };
        match name {
            "--metal" => graphics = Some(wgpu::Backends::METAL),
            "--vulkan" => graphics = Some(wgpu::Backends::VULKAN),
            "--prepare" => prepare = true,
            "--game" | "--data" => {
                let value = value.or_else(|| given.next()).filter(|v| !v.is_empty());
                let value = value.ok_or_else(|| format!("Expected a path after {name}"))?;
                let place = if name == "--game" {
                    &mut rom
                } else {
                    &mut data
                };
                *place = Some(value);
            }
            _ => args.push(arg),
        }
    }
    // Everything the game writes goes here. Without a choice, that is the current folder.
    let data = data.or_else(|| std::env::var("RECOMPLAUNCHER_DATA").ok());
    let data = PathBuf::from(data.unwrap_or_default());
    let mut args = args.into_iter().peekable();
    let is_image = |a: &String| {
        [".nes", ".zip"]
            .iter()
            .any(|e| a.to_lowercase().ends_with(e))
    };
    let rom = rom.or_else(|| args.next_if(is_image));
    if prepare {
        return first_launch::prepare(&data.join("assets"), rom.as_deref().map(Path::new));
    }
    let option = args.next();
    // On a Mac the window system has to be ready before the first dialog.
    let events = option.is_none().then(window::events).transpose()?;
    let content = assets::open(&data.join("assets"), || match rom {
        Some(path) => first_launch::read(path.as_ref()),
        None if events.is_some() => first_launch::choose(),
        None => first_launch::read(ROM.as_ref()),
    })?;
    let mut m = Machine::new(&content)?;
    if option.as_deref() == Some("replay") {
        let path = args.next().ok_or("Expected a trace file")?;
        let trace = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
        println!("{}", trace::replay(&mut m, &trace)?);
        return Ok(());
    }
    if let Some(frames) = option {
        let frames = frames
            .parse::<usize>()
            .map_err(|_| "Expected a cartridge image (.nes), a frame count or 'replay'")?;
        for f in 1..=frames {
            m.frame(if f == 30 || f == 250 { 8 } else { 0 })?;
        }
        let mut pixels = vec![0; W * H];
        m.hw.video.render(&mut pixels);
        println!(
            "Frame {frames} mode {}:{} group {}",
            m.hw.ram[ram::MODE],
            m.hw.ram[ram::SUBMODE],
            m.hw.ram[ram::MODE_GROUP]
        );
        let mut data = format!("P6\n{W} {H}\n255\n").into_bytes();
        for p in pixels {
            data.extend_from_slice(&p.to_be_bytes()[1..])
        }
        std::fs::create_dir_all("target").map_err(|e| e.to_string())?;
        return std::fs::write("target/frame.ppm", data).map_err(|e| e.to_string());
    }
    match events {
        Some(events) => window::run(events, m, graphics, data.join(settings::FILE)),
        None => Ok(()),
    }
}
