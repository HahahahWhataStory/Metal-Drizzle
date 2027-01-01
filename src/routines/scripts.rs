use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::RUN_SCRIPT => run_script(h, r),
        at::SCRIPTS_804B => scripts_804b(h, r),
        at::SCRIPTS_8058 => {
            scripts_8058(h, r);
            r.resume(h)
        }
        at::SCRIPTS_805F => scripts_805f(h, r),
        at::DISPATCH_SCRIPT_COMMAND => dispatch_script_command(h, r),
        at::QUEUE_SCRIPT_TEXT => queue_script_text(h, r),
        at::SCRIPTS_808F => scripts_808f(h, r),
        at::SCRIPT_COMMANDS_0A => {
            script_commands_0a(h, r);
            r.resume(h)
        }
        at::SCRIPT_STEP_02 => script_step_02(h, r),
        at::SCRIPT_STEP_01 => script_step_01(h, r),
        at::SCRIPT_COMMANDS_0B => {
            script_commands_0b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_80E3 => {
            scripts_80e3(h, r);
            r.resume(h)
        }
        at::SCRIPT_COMMANDS_08 => script_commands_08(h, r),
        at::SCRIPT_COMMANDS_00 => script_commands_00(h, r),
        at::SCRIPTS_8130 => {
            scripts_8130(h, r);
            r.resume(h)
        }
        at::SCRIPT_COMMANDS_0C => script_commands_0c(h, r),
        at::SCRIPT_COMMANDS_02 => script_commands_02(h, r),
        at::SCRIPT_COMMANDS_03 => script_commands_03(h, r),
        at::SCRIPT_COMMANDS_01 => {
            script_commands_01(h, r);
            r.resume(h)
        }
        at::SCRIPT_COMMANDS_0F => script_commands_0f(h, r),
        at::SCRIPT_COMMANDS_06 => script_commands_06(h, r),
        at::SCRIPTS_81BE => scripts_81be(h, r),
        at::SCRIPT_COMMANDS_07 => script_commands_07(h, r),
        at::SCRIPT_COMMANDS_0E => script_commands_0e(h, r),
        at::SCRIPTS_8202 => scripts_8202(h, r),
        at::SCRIPTS_8206 => scripts_8206(h, r),
        at::SCRIPTS_820C => scripts_820c(h, r),
        at::SCRIPTS_8212 => {
            scripts_8212(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8218 => {
            scripts_8218(h, r);
            r.resume(h)
        }
        at::ENTER_SCRIPT_MODE => enter_script_mode(h, r),
        at::SCRIPTS_822B => scripts_822b(h, r),
        at::SCRIPTS_824C => {
            scripts_824c(h, r);
            r.resume(h)
        }
        at::SCRIPTS_827A => {
            scripts_827a(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8283 => {
            scripts_8283(h, r);
            r.resume(h)
        }
        at::SCRIPTS_82AA => {
            scripts_82aa(h, r);
            r.resume(h)
        }
        at::SCRIPTS_82D3 => {
            scripts_82d3(h, r);
            r.resume(h)
        }
        at::SCRIPTS_82E0 => {
            scripts_82e0(h, r);
            r.resume(h)
        }
        at::SCRIPTS_82EF => {
            scripts_82ef(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8303 => {
            scripts_8303(h, r);
            r.resume(h)
        }
        at::SCRIPT_COMMANDS_05 => script_commands_05(h, r),
        at::SCRIPT_COMMANDS_04 => script_commands_04(h, r),
        at::SCRIPT_COMMANDS_0D => script_commands_0d(h, r),
        at::SCRIPTS_834F => {
            scripts_834f(h, r);
            r.resume(h)
        }
        at::SCRIPTS_836D => {
            scripts_836d(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8379 => {
            scripts_8379(h, r);
            r.resume(h)
        }
        at::SCRIPTS_838B => {
            scripts_838b(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_1D => scene_handlers_1d(h, r),
        at::SCRIPTS_8491 => {
            scripts_8491(h, r);
            r.resume(h)
        }
        at::SCRIPTS_849B => {
            scripts_849b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_849D => {
            scripts_849d(h, r);
            r.resume(h)
        }
        at::SCRIPTS_849F => {
            scripts_849f(h, r);
            r.resume(h)
        }
        at::SCRIPTS_84AD => {
            scripts_84ad(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_18 => {
            scene_handlers_18(h, r);
            r.resume(h)
        }
        at::SCRIPTS_84F1 => {
            scripts_84f1(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_17 => scene_handlers_17(h, r),
        at::SCRIPTS_8579 => scripts_8579(h, r),
        at::SCENE_HANDLERS_16 => scene_handlers_16(h, r),
        at::SCENE_HANDLERS_10 => scene_handlers_10(h, r),
        at::SCENE_HANDLERS_13 => {
            scene_handlers_13(h, r);
            r.resume(h)
        }
        at::SCRIPTS_85E2 => {
            scripts_85e2(h, r);
            r.resume(h)
        }
        at::SCRIPTS_860B => {
            scripts_860b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_860F => {
            scripts_860f(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_19 => {
            scene_handlers_19(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8624 => {
            scripts_8624(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_1A => {
            scene_handlers_1a(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_12 => {
            scene_handlers_12(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8676 => {
            scripts_8676(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8687 => {
            scripts_8687(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8693 => {
            scripts_8693(h, r);
            r.resume(h)
        }
        at::SCRIPTS_869E => {
            scripts_869e(h, r);
            r.resume(h)
        }
        at::SCRIPTS_86AE => {
            scripts_86ae(h, r);
            r.resume(h)
        }
        at::SCRIPTS_86B2 => {
            scripts_86b2(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_1B => {
            scene_handlers_1b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_86F1 => {
            scripts_86f1(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_15 => {
            scene_handlers_15(h, r);
            r.resume(h)
        }
        at::SCRIPTS_8704 => {
            scripts_8704(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_11 => {
            scene_handlers_11(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_0E => {
            scene_handlers_0e(h, r);
            r.resume(h)
        }
        at::SCRIPTS_968F => {
            scripts_968f(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_0F => scene_handlers_0f(h, r),
        at::SCRIPTS_96A1 => scripts_96a1(h, r),
        at::SCENE_HANDLERS_1C => scene_handlers_1c(h, r),
        at::SCENE_HANDLERS_14 => scene_handlers_14(h, r),
        at::SCRIPTS_96CD => {
            scripts_96cd(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_0D => {
            scene_handlers_0d(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_0C => {
            scene_handlers_0c(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9713 => {
            scripts_9713(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_07 => {
            scene_handlers_07(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9744 => {
            scripts_9744(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9759 => {
            scripts_9759(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_0A => {
            scene_handlers_0a(h, r);
            r.resume(h)
        }
        at::SCRIPTS_976B => {
            scripts_976b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_977B => {
            scripts_977b(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_09 => {
            scene_handlers_09(h, r);
            r.resume(h)
        }
        at::SCRIPTS_97A4 => {
            scripts_97a4(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_08 => {
            scene_handlers_08(h, r);
            r.resume(h)
        }
        at::SCRIPTS_97B9 => {
            scripts_97b9(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_00 => {
            scene_handlers_00(h, r);
            r.resume(h)
        }
        at::SCRIPTS_97F5 => {
            scripts_97f5(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_06 => scene_handlers_06(h, r),
        at::SCRIPTS_9809 => {
            scripts_9809(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9812 => {
            scripts_9812(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9829 => {
            scripts_9829(h, r);
            r.resume(h)
        }
        at::SCRIPTS_982B => {
            scripts_982b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_983C => {
            scripts_983c(h, r);
            r.resume(h)
        }
        at::SCRIPTS_989D => {
            scripts_989d(h, r);
            r.resume(h)
        }
        at::SCRIPTS_989E => scripts_989e(h, r),
        at::SCRIPTS_98A1 => {
            scripts_98a1(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_0B => scene_handlers_0b(h, r),
        at::SCRIPTS_98BD => {
            scripts_98bd(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9903 => scripts_9903(h, r),
        at::SCRIPTS_990B => {
            scripts_990b(h, r);
            r.resume(h)
        }
        at::SCRIPTS_990D => {
            scripts_990d(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9916 => {
            scripts_9916(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9918 => {
            scripts_9918(h, r);
            r.resume(h)
        }
        at::SCRIPTS_991F => {
            scripts_991f(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9923 => {
            scripts_9923(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9951 => {
            scripts_9951(h, r);
            r.resume(h)
        }
        at::SCRIPTS_99DE => {
            scripts_99de(h, r);
            r.resume(h)
        }
        at::SCRIPTS_99EB => {
            scripts_99eb(h, r);
            r.resume(h)
        }
        at::SCRIPTS_99F2 => {
            scripts_99f2(h, r);
            r.resume(h)
        }
        at::SCRIPTS_99FA => {
            scripts_99fa(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9A11 => {
            scripts_9a11(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_01 => {
            scene_handlers_01(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_02 => {
            scene_handlers_02(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_03 => scene_handlers_03(h, r),
        at::SCRIPTS_9A27 => {
            scripts_9a27(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_04 => scene_handlers_04(h, r),
        at::SCRIPTS_9A30 => {
            scripts_9a30(h, r);
            r.resume(h)
        }
        at::SCENE_HANDLERS_05 => {
            scene_handlers_05(h, r);
            r.resume(h)
        }
        at::SCRIPTS_9A38 => {
            scripts_9a38(h, r);
            r.resume(h)
        }
        _ => at::NOWHERE,
    }
}

// Listing: pair 1, 8048
pub(super) fn run_script(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_824c(h, r);
    scripts_804b(h, r)
}

// Listing: pair 1, 804B
pub(super) fn scripts_804b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SCORE_DIGITS];
    r.carry = true;
    r.add(!0x01);
    h.ram[SCORE_DIGITS] = r.a;
    if r.carry {
        scripts_8058(h, r);
        return r.resume(h);
    }
    h.ram[SCORE_DIGITS + 1] = r.nz(h.ram[SCORE_DIGITS + 1].wrapping_sub(1));
    if !(r.negative) {
        scripts_8058(h, r);
        return r.resume(h);
    }
    r.a = 0x00;
    h.ram[SCORE_DIGITS] = r.a;
    h.ram[SCORE_DIGITS + 1] = r.a;
    scripts_805f(h, r)
}

// Listing: pair 1, 8058
pub(super) fn scripts_8058(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 805F
pub(super) fn scripts_805f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.carry = true;
    dispatch_script_command(h, r)
}

// Listing: pair 1, 8064
pub(super) fn dispatch_script_command(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.add(!0xf0);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCRIPT_COMMANDS, r.x as u16);
    h.ram[HANDLER_PTR] = r.a;
    r.a = r.nz(h.table(tables::SCRIPT_COMMANDS, r.x as u16 + 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    scripts_8212(h, r);
    h.ptr(HANDLER_PTR)
}

// Listing: pair 1, 8078
pub(super) fn queue_script_text(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.nz(r.x.wrapping_add(1));
    scripts_8212(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.nz(r.x.wrapping_add(1));
    scripts_8212(h, r);
    scripts_808f(h, r)
}

// Listing: pair 1, 808F
pub(super) fn scripts_808f(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.y.wrapping_add(1);
        if r.a != 0xff {
            continue;
        }
        h.ram[QUEUE_WRITE] = r.x;
        r.a = r.y;
        r.carry = false;
        r.add(h.ram[SCRIPT_PTR]);
        h.ram[SCRIPT_PTR] = r.a;
        if !r.carry {
            return at::SCRIPTS_805F;
        }
        h.ram[SCRIPT_PTR + 1] = h.ram[SCRIPT_PTR + 1].wrapping_add(1);
        return at::SCRIPTS_805F;
    }
}

// Listing: pair 1, 80A8
pub(super) fn script_commands_0a(h: &mut Hardware, r: &mut Locals) {
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCENE_HANDLERS, r.x as u16);
    h.ram[PLAYER_DRIFT] = r.a;
    r.a = r.nz(h.table(tables::SCENE_HANDLERS, r.x as u16 + 1));
    h.ram[CAMERA_DY] = r.a;
    scripts_8212(h, r);
    h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
}

// Listing: pair 1, 80BC
pub(super) fn script_step_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SCORE_DIGITS];
    r.carry = true;
    r.add(!0x01);
    h.ram[SCORE_DIGITS] = r.a;
    if r.carry {
        return script_step_01(h, r);
    }
    h.ram[SCORE_DIGITS + 1] = r.nz(h.ram[SCORE_DIGITS + 1].wrapping_sub(1));
    if !r.negative {
        return script_step_01(h, r);
    }
    scripts_80e3(h, r);
    script_step_01(h, r)
}

// Listing: pair 1, 80CC
pub(super) fn script_step_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_824c(h, r);
    h.ptr(PLAYER_DRIFT)
}

// Listing: pair 1, 80D2
pub(super) fn script_commands_0b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::SCENE_HANDLERS, 0);
    h.ram[PLAYER_DRIFT] = r.a;
    r.a = h.table(tables::SCENE_HANDLERS, 1);
    h.ram[CAMERA_DY] = r.a;
    r.a = 0x02;
    h.ram[SUBMODE] = r.a;
    script_commands_01(h, r);
}

// Listing: pair 1, 80E3
pub(super) fn scripts_80e3(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
    h.ram[SCORE_DIGITS] = r.a;
    h.ram[SCORE_DIGITS + 1] = r.a;
}

// Listing: pair 1, 80EC
pub(super) fn script_commands_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCORE_DIGITS + 2] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCORE_DIGITS + 3] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCORE_DIGITS + 4] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCORE_DIGITS + 5] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCORE_DIGITS + 6] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[DIGIT_SCRATCH] = r.a;
    scripts_8212(h, r);
    scripts_81be(h, r)
}

// Listing: pair 1, 810F
pub(super) fn script_commands_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    if !(r.a >= 128) {
        r.x = r.nz(r.a);
        scripts_8212(h, r);
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        h.ram[indexed(SOUND_EFFECT, r.x)] = r.a;
        scripts_8212(h, r);
        return r.resume(h);
    }
    r.a = h.ram[PPU_MASK_SHADOW];
    r.a = r.a & 0x07;
    h.ram[PPU_MASK_SHADOW] = r.a;
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.a = r.a & 0x1f;
    r.a = r.nz(r.a | h.ram[PPU_MASK_SHADOW]);
    h.ram[PPU_MASK_SHADOW] = r.a;
    r.save_return(h, at::SCRIPTS_8130);
    at::QUEUE_PALETTE
}

// Listing: pair 1, 8130
pub(super) fn scripts_8130(h: &mut Hardware, r: &mut Locals) {
    scripts_8212(h, r);
}

// Listing: pair 1, 8133
pub(super) fn script_commands_0c(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::suppress_video(h, r);
    at::SCRIPTS_805F
}

// Listing: pair 1, 8139
pub(super) fn script_commands_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.x = r.nz(r.a);
    scripts_8212(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[indexed(CHR_BANKS, r.x)] = r.a;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
    scripts_820c(h, r)
}

// Listing: pair 1, 814C
pub(super) fn script_commands_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[FADE_THROUGH_WHITE] = r.a;
    scripts_8212(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    if r.negative {
        scripts_8212(h, r);
        return at::COMMON_CA1C;
    }
    scripts_8212(h, r);
    at::ENTER_FADE_MODE
}

// Listing: pair 1, 8164
pub(super) fn script_commands_01(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[SCORE_DIGITS] = r.a;
    scripts_8212(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCORE_DIGITS + 1] = r.a;
    scripts_8212(h, r);
}

// Listing: pair 1, 8172
pub(super) fn script_commands_0f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[RETURN_MODE];
    h.ram[MODE] = r.a;
    r.a = h.ram[RETURN_SUBMODE];
    h.ram[SUBMODE] = r.a;
    r.a = r.nz(0x00);
    at::MAP_MODE_BANK
}

// Listing: pair 1, 8181
pub(super) fn script_commands_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    if r.a >= 128 {
        r.a = r.a ^ 0x07;
        r.a = r.left(r.a, false);
        r.a = r.left(r.a, false);
        r.x = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        h.ram[indexed(PALETTE_BACKUP + 1, r.x)] = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        h.ram[indexed(PALETTE_BACKUP + 2, r.x)] = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        h.ram[indexed(PALETTE_BACKUP + 3, r.x)] = r.a;
        return scripts_81be(h, r);
    }
    r.a = r.a ^ 0x07;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(PALETTE_BUFFER + 1, r.x)] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(PALETTE_BUFFER + 2, r.x)] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(PALETTE_BUFFER + 3, r.x)] = r.a;
    scripts_81be(h, r)
}

// Listing: pair 1, 81BE
pub(super) fn scripts_81be(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SCRIPT_PTR];
    r.carry = false;
    r.add(0x05);
    h.ram[SCRIPT_PTR] = r.a;
    if !r.carry {
        return at::SCRIPTS_805F;
    }
    h.ram[SCRIPT_PTR + 1] = h.ram[SCRIPT_PTR + 1].wrapping_add(1);
    at::SCRIPTS_805F
}

// Listing: pair 1, 81CC
pub(super) fn script_commands_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[CAMERA_XHI] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[CAMERA_XLO] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[CAMERA_YHI] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[CAMERA_YLO] = r.a;
    r.a = h.ram[SCRIPT_PTR];
    r.carry = false;
    r.add(0x04);
    h.ram[SCRIPT_PTR] = r.a;
    if !r.carry {
        return at::SCRIPTS_805F;
    }
    h.ram[SCRIPT_PTR + 1] = h.ram[SCRIPT_PTR + 1].wrapping_add(1);
    at::SCRIPTS_805F
}

// Listing: pair 1, 81F1
pub(super) fn script_commands_0e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[WORK61] = r.a;
    scripts_8212(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[FILL_TILE] = r.a;
    r.y = r.nz(h.ram[WORK61]);
    r.save_return(h, at::SCRIPTS_8202);
    at::FILL_NAMETABLE_BANKED
}

// Listing: pair 1, 8202
pub(super) fn scripts_8202(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0xc0;
    r.a = 0x00;
    scripts_8206(h, r)
}

// Listing: pair 1, 8206
pub(super) fn scripts_8206(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        let value = r.a;
        h.write(0x2007, value);
        r.x = r.nz(r.x.wrapping_add(1));
        if !r.zero {
            continue;
        }
        return scripts_820c(h, r);
    }
}

// Listing: pair 1, 820C
pub(super) fn scripts_820c(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_8212(h, r);
    at::SCRIPTS_805F
}

// Listing: pair 1, 8212
pub(super) fn scripts_8212(h: &mut Hardware, r: &mut Locals) {
    h.ram[SCRIPT_PTR] = r.nz(h.ram[SCRIPT_PTR].wrapping_add(1));
    if !r.zero {
        scripts_8218(h, r);
        return;
    }
    h.ram[SCRIPT_PTR + 1] = r.nz(h.ram[SCRIPT_PTR + 1].wrapping_add(1));
    scripts_8218(h, r);
}

// Listing: pair 1, 8218
pub(super) fn scripts_8218(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 8219
pub(super) fn enter_script_mode(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[MODE];
    h.ram[RETURN_MODE] = r.a;
    r.a = h.ram[SUBMODE];
    h.ram[RETURN_SUBMODE] = r.a;
    r.a = 0x00;
    h.ram[MODE] = r.a;
    h.ram[SUBMODE] = r.a;
    r.x = 0x0d;
    scripts_822b(h, r)
}

// Listing: pair 1, 822B
pub(super) fn scripts_822b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.a = h.ram[SCREEN_NUMBER];
        r.a = r.left(r.a, false);
        r.x = r.a;
        r.a = h.table(tables::SCENE_SCRIPTS, r.x as u16);
        h.ram[SCRIPT_PTR] = r.a;
        r.a = h.table(tables::SCENE_SCRIPTS, r.x as u16 + 1);
        h.ram[SCRIPT_PTR + 1] = r.a;
        h.ram[HUD_HIDDEN] = 0x80;
        h.ram[SKIP_SPRITE_BUILD] = 0x80;
        r.a = r.nz(0x01);
        return at::MAP_MODE_BANK;
    }
}

// Listing: pair 1, 824C
pub(super) fn scripts_824c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CAMERA_X_FRACTION];
    r.carry = false;
    r.add(h.ram[SCORE_DIGITS + 2]);
    h.ram[CAMERA_X_FRACTION] = r.a;
    r.a = h.ram[CAMERA_XLO];
    r.add(h.ram[SCORE_DIGITS + 3]);
    h.ram[CAMERA_XLO] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(h.ram[SCORE_DIGITS + 4]);
    h.ram[CAMERA_XHI] = r.a;
    r.a = h.ram[CAMERA_Y_FRACTION];
    r.carry = false;
    r.add(h.ram[SCORE_DIGITS + 5]);
    h.ram[CAMERA_Y_FRACTION] = r.a;
    r.a = h.ram[CAMERA_YLO];
    r.add(h.ram[SCORE_DIGITS + 6]);
    if !r.carry {
        scripts_827a(h, r);
        return;
    }
    r.add(!0xf0);
    h.ram[CAMERA_YHI] = h.ram[CAMERA_YHI].wrapping_add(1);
    scripts_827a(h, r);
}

// Listing: pair 1, 827A
pub(super) fn scripts_827a(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        scripts_8283(h, r);
        return;
    }
    r.add(!0xf0);
    h.ram[CAMERA_YHI] = h.ram[CAMERA_YHI].wrapping_add(1);
    scripts_8283(h, r);
}

// Listing: pair 1, 8283
pub(super) fn scripts_8283(h: &mut Hardware, r: &mut Locals) {
    h.ram[CAMERA_YLO] = r.a;
    r.a = h.ram[CAMERA_YHI];
    r.carry = false;
    r.add(h.ram[DIGIT_SCRATCH]);
    h.ram[CAMERA_YHI] = r.a;
    r.a = h.ram[CAMERA_XLO];
    h.ram[SCROLL_X] = r.a;
    r.a = h.ram[CAMERA_YLO];
    h.ram[SCROLL_Y] = r.a;
    h.ram[PPU_CTRL_SHADOW] = r.right(h.ram[PPU_CTRL_SHADOW], false);
    h.ram[PPU_CTRL_SHADOW] = r.right(h.ram[PPU_CTRL_SHADOW], false);
    r.a = h.ram[CAMERA_YHI];
    r.a = r.right(r.a, false);
    h.ram[PPU_CTRL_SHADOW] = r.left(h.ram[PPU_CTRL_SHADOW], r.carry);
    r.a = h.ram[CAMERA_XHI];
    r.a = r.right(r.a, false);
    h.ram[PPU_CTRL_SHADOW] = r.left(h.ram[PPU_CTRL_SHADOW], r.carry);
}

// Listing: pair 1, 82AA
pub(super) fn scripts_82aa(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[PROBE_X];
    h.ram[SPRITE_TABLE_PTR] = 0x00;
    h.ram[SPRITE_DEF_PTR] = 0x00;
    r.a = h.table(tables::SCENES_POINTER, r.y as u16);
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.y = h.ram[PROBE_Y];
    r.a = r.nz(h.table(tables::SCENES_POINTER, r.y as u16 + 4));
    h.ram[SPRITE_DEF_PTR + 1] = r.a;
    scripts_82d3(h, r);
    h.ram[SPRITE_TABLE_PTR + 1] = h.ram[SPRITE_TABLE_PTR + 1].wrapping_add(1);
    h.ram[SPRITE_DEF_PTR + 1] = r.nz(h.ram[SPRITE_DEF_PTR + 1].wrapping_add(1));
    scripts_82d3(h, r);
    h.ram[SPRITE_TABLE_PTR + 1] = h.ram[SPRITE_TABLE_PTR + 1].wrapping_add(1);
    h.ram[SPRITE_DEF_PTR + 1] = r.nz(h.ram[SPRITE_DEF_PTR + 1].wrapping_add(1));
    scripts_82d3(h, r);
    h.ram[SPRITE_TABLE_PTR + 1] = h.ram[SPRITE_TABLE_PTR + 1].wrapping_add(1);
    h.ram[SPRITE_DEF_PTR + 1] = r.nz(h.ram[SPRITE_DEF_PTR + 1].wrapping_add(1));
    scripts_82d3(h, r);
}

// Listing: pair 1, 82D3
pub(super) fn scripts_82d3(h: &mut Hardware, r: &mut Locals) {
    scripts_82e0(h, r);
    r.a = h.ram[SPRITE_DEF_PTR + 1];
    let value = r.a;
    h.write(0x2006, value);
    r.a = h.ram[SPRITE_DEF_PTR];
    let value = r.a;
    h.write(0x2006, value);
    scripts_8303(h, r);
}

// Listing: pair 1, 82E0
pub(super) fn scripts_82e0(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SPRITE_TABLE_PTR + 1];
    let value = r.a;
    h.write(0x2006, value);
    r.a = h.ram[SPRITE_TABLE_PTR];
    let value = r.a;
    h.write(0x2006, value);
    r.a = h.read(0x2007);
    r.x = 0x00;
    scripts_82ef(h, r);
}

// Listing: pair 1, 82EF
pub(super) fn scripts_82ef(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.read(0x2007);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_add(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 8303
pub(super) fn scripts_8303(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[OAM_Y + r.x as usize];
        let value = r.a;
        h.write(0x2007, value);
        r.a = 0xf0;
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_add(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 8312
pub(super) fn script_commands_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::suppress_video(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.carry = false;
    r.add(0x10);
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.a = r.nz(0x00);
    h.ram[SPRITE_TABLE_PTR] = r.a;
    scripts_82e0(h, r);
    at::SCRIPTS_820C
}

// Listing: pair 1, 8326
pub(super) fn script_commands_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[SCREEN_NUMBER] = r.a;
    scripts_834f(h, r);
    at::SCRIPTS_820C
}

// Listing: pair 1, 8331
pub(super) fn script_commands_0d(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::suppress_video(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(0x00);
    h.ram[PROBE_X] = r.a;
    scripts_82aa(h, r);
    at::SCRIPTS_820C
}

// Listing: pair 1, 834F
pub(super) fn scripts_834f(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[SCREEN_NUMBER];
    r.x = h.table(tables::SCENES_VALUES, r.y as u16);
    r.a = h.table(tables::SCENES_SCREEN_X, r.x as u16);
    h.ram[ATTRIBUTE_PTR] = r.a;
    r.a = h.table(tables::SCENES_SCREEN_X, r.x as u16 + 1);
    h.ram[ATTRIBUTE_PTR + 1] = r.a;
    r.a = h.table(tables::SCENES_SCREEN_X, r.x as u16 + 2);
    h.ram[SCREEN_X] = r.a;
    r.a = h.table(tables::SCENES_SCREEN_X, r.x as u16 + 3);
    h.ram[SUPPORT_TILES] = r.a;
    r.a = h.table(tables::SCENES_SCREEN_X, r.x as u16 + 4);
    r.y = r.a;
    scripts_836d(h, r);
}

// Listing: pair 1, 836D
pub(super) fn scripts_836d(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCREEN_X];
    r.a = h.ram[ATTRIBUTE_PTR + 1];
    let value = r.a;
    h.write(0x2006, value);
    r.a = h.ram[ATTRIBUTE_PTR];
    let value = r.a;
    h.write(0x2006, value);
    scripts_8379(h, r);
}

// Listing: pair 1, 8379
pub(super) fn scripts_8379(h: &mut Hardware, r: &mut Locals) {
    loop {
        let value = r.y;
        h.write(0x2007, value);
        r.y = r.y.wrapping_add(1);
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        r.a = h.ram[ATTRIBUTE_PTR];
        r.carry = false;
        r.add(0x20);
        h.ram[ATTRIBUTE_PTR] = r.a;
        if !r.carry {
            scripts_838b(h, r);
            return;
        }
        h.ram[ATTRIBUTE_PTR + 1] = h.ram[ATTRIBUTE_PTR + 1].wrapping_add(1);
        scripts_838b(h, r);
        return;
    }
}

// Listing: pair 1, 838B
pub(super) fn scripts_838b(h: &mut Hardware, r: &mut Locals) {
    h.ram[SUPPORT_TILES] = r.nz(h.ram[SUPPORT_TILES].wrapping_sub(1));
    if !(!r.zero) {
        return;
    }
    scripts_836d(h, r);
}

// Listing: pair 1, 840D
pub(super) fn scene_handlers_1d(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_991f(h, r);
    r.y = r.nz(h.ram[QUEUE_WRITE]);
    scripts_84ad(h, r);
    r.a = 0x03;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_1D_UPLOAD, r.x as u16 + 1);
    h.ram[VRAM_QUEUE + 1 + r.y as usize] = r.a;
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_1D_UPLOAD, r.x as u16);
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.nz(r.y.wrapping_add(1));
    scripts_849b(h, r);
    r.a = 0x03;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.ram[SPRITE_TABLE_PTR];
    r.carry = false;
    r.add(0x20);
    h.ram[VRAM_QUEUE + 1 + r.y as usize] = r.a;
    r.a = h.ram[SPRITE_TABLE_PTR + 1];
    r.add(0x00);
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.nz(r.y.wrapping_add(1));
    scripts_849b(h, r);
    h.ram[QUEUE_WRITE] = r.y;
    super::common::finish_vram_queue(h, r);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0x0f);
    if !(r.zero) {
        return r.resume(h);
    }
    if h.ram[BOSS_ACTIVE] < 128 {
        r.a = 0x38;
        h.ram[MUSIC_REQUEST] = r.a;
        scripts_9759(h, r);
        return r.resume(h);
    }
    r.a = 0x3a;
    h.ram[MUSIC_REQUEST] = r.a;
    scripts_9759(h, r);
    r.resume(h)
}

// Listing: pair 1, 8491
pub(super) fn scripts_8491(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x04;
    if r.x != 0 {
        scripts_849d(h, r);
        return;
    }
    r.x = 0x20;
    r.a = 0x72;
    if r.a != 0 {
        scripts_849f(h, r);
        return;
    }
    scripts_849b(h, r);
}

// Listing: pair 1, 849B
pub(super) fn scripts_849b(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x20;
    scripts_849d(h, r);
}

// Listing: pair 1, 849D
pub(super) fn scripts_849d(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x7f;
    scripts_849f(h, r);
}

// Listing: pair 1, 849F
pub(super) fn scripts_849f(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[VRAM_QUEUE + r.y as usize] = r.a;
        r.y = r.y.wrapping_add(1);
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        r.a = 0xff;
        h.ram[VRAM_QUEUE + r.y as usize] = r.a;
        r.y = r.nz(r.y.wrapping_add(1));
        return;
    }
}

// Listing: pair 1, 84AD
pub(super) fn scripts_84ad(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x03;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = 0x21;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = 0xce;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.nz(r.y.wrapping_add(1));
    scripts_8491(h, r);
    r.a = 0x03;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = 0x21;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = 0xee;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.nz(r.y.wrapping_add(1));
    scripts_8491(h, r);
    r.a = 0x03;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = 0x22;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = 0x0e;
    h.ram[VRAM_QUEUE + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    scripts_8491(h, r);
}

// Listing: pair 1, 84EC
pub(super) fn scene_handlers_18(h: &mut Hardware, r: &mut Locals) {
    scene_handlers_02(h, r);
    r.x = 0x00;
    scripts_84f1(h, r);
}

// Listing: pair 1, 84F1
pub(super) fn scripts_84f1(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[OAM_ATTR + r.x as usize];
        r.a = r.a | 0x20;
        h.ram[OAM_ATTR + r.x as usize] = r.a;
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        if r.x != 0 {
            continue;
        }
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 8502
pub(super) fn scene_handlers_17(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_991f(h, r);
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x26;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xaa;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 1];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 2];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x24;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 3];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 4];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 5];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 6];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x24;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 7];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 8];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[COLLISION_GRID + 9];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x04;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x27;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xe0;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x08;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.y = 0x08;
    r.a = 0xff;
    scripts_8579(h, r)
}

// Listing: pair 1, 8579
pub(super) fn scripts_8579(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.zero {
            continue;
        }
        h.ram[QUEUE_WRITE] = r.x;
        super::common::finish_vram_queue(h, r);
        scripts_9759(h, r);
        return r.resume(h);
    }
}

// Listing: pair 1, 8587
pub(super) fn scene_handlers_16(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_991f(h, r);
    r.a = h.ram[PAD1];
    if r.a & 0x08 != 0 {
        r.a = 0x01;
        h.ram[MUSIC_REQUEST] = r.a;
        scripts_9759(h, r);
        return r.resume(h);
    }
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.a & 0x38;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_16_VALUES, r.x as u16);
    h.ram[PALETTE_BUFFER + 30] = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_16_VALUES_2, r.x as u16);
    h.ram[PALETTE_BUFFER + 26] = r.a;
    h.ram[PALETTE_BUFFER + 22] = 0x3c;
    h.ram[PALETTE_BUFFER + 18] = 0x3c;
    r.a = r.nz(0x15);
    h.ram[PALETTE_BUFFER + 20] = r.a;
    h.ram[PALETTE_BUFFER + 16] = r.a;
    at::QUEUE_PALETTE
}

// Listing: pair 1, 85CB
pub(super) fn scene_handlers_10(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[FADE_THROUGH_WHITE] = r.a;
    scripts_991f(h, r);
    scene_handlers_04(h, r)
}

// Listing: pair 1, 85D6
pub(super) fn scene_handlers_13(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    if r.a != 0x06 {
        scripts_85e2(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[OAM_BOUNDARY] = r.a;
    scripts_85e2(h, r);
}

// Listing: pair 1, 85E2
pub(super) fn scripts_85e2(h: &mut Hardware, r: &mut Locals) {
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_13_SPRITE_TILE, r.y as u16);
    h.ram[OAM_TILE] = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_13_SPRITE_TILE, r.y as u16 + 1);
    h.ram[OAM_TILE + 4] = r.a;
    h.ram[OAM_Y] = h.ram[OAM_Y].wrapping_add(1);
    h.ram[OAM_Y + 4] = h.ram[OAM_Y + 4].wrapping_add(1);
    r.a = h.ram[OAM_X];
    r.carry = false;
    r.add(0x02);
    h.ram[OAM_X] = r.a;
    r.a = h.ram[OAM_X + 4];
    r.carry = false;
    r.add(0x02);
    if r.carry {
        scripts_860b(h, r);
        return;
    }
    h.ram[OAM_X + 4] = r.a;
}

// Listing: pair 1, 860B
pub(super) fn scripts_860b(h: &mut Hardware, r: &mut Locals) {
    r.a = 0xf0;
    r.x = 0x07;
    scripts_860f(h, r);
}

// Listing: pair 1, 860F
pub(super) fn scripts_860f(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 8618
pub(super) fn scene_handlers_19(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    if r.a != 0x06 {
        scripts_8624(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[OAM_BOUNDARY] = r.a;
    scripts_8624(h, r);
}

// Listing: pair 1, 8624
pub(super) fn scripts_8624(h: &mut Hardware, r: &mut Locals) {
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_13_SPRITE_TILE, r.y as u16);
    h.ram[OAM_TILE] = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_13_SPRITE_TILE, r.y as u16 + 1);
    h.ram[OAM_TILE + 4] = r.a;
    h.ram[OAM_Y] = h.ram[OAM_Y].wrapping_add(1);
    h.ram[OAM_Y + 4] = h.ram[OAM_Y + 4].wrapping_add(1);
    r.a = h.ram[OAM_X + 4];
    r.carry = true;
    r.add(!0x02);
    h.ram[OAM_X + 4] = r.a;
    r.a = h.ram[OAM_X];
    r.carry = true;
    r.add(!0x02);
    if !r.carry {
        scripts_860b(h, r);
        return;
    }
    h.ram[OAM_X] = r.a;
}

// Listing: pair 1, 8659
pub(super) fn scene_handlers_1a(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0x12);
    if r.zero {
        scripts_86ae(h, r);
        r.x = 0x07;
        scripts_8676(h, r);
        return;
    }
    r.a = r.right(r.a, false);
    if !(!r.carry) {
        return;
    }
    scripts_8693(h, r);
}

// Listing: pair 1, 8665
pub(super) fn scene_handlers_12(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0x12);
    if r.zero {
        scripts_86ae(h, r);
        r.x = 0x07;
        scripts_8687(h, r);
        return;
    }
    r.a = r.right(r.a, false);
    if !(!r.carry) {
        return;
    }
    scripts_8693(h, r);
}

// Listing: pair 1, 8676
pub(super) fn scripts_8676(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_12_SPRITE_Y_2, r.x as u16);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 8687
pub(super) fn scripts_8687(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_12_SPRITE_Y, r.x as u16);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 8693
pub(super) fn scripts_8693(h: &mut Hardware, r: &mut Locals) {
    r.x = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_12_VALUES, r.x as u16);
    r.y = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_07_SPRITE_TILE, r.y as u16);
    r.y = r.a;
    r.x = 0x00;
    scripts_869e(h, r);
}

// Listing: pair 1, 869E
pub(super) fn scripts_869e(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_12_SPRITE_TILE, r.y as u16);
        h.ram[OAM_TILE + r.x as usize] = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        r.compare(r.x, 0x18);
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 86AE
pub(super) fn scripts_86ae(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x1f;
    r.a = 0xf0;
    scripts_86b2(h, r);
}

// Listing: pair 1, 86B2
pub(super) fn scripts_86b2(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 86EA
pub(super) fn scene_handlers_1b(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x18);
    scripts_9916(h, r);
    r.x = 0x17;
    scripts_86f1(h, r);
}

// Listing: pair 1, 86F1
pub(super) fn scripts_86f1(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_1B_SPRITE_Y, r.x as u16);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 86FD
pub(super) fn scene_handlers_15(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x18);
    scripts_9916(h, r);
    r.x = 0x17;
    scripts_8704(h, r);
}

// Listing: pair 1, 8704
pub(super) fn scripts_8704(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_15_SPRITE_Y, r.x as u16);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 9682
pub(super) fn scene_handlers_11(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 9683
pub(super) fn scene_handlers_0e(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = r.nz(h.ram[OAM_BOUNDARY].wrapping_add(1));
    scripts_99de(h, r);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0x1e);
    if !(r.zero) {
        return;
    }
    scripts_9759(h, r);
}

// Listing: pair 1, 968F
pub(super) fn scripts_968f(h: &mut Hardware, r: &mut Locals) {
    scripts_9759(h, r);
}

// Listing: pair 1, 9692
pub(super) fn scene_handlers_0f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[BOSS_ACTIVE] < 128 {
        return scripts_96a1(h, r);
    }
    r.a = h.table(tables::ENDING_SCRIPT, 0);
    h.ram[SCRIPT_PTR] = r.a;
    r.a = h.table(tables::ENDING_SCRIPT, 1);
    h.ram[SCRIPT_PTR + 1] = r.a;
    scripts_96a1(h, r)
}

// Listing: pair 1, 96A1
pub(super) fn scripts_96a1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::ENDING_HANDLER, 0);
    h.ram[PLAYER_DRIFT] = r.a;
    r.a = r.nz(h.table(tables::ENDING_HANDLER, 1));
    h.ram[CAMERA_DY] = r.a;
    scene_handlers_1c(h, r)
}

// Listing: pair 1, 96B2
pub(super) fn scene_handlers_1c(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_991f(h, r);
    scene_handlers_14(h, r)
}

// Listing: pair 1, 96B5
pub(super) fn scene_handlers_14(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    if !(r.a == 0xff) {
        return at::SCRIPTS_804B;
    }
    r.a = h.ram[SCORE_DIGITS];
    r.carry = true;
    r.add(!0x01);
    h.ram[SCORE_DIGITS] = r.a;
    if r.carry {
        scripts_96cd(h, r);
        return r.resume(h);
    }
    h.ram[SCORE_DIGITS + 1] = r.nz(h.ram[SCORE_DIGITS + 1].wrapping_sub(1));
    if !(r.negative) {
        scripts_96cd(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x00);
    h.ram[SCORE_DIGITS] = r.a;
    h.ram[SCORE_DIGITS + 1] = r.a;
    scripts_8212(h, r);
    scripts_9759(h, r);
    r.resume(h)
}

// Listing: pair 1, 96CD
pub(super) fn scripts_96cd(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 96DA
pub(super) fn scene_handlers_0d(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = r.nz(h.ram[OAM_BOUNDARY].wrapping_add(1));
    scripts_99de(h, r);
    scripts_991f(h, r);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.a & 0x38;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCENE_HANDLERS_0D_TILE_BANKS, r.x as u16);
    h.ram[CHR_BANKS] = r.a;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0x3f);
    if !r.zero {
        return;
    }
    r.a = 0x00;
    h.ram[FADE_THROUGH_WHITE] = r.a;
    scripts_9759(h, r);
}

// Listing: pair 1, 970C
pub(super) fn scene_handlers_0c(h: &mut Hardware, r: &mut Locals) {
    scripts_991f(h, r);
    r.x = 0x0c;
    h.ram[QUEUE_WRITE] = r.x;
    scripts_9713(h, r);
}

// Listing: pair 1, 9713
pub(super) fn scripts_9713(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_0C_UPLOAD, r.x as u16);
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.a = r.nz(0x00);
        h.ram[QUEUE_READ] = r.a;
        scripts_99de(h, r);
        scripts_9759(h, r);
        return;
    }
}

// Listing: pair 1, 9732
pub(super) fn scene_handlers_07(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.a & 0x1c;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.x = r.a;
    r.y = h.table(tables::SCENE_HANDLERS_07_SPRITE_TILE, r.x as u16);
    r.compare(r.y, 0x18);
    if r.zero {
        scripts_9759(h, r);
        return;
    }
    r.x = 0x00;
    scripts_9744(h, r);
}

// Listing: pair 1, 9744
pub(super) fn scripts_9744(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_07_SPRITE_TILE_2, r.y as u16);
        h.ram[OAM_TILE + r.x as usize] = r.a;
        r.a = 0x00;
        h.ram[OAM_ATTR + r.x as usize] = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        r.compare(r.x, 0x18);
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 9759
pub(super) fn scripts_9759(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[OAM_BOUNDARY] = r.a;
    scripts_80e3(h, r);
}

// Listing: pair 1, 9760
pub(super) fn scene_handlers_0a(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.right(r.a, false);
    if !r.carry {
        scripts_977b(h, r);
        return;
    }
    r.compare(r.a, 0x08);
    if r.zero {
        scripts_9759(h, r);
        return;
    }
    scripts_976b(h, r);
}

// Listing: pair 1, 976B
pub(super) fn scripts_976b(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[OAM_ATTR + r.x as usize];
        r.a = r.a ^ 0x02;
        h.ram[OAM_ATTR + r.x as usize] = r.a;
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        r.compare(r.x, 0x18);
        if !r.zero {
            continue;
        }
        scripts_977b(h, r);
        return;
    }
}

// Listing: pair 1, 977B
pub(super) fn scripts_977b(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 979D
pub(super) fn scene_handlers_09(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(0x00);
    scripts_9916(h, r);
    r.x = 0x20;
    scripts_97a4(h, r);
}

// Listing: pair 1, 97A4
pub(super) fn scripts_97a4(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(
            tables::SCENE_HANDLERS_09_SPRITE_Y,
            (r.x as u16).wrapping_sub(32),
        );
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_add(1);
        if r.x != 0 {
            continue;
        }
        scripts_80e3(h, r);
        return;
    }
}

// Listing: pair 1, 97B0
pub(super) fn scene_handlers_08(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(0x00);
    h.ram[OAM_BOUNDARY] = r.x;
    scripts_9916(h, r);
    r.x = 0x17;
    scripts_97b9(h, r);
}

// Listing: pair 1, 97B9
pub(super) fn scripts_97b9(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENE_HANDLERS_08_SPRITE_Y, r.x as u16);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_80e3(h, r);
        return;
    }
}

// Listing: pair 1, 97DD
pub(super) fn scene_handlers_00(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PAD1];
    r.a = r.nz(r.a & 0x0c);
    if r.zero {
        scripts_97f5(h, r);
        return;
    }
    r.a = h.table(tables::SCENE_SKIP, 0);
    h.ram[SCRIPT_PTR] = r.a;
    r.a = h.table(tables::SCENE_SKIP, 1);
    h.ram[SCRIPT_PTR + 1] = r.a;
    r.a = 0x01;
    h.ram[MUSIC_REQUEST] = r.a;
    scripts_80e3(h, r);
}

// Listing: pair 1, 97F5
pub(super) fn scripts_97f5(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 97F6
pub(super) fn scene_handlers_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    scripts_991f(h, r);
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0xa0);
    if !r.carry {
        scripts_9809(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x80);
    h.ram[FADE_THROUGH_WHITE] = r.a;
    r.save_return(h, at::SCRIPTS_9809);
    at::COMMON_CA94
}

// Listing: pair 1, 9809
pub(super) fn scripts_9809(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PALETTE_BUFFER + 31];
    r.compare(r.a, 0x0f);
    if !r.zero {
        scripts_9812(h, r);
        return;
    }
    scripts_9829(h, r);
    scripts_9812(h, r);
}

// Listing: pair 1, 9812
pub(super) fn scripts_9812(h: &mut Hardware, r: &mut Locals) {
    scripts_99de(h, r);
    r.a = r.nz(h.ram[OAM_BOUNDARY]);
    if !r.negative {
        scripts_97f5(h, r);
        return;
    }
    scripts_983c(h, r);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0xef);
    if !r.carry {
        scripts_97f5(h, r);
        return;
    }
    scripts_9759(h, r);
}

// Listing: pair 1, 9829
pub(super) fn scripts_9829(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x03;
    scripts_982b(h, r);
}

// Listing: pair 1, 982B
pub(super) fn scripts_982b(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENES_VALUES_2, r.x as u16);
        h.ram[short(PALETTE_BUFFER + 12, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP + 12, r.x)] = r.a;
        h.ram[short(PALETTE_BUFFER + 28, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP + 28, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 983C
pub(super) fn scripts_983c(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x21;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.a & 0x78;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    h.ram[WORK5F] = r.a;
    r.carry = false;
    r.add(0xdf);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x7f;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.a & 0x07;
    r.carry = false;
    r.add(0xc0);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x21;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    r.carry = true;
    r.add(!h.ram[WORK5F]);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.a = r.a & 0x07;
    h.ram[WORK5F] = r.a;
    r.a = 0xcf;
    r.carry = true;
    r.add(!h.ram[WORK5F]);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x7f;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = r.nz(0x00);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_READ] = r.a;
    h.ram[QUEUE_WRITE] = r.x;
    scripts_989d(h, r);
}

// Listing: pair 1, 989D
pub(super) fn scripts_989d(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 989E
pub(super) fn scripts_989e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::SCRIPTS_98A1);
    at::SCRIPTS_9903
}

// Listing: pair 1, 98A1
pub(super) fn scripts_98a1(h: &mut Hardware, r: &mut Locals) {
    scripts_99de(h, r);
    r.a = h.ram[FADE_CHANGED];
    r.compare(r.a, 0x08);
    if r.carry {
        scripts_989d(h, r);
        return;
    }
    scripts_9759(h, r);
}

// Listing: pair 1, 98AE
pub(super) fn scene_handlers_0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OAM_BOUNDARY] = h.ram[OAM_BOUNDARY].wrapping_add(1);
    r.a = h.ram[OAM_BOUNDARY];
    r.compare(r.a, 0x08);
    if !r.carry {
        scripts_98bd(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x0f);
    if r.carry {
        return at::SCRIPTS_989E;
    }
    r.save_return(h, at::SCRIPTS_98BD);
    at::SCRIPTS_9903
}

// Listing: pair 1, 98BD
pub(super) fn scripts_98bd(h: &mut Hardware, r: &mut Locals) {
    scripts_99de(h, r);
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x21;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xee;
    r.carry = true;
    r.add(!h.ram[OAM_BOUNDARY]);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xc0;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x21;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xf1;
    r.carry = false;
    r.add(h.ram[OAM_BOUNDARY]);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xcf;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = r.nz(0x00);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_READ] = r.a;
    h.ram[QUEUE_WRITE] = r.x;
}

// Listing: pair 1, 9903
pub(super) fn scripts_9903(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x80);
    h.ram[FADE_THROUGH_WHITE] = r.a;
    r.save_return(h, at::SCRIPTS_990B);
    at::COMMON_CA38
}

// Listing: pair 1, 990B
pub(super) fn scripts_990b(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x02;
    scripts_990d(h, r);
}

// Listing: pair 1, 990D
pub(super) fn scripts_990d(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[indexed(PALETTE_BACKUP + 28, r.x)];
        h.ram[short(PALETTE_BUFFER + 28, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 9916
pub(super) fn scripts_9916(h: &mut Hardware, r: &mut Locals) {
    r.a = 0xf0;
    scripts_9918(h, r);
}

// Listing: pair 1, 9918
pub(super) fn scripts_9918(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_add(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 991F
pub(super) fn scripts_991f(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x20;
    r.y = 0x08;
    scripts_9923(h, r);
}

// Listing: pair 1, 9923
pub(super) fn scripts_9923(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[OAM_Y + r.x as usize];
        r.carry = false;
        r.add(h.table(tables::SCENES_VALUES_4, r.y as u16));
        if r.a >= 0xe8 {
            scripts_9951(h, r);
            return;
        }
        if r.a < 0x08 {
            scripts_9951(h, r);
            return;
        }
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.a = h.ram[OAM_X + r.x as usize];
        r.carry = false;
        r.add(h.table(tables::SCENES_VALUES_3, r.y as u16));
        if r.a >= 0xf8 {
            scripts_9951(h, r);
            return;
        }
        if r.a < 0x08 {
            scripts_9951(h, r);
            return;
        }
        h.ram[OAM_X + r.x as usize] = r.a;
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        r.y = r.y.wrapping_add(1);
        r.compare(r.y, 0x40);
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 1, 9951
pub(super) fn scripts_9951(h: &mut Hardware, r: &mut Locals) {
    h.ram[OAM_Y + r.x as usize] = 0x78;
    r.a = 0x7c;
    h.ram[OAM_X + r.x as usize] = r.a;
    scripts_9923(h, r);
}

// Listing: pair 1, 99DE
pub(super) fn scripts_99de(h: &mut Hardware, r: &mut Locals) {
    h.ram[SPRITE_PASS] = h.ram[SPRITE_PASS].wrapping_add(1);
    r.x = 0x02;
    r.a = h.ram[SPRITE_PASS];
    r.a = r.right(r.a, false);
    if !r.carry {
        scripts_99f2(h, r);
        return;
    }
    r.a = 0x0f;
    scripts_99eb(h, r);
}

// Listing: pair 1, 99EB
pub(super) fn scripts_99eb(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[short(PALETTE_BUFFER + 28, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        if r.negative {
            scripts_99fa(h, r);
            return;
        }
        scripts_99f2(h, r);
        return;
    }
}

// Listing: pair 1, 99F2
pub(super) fn scripts_99f2(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::SCENES_VALUES_2, r.x as u16);
        h.ram[short(PALETTE_BUFFER + 28, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        scripts_99fa(h, r);
        return;
    }
}

// Listing: pair 1, 99FA
pub(super) fn scripts_99fa(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[PALETTE_PENDING]);
    if r.negative {
        scripts_9a11(h, r);
        return;
    }
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x01;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x00;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_WRITE] = r.x;
    h.ram[QUEUE_READ] = r.a;
    r.a = r.nz(0x80);
    h.ram[PALETTE_PENDING] = r.a;
    scripts_9a11(h, r);
}

// Listing: pair 1, 9A11
pub(super) fn scripts_9a11(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 1, 9A14
pub(super) fn scene_handlers_01(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    let value = r.a;
    h.set_mirroring(value);
    scripts_80e3(h, r);
}

// Listing: pair 1, 9A1C
pub(super) fn scene_handlers_02(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x01;
    let value = r.a;
    h.set_mirroring(value);
    scripts_80e3(h, r);
}

// Listing: pair 1, 9A24
pub(super) fn scene_handlers_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::SCRIPTS_9A27);
    at::COMMON_CA94
}

// Listing: pair 1, 9A27
pub(super) fn scripts_9a27(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[FADE_CHANGED]);
    if !(r.zero) {
        return;
    }
    scripts_80e3(h, r);
}

// Listing: pair 1, 9A2D
pub(super) fn scene_handlers_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::SCRIPTS_9A30);
    at::COMMON_CA38
}

// Listing: pair 1, 9A30
pub(super) fn scripts_9a30(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[FADE_CHANGED]);
    if !(r.zero) {
        return;
    }
    scripts_80e3(h, r);
}

// Listing: pair 1, 9A36
pub(super) fn scene_handlers_05(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x00;
    scripts_9a38(h, r);
}

// Listing: pair 1, 9A38
pub(super) fn scripts_9a38(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OAM_Y + r.x as usize] = h.ram[OAM_Y + r.x as usize].wrapping_add(1);
        h.ram[OAM_X + r.x as usize] = h.ram[OAM_X + r.x as usize].wrapping_sub(1);
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        r.compare(r.x, 0x80);
        if !r.zero {
            continue;
        }
        scripts_80e3(h, r);
        return;
    }
}
