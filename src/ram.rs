//! Names for the original's 2 KiB of work memory.
//!
//! The game logic keeps its state where the original kept it, which is what
//! lets it be compared with the original byte by byte.
//!
//! Numbers of two bytes are stored low byte first. A name without `_LO` or
//! `_HI` stands for the first byte. Every field of an object is a row of
//! [`OBJECT_SLOTS`] bytes, one for each object, with the player in slot 0.
//! The original reused many places, so some names describe the main use and the
//! comment tells the others.

// Picture

/// The 32 colors shown now.
pub const PALETTE_BUFFER: usize = 0x00;
/// The picture controller's settings. Bits 0 and 1 choose the visible page.
pub const PPU_CTRL_SHADOW: usize = 0x20;
pub const PPU_MASK_SHADOW: usize = 0x21;
pub const SCROLL_X: usize = 0x22;
pub const SCROLL_Y: usize = 0x23;

// Pointers

/// Also the map of the stage while columns are drawn.
pub const SPRITE_TABLE_PTR: usize = 0x24;
/// Also the stage's blocks.
pub const SPRITE_DEF_PTR: usize = 0x26;
/// Frames of an animation, or the tiles of blocks.
pub const SEQUENCE_PTR: usize = 0x28;
/// Tiles of a sprite, or the colors of blocks.
pub const TILE_LIST_PTR: usize = 0x2a;
/// Attributes of a sprite, or where an upload goes.
pub const ATTRIBUTE_PTR: usize = 0x2c;
/// How the background moves, one of `backdrop` in `game::video`.
pub const BACKDROP: usize = 0x2e;

// Main loop and input

/// Bit 7 is set while the game logic runs.
pub const FRAME_BUSY: usize = 0x30;
/// Buttons held on the first controller.
pub const PAD1: usize = 0x31;
pub const PAD2: usize = 0x32;
/// Counts pictures, including those without game logic.
pub const NMI_COUNT: usize = 0x33;
/// What the program is doing. See [`mode`].
pub const MODE: usize = 0x34;
/// The step within the mode.
pub const SUBMODE: usize = 0x35;
/// 1 while the ending scenes run, which have steps of their own.
pub const MODE_GROUP: usize = 0x38;
pub const SCRIPT_PTR: usize = 0x3d;
pub const SKIP_VIDEO: usize = 0x41;
/// Where the first sprite of this picture goes in the list.
pub const OAM_BOUNDARY: usize = 0x42;

// Score, stage and time

/// Seven digits, most significant first. Scripts keep the camera's speed here.
pub const SCORE_DIGITS: usize = 0x43;
/// Eight digits to add or to draw. Values up to [`PREVIOUS_TARGET_DY`] share
/// this place.
pub const DIGIT_SCRATCH: usize = 0x4a;
/// The player's own horizontal movement, or the distance the ground drifts.
pub const PLAYER_DRIFT: usize = 0x4b;
/// How far the camera moves vertically in this frame.
pub const CAMERA_DY: usize = 0x4c;
/// Movement of the object that touches the player, as it was before.
pub const TARGET_DX: usize = 0x4d;
pub const TARGET_DY: usize = 0x4e;
pub const PREVIOUS_TARGET_DY: usize = 0x4f;
/// On the title screen: frames without a button, in two bytes.
pub const TITLE_IDLE: usize = 0x4f;
/// Bit 7: the stage continues from its bottom to its top.
pub const VERTICAL_WRAP: usize = 0x50;
/// The stage counted from 0. The second loop continues from 33.
pub const LEVEL: usize = 0x51;
/// The first digit to draw, which hides leading zeros.
pub const FIRST_DIGIT: usize = 0x52;
/// Counts frames of game logic.
pub const GAME_TICK: usize = 0x53;
/// Three digits, least significant first.
pub const TIMER_DIGITS: usize = 0x54;
/// On the password screen: frames until a held button repeats.
pub const KEY_REPEAT: usize = 0x54;
/// Frames until the timer loses a second.
pub const TIMER_DIVIDER: usize = 0x57;

