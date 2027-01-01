//! Ground enemies in pair 2. Both turn by toggling the horizontal flip flag.
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::at,
};

const FACING_RIGHT: u8 = 0x40;
const DEFEATED: u16 = at::ACTORS_8AFF;

impl Hardware {
    /// Find the floor cell just beyond the leading edge. Inverted enemies walk
    /// on ceilings, so their probe sits above them.
    pub(super) fn aim_ledge_probe(&mut self, slot: usize) {
        let (x, y) = self.object_position(slot);
        let reach = if self.ram[VELOCITY_X + slot] < 128 {
            23
        } else {
            0
        };
        self.put_ptr(PROBE_X, x.wrapping_add(reach));
        let wraps = self.ram[VERTICAL_WRAP] >= 128;
        let y = match (self.ram[OBJ_RENDER_FLAGS + slot] >= 128, wraps) {
            // At the seam the cartridge leaves 255 here instead of row 239.
            (true, true) => u16::from((y as u8).wrapping_sub(1)),
            (false, true) => ((y & 255) + 32) % 240,
            (true, false) => y.wrapping_sub(1),
            (false, false) => y.wrapping_add(32),
        };
        self.put_ptr(PROBE_Y, y);
    }
}

impl Machine {
    /// Walk until a ledge or wall, then turn. Stop while airborne.
    pub(super) fn patrol(&mut self) {
        let slot = self.reg.x as usize;
        if self.hw.ram[JUMP_TIME + slot] != 0 {
            self.hw.ram[VELOCITY_X + slot] = 0;
            return;
        }
        let blocked = self.hw.ram[VELOCITY_X + slot] == 0 || {
            self.hw.aim_ledge_probe(slot);
            self.collision_cell();
            self.reg.y = 0;
            self.hw.read(self.hw.ptr(COLLISION_CELL_PTR)) < 128
        };
        let r = &mut self.hw.ram;
        if blocked {
            r[OBJ_RENDER_FLAGS + slot] ^= FACING_RIGHT;
        }
        r[VELOCITY_X + slot] = if r[OBJ_RENDER_FLAGS + slot] & FACING_RIGHT != 0 {
            1
        } else {
            255
        };
    }

    /// A turret that tracks the player and fires every 75 active frames.
    pub(super) fn turret(&mut self) -> Result<Option<u16>, String> {
        let slot = self.reg.x as usize;
        if self.hw.ram[OBJ_POSE + slot] >= 128 {
            return Ok(Some(DEFEATED));
        }
        if self.hw.ram[SPRITE_PASS] & 1 == 0 {
            let r = &mut self.hw.ram;
            r[OBJ_TIMER + slot] = r[OBJ_TIMER + slot].wrapping_sub(1);
            if r[OBJ_TIMER + slot] == 0 {
                r[PARENT_SLOT] = slot as u8;
                r[OBJ_TIMER + slot] = 75;
                if r[VISIBLE + slot] >= 128 {
                    self.free_slot();
                    if self.reg.carry {
                        self.turret_shot(slot, self.reg.x as usize)?;
                    }
                }
            }
        }
        // A failed slot search leaves its result in X. The cartridge then turns
        // that object instead of the turret, so full object lists look odd.
        self.track_player(self.reg.x as usize);
        Ok(None)
    }
    fn turret_shot(&mut self, slot: usize, shot: usize) -> Result<(), String> {
        self.hw.ram[OBJECT_SLOT] = shot as u8;
        self.hw.reset_object(shot);
        let (x, y) = self.hw.object_position(slot);
        self.hw.set_object_x(shot, x);
        let r = &mut self.hw.ram;
        r[OBJ_YLO + shot] = y as u8;
        r[OBJ_TYPE + shot] = 15;
        let facing = r[OBJ_RENDER_FLAGS + slot] & FACING_RIGHT;
        r[VELOCITY_X + shot] = if facing != 0 { 3 } else { 253 };
        r[PRIORITY_SOUND] = 0x26;
        self.reg.x = shot as u8;
        self.call(at::ACTORS_848F, at::ACTORS_863C)?;
        let r = &mut self.hw.ram;
        let shot = r[OBJECT_SLOT] as usize;
        r[OBJECT_SLOT] = slot as u8;
        r[OBJ_RENDER_FLAGS + shot] = r[OBJ_RENDER_FLAGS + slot] & FACING_RIGHT;
        self.reg.x = slot as u8;
        Ok(())
    }
    fn track_player(&mut self, slot: usize) {
        let ahead = self.hw.object_position(slot).0 >= self.hw.object_position(0).0;
        let r = &mut self.hw.ram;
        let right = r[OBJ_RENDER_FLAGS + slot] & FACING_RIGHT != 0;
        // A turn takes five poses, one on each odd animation frame.
        if (r[OBJ_POSE + slot] == 0 && right != ahead) || r[OBJ_FRAME + slot] & 1 == 0 {
            return;
        }
        if r[OBJ_POSE + slot] == 3 {
            r[OBJ_RENDER_FLAGS + slot] ^= FACING_RIGHT;
        }
        r[OBJ_POSE + slot] = match r[OBJ_POSE + slot] {
            4 => 0,
            pose => pose + 1,
        };
    }
}
