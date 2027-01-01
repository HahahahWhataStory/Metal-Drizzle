//! An independent slot zero for each local player. The original routines use
//! scratch addresses all over work RAM, so give each robot its own work RAM.
use crate::{
    machine::Hardware,
    ram::{button::*, *},
    scene::Scene,
};

pub(super) struct Robot {
    pub ram: Box<[u8; RAM_SIZE]>,
}
impl Robot {
    pub fn new(left: bool) -> Self {
        let mut ram = Box::new([0; RAM_SIZE]);
        ram[OBJ_ACTIVE] = 128;
        ram[OBJ_POSE] = 7;
        ram[OBJ_FRAME] = 2;
        ram[FACING] = if left { LEFT } else { RIGHT };
        ram[TURNING] = if left { 64 } else { 0 };
        ram[OBJ_RENDER_FLAGS] = ram[TURNING];
        ram[STAGE_END] = 255;
        Self { ram }
    }

    /// Keep a tile-aligned neighborhood around the player in the cartridge's
    /// 20-column collision grid, even below the first 240 rows of the arena.
    pub fn step(
        &mut self,
        hw: &mut Hardware,
        pos: &mut [i32; 2],
        pad: u8,
        solid: impl Fn(i32, i32) -> bool,
    ) {
        let origin = pos.map(|n| (n & !15) - 112);
        let r = &mut self.ram;
        for row in 5..=9 {
            for col in 5..=9 {
                let wall = solid(origin[0] + col * 16, origin[1] + row * 16);
                r[COLLISION_GRID + (row * 20 + col) as usize] = if wall { 0xe0 } else { 0 };
            }
        }
        r[GRAVITY_CONTROL] = hw.ram[GRAVITY_CONTROL];
        r[GRAVITY_CONTROL_INVERSE] = r[GRAVITY_CONTROL] ^ 128;
        r[PAD1] = pad;
        r[CONTACT] = 0;
        r[TARGET_DX..=TARGET_DY].fill(0);
        r[PRIORITY_SOUND] = 0;
        r[SOUND_EFFECT] = 0;
        r[OBJ_ACTIVE + 2..=OBJ_ACTIVE + 3].fill(0);
        r[OBJ_XLO] = (pos[0] - origin[0] - 16) as u8;
        r[OBJ_YLO] = (pos[1] - origin[1] - 16) as u8;
        let old = [r[OBJ_XLO], r[OBJ_YLO]];
        std::mem::swap(&mut hw.ram, r);
        hw.move_player();
        hw.finish_ride();
        hw.advance_jump();
        hw.ram[GAME_TICK] = hw.ram[GAME_TICK].wrapping_add(1);
        hw.advance_player_frame();
        hw.animate_player();
        hw.update_weapons();
        std::mem::swap(&mut hw.ram, r);
        r[ANIMATION_MASK] = hw.data.gunner.poses[usize::from(r[OBJ_POSE])].rate;
        for (i, field) in [OBJ_XLO, OBJ_YLO].into_iter().enumerate() {
            pos[i] += i32::from(r[field]) - i32::from(old[i]);
        }
        for sound in [SOUND_EFFECT, PRIORITY_SOUND] {
            if r[sound] != 0 {
                hw.ram[sound] = r[sound];
            }
        }
    }

    pub fn draw(&self, s: &mut Scene, hw: &Hardware, pos: [i32; 2], player: usize, lit: bool) {
        s.gunner(hw, pos, &self.ram, player, lit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Machine;

    #[test]
    #[ignore = "requires local US cartridge"]
    fn movement_and_animation_match_single_player() {
        let mut game = Machine::load(&std::fs::read(crate::ROM).unwrap()).unwrap();
        for _ in 0..400 {
            game.frame(0).unwrap();
        }
        game.select_stage(0);
        for _ in 0..400 {
            game.frame(0).unwrap();
        }
        assert_eq!(game.hw.ram[MODE], mode::PLAY);
        let mut robot = Robot::new(false);
        let (x, y) = game.hw.object_position(0);
        let mut pos = [i32::from(x) + 16, i32::from(y) + 16];
        robot.ram[GAME_TICK] = game.hw.ram[GAME_TICK];
        robot.ram[ANIMATION_MASK] = game.hw.ram[ANIMATION_MASK];
        robot.ram[RUN_FRACTION] = game.hw.ram[RUN_FRACTION];
        for (pad, ticks) in [
            (0, 2),
            (RIGHT, 16),
            (LEFT, 9),
            (UP, 9),
            (DOWN, 10),
            (A, 7),
            (0, 54),
            (UP | A, 2),
            (0, 65),
            (DOWN | A, 2),
            (0, 65),
        ] {
            for _ in 0..ticks {
                let grid = game.hw.ram;
                let input = grid[PAD1];
                robot.step(&mut game.hw, &mut pos, input, |x, y| {
                    if !(0..240).contains(&y) {
                        return false;
                    }
                    let at = super::super::physics::collision_address(
                        x as u16,
                        y as u8,
                        grid[STAGE_END + 1],
                    );
                    grid[at as usize] & 128 != 0
                });
                game.frame(pad).unwrap();
                while game.pending.is_some() {
                    game.frame(pad).unwrap();
                }
                let (x, y) = game.hw.object_position(0);
                assert_eq!(
                    pos,
                    [i32::from(x) + 16, i32::from(y) + 16],
                    "pad {input} tick {}",
                    grid[GAME_TICK]
                );
                for field in [
                    JUMP_TIME,
                    GRAVITY,
                    TURNING,
                    OBJ_POSE,
                    OBJ_FRAME,
                    ANIMATING,
                    FLIPPING_GRAVITY,
                ] {
                    assert_eq!(
                        robot.ram[field], game.hw.ram[field],
                        "field {field:x} pad {input} tick {}",
                        grid[GAME_TICK]
                    );
                }
                assert_eq!(
                    robot.ram[OBJ_RENDER_FLAGS] & 192,
                    game.hw.ram[OBJ_RENDER_FLAGS] & 192
                );
            }
        }
    }
}