// Working values

pub const BANK_WRITE_BUSY: usize = 0x58;
/// A place in the stage.
pub const PROBE_X: usize = 0x59;
pub const PROBE_Y: usize = 0x5b;
/// While a sprite is drawn: what is left of a row, of the rows, and its tiles.
pub const COLUMNS_LEFT: usize = 0x59;
pub const ROWS_LEFT: usize = 0x5a;
pub const TILE_COUNT: usize = 0x5b;
pub const WORK5F: usize = 0x5f;
/// The object being handled.
pub const OBJECT_SLOT: usize = 0x60;
pub const SPRITE_CURSOR: usize = 0x61;
pub const SPRITE_ATTRIBUTES: usize = 0x62;
/// Bit 7: the clock that measures the stage for the bonus runs.
pub const STAGE_CLOCK_RUNNING: usize = 0x63;
/// Colors of the timer, which blinks when little time is left.
pub const TIMER_PALETTE: usize = 0x66;
/// The number of the boss, which the text after the fight shows.
pub const DEFEATED_BOSS: usize = 0x67;
/// How far a moving object pushes the player, in two bytes each.
pub const PUSH_X: usize = 0x68;
pub const PUSH_Y: usize = 0x6a;
/// Movements of a stage that scrolls by itself.
pub const STAGE_PATH_PTR: usize = 0x6c;
/// The place found in [`COLLISION_GRID`].
pub const COLLISION_CELL_PTR: usize = 0x6e;

// Drawing of one sprite, and tests against the stage

pub const SLOT_ZERO_MASK: usize = 0x70;
pub const SCREEN_X: usize = 0x71;
/// While objects move: how many pixels.
pub const STEP_LENGTH: usize = 0x71;
/// While objects move: solid tiles found below them.
pub const SUPPORT_TILES: usize = 0x72;
pub const SCREEN_Y: usize = 0x73;
/// While the player moves: a tile that hurts was touched.
pub const HAZARD: usize = 0x73;
/// While objects move: working values.
pub const WORK72: usize = 0x72;
pub const WORK73: usize = 0x73;
pub const WORK74: usize = 0x74;
/// Objects are removed beyond these two edges.
pub const CULL_RIGHT: usize = 0x75;
pub const CULL_LEFT: usize = 0x77;
/// While a sprite is drawn: where each of its rows starts, and its size.
pub const SPRITE_ORIGIN: usize = 0x75;
pub const SPRITE_WIDTH: usize = 0x77;
pub const SPRITE_HEIGHT: usize = 0x78;
pub const FLIP_ATTRIBUTES: usize = 0x79;
pub const TILE_INDEX: usize = 0x7a;
/// A counter of screens, or working values.
pub const WORK7B: usize = 0x7b;
/// The box of an object: offset, then size.
pub const BOX_DX: usize = 0x7b;
pub const BOX_DY: usize = 0x7c;
pub const BOX_WIDTH: usize = 0x7d;
pub const BOX_HEIGHT: usize = 0x7e;
/// Bank of a sprite's tiles.
pub const SPRITE_BANK: usize = 0x7f;
/// While the player moves: the flag of tiles that block the way up.
pub const CEILING_MASK: usize = 0x7f;

// Changes that wait for the picture controller

pub const VRAM_QUEUE: usize = 0x80;
pub const QUEUE_READ: usize = 0xed;
pub const QUEUE_WRITE: usize = 0xee;
pub const PALETTE_PENDING: usize = 0xef;

// Sound, working values

pub const SOUND_PTR: usize = 0xf0;
/// Vibrato and decay of the two pulse channels of the music, four bytes each.
pub const VIBRATO: usize = 0xf2;
/// The vibrato, unless a sound effect uses the channel.
pub const VIBRATO_ACTIVE: usize = 0xf3;
pub const SOUND_CURSOR: usize = 0xf4;
pub const VIBRATO_PHASE: usize = 0xf8;
pub const DECAY: usize = 0xf9;
pub const DECAY_RATE: usize = 0xfa;
pub const DECAY_DELAY: usize = 0xfb;

