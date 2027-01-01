//! Native frame and object logic. The remaining statically ported routines
//! share a small calling convention until they have typed Rust interfaces.
mod actors;
pub(crate) mod cheats;
mod combat;
mod contacts;
mod enemies;
mod fade;
mod frame;
mod hud;
mod movement;
mod objects;
mod password;
mod physics;
mod player;
mod sound;
mod sprites;
mod stage;
pub(crate) mod stage_select;
mod terrain;
mod title;
mod video;
mod weapons;
pub(crate) mod widescreen;
use crate::ram::button::*;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::{at, tables},
};

#[derive(Default, Clone, Copy)]
pub(crate) struct Locals {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub negative: bool,
    pub zero: bool,
    pub carry: bool,
}
impl Locals {
    pub fn nz(&mut self, v: u8) -> u8 {
        self.negative = v >= 128;
        self.zero = v == 0;
        v
    }
    pub fn compare(&mut self, a: u8, b: u8) {
        self.carry = a >= b;
        self.nz(a.wrapping_sub(b));
    }
    pub fn add(&mut self, v: u8) {
        let sum = self.a as u16 + v as u16 + self.carry as u16;
        self.carry = sum > 255;
        self.a = self.nz(sum as u8);
    }
    pub fn left(&mut self, v: u8, low: bool) -> u8 {
        self.carry = v >= 128;
        self.nz((v << 1) | low as u8)
    }
    pub fn right(&mut self, v: u8, high: bool) -> u8 {
        self.carry = v & 1 != 0;
        self.nz((v >> 1) | ((high as u8) << 7))
    }
    pub fn push(&mut self, h: &mut Hardware, v: u8) {
        h.ram[STACK + self.sp as usize] = v;
        self.sp = self.sp.wrapping_sub(1);
    }
    pub fn pop(&mut self, h: &Hardware) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        h.ram[STACK + self.sp as usize]
    }
    // Translated handlers share the cartridge stack with native callers.
    pub fn save_return(&mut self, h: &mut Hardware, next: u16) {
        let [lo, hi] = next.wrapping_sub(1).to_le_bytes();
        self.push(h, hi);
        self.push(h, lo)
    }
    pub fn resume(&mut self, h: &Hardware) -> u16 {
        u16::from_le_bytes([self.pop(h), self.pop(h)]).wrapping_add(1)
    }
}
impl Machine {
    /// Note the group of the running service. The game restores it on return.
    fn select_group(&mut self, group: u8) {
        self.hw.ram[ACTIVE_GROUP] = group;
        self.reg.carry = false;
        self.reg.a = self.reg.nz(0);
    }
    /// Find service `a` of group `x`. Some script calls leave the group active.
    fn service_entry(&mut self, restore: bool) -> u16 {
        let offset = self.reg.a.wrapping_mul(2);
        if restore {
            let previous = self.hw.ram[ACTIVE_GROUP];
            self.reg.push(&mut self.hw, previous);
            self.reg.save_return(&mut self.hw, at::COMMON_D763);
        }
        let group = tables::SERVICES.get(usize::from(self.reg.x));
        let handler = group.and_then(|g| g.get(usize::from(self.reg.a & 127)));
        let handler = handler.copied().unwrap_or(at::NOWHERE);
        self.select_group(self.reg.x);
        self.hw.put_ptr(BANK_CALL_PTR, handler);
        self.reg.y = offset;
        self.reg.a = self.reg.nz((handler >> 8) as u8);
        handler
    }
    /// Shortcuts for the services that everything shares.
    fn service(&mut self, entry: u16) -> u16 {
        if entry == at::FILL_NAMETABLE_BANKED {
            self.hw.ram[WORK61] = self.reg.y;
            self.hw.ram[FILL_TILE] = self.reg.a;
        }
        (self.reg.x, self.reg.a) = match entry {
            at::TICK_AUDIO_BANKED => (1, 0),     // music and effects
            at::INIT_RAM_BANKED => (0, 1),       // clear RAM
            at::FILL_NAMETABLE_BANKED => (0, 2), // fill a nametable
            at::DIVIDE_BANKED => (0, 3),         // divide
            at::MULTIPLY_BANKED => (0, 4),       // multiply
            at::DECIMAL_BANKED => (0, 5),        // decimal digits
            at::INIT_VIDEO_BANKED => (0, 6),     // video setup
            _ => (0, 7),                         // random number
        };
        self.service_entry(true)
    }

