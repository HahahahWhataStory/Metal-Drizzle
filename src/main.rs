mod assets;
mod audio;
mod bindings;
mod controllers;
mod data;
mod first_launch;
mod gpu;
mod play;
mod ram;
#[rustfmt::skip]
#[allow(clippy::all, unused_variables)]
mod routines;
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
    let mut args = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--metal" => graphics = Some(wgpu::Backends::METAL),
            "--vulkan" => graphics = Some(wgpu::Backends::VULKAN),
            _ => args.push(arg),
        }
    }
    let mut args = args.into_iter().peekable();
    let rom = args.next_if(|a| a.to_lowercase().ends_with(".nes"));
    let option = args.next();
    // On a Mac the window system has to be ready before the first dialog.
    let events = option.is_none().then(window::events).transpose()?;
    let content = assets::open("assets".as_ref(), || match rom {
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
            m.hw.ram[ram::ACTIVE_GROUP]
        );
        let mut data = format!("P6\n{W} {H}\n255\n").into_bytes();
        for p in pixels {
            data.extend_from_slice(&p.to_be_bytes()[1..])
        }
        std::fs::create_dir_all("target").map_err(|e| e.to_string())?;
        return std::fs::write("target/frame.ppm", data).map_err(|e| e.to_string());
    }
    match events {
        Some(events) => window::run(events, m, graphics),
        None => Ok(()),
    }
}