// Title, demo and password

/// The difference between two speeds, at the bottom of the original's stack.
pub const SPEED_DIFFERENCE: usize = 0x100;
pub const STACK: usize = 0x100;
/// Frames until the title screen changes its colors.
pub const TITLE_PALETTE_DELAY: usize = 0x105;
/// Where a script returns to.
pub const RETURN_MODE: usize = 0x106;
pub const RETURN_SUBMODE: usize = 0x107;
/// Colors kept during the flash after a boss.
pub const SAVED_COLORS: usize = 0x108;
pub const SCREEN_NUMBER: usize = 0x112;
/// How far moving objects carried the player in this frame, two bytes each.
pub const CARRIED_X: usize = 0x113;
pub const CARRIED_Y: usize = 0x115;
/// Bit 7: a moving object pushed the player.
pub const PUSHED: usize = 0x117;
/// The gravity button, and the opposite setting.
pub const GRAVITY_CONTROL: usize = 0x119;
pub const GRAVITY_CONTROL_INVERSE: usize = 0x11a;
pub const STAGE_PREPARED: usize = 0x11b;
/// Frames that are left of the demo, in two bytes.
pub const DEMO_TIME: usize = 0x11c;
pub const DEMO_NUMBER: usize = 0x11e;
/// The setting to return to after the demo.
pub const SAVED_GRAVITY_CONTROL: usize = 0x11f;
/// Ten digits. Those at 0 and 4 are check digits and the one at 9 is the key.
pub const PASSWORD: usize = 0x120;
/// Three bytes that hold the score of a password.
pub const PASSWORD_SCORE: usize = 0x12a;
pub const PASSWORD_WORK: usize = 0x12d;

// Lists of sprites

/// Tiles of the sprite being built.
pub const SPRITE_TILE_BUFFER: usize = 0x130;
pub const SPRITE_ATTRIBUTE_BUFFER: usize = 0x150;
/// 64 hardware sprites of four bytes: y, tile, attributes, x.
pub const OAM_Y: usize = 0x200;
pub const OAM_TILE: usize = 0x201;
pub const OAM_ATTR: usize = 0x202;
pub const OAM_X: usize = 0x203;

/// The solid parts of the stage around the camera: 20 columns of 15 cells.
/// The password screen keeps its digits here.
pub const COLLISION_GRID: usize = 0x300;

// Stage

/// An object thinks when this mask matches the count of pictures.
pub const THINK_MASK: usize = 0x42c;
pub const TURN_MASK: usize = 0x42d;
/// Bit 7: this stage follows directly on the one before.
pub const STAGE_CONTINUES: usize = 0x42e;
/// Changes every half second.
pub const HALF_SECOND: usize = 0x42f;
/// The color behind everything.
pub const BACKDROP_COLOR: usize = 0x430;
/// Bit 0 chooses the order in which objects are drawn.
pub const SPRITE_PASS: usize = 0x431;
/// The event that is active at this place of the stage.
pub const STAGE_EVENT: usize = 0x432;
pub const LIVE_ENEMIES: usize = 0x433;
/// Counters of stage events.
pub const EVENT_COUNTERS: usize = 0x434;
pub const EVENT_DELAY: usize = 0x437;
pub const SCRIPT_WAIT: usize = 0x438;
/// The stage within its loop, for tables.
pub const STAGE_INDEX: usize = 0x439;
/// Not 0: the stage ends at an exit. Otherwise a boss ends it.
pub const STAGE_EXIT: usize = 0x43a;
/// Bit 7: columns are loaded without their enemies.
pub const SKIP_ENEMIES: usize = 0x43b;

// Equipment

