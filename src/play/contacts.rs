//! Test each enemy against the four player-side slots, highest slot first.
//! The first damaging hit ends the scan.
use super::combat::Hit;
use super::objects::Bounds;
use crate::ram::*;
use crate::{
    machine::{Hardware, Machine},
    routines::tables,
};

fn first_shape(weapon: u8, effect: u8, flipped: bool, pose: u8, alternate: bool) -> u8 {
    // Each group in the four parallel edge tables holds one entry per slot.
    let group = if weapon >= 128 { 4 } else { weapon };
    let extra = match (effect, flipped) {
        (0, _) => 0,
        (_, false) => 8,
        (_, true) => 16,
    };
    (group | 3).wrapping_add(extra + 24 * u8::from(pose == 3) + 48 * u8::from(alternate))
}

impl Bounds {
    fn touches(&self, target: &Bounds, wraps: bool, target_crosses: bool) -> bool {
        // Negative coordinates mark edges outside the playfield.
        let horizontal = if self.left < 0x8000 && self.left >= target.left {
            self.left <= target.right
        } else {
            self.right < 0x8000 && self.right >= target.left
        };
        if !horizontal {
            return false;
        }
        let (top, bottom) = (self.top, self.bottom);
        if wraps && target_crosses {
            return top >= target.top
                || top <= target.bottom
                || bottom >= target.top
                || bottom < target.bottom
                || bottom < top;
        }
        if wraps && top >= bottom {
            // The cartridge gives a zero-height box the same treatment as a seam.
            return if top < target.top {
                bottom < target.top
            } else {
                top <= target.bottom || bottom >= target.top
            };
        }
        if top < 0x8000 && top >= target.top {
            top <= target.bottom
        } else {
            bottom < 0x8000
                && (bottom >= target.top
                    || (bottom >> 8 == target.top >> 8
                        && (bottom as u8) < (top as u8)
                        && top < 0x8000))
        }
    }
}

impl Hardware {
    fn contact_target(&mut self, slot: usize) -> (Bounds, bool) {
        let index = u16::from(self.ram[CONTACT_SHAPE]);
        let (x, y) = self.object_position(slot);
        let edge = |origin: u16, offset: u8| origin.wrapping_add(u16::from(offset));
        let left = edge(x, self.table(tables::CONTACT_EDGES, index));
        let right = edge(x, self.table(tables::CONTACT_EDGES, index + 96));
        let wrap = self.ram[VERTICAL_WRAP] != 0;
        let y = if wrap { y & 255 } else { y };
        let mut top = edge(y, self.table(tables::CONTACT_EDGES, index + 192));
        let mut bottom = edge(y, self.table(tables::CONTACT_EDGES, index + 288));
        let crosses = wrap && ((top >= 240) != (bottom >= 240));
        if wrap {
            if top >= 240 {
                top -= 240;
            }
            if bottom >= 240 {
                bottom -= 240;
            }
        }
        // Keep the scratch box available to the object handlers.
        self.put_ptr(TARGET_LEFT, left);
        self.put_ptr(TARGET_RIGHT, right);
        self.put_ptr(TARGET_TOP, top);
        self.put_ptr(TARGET_BOTTOM, bottom);
        self.ram[TARGET_WRAPS] = if crosses { 128 } else { 0 };
        (
            Bounds {
                left,
                right,
                top,
                bottom,
            },
            crosses,
        )
    }
}

impl Machine {
    pub(super) fn check_contacts(&mut self, enemy: usize) -> Result<(), String> {
        if enemy < 4 || self.hw.ram[OBJ_TYPE + enemy] >= 128 {
            return Ok(());
        }
        self.hw.ram[OBJECT_SLOT] = enemy as u8;
        self.hw.ram[WORK61] = self.reg.y;
        self.scan_contacts()
    }

    pub(super) fn scan_contacts(&mut self) -> Result<(), String> {
        let h = &mut self.hw;
        let enemy_slot = h.ram[OBJECT_SLOT] as usize;
        let mut pickup = false;
        {
            let r = &mut h.ram;
            r[WORK5F] = 3;
            r[CONTACT_SHAPE] = first_shape(
                r[WEAPON],
                r[OBJ_POSE + 1],
                r[OBJ_RENDER_FLAGS + 1] >= 128,
                r[OBJ_POSE],
                r[GRAVITY] >= 128,
            );
        }
        let enemy = Bounds {
            left: h.ptr(PLAYER_LEFT),
            top: h.ptr(PLAYER_TOP),
            right: h.ptr(PLAYER_RIGHT),
            bottom: h.ptr(PLAYER_BOTTOM),
        };
        while h.ram[WORK5F] < 4 {
            let slot = h.ram[WORK5F] as usize;
            self.reg.a = h.ram[OBJ_ACTIVE + slot];
            if self.reg.a >= 128 {
                let (target, crosses) = h.contact_target(slot);
                if enemy.touches(&target, h.ram[VERTICAL_WRAP] != 0, crosses) {
                    match h.resolve_hit(enemy_slot, slot) {
                        Hit::Stop => break,
                        Hit::Continue => (),
                        Hit::Pickup => {
                            pickup = true;
                            break;
                        }
                    }
                }
            }
            h.ram[CONTACT_SHAPE] = h.ram[CONTACT_SHAPE].wrapping_sub(1);
            h.ram[WORK5F] = h.ram[WORK5F].wrapping_sub(1);
        }
        if pickup {
            self.collect_pickup(enemy_slot)?;
        }
        self.reg.y = self.hw.ram[WORK61];
        self.reg.x = self.reg.nz(self.hw.ram[OBJECT_SLOT]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(left: u16, top: u16, bottom: u16) -> Bounds {
        Bounds {
            left,
            right: left + 8,
            top,
            bottom,
        }
    }
    #[test]
    fn edges_are_inclusive() {
        let target = rect(256, 20, 32);
        assert!(rect(248, 10, 20).touches(&target, false, false));
        assert!(!rect(247, 10, 20).touches(&target, false, false));
        assert!(!rect(256, 33, 40).touches(&target, false, false));
    }
    #[test]
    fn seam_hits_both_ends_of_the_screen() {
        let target = rect(2, 235, 5);
        assert!(rect(3, 5, 15).touches(&target, true, true));
        assert!(rect(3, 230, 235).touches(&target, true, true));
        assert!(!rect(3, 6, 234).touches(&target, true, true));
    }
}
