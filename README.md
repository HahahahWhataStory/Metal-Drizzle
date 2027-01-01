# Metal Drizzle

Metal Storm (USA) in Rust. Supply your own cartridge dump for graphics, maps, sound data and lookup tables. The game logic is compiled into the executable.

## Play

Run from the project directory with a recent stable Rust toolchain.

```sh
cargo run --release
```

The first launch asks for your cartridge image. It must match the known US dump, checked by SHA-256. If you choose another file, the game explains what is wrong with it, such as a ZIP archive, another game, an incomplete dump or a changed one, and lets you choose again. To skip the question, give the path: `cargo run --release -- "/path/to/Metal Storm (USA).nes"`. Commands without a window never ask and read `../Metal Storm (USA).nes`.

The game converts the cartridge's data into `assets/` in the current directory, and later launches read only that folder.

The game draws with Metal on a Mac and with Vulkan elsewhere. To choose, add `--metal` or `--vulkan`, for example `cargo run --release -- --vulkan`. On a Mac, Vulkan needs the Vulkan loader and [MoltenVK](https://github.com/KhronosGroup/MoltenVK), where the system can find `libvulkan.dylib`.

| NES controller | Keyboard | Gamepad |
|---|---|---|
| D-pad | Arrow keys | D-pad or left stick |
| A | X | Bottom button: A on Xbox, Cross on PlayStation |
| B | Z | Left button: X on Xbox, Square on PlayStation |
| Start | Enter | Start, Menu or Options |
| Select | Right Shift | Back, View or Create |
| Port menu | F2 | Left shoulder button |
| Switch between window and fullscreen | Alt+Enter, Option+Enter on a Mac | |
| Quit, after a question | Escape | |

F2 pauses the game and opens the port menu. Up and Down move, and X or Enter changes a setting. Z or Escape goes back, and F2 returns to the game. On a gamepad, the bottom button changes and the right button goes back, whatever the bindings are. Escape during the game asks whether to quit.

| Menu | Effect |
|---|---|
| Display | Windowed or fullscreen |
| Widescreen | Shows more of the stage on both sides, up to 16:9 |
| Stage | Starts any stage |
| Controls | Changes the bindings of the controller and the keyboard |
| Cheats | Opens the list of cheats |

In widescreen, enemies load, wake up and disappear at the edges of the wide picture. They attack from farther away than in the original, and more of them are active at once, so the game is a little different. The shape of the window does not matter: enemies always act as if the picture were 16:9. Moving backgrounds follow the wide picture too. Boss rooms, stages 4-1 and 4-2, the recorded demos and all other screens keep their original width and rules.

The original draws at most 64 sprites and changes their order in every frame, so busy scenes flicker. The port draws all of them in a fixed order, in both widths. The player still blinks after a hit, which shows that nothing can hurt the gunner for a moment.

The game saves the display settings and the bindings in `settings.json` in the current directory and uses them at the next start. Delete the file to go back to a normal window and the first bindings.

To change stage, move to Stage, choose with Left and Right, then press X or Enter. The list holds every stage part and boss in cartridge order. From the title screen this starts a new game. During a game you keep your score, lives and power-ups, and in the second quest the list selects its harder versions.

Cheats start off, last until you close the program, and never affect the recorded demos.

| Cheat | Effect |
|---|---|
| Invincibility | Enemies and bullets pass through you. Items and your gravity attack still work. Spikes, crushing and the timer can still kill you |
| Full power up | Power beam, shield, gravity attack and armor together. Turning it off restores the power-ups you had |
| Infinite lives | Keeps at least two spare gunners |
| Stop timer | Freezes the stage timer |

The window can be resized. Audio falls back to silence if no compatible floating-point output device is available.

### Controllers

Controllers need [SDL 3](https://www.libsdl.org), which the game loads when it starts. Without it, only the keyboard works.

| System | SDL 3 |
|---|---|
| macOS | `brew install sdl3` |
| Windows | `SDL3.dll` beside the executable |
| Linux | The `libSDL3.so.0` of your distribution |

SDL handles XInput and DirectInput controllers on Windows, and on all three systems the DualSense and other controllers that it knows. The Steam Controller of 2026 needs SDL 3.4.10 or later. Its touch sensors are ignored, so resting a thumb presses nothing. Controllers can be connected while the game runs, and all of them control the one player.

To change a binding, open Controls in the port menu and choose the controller or the keyboard. X replaces a binding with the next button you press. Right adds another one, and Left clears it. The same button cannot do two things, so it moves to its new place. Gamepads share one set of bindings. Older joysticks without a known layout have their own, with names such as `BUTTON 3`. Escape and F2 always keep their function on the keyboard.

## Assets

The first launch converts the cartridge into ordinary files. You can edit them, and changes appear at the next launch.

| Files | Content |
|---|---|
| `stages/*.tmj` | Stage and boss maps for the [Tiled](https://www.mapeditor.org) editor, with enemies, items and palettes |
| `stages/blocks/` | Tilesets of 32-pixel blocks, with the tiles, collision and palettes of each block |
| `stages/events.json`, `paths.json` | What happens at each 16-pixel column, and routes of cameras that do not follow the player. A route step is a direction and a number of frames, and 128 ends it |
| `tiles/*.png` | All graphics, 256 tiles per sheet, in four shades of gray. The game adds the colors |
| `sprites/*.json` | Poses, hitboxes, animation and pictures made of tile numbers |
| `objects/` | Which sprite and palettes each object kind uses, scripted movements, explosions and other effects, and aiming directions |
| `sound/music.txt` | Songs and sound effects as notes and commands |
| `scenes/*.txt` | The title and ending, as commands and text |
| `screens/` | Stage introductions, score, password and game over screens, and picture layouts |
| `demos/*.txt` | Buttons pressed in the title screen demos |
| `tables/*.json` | Small number tables for individual enemies, bosses and effects |

Notes for editing:

- Every text file starts with a short description of its commands.
- Colors are NES palette numbers in hexadecimal, with the background color first.
- Enemies and items are objects on the map, named `object 9` or `pickup 3`. Each stage has separate layers for the first and second quest. A column 16 pixels wide holds at most one enemy and one item. Stages are at most 64 blocks wide.
- In stages 4-1 and 4-2 the camera follows a route, so their objects lie outside the map. The x position counts 16 pixels for each step of the route. The y position is a place on the edge of the screen, from 0 to 65 clockwise from the top left.
- The pictures in `stages/blocks/` are previews for Tiled. The game does not read them, so changing a tile or palette does not update them.
- PNG sheets must stay 128×128 pixels. Screen layouts take up some tile space, so those places in the sheets are blank.
- Tables must keep their length.

A file that cannot be used stops the game with its name and the place of the problem. To restore the originals, move `assets/` away and launch with the cartridge image again. The folder holds the original game's data, so Git ignores it. Do not publish it.

[The extraction](src/assets/extract.rs) and its [list of table offsets](src/assets/source.rs) are the only code that knows the cartridge's layout. Everything after the first launch works with named tables and [typed content](src/data.rs). Translated routines still follow references through the game's RAM, so the content is laid out in a memory area of its own at startup. Some routines without a better name carry their address in the disassembly, such as `modes_ab53`. That is only a label.

The cartridge's 6502 code is not converted, since the port replaces it. A few small tables include bytes past their end, because the original reads them too. Some of those bytes are program code. Debug builds print a message if the game reads past a table.

## Runtime

The frame loop calls Rust routines directly. There is no opcode fetch, CPU interpreter or fallback to executing the cartridge. The project follows [Shadowjog](https://github.com/HahahahWhataStory/Shadowjog) in separating play logic from the host and renderer.

| Module | Responsibility |
|---|---|
| [Frame](src/play/frame.rs) | Startup, frame order, mode selection, input sampling and random seed |
| [Player](src/play/player.rs) | Gameplay sequence, gravity-relative poses, contacts and pause |
| [Physics](src/play/physics.rs) | Gravity reversal, jump timing and collision map lookup |
| [Movement](src/play/movement.rs) | Half-pixel walking, wall stops, landings, hazards and platform crushes |
| [Weapons](src/play/weapons.rs) | Turning, shield positioning, fire rate and projectile spawning |
| [Combat](src/play/combat.rs) | Armor, hit recovery, gravity attacks, enemy defeat and pickup scoring |
| [Objects](src/play/objects.rs) | Movement, screen wrapping and pose-dependent hitboxes |
| [Contacts](src/play/contacts.rs) | Player and projectile overlap checks, including the vertical seam |
| [Sprites](src/play/sprites.rs) | Object iteration, the original sprite list, pose lookup, flipping and clipping |
| [Cheats](src/play/cheats.rs) | Optional cheats |
| [Port menu](src/menu.rs) | F2 menu and quit question, drawn with the cartridge font |
| [Widescreen](src/play/widescreen.rs) | Enemies and terrain beside the original picture, and the complete sprite list |
| [Settings](src/settings.rs) | Saving and loading the display settings and bindings |
| [Bindings](src/bindings.rs) | Which keys and buttons press what, and their names |
| [Controllers](src/controllers.rs) | Loading SDL and reading controllers |
| [First launch](src/first_launch.rs) | Asking for the cartridge image |
| [Window](src/window.rs) | Window, input and frame pacing |
| [Stage select](src/play/stage_select.rs) | Starting any stage from the port menu |
| [Traces](src/trace.rs) | Recording and replaying sessions |
| [Terrain](src/play/terrain.rs) | Object and projectile collisions with the level |
| [Stage](src/play/stage.rs) | Camera tracking and column streaming |
| [Actors](src/play/actors.rs) | Stage events, stage clocks and object dispatch |
| [Enemies](src/play/enemies.rs) | Patrol and turret behavior |
| [Title](src/play/title.rs) | Title menu, idle timer and recorded demos |
| [Password](src/play/password.rs) | Password grid and its opening scroll |
| [Fades](src/play/fade.rs) | Palette fades through black or white |
| [HUD](src/play/hud.rs) | Score, timer, warning flash and time-out |
| [Video transfers](src/play/video.rs) | Upload queue, scrolling and frame waits |
| [Sound](src/play/sound.rs) | Cartridge stream decoding, channel priority, pulse vibrato and decay |
| [Video state](src/video.rs) | Tile maps, palettes and sprites that the game writes, and the software renderer for tests |
| [Scene](src/scene.rs) | Turns the video state or the menu into tiles and quads |
| [GPU](src/gpu.rs), [shaders](src/scene.wgsl) | Draws scenes with Metal or Vulkan, without the eight-sprites-per-line limit, and scales them to the window |
| [Assets](src/assets/mod.rs) | Converting the cartridge on the first launch, and reading and writing each file format |
| [Data](src/data.rs) | The game's content, and the form the routines read |
| [RAM](src/ram.rs) | Names for every place in the game's work memory, its modes and its buttons |
| [Machine](src/machine.rs) | Work memory, tile banks and the rp2a03 sound chip |

Handwritten Rust covers 6,407 of the 19,381 decoded instruction locations. Those locations accounted for 99.2% of the instructions executed across the five reference runs. This percentage depends on which stages and behaviors the runs exercised.

[Generated routines](src/routines/) cover the other 12,974 locations as 1,722 Rust functions, grouped by purpose. They are mostly individual enemies, bosses, stage events, item effects and script handlers. They have loops, branches and named RAM fields, but still pass values through register-style state. Most of these locations never run in the reference replays.

Ordinary builds need only Cargo and the source tree. To port a routine:

1. Copy the project folder somewhere else as the reference.
2. Write the replacement in `src/play/` and connect its entry points in `src/play/mod.rs`.
3. Exclude the half-open address range in `tools/translate.py` and run `../.venv/bin/python tools/translate.py`. This overwrites `src/routines/` and `src/assets/source.rs`, and takes the names of RAM places from `src/ram.rs`.
4. Run `../.venv/bin/python tools/check_entries.py`. It lists any jump, call or table entry that leads to an unconnected handwritten routine. The replays cannot find these in code they never reach.
5. Run `tools/compare.zsh <copy> <work folder> object_updates_0d`, naming each routine as in `src/routines/at.rs`. It runs the old and new versions on 20,000 random RAM states and compares the results. Register differences matter only if a caller reads that register.
6. Run the parity test below.

An unknown entry returns an error identifying the routine and mode.

## Frame parity

```sh
cargo test --release parity::every_frame -- --ignored
```

The test needs `../Metal Storm (USA).nes`, which it converts as on the first launch. It replays five 6,000-frame input sequences in parallel, covering idle demos, menus, pause, running, jumping, firing and camera movement. [The test](src/parity.rs) reports the first failing scenario and frame. [The binary fixture](tests/frames.sha256) contains only hashes captured from the previous Rust interpreter with its original 40,000-instruction frame limit. Keep the fixture independent of the port.

Each frame has a SHA-256 over all 61,440 little-endian framebuffer words followed by 800 little-endian mono f32 samples at 48 kHz, before device output. A second 16-byte digest checks the game's RAM, except for places that hold references to routines and data. On 11 suspended frames, the digest covers buttons, frame counter, modes, sprite list and random seed. The two versions can pause at different points during a tile upload. Temporary RAM differs on those frames. The complete picture and audio checks still run.

The original runtime occasionally interrupted a long stage redraw. The port splits full redraws between columns across two frames and resumes queued uploads after the next video update. The tests establish parity with the previous Metal Drizzle runtime for these sequences. Original console timing remains unverified.

[A second set](src/reference.rs) plays all 66 stage entries of both quests with fixed pseudo-random input, both endings and the idle demos, 490,000 frames in total. Its hashes come from the version that still used the cartridge's memory layout. They cover sound and RAM in every frame and the picture in every tenth.

## GPU parity

```sh
cargo test --release matches -- --ignored
```

The software renderer produces the pictures for the frame hashes. These tests play every stage and compare the GPU's picture with it pixel by pixel, in the original width and in widescreen. They use the original sprite list, which the software renderer shares, and skip an interface that the computer lacks. Another test checks in every stage that the complete list holds every sprite of the original one. The `widescreen` tests check that demos and boss rooms keep the original rules, and that enemies arrive at the edge of the wide picture and are awake inside it.

## Session traces

Debug builds (`cargo run`) record each session in `target/traces/`. A trace holds the buttons, cheats, widescreen setting and stage choices of every frame with a digest of the game RAM. If the game stops with an error, the message names the trace. To repeat a session:

```sh
cargo run -- replay target/traces/<name>.trace
```

The replay stops at the same error, or reports the first frame whose RAM differs from the recording. Use it to check that a change leaves a long session untouched. Traces do not compare the port with the cartridge, and old ones accumulate until you delete them.

## Other checks

```sh
cargo test --release -- --include-ignored
cargo clippy --all-targets -- -D warnings
cargo run --release -- 500
```

The first command runs everything above. It needs SDL 3 for a test with virtual controllers. It also checks that the converted files reproduce the cartridge's content exactly, and that damaged or randomly edited files never crash the game.

The last command runs without a window or sound device, presses Start on frames 30 and 250, and writes the final image to `target/frame.ppm`.