/// Bit 7: the player owns the gravity attack.
pub const GRAVITY_ATTACK: usize = 0x43c;
pub const GRAVITY_ATTACK_ACTIVE: usize = 0x43d;
pub const SHIELD_DIRECTION: usize = 0x43e;
pub const FACING: usize = 0x43f;
/// Bit 7: enemies stand still, for the time in the next two bytes.
pub const FREEZE: usize = 0x440;
pub const FREEZE_TIME: usize = 0x441;

// Bonus after a stage

pub const SHOWN_SCORE: usize = 0x450;
pub const BONUS_SUM: usize = 0x456;
pub const SCORE_LINE: usize = 0x45c;
pub const BONUS_LINE: usize = 0x461;
/// Digits of the bonus for a fast stage: tens of thousands, then lower.
pub const SPEED_BONUS: usize = 0x463;
/// Seven digits: the best score, or the other player's.
pub const SECOND_SCORE: usize = 0x466;
/// Time spent in this stage: frames, then seconds in two bytes.
pub const STAGE_CLOCK: usize = 0x46d;
pub const STAGE_CLOCK_SECONDS: usize = 0x46e;

// State of a boss, or the password screen

pub const BOSS_PHASE: usize = 0x470;
pub const BOSS_DELAY: usize = 0x471;
pub const BOSS_RETREAT: usize = 0x472;
pub const BOSS_SWING: usize = 0x473;
pub const BOSS_ANGLE: usize = 0x474;
pub const BOSS_GOAL: usize = 0x475;
pub const BOSS_STEP: usize = 0x476;
pub const BOSS_COUNTER: usize = 0x477;
pub const BOSS_FLASH: usize = 0x478;
pub const BOSS_WAITING: usize = 0x47c;
pub const BOSS_MOVING: usize = 0x47d;
pub const BOSS_TIME: usize = 0x47e;
pub const BOSS_PART: usize = 0x47f;

/// The selected key of the password screen.
pub const PASSWORD_KEY: usize = 0x470;
/// The digit that is entered next.
pub const PASSWORD_POSITION: usize = 0x471;
pub const PASSWORD_CURSOR_TILES: usize = 0x472;
pub const PASSWORD_INTRO_STEP: usize = 0x475;
pub const PASSWORD_BUTTONS: usize = 0x47c;
pub const PASSWORD_CHECK: usize = 0x47e;

// Objects

/// The player, then 23 enemies, shots and effects.
pub const OBJECT_SLOTS: usize = 24;
pub const OBJ_XLO: usize = 0x480;
pub const OBJ_XHI: usize = 0x498;
pub const OBJ_YLO: usize = 0x4b0;
pub const OBJ_YHI: usize = 0x4c8;
/// Which of the object's animations runs. Bit 7: it was hit.
pub const OBJ_POSE: usize = 0x4e0;
pub const OBJ_FRAME: usize = 0x4f8;
/// Bit 7: the slot is in use.
pub const OBJ_ACTIVE: usize = 0x510;
pub const OBJ_TYPE: usize = 0x528;
/// Mirroring, colors and layer.
pub const OBJ_RENDER_FLAGS: usize = 0x540;
pub const VELOCITY_X: usize = 0x558;
pub const VELOCITY_Y: usize = 0x570;
/// Frames that the current picture of the animation has been shown.
pub const ANIMATING: usize = 0x588;
pub const ANIMATION_MASK: usize = 0x5a0;
/// How long the object has been in the air.
pub const JUMP_TIME: usize = 0x5b8;
pub const HEALTH: usize = 0x5d0;
pub const CONTACT: usize = 0x5e8;
pub const COLLISION_FLAGS: usize = 0x600;
/// Meaning depends on the type. The player: an idle or blocked step.
pub const OBJ_STATE: usize = 0x618;
/// Meaning depends on the type. The player: a picture of the gravity attack.
pub const OBJ_PHASE: usize = 0x630;
/// Frames until the next action. The player: recovers from a hit.
pub const OBJ_DELAY: usize = 0x648;
/// A longer time, or a partner's slot. The player: cannot be hurt.
pub const OBJ_TIMER: usize = 0x660;
pub const OBJ_FLASH_COUNTER: usize = 0x678;
/// The variant from the stage, or what a shot can hit.
pub const OBJ_VARIANT: usize = 0x690;
/// The object is inside the picture.
pub const VISIBLE: usize = 0x6a8;