    fn call(&mut self, entry: u16, back: u16) -> Result<(), String> {
        self.reg.save_return(&mut self.hw, back);
        self.run(entry, back)
    }
    fn run(&mut self, mut entry: u16, back: u16) -> Result<(), String> {
        // Diagnostic guard for bad control flow, independent of frame pacing.
        for iteration in 0..200_000 {
            if entry == back {
                return Ok(());
            }
            if iteration != 0 && back == frame::MODE_RETURN && self.waiting_for_upload(entry) {
                self.pending = Some(entry);
                return Ok(());
            }
            match entry {
                at::MODES_BBB1 | at::MODES_BC04 => {
                    if let Some(column) = self.hw.track_camera(entry == at::MODES_BBB1) {
                        self.hw.request_column(column);
                        entry = at::MODES_BA86;
                        continue;
                    }
                }
                at::MODES_BA71 => {
                    // A new stage starts without the enemies near its entrance.
                    self.hw.enemies_to = widescreen::AHEAD as u8;
                    self.hw.request_column(self.reg.a);
                    entry = at::MODES_BA86;
                    continue;
                }
                at::MODES_BA86 => self.stream_column()?,
                at::COMMON_CAF9 => self.stream_column_data()?,
                at::BOSS_00 => {
                    if self.hw.password_input() {
                        self.hw.hide_cursor();
                        self.hw.ram[PASSWORD_INTRO_STEP] = 0;
                        self.reg.a = 10;
                        self.reg.x = 0;
                        entry = self.service_entry(true);
                        continue;
                    }
                }
                at::BOSS_03 => {
                    self.hw.select_character();
                }
                at::BOSS_01 => {
                    self.hw.ram[PALETTE_BUFFER + 29..=PALETTE_BUFFER + 30].fill(15);
                    self.reg.save_return(&mut self.hw, at::EFFECTS_B4CB);
                    entry = at::QUEUE_PALETTE;
                    continue;
                }
                at::EFFECTS_B4CB => self.hw.password_intro(),
                at::FADE_THEN_RESTORE
                | at::FADE_OTHER_THEN_RESTORE
                | at::COMMON_CA38
                | at::COMMON_CA94
                | at::FADE_00
                | at::FADE_01 => {
                    if !matches!(entry, at::COMMON_CA38 | at::COMMON_CA94) {
                        self.reg.save_return(&mut self.hw, at::COMMON_CA16);
                    }
                    if self.hw.fade(matches!(
                        entry,
                        at::FADE_THEN_RESTORE | at::COMMON_CA94 | at::FADE_00
                    )) {
                        entry = at::QUEUE_PALETTE;
                        continue;
                    }
                }
                at::COMMON_CA16 => self.hw.finish_fade(),
                at::COMMON_CA1C => {
                    self.hw.enter_fade_mode();
                    self.hw.ram[SUBMODE] = 1;
                }
                at::ENTER_FADE_MODE => self.hw.enter_fade_mode(),
                at::QUEUE_PALETTE => {
                    if self.waiting_for_upload(entry) {
                        // The console idles here until the next vblank. Calls
                        // from enemy code cannot pause, so upload right away.
                        let y = self.reg.y;
                        self.upload_queue()?;
                        self.reg.y = y;
                    }
                    self.hw.queue_palette();
                    self.reg.x = self.hw.ram[QUEUE_WRITE];
                    self.reg.a = self.reg.nz(0);
                }
                at::INIT_RAM_BANKED
                | at::FILL_NAMETABLE_BANKED
                | at::DIVIDE_BANKED
                | at::MULTIPLY_BANKED
                | at::DECIMAL_BANKED
                | at::INIT_VIDEO_BANKED
                | at::STEP_RNG_BANKED
                | at::TICK_AUDIO_BANKED => {
                    entry = self.service(entry);
                    continue;
                }
                at::RESET => {
                    // The console restarts here. Finish the frame loop first.
                    self.restart = true;
                    return Ok(());
                }
                at::COMMON_D45E => {
                    self.hw.reset_object(self.reg.x as usize);
                    self.reg.a = self.reg.nz(128);
                }
                at::COMMON_E338 => self.scan_contacts()?,
                at::MODES_AF7D => {
                    self.hw.update_weapons();
                    entry = at::UPDATE_SCROLL_AND_OBJECTS;
                    continue;
                }
                at::DISPATCH_SCROLL_EFFECT => self.scroll_effect()?,
                at::UPDATE_SCROLL_AND_OBJECTS => {
                    self.hw.ram[PUSHED] = 0;
                    self.scroll_effect()?;
                    self.scroll_camera()?;
                    self.reg.a = 0;
                    self.reg.x = 2;
                    entry = self.service_entry(true);
                    continue;
                }
                at::MODES_AB53 => {
                    entry = self.ride_platform();
                    continue;
                }
                at::MODES_AB87 => self.hw.finish_ride(),
                at::TITLE_00 => {
                    // Left and Right together check a saved password first.
                    let check = self.hw.ram[PAD1] == button::A | button::B;
                    let back = if check {
                        at::MODES_BCEE
                    } else {
                        at::MODES_BD0B
                    };
                    self.reg.save_return(&mut self.hw, back);
                    (self.reg.a, self.reg.x) = if check { (16, 4) } else { (12, 2) };
                    entry = self.service_entry(true);
                    continue;
                }
                at::MODES_BCEE => {
                    let r = &mut self.hw.ram;
                    if r[PASSWORD_CHECK] == r[PASSWORD] && r[PASSWORD_CHECK + 1] == r[PASSWORD + 4]
                    {
                        r[PAD1] |= DOWN;
                    }
                    self.reg.save_return(&mut self.hw, at::MODES_BD0B);
                    self.reg.a = 12;
                    self.reg.x = 2;
                    entry = self.service_entry(true);
                    continue;
                }
                at::MODES_BD0B => {
                    if self.hw.title_idle() {
                        entry = at::COMMON_CA1C;
                        continue;
                    }
                }
                at::TITLE_03 => {
                    entry = self.demo_frame();
                    continue;
                }
                at::MODES_BD74 => {
                    self.reg.save_return(&mut self.hw, at::MODES_BD77);
                    entry = at::GAMEPLAY_FRAME;
                    continue;
                }
                at::MODES_BD77 => {
                    // Losing the demo ends it, like any other mode change.
                    if self.hw.ram[MODE] != mode::TITLE {
                        self.hw.ram[MODE] = mode::TITLE;
                        entry = self.end_demo();
                        continue;
                    }
                }
                at::MODES_BD97 => {
                    entry = self.restart_title();
                    continue;
                }
                at::MODES_B283 => {
                    self.hw.horizontal_shield(false);
                    self.reg.a = self.reg.nz(self.hw.ram[OBJ_RENDER_FLAGS + 1]);
                }
                at::MODES_B413 | at::MODES_B458 => self.hw.check_wall(entry == at::MODES_B413),
                at::COMMON_DD06 => self.load_bounds(),
                at::COMMON_DE10 => self.update_bounds(),
                at::COMMON_DD48 => self.move_object(),
                at::COMMON_EB22 => self.collision_cell(),
                at::COMMON_EA4E => self.advance_jump(),
                at::COMMON_E324 => self.apply_gravity(),
                at::MODES_ADB7 => {
                    entry = self.after_camera()?;
                    continue;
                }
                at::GAMEPLAY_FRAME => {
                    entry = self.gameplay()?;
                    continue;
                }
                at::ENTER_PAUSE | at::WAIT_FOR_UNPAUSE => self.pause_menu(entry == at::ENTER_PAUSE),
                at::CONVERT_TO_DECIMAL => self.decimal_digits(),
                at::FIND_FREE_OBJECT_SLOT => self.free_slot(),
                at::ADD_SCORE_DIGITS => self.add_score(SCORE_DIGITS),
                at::COMMON_D607 => self.add_score(SECOND_SCORE),
                at::COMMON_DCAE => self.refresh_objects()?,
                at::UPDATE_AUDIO => self.sound_frame()?,
                at::CALL_BANKED | at::CALL_BANKED_KEEP_MAPPING => {
                    entry = self.service_entry(entry == at::CALL_BANKED);
                    continue;
                }
                at::COMMON_D763 => {
                    let previous = self.reg.pop(&self.hw);
                    self.select_group(previous);
                }
                at::MAP_MODE_BANK => {
                    self.select_group(self.reg.a);
                    self.hw.ram[MODE_GROUP] = self.hw.ram[ACTIVE_GROUP];
                    self.reg.a = self.reg.nz(128);
                }
                at::SET_MIRRORING => {
                    self.reg.a = self.reg.nz(self.reg.a & 1);
                    self.hw.video.horizontal = self.reg.a != 0;
                }
                at::MULTIPLY8_BY8 => {
                    let product = self.hw.ram[OPERAND] as u16 * self.hw.ram[OPERAND + 1] as u16;
                    self.hw.put_ptr(RESULT, product);
                    self.hw.ram[OPERAND] = 0;
                    self.reg.a = (product >> 8) as u8;
                    self.reg.x = self.reg.nz(0);
                }
                at::DIVIDE16_BY8 => {
                    // Remainder is eight bits even during intermediate shifts.
                    let mut quotient = self.hw.ptr(OPERAND);
                    let divisor = self.hw.ram[RESULT];
                    let mut remainder = 0u8;
                    for _ in 0..16 {
                        remainder = (remainder << 1) | (quotient >> 15) as u8;
                        quotient <<= 1;
                        if remainder >= divisor {
                            remainder -= divisor;
                            quotient |= 1
                        }
                    }
                    self.hw.put_ptr(OPERAND, quotient);
                    self.hw.ram[RESULT + 1] = remainder;
                    self.reg.a = remainder;
                    self.reg.x = self.reg.nz(0);
                }
                at::MAP_PRG_PAIR => self.select_group(self.reg.a),
                at::PROCESS_VRAM_QUEUE => self.upload_queue()?,
                at::APPLY_SCROLL => self.apply_scroll(),
                at::ADVANCE_RNG => self.random(),
                at::READ_CONTROLLERS => self.read_pad(),
                at::CLEAR_GAME_RAM => self.clear_ram(),
                at::FILL_NAMETABLE => self.fill_nametable(),
                at::PREPARE_SCROLL => self.scroll_camera()?,
                at::UPDATE_OBJECTS => self.actor_frame()?,
                at::DISPATCH_SECONDARY_OBJECT => {
                    entry = self.secondary_actor();
                    continue;
                }
                at::OBJECT_UPDATES_0D => {
                    if let Some(next) = self.turret()? {
                        entry = next;
                        continue;
                    }
                }
                at::OBJECT_UPDATES_09 => {
                    let defeated = self.hw.ram[OBJ_POSE + self.reg.x as usize] >= 128;
                    if self.hw.ram[BOSS_ACTIVE] >= 128 || defeated {
                        let armed = self.hw.ram[BOSS_ACTIVE] >= 128;
                        entry = if armed {
                            at::ACTORS_8984
                        } else {
                            at::ACTORS_8AFF
                        };
                        continue;
                    }
                    self.patrol();
                }
                at::ACTORS_8A09 => self.patrol(),
                at::ACTORS_SERVICE_0C => match self.hw.title_menu() {
                    title::Menu::Wait => {}
                    title::Menu::Upload => {
                        entry = at::QUEUE_PALETTE;
                        continue;
                    }
                    title::Menu::Leave => {
                        entry = at::COMMON_CA1C;
                        continue;
                    }
                },
                at::ACTORS_SERVICE_03 => self.hw.finish_actors(true),
                at::SPECIAL_UPDATES_02 => (),
                at::SPECIAL_UPDATES_03 => self.hw.tick_impact(self.reg.x as usize),
                at::SPECIAL_UPDATES_00 => self.hw.tick_shot(self.reg.x as usize),
                _ => {
                    let dest = crate::routines::dispatch(&mut self.hw, &mut self.reg, entry);
                    if dest == at::NOWHERE {
                        return Err(format!(
                            "No routine follows {} (mode {}:{})",
                            at::NAMES[usize::from(entry)],
                            self.hw.ram[MODE],
                            self.hw.ram[SUBMODE]
                        ));
                    }
                    entry = dest;
                    continue;
                }
            };
            entry = self.reg.resume(&self.hw)
        }
        Err(format!(
            "{} stalled in {}",
            at::NAMES[usize::from(back)],
            at::NAMES[usize::from(entry)]
        ))
    }
}
