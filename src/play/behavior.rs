//! Which behavior belongs to each kind of object.
use super::creatures::Charge;
use super::wall_bosses::{HEAD, LEFT_ARM, RIGHT_ARM};
use crate::ram::*;
use crate::{machine::Machine, tables};

impl Machine {
    /// One frame of an object. The two groups of chargers differ in the side
    /// they watch, how far, and how fast they are.
    pub(super) fn update_object(&mut self, slot: usize) {
        let charge = |reach, right, speed, eager| Charge {
            reach,
            right,
            speed,
            eager,
        };
        let h = &mut self.hw;
        let kind = h.ram[OBJ_TYPE + slot];
        match kind {
            0x03 => self.update_debris(slot),
            0x06 => self.update_armed_half(slot),
            0x07 => self.update_half(slot),
            0x08 | 0x12 => self.update_crawler(slot),
            0x09 | 0x11 => self.update_patrol(slot),
            0x0d | 0x13 => self.update_gun(slot),
            0x0e => self.update_gunner(slot),
            0x0f | 0x47 => self.update_looping_shot(slot),
            0x10 => self.update_shot(slot),
            0x14 => h.update_sleeper(slot),
            0x15 => self.update_center(slot),
            0x16 => self.update_satellite(slot, true, true),
            0x17 => self.update_repairing_gun(slot),
            0x18 => self.update_spinner(slot),
            0x1b => self.update_formation_flyer(slot),
            0x1c => h.stop_object(slot),
            0x1d | 0x28 => self.update_arm(slot),
            0x1e | 0x1f => self.update_piece(slot),
            0x20 => self.update_walker(slot),
            0x21 => self.update_bouncer(slot),
            0x22 => h.update_sinking_bomb(slot),
            0x23 => h.update_bouncing_bomb(slot),
            0x24 | 0x68 => self.update_block(slot),
            0x25 => self.update_satellite(slot, true, false),
            0x26 => self.update_satellite(slot, false, true),
            0x27 => self.update_satellite(slot, false, false),
            0x29 | 0x69 => self.update_bomber(slot),
            0x2a => self.update_bomb(slot, tables::BOMB_SPEEDS),
            0x2b => h.charge(slot, charge(0x60, true, 2, false)),
            0x2c => h.charge(slot, charge(0x60, false, 254, false)),
            0x2d => h.charge(slot, charge(0xc0, true, 4, false)),
            0x2e => h.charge(slot, charge(0xc0, false, 252, false)),
            0x31 => h.follow_boss(slot),
            0x32 => self.update_cannon(slot),
            0x33 => {
                h.lead_cannons();
                self.update_cannon(slot);
            }
            0x35 | 0x36 => h.update_flame(slot),
            0x37 => self.update_swooper(slot),
            0x39 => self.update_piston_mount(slot, 16),
            0x3a => self.update_piston_mount(slot, 192),
            0x3b => h.level_out(slot),
            0x3c => h.update_piston(slot, true),
            0x3d => h.update_piston(slot, false),
            0x3e | 0x3f => self.update_rider(slot),
            0x40 => self.update_cover(slot),
            0x41 | 0x42 => self.update_rail_rider(slot),
            0x44 => self.update_lifted_gun(slot),
            0x45 => h.update_lift(slot),
            0x46 => h.update_rising_lift(slot),
            0x48..=0x4b | 0x4e..=0x51 => h.update_gate(slot, false),
            0x4c | 0x4d | 0x52 | 0x53 => h.update_gate(slot, true),
            0x54 => h.update_conveyor(slot),
            0x55 => h.update_jumper(slot),
            0x56 => h.update_orb(slot),
            0x57 => h.update_pursuer(slot),
            0x58 | 0x5a => self.update_long_gun(slot),
            0x59 => h.update_long_shot(slot),
            0x5b => self.update_mine(slot),
            0x5c => h.update_burst(slot),
            0x5d => h.update_spark(slot),
            0x5e => self.lead_turrets(slot),
            0x5f => h.update_turret(slot),
            0x60 => h.update_zigzag(slot),
            0x61 => h.update_turret_bomb(slot),
            0x62 => h.update_turret_missile(slot),
            0x63 => h.update_train(),
            0x64 => self.update_core(slot),
            0x65 => h.update_drone(slot),
            0x66 => self.update_barrier(),
            0x67 => self.update_double_barrier(slot),
            0x6a => self.update_bomb(slot, tables::FAST_BOMB_SPEEDS),
            0x6b => h.charge(slot, charge(0xc0, true, 4, true)),
            0x6c => h.charge(slot, charge(0xc0, false, 252, true)),
            0x6d => h.charge(slot, charge(0x60, true, 2, true)),
            0x6e => h.charge(slot, charge(0x60, false, 254, true)),
            0x6f => self.update_homing_missile(slot),
            0x70 => {
                h.ram[OBJ_TYPE + slot] = 0x44;
                self.update_lifted_gun(slot);
            }
            0x80 | 0x81 => h.tick_shot(slot),
            0x83 | 0x89 | 0x8a => h.tick_impact(slot),
            0x85 => self.update_part(slot, &LEFT_ARM),
            0x86 => self.update_part(slot, &RIGHT_ARM),
            0x87 => self.update_part(slot, &HEAD),
            0x88 => self.update_last_core(slot),
            // Effects, pickups, and parts that others move.
            0x00..=0x79 | 0x82..=0x8f => {}
            _ => {
                self.failure = Some(format!("Objects of kind {kind:02X} have no behavior"));
            }
        }
    }
    /// The second loop's enemies also fire as they patrol.
    fn update_patrol(&mut self, slot: usize) {
        if self.hw.ram[BOSS_ACTIVE] >= 128 {
            self.update_armed_walker(slot);
        } else if self.hw.ram[OBJ_POSE + slot] >= 128 {
            self.destroy(slot);
        } else {
            self.patrol(slot);
        }
    }
}