// Enemies and bosses

/// Where an object's parts or shots appear.
pub const SPAWN_X: usize = 0x6c0;
pub const SPAWN_Y: usize = 0x6c2;
/// The enemy that hit the player.
pub const ATTACKER: usize = 0x6c4;
/// Bit 7: pictures in which the slow counters do not advance.
pub const TICK_OFF: usize = 0x6c5;
pub const TIMER_PAUSED: usize = 0x6c6;
/// Bit 7 changes at a fixed rate and lets enemies appear.
pub const SPAWN_PHASE: usize = 0x6c7;
pub const EXPLOSION_PATTERN: usize = 0x6c8;
pub const EXPLOSION_X: usize = 0x6c9;
pub const EXPLOSION_Y: usize = 0x6ca;
pub const EXPLOSION_DELAY: usize = 0x6cb;
/// Steps of the scenes after a stage and after a boss.
pub const CLEAR_COUNTER: usize = 0x6cc;
pub const CLEAR_DELAY: usize = 0x6cd;
pub const EXPLOSION_NUMBER: usize = 0x6ce;
/// Bit 7: the boss has appeared.
pub const BOSS_ACTIVE: usize = 0x6cf;
/// Places in the picture that a boss changes, two bytes each.
pub const BOSS_TILES: usize = 0x6d0;
/// Time until a boss gives up, in two bytes.
pub const BOSS_TIMEOUT: usize = 0x6da;
/// Health of each object in the previous frame.
pub const PREVIOUS_HEALTH: usize = 0x6dc;
/// Vertical speed that an object returns to, by slot.
pub const SAVED_VELOCITY_Y: usize = 0x6dd;
/// Bit 7: new colors were written. Some bosses: a flag for each slot.
pub const PALETTE_UPLOAD: usize = 0x6e0;
/// The background of a stage that scrolls by itself.
pub const PATH_COLUMN: usize = 0x6e1;
pub const PATH_LAST_COLUMN: usize = 0x6e2;
pub const PATH_X: usize = 0x6ea;
/// The timer's digits while they turn into score.
pub const TIME_BONUS: usize = 0x6ec;
/// Eight bytes with a meaning of their own for every boss.
pub const BOSS_WORK: usize = 0x6f0;
/// Bit 7: this stage scrolls by itself.
pub const PATH_ACTIVE: usize = 0x6f8;
pub const PATH_DIRECTION: usize = 0x6f9;
pub const PATH_TIME: usize = 0x6fa;
pub const PATH_DX: usize = 0x6fb;
pub const PATH_DY: usize = 0x6fc;
pub const PATH_STEP: usize = 0x6fd;
/// Bit 7: this picture completes a half second, which the next byte counts.
pub const HALF_SECOND_TICK: usize = 0x6fe;
pub const HALF_SECONDS: usize = 0x6ff;

// Camera

pub const STAGE_WIDTH: usize = 0x700;
pub const SKIP_SPRITE_BUILD: usize = 0x701;
pub const SKIP_AUDIO: usize = 0x702;
/// The tile that clears the picture, or a working value.
pub const FILL_TILE: usize = 0x703;
pub const DECIMAL_DIGITS: usize = 0x709;
/// Parts of a pixel, below [`CAMERA_XLO`] and [`CAMERA_YLO`].
pub const CAMERA_X_FRACTION: usize = 0x70f;
pub const CAMERA_XLO: usize = 0x710;
pub const CAMERA_XHI: usize = 0x711;
pub const CAMERA_Y_FRACTION: usize = 0x712;
pub const CAMERA_YLO: usize = 0x713;
pub const CAMERA_YHI: usize = 0x714;
/// Bit 7: score, time and lives are not shown.
pub const HUD_HIDDEN: usize = 0x715;
pub const LIVES: usize = 0x716;
pub const SHIELD: usize = 0x717;
pub const WEAPON: usize = 0x718;
pub const RANDOM_SEED: usize = 0x719;
/// Where the camera stops, in two bytes.
pub const CAMERA_END: usize = 0x71a;

