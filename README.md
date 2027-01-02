# Metal Drizzle

<a href="https://recomplauncher.com"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>

Metal Drizzle is a native PC port of **Metal Storm**, originally for the NES. It runs on Windows, macOS, and Linux, with optional widescreen play, uninterrupted music, and remappable keyboard and controller inputs.

**You’ll need your own `.nes` ROM of Metal Storm (USA) for the first launch, as it is or in a `.zip`.** The download does not contain any game files.

## Download and play

Open **Releases** on this repository’s GitHub page and download the archive for your system.

| System | Archive | Run from the extracted folder |
| --- | --- | --- |
| Windows x64 | `metal-drizzle-windows-x86_64.zip` | `.\metal-drizzle.exe` |
| macOS, Apple Silicon or Intel | `metal-drizzle-macos-universal.tar.gz` | `./metal-drizzle` |
| Linux x86-64 | `metal-drizzle-linux-x86_64.tar.gz` | `./metal-drizzle` |

1. Extract the archive to a folder where you can save files.
2. Open a terminal in that folder and run the command above. On Windows, you can also double-click `metal-drizzle.exe`.
3. Select your ROM when prompted. The game verifies the US release and extracts its graphics, maps, and sound into `assets/`.

Launch from the same folder each time. The game reads `assets/` and saves your preferences in `settings.json` in the current working directory. When updating, replace the executable and keep those files.

To keep them somewhere else, start the game with `--data <folder>`. To choose the ROM without a dialog, add `--game <path>`.

### Graphics and controllers

Windows and Linux use Vulkan and need a Vulkan-capable graphics driver. macOS uses Metal by default. To use Vulkan on macOS, install the Vulkan loader and [MoltenVK](https://github.com/KhronosGroup/MoltenVK), then run `./metal-drizzle --vulkan`.

Keyboard and controller input work out of the box. There is nothing else to install.

| System | Controllers |
| --- | --- |
| Windows | Xbox (XInput) controllers, the DualSense and DualSense Edge, the 2026 Steam Controller, and others through DirectInput. |
| macOS | Controllers that macOS supports through its Game Controller framework. |
| Linux | Controllers that SDL 2 has a mapping for. SDL 2 is built into the game. |

## Extra

Choose **Extra** on the title screen with **Up** or **Down** and **Start**.

- **Boss Rush** runs through all 14 boss encounters. After every second fight, walk to one of two random power-ups to add it to your equipment and continue. Once little is left to equip, the rooms offer an extra life or points.
- **Mirror Mode** starts the main game with its stages flipped horizontally. 
- **2P Battle** gives each player one life and three respawns. Use two controllers, or use the keyboard for P1 and one controller for P2.

Press **Start** to pause or resume a battle. Press **B** while paused to return to Extra. 

## F2 settings

Press **F2** to pause and open the menu. Use **Up** and **Down** to move, **X** or **Enter** to select, and **Z** or **Escape** to go back. Press **F2** again to resume.

| Setting | What it does |
| --- | --- |
| Display | Switch between a resizable window and fullscreen. |
| Widescreen | Show more of the stage on both sides, up to 16:9. |
| Full Music | Keep every music part playing during sound effects. Enabled by default. |
| Stage | Choose a stage or boss with **Left** and **Right**, then press **X** or **Enter** to start. During a game, you keep your score, lives, and power-ups. |
| Controls | Remap keyboard and controller inputs or restore the defaults. |
| Cheats | Toggle Invincibility, Full Power Up, Infinite Lives, and Stop Timer. |

Widescreen changes gameplay. Enemies can become active farther away and fire earlier. Boss rooms, stages 4-1 and 4-2, and recorded demos keep their original width. Both display modes draw all sprites to prevent flicker in busy scenes.

Display, music, and input settings carry over between sessions. Cheats reset when you quit. Invincibility protects against enemies and bullets, but spikes, crushing, and running out of time can still cost you a life.

## Build from source

Install the latest stable [Rust toolchain](https://rustup.rs/) and the build tools for your platform.

| System | Build tools |
| --- | --- |
| Windows | Visual Studio Build Tools with **Desktop development with C++** and the Windows SDK. Use the MSVC Rust toolchain. |
| macOS | Install the Xcode Command Line Tools with `xcode-select --install`. |
| Linux | Install a C toolchain, CMake, pkg-config, and the ALSA and udev development headers. On Debian or Ubuntu, run `sudo apt install build-essential cmake pkg-config libasound2-dev libudev-dev`. |

From the directory containing `Cargo.toml`, build and launch the game with Cargo.

```sh
cargo run --release --locked
```

To build without launching, run `cargo build --release --locked`. The executable is in `target/release/`.
