//! Run the current stage event, then visit live actors back to front.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::tables,
};

fn tick_freeze(r: &mut [u8]) {
    if r[FREEZE] != 0 {
        r[FREEZE] ^= 0xc0;
        let time = u16::from_le_bytes([r[FREEZE_TIME], r[FREEZE_TIME + 1]]).wrapping_add(1);
        r[FREEZE_TIME..=FREEZE_TIME + 1].copy_from_slice(&time.to_le_bytes());
        if time == 0 {
            r[FREEZE] = 0;
        }
    }
}

fn tick_clocks(r: &mut [u8]) {
    if r[STAGE_CLOCK_RUNNING] >= 128 {
        r[STAGE_CLOCK] = r[STAGE_CLOCK].wrapping_sub(1);
        if r[STAGE_CLOCK] == 0 {
            r[STAGE_CLOCK] = 60;
            let seconds = u16::from_le_bytes([r[STAGE_CLOCK_SECONDS], r[STAGE_CLOCK_SECONDS + 1]]);
            r[STAGE_CLOCK_SECONDS..=STAGE_CLOCK_SECONDS + 1]
                .copy_from_slice(&seconds.wrapping_sub(1).to_le_bytes());
            if seconds == 0 {
                r[MODE] = mode::BOSS_DEFEAT;
                r[SUBMODE] = r[STAGE_INDEX];
            }
        }
    }
    if r[TICK_OFF] < 128 {
        r[HALF_SECOND] = r[HALF_SECOND].wrapping_add(1);
        r[HALF_SECOND_TICK] = 0;
        if r[HALF_SECOND] >= 30 {
            r[HALF_SECONDS] = r[HALF_SECONDS].wrapping_add(1);
            r[HALF_SECOND] = 0;
            r[HALF_SECOND_TICK] = 128;
        }
    }
}

impl Hardware {
    pub(super) fn finish_actors(&mut self, force_clear: bool) {
        let at_exit = self.ram[STAGE_EXIT] != 0
            && self.ram[OBJ_XHI] == self.ram[STAGE_END + 1]
            && self.ram[OBJ_XLO] >= self.ram[STAGE_END];
        let r = &mut self.ram;
        if !force_clear
            && r[PALETTE_UPLOAD] >= 128
            && r[PALETTE_PENDING] < 128
            && r[QUEUE_WRITE] == 0
        {
            r[VRAM_QUEUE..=VRAM_QUEUE + 1].copy_from_slice(&[1, 0]);
            r[QUEUE_WRITE] = 1;
            r[QUEUE_READ] = 0;
            r[PALETTE_UPLOAD] = 0;
        }
        if force_clear || at_exit {
            r[SUBMODE] = r[SUBMODE].wrapping_add(1);
            r[TIMER_PAUSED] = 128;
            r.copy_within(TIMER_DIGITS..BANK_WRITE_BUSY, EVENT_COUNTERS);
        } else {
            if r[OBJ_DELAY] < 128 {
                return;
            }
            r[BLINK_TIME] = r[BLINK_TIME].wrapping_sub(1);
            if r[BLINK_TIME] != 0 {
                r[SLOT_ZERO_MASK] ^= 128;
                return;
            }
        }
        r[OBJ_DELAY] = 0;
        r[SLOT_ZERO_MASK] = 128;
        r[FADE_CHANGED] = 128;
    }

    pub(super) fn tick_shot(&mut self, slot: usize) {
        let x = self.object_position(slot).0;
        let r = &mut self.ram;
        r[OBJ_DELAY + slot] = r[OBJ_DELAY + slot].saturating_sub(1);
        let hit = r[OBJ_STATE + slot];
        if hit < 128 {
            r[OBJ_TIMER + slot] = r[OBJ_TIMER + slot].wrapping_sub(1);
            if r[OBJ_TIMER + slot] == 0 {
                r[OBJ_ACTIVE + slot] = 0;
                r[OBJ_XHI + slot] = 128;
            }
        } else {
            r[OBJ_STATE + slot] = 0;
            r[OBJ_PHASE + slot] = 0;
            r[OBJ_TYPE + slot] = 0x83;
            r[COLLISION_FLAGS + slot] = 5;
            self.set_object_x(slot, x.wrapping_sub(u16::from(hit & 15)));
        }
    }
    pub(super) fn tick_impact(&mut self, slot: usize) {
        if self.ram[GAME_TICK] & 1 != 0 {
            return;
        }
        let frame = &mut self.ram[OBJ_PHASE + slot];
        *frame = frame.wrapping_add(1);
        if *frame == 4 && self.ram[OBJ_STATE + slot] == 1 {
            self.ram[OBJ_PHASE + slot] = 0;
            self.ram[OBJ_STATE + slot] = 2;
            let (x, y) = self.object_position(slot);
            self.set_object_x(slot, x.wrapping_sub(8));
            if self.ram[VERTICAL_WRAP] >= 128 {
                self.ram[OBJ_YLO + slot] = ((y & 255) + 232).rem_euclid(240) as u8;
            } else {
                self.set_object_y(slot, y.wrapping_sub(8));
            }
        }
    }
}

impl Machine {
    pub(super) fn actor_frame(&mut self) -> Result<(), String> {
        let index = self.hw.ram[STAGE_EVENT].wrapping_mul(2);
        let event = self
            .hw
            .data
            .entry(tables::STAGE_EVENTS, u16::from(index / 2));
        self.hw.put_ptr(HANDLER_PTR, event);
        self.reg.x = index;
        self.reg.carry = false;
        self.reg.a = self.reg.nz((event >> 8) as u8);
        self.stage_event(event)?;
        tick_freeze(&mut self.hw.ram);
        tick_clocks(&mut self.hw.ram);
        self.update_objects()?;
        self.hw.finish_actors(false);
        Ok(())
    }
    pub(super) fn secondary_actor(&mut self) -> u16 {
        let slot = self.hw.ram[OBJECT_SLOT];
        let kind = self.hw.ram[OBJ_TYPE + slot as usize];
        let handler = self
            .hw
            .data
            .entry(tables::SECONDARY_UPDATES, u16::from(kind & 127));
        self.hw.put_ptr(HANDLER_PTR, handler);
        self.reg.carry = kind >= 128;
        self.reg.x = slot;
        self.reg.a = (handler >> 8) as u8;
        self.reg.y = self.reg.nz(0);
        handler
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn freeze_alternates_and_expires_on_overflow() {
        let mut r = [0; RAM_SIZE];
        r[FREEZE..=FREEZE_TIME + 1].copy_from_slice(&[128, 254, 255]);
        tick_freeze(&mut r);
        assert_eq!(r[FREEZE], 64);
        tick_freeze(&mut r);
        assert_eq!(r[FREEZE..=FREEZE_TIME + 1], [0; 3]);
    }
    #[test]
    fn stage_clock_borrows_and_expires() {
        let mut r = [0; RAM_SIZE];
        r[STAGE_CLOCK_RUNNING] = 128;
        r[STAGE_CLOCK] = 1;
        r[STAGE_CLOCK_SECONDS + 1] = 1;
        tick_clocks(&mut r);
        assert_eq!(&r[STAGE_CLOCK..=STAGE_CLOCK_SECONDS + 1], &[60, 255, 0]);
        r[STAGE_CLOCK_SECONDS] = 0;
        for _ in 0..60 {
            tick_clocks(&mut r);
        }
        assert_eq!(r[MODE], mode::BOSS_DEFEAT);
    }
}