// Columns of the stage that are drawn while the camera moves

pub const CAMERA_COLUMN: usize = 0x71c;
pub const STREAM_COLUMN: usize = 0x71d;
pub const STREAM_BLOCK_COLUMN: usize = 0x71e;
pub const ROW_SIZE: usize = 0x71f;
pub const COLUMN_PALETTES: usize = 0x720;
pub const COLUMN_BLOCKS: usize = 0x728;

// Player

/// Parts of a pixel while running.
pub const RUN_FRACTION: usize = 0x730;
/// The end of the stage, in two bytes.
pub const STAGE_END: usize = 0x732;
/// Bit 7: up.
pub const GRAVITY: usize = 0x734;
/// The selected line of the title screen.
pub const TITLE_CURSOR: usize = 0x734;
/// Buttons that were held before and do not count again.
pub const BUTTON_LATCH: usize = 0x735;
pub const TITLE_TILT: usize = 0x736;
pub const FLIPPING_GRAVITY: usize = 0x737;
/// The box of the player in the stage, two bytes each.
pub const PLAYER_LEFT: usize = 0x738;
pub const PLAYER_TOP: usize = 0x73a;
pub const PLAYER_RIGHT: usize = 0x73c;
pub const PLAYER_BOTTOM: usize = 0x73e;
/// The box of the object that is tested against it.
pub const TARGET_LEFT: usize = 0x740;
pub const TARGET_RIGHT: usize = 0x742;
pub const TARGET_TOP: usize = 0x744;
pub const TARGET_BOTTOM: usize = 0x746;
/// Bit 7: that box continues from the bottom of the stage to its top.
pub const TARGET_WRAPS: usize = 0x748;
pub const CONTACT_SHAPE: usize = 0x749;
pub const SHIELD_TURN_DELAY: usize = 0x74a;
/// Frames in which the player blinks and cannot be hurt.
pub const BLINK_TIME: usize = 0x74b;
/// What defeated the player. Objects use it as a working value.
pub const DEFEAT_CAUSE: usize = 0x74c;

// Fades and saved state

pub const FADE_COUNTDOWN: usize = 0x74d;
pub const FADE_CHANGED: usize = 0x74e;
pub const FADE_THROUGH_WHITE: usize = 0x74f;
pub const SAVED_MODE: usize = 0x750;
pub const SAVED_SUBMODE: usize = 0x751;
/// Only ever cleared.
pub const UNUSED_753: usize = 0x753;
/// Bit 7: the player turns around. Bit 6: to which side.
pub const TURNING: usize = 0x754;
pub const CHR_DIRTY: usize = 0x755;
/// Six banks of tiles: two for the background, four for sprites.
pub const CHR_BANKS: usize = 0x756;
/// A slot or value that objects keep while they create others.
pub const PARENT_SLOT: usize = 0x75d;
/// Frames until the scene continues, and its part.
pub const SCENE_DELAY: usize = 0x75e;
pub const SCENE_STEP: usize = 0x75f;
/// The colors that a fade leads to.
pub const PALETTE_BACKUP: usize = 0x760;

// Sound: 16 bytes of sound effects, then the same for music

/// Values of the sound registers, four for each channel.
pub const CHANNEL_REGISTERS: usize = 0x780;
pub const MUSIC_REGISTERS: usize = 0x790;
/// Where a phrase returns to.
pub const PHRASE_RETURN_PTR: usize = 0x7a0;
pub const IN_PHRASE: usize = 0x7a2;
pub const CHANNEL_ACTIVE: usize = 0x7a3;
pub const MUSIC_ACTIVE: usize = 0x7b3;
pub const NOTE_LENGTH: usize = 0x7c0;
pub const NOTE_AGE: usize = 0x7c1;
pub const FINE_TUNE: usize = 0x7c2;
pub const LENGTH_BITS: usize = 0x7c3;
pub const PULSE_VOLUME: usize = 0x7db;
pub const TRANSPOSE: usize = 0x7e0;
pub const STREAM_PTR: usize = 0x7e1;
/// A sound to start, which another sound may replace.
pub const SOUND_EFFECT: usize = 0x7e3;
/// A sound to start in any case.
pub const PRIORITY_SOUND: usize = 0x7e7;
pub const MUSIC_REQUEST: usize = 0x7f3;
/// Commands that fade the sound or change its speed.
pub const SOUND_COMMAND: usize = 0x7f7;
pub const CURRENT_PULSE: usize = 0x7fb;
pub const RAM_SIZE: usize = 2048;

/// Two bytes each that only the original's own program needed.
pub const ORIGINAL_ONLY: [usize; 6] = [0x36, 0x39, 0x3b, 0x3f, 0x5d, 0x704];

/// Working values. Nothing may depend on them after the calculation that wrote
/// them, so the comparisons with earlier versions skip them.
pub const SCRATCH: [std::ops::RangeInclusive<usize>; 11] = [
    DIGIT_SCRATCH..=DIGIT_SCRATCH,
    BANK_WRITE_BUSY..=WORK5F,
    SPRITE_CURSOR..=SPRITE_ATTRIBUTES,
    COLLISION_CELL_PTR..=COLLISION_CELL_PTR + 1,
    SCREEN_X..=SPRITE_BANK,
    SPEED_DIFFERENCE..=SPEED_DIFFERENCE,
    PASSWORD_SCORE..=PASSWORD_WORK + 2,
    THINK_MASK..=TURN_MASK,
    FILL_TILE..=DECIMAL_DIGITS + 5,
    UNUSED_753..=UNUSED_753,
    PARENT_SLOT..=PARENT_SLOT,
];

/// A place counted from `base`. As in the original, it continues at the start
/// when it passes the end.
#[inline]
pub const fn indexed(base: usize, index: u8) -> usize {
    (base + index as usize) % RAM_SIZE
}
/// A place in the first 256 bytes, which the original never leaves this way.
#[inline]
pub const fn short(base: usize, index: u8) -> usize {
    (base + index as usize) % 256
}

/// Values of [`MODE`]. `game::steps` has the steps of each.
#[allow(dead_code)]
pub mod mode {
    pub const PLAY: u8 = 0;
    pub const PAUSE: u8 = 1;
    pub const LOST_LIFE: u8 = 2;
    pub const FADE: u8 = 3;
    pub const SCREEN: u8 = 4;
    pub const INTRO: u8 = 5;
    pub const BOSS_DEFEAT: u8 = 6;
    pub const STAGE_CLEAR: u8 = 8;
    pub const PASSWORD: u8 = 9;
    pub const TITLE: u8 = 10;
    pub const SUPPLY: u8 = 11;
    pub const ARENA: u8 = 12;
    pub const RESULTS: u8 = 13;
}

/// Bits of [`PAD1`] and [`BUTTON_LATCH`].
pub mod button {
    pub const A: u8 = 1;
    pub const B: u8 = 2;
    pub const SELECT: u8 = 4;
    pub const START: u8 = 8;
    pub const UP: u8 = 16;
    pub const DOWN: u8 = 32;
    pub const LEFT: u8 = 64;
    pub const RIGHT: u8 = 128;
    pub const SIDEWAYS: u8 = LEFT | RIGHT;
    pub const VERTICAL: u8 = UP | DOWN;
    pub const DIRECTIONS: u8 = SIDEWAYS | VERTICAL;
}
