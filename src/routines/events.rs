use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::EVENTS_SERVICE_05 => events_service_05(h, r),
        at::EVENTS_A6DA => events_a6da(h, r),
        at::EVENTS_A6E1 => events_a6e1(h, r),
        at::EVENTS_A6F1 => events_a6f1(h, r),
        at::EVENTS_A6F5 => events_a6f5(h, r),
        at::EVENTS_A700 => events_a700(h, r),
        at::EVENTS_A706 => events_a706(h, r),
        at::EVENTS_A721 => {
            events_a721(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_00 => {
            events_service_00(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_01 => events_service_01(h, r),
        at::EVENTS_A783 => {
            events_a783(h, r);
            r.resume(h)
        }
        at::EVENTS_A789 => {
            events_a789(h, r);
            r.resume(h)
        }
        at::EVENTS_A791 => {
            events_a791(h, r);
            r.resume(h)
        }
        at::SCREEN_COMMAND_0A => screen_command_0a(h, r),
        at::SCREEN_COMMAND_02 => screen_command_02(h, r),
        at::SCREEN_COMMAND_03 => screen_command_03(h, r),
        at::SCREEN_COMMAND_01 => {
            screen_command_01(h, r);
            r.resume(h)
        }
        at::SCREEN_COMMAND_0F => {
            screen_command_0f(h, r);
            r.resume(h)
        }
        at::SCREEN_COMMAND_07 => screen_command_07(h, r),
        at::SCREEN_COMMAND_06 => screen_command_06(h, r),
        at::EVENTS_A805 => events_a805(h, r),
        at::SCREEN_COMMAND_09 => screen_command_09(h, r),
        at::SCREEN_COMMAND_0C => screen_command_0c(h, r),
        at::EVENTS_A850 => events_a850(h, r),
        at::EVENTS_A859 => {
            events_a859(h, r);
            r.resume(h)
        }
        at::SCREEN_COMMAND_00 => screen_command_00(h, r),
        at::EVENTS_A878 => events_a878(h, r),
        at::SCREEN_COMMAND_0D => screen_command_0d(h, r),
        at::SCREEN_COMMAND_0B => screen_command_0b(h, r),
        at::SCREEN_COMMAND_08 => screen_command_08(h, r),
        at::EVENTS_A903 => {
            events_a903(h, r);
            r.resume(h)
        }
        at::SCREEN_COMMAND_04 => screen_command_04(h, r),
        at::SCREEN_COMMAND_05 => screen_command_05(h, r),
        at::EVENTS_A942 => events_a942(h, r),
        at::SCREEN_COMMAND_0E => screen_command_0e(h, r),
        at::EVENTS_A96F => events_a96f(h, r),
        at::EVENTS_A975 => {
            events_a975(h, r);
            r.resume(h)
        }
        at::EVENTS_A97B => {
            events_a97b(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_02 => {
            events_service_02(h, r);
            r.resume(h)
        }
        at::EVENTS_A985 => {
            events_a985(h, r);
            r.resume(h)
        }
        at::EVENTS_B290 => events_b290(h, r),
        at::EVENTS_B299 => {
            events_b299(h, r);
            r.resume(h)
        }
        at::EVENTS_B29C => events_b29c(h, r),
        at::EVENTS_B2A6 => {
            events_b2a6(h, r);
            r.resume(h)
        }
        at::EVENTS_B2C8 => events_b2c8(h, r),
        at::EVENTS_B2D2 => {
            events_b2d2(h, r);
            r.resume(h)
        }
        at::EVENTS_B2D6 => events_b2d6(h, r),
        at::EVENTS_B2E2 => events_b2e2(h, r),
        at::EVENTS_SERVICE_0B => events_service_0b(h, r),
        at::EVENTS_B312 => events_b312(h, r),
        at::EVENTS_B338 => events_b338(h, r),
        at::EVENTS_B366 => events_b366(h, r),
        at::EVENTS_B379 => {
            events_b379(h, r);
            r.resume(h)
        }
        at::EVENTS_B390 => {
            events_b390(h, r);
            r.resume(h)
        }
        at::EVENTS_B3B7 => {
            events_b3b7(h, r);
            r.resume(h)
        }
        at::EVENTS_B3CA => {
            events_b3ca(h, r);
            r.resume(h)
        }
        at::EVENTS_B41B => {
            events_b41b(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_0A => events_service_0a(h, r),
        at::EVENTS_B448 => {
            events_b448(h, r);
            r.resume(h)
        }
        at::EVENTS_B455 => events_b455(h, r),
        at::EVENTS_B460 => events_b460(h, r),
        at::EVENTS_B472 => events_b472(h, r),
        at::EVENTS_B492 => events_b492(h, r),
        at::EVENTS_B4A6 => events_b4a6(h, r),
        at::EVENTS_B4AD => events_b4ad(h, r),
        at::EVENTS_B4BA => events_b4ba(h, r),
        at::EVENTS_B4D2 => events_b4d2(h, r),
        at::EVENTS_B4D5 => {
            events_b4d5(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_0D => {
            events_service_0d(h, r);
            r.resume(h)
        }
        at::EVENTS_B544 => {
            events_b544(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_0E => {
            events_service_0e(h, r);
            r.resume(h)
        }
        at::EVENTS_B58A => {
            events_b58a(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_09 => {
            events_service_09(h, r);
            r.resume(h)
        }
        at::EVENTS_B5BF => {
            events_b5bf(h, r);
            r.resume(h)
        }
        at::EVENTS_B5DC => {
            events_b5dc(h, r);
            r.resume(h)
        }
        at::EVENTS_B5DD => events_b5dd(h, r),
        at::EVENTS_B5E7 => {
            events_b5e7(h, r);
            r.resume(h)
        }
        at::EVENTS_B5EB => events_b5eb(h, r),
        at::EVENTS_B5F7 => events_b5f7(h, r),
        at::EVENTS_B604 => events_b604(h, r),
        at::EVENTS_B651 => events_b651(h, r),
        at::EVENTS_B664 => events_b664(h, r),
        at::EVENTS_B66F => events_b66f(h, r),
        at::EVENTS_B6A4 => events_b6a4(h, r),
        at::EVENTS_B6B7 => events_b6b7(h, r),
        at::EVENTS_B6C2 => events_b6c2(h, r),
        at::EVENTS_SERVICE_08 => events_service_08(h, r),
        at::EVENTS_B6D1 => {
            events_b6d1(h, r);
            r.resume(h)
        }
        at::EVENTS_B6DA => {
            events_b6da(h, r);
            r.resume(h)
        }
        at::EVENTS_B6F0 => {
            events_b6f0(h, r);
            r.resume(h)
        }
        at::EVENTS_B6F9 => {
            events_b6f9(h, r);
            r.resume(h)
        }
        at::EVENTS_B71C => {
            events_b71c(h, r);
            r.resume(h)
        }
        at::EVENTS_B722 => {
            events_b722(h, r);
            r.resume(h)
        }
        at::EVENTS_B727 => {
            events_b727(h, r);
            r.resume(h)
        }
        at::EVENTS_B731 => {
            events_b731(h, r);
            r.resume(h)
        }
        at::EVENTS_B74D => {
            events_b74d(h, r);
            r.resume(h)
        }
        at::EVENTS_B755 => {
            events_b755(h, r);
            r.resume(h)
        }
        at::EVENTS_B75C => {
            events_b75c(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_07 => events_service_07(h, r),
        at::EVENTS_B789 => {
            events_b789(h, r);
            r.resume(h)
        }
        at::EVENTS_B78A => events_b78a(h, r),
        at::EVENTS_B79D => events_b79d(h, r),
        at::EVENTS_B7A3 => events_b7a3(h, r),
        at::EVENTS_B7AE => events_b7ae(h, r),
        at::EVENTS_B7CE => events_b7ce(h, r),
        at::EVENTS_B816 => events_b816(h, r),
        at::EVENTS_SERVICE_06 => {
            events_service_06(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_04 => {
            events_service_04(h, r);
            r.resume(h)
        }
        at::EVENTS_B89F => {
            events_b89f(h, r);
            r.resume(h)
        }
        at::EVENTS_B8B3 => {
            events_b8b3(h, r);
            r.resume(h)
        }
        at::EVENTS_B8BF => {
            events_b8bf(h, r);
            r.resume(h)
        }
        at::EVENTS_B8CC => {
            events_b8cc(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_03 => {
            events_service_03(h, r);
            r.resume(h)
        }
        at::EVENTS_B923 => {
            events_b923(h, r);
            r.resume(h)
        }
        at::EVENTS_B92E => {
            events_b92e(h, r);
            r.resume(h)
        }
        at::EVENTS_B931 => {
            events_b931(h, r);
            r.resume(h)
        }
        at::EVENTS_B944 => {
            events_b944(h, r);
            r.resume(h)
        }
        at::EVENTS_B955 => {
            events_b955(h, r);
            r.resume(h)
        }
        at::EVENTS_B96A => {
            events_b96a(h, r);
            r.resume(h)
        }
        at::EVENTS_B96F => {
            events_b96f(h, r);
            r.resume(h)
        }
        at::EVENTS_B982 => {
            events_b982(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_0F => {
            events_service_0f(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_10 => {
            events_service_10(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_12 => events_service_12(h, r),
        at::EVENTS_BAE9 => events_bae9(h, r),
        at::EVENTS_BAEC => {
            events_baec(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_13 => {
            events_service_13(h, r);
            r.resume(h)
        }
        at::EVENTS_BB19 => {
            events_bb19(h, r);
            r.resume(h)
        }
        at::EVENTS_BB1C => {
            events_bb1c(h, r);
            r.resume(h)
        }
        at::EVENTS_BB48 => {
            events_bb48(h, r);
            r.resume(h)
        }
        at::EVENTS_BB4C => {
            events_bb4c(h, r);
            r.resume(h)
        }
        at::EVENTS_BB53 => {
            events_bb53(h, r);
            r.resume(h)
        }
        at::EVENTS_BB7B => {
            events_bb7b(h, r);
            r.resume(h)
        }
        at::EVENTS_BB8E => {
            events_bb8e(h, r);
            r.resume(h)
        }
        at::EVENTS_BBA0 => {
            events_bba0(h, r);
            r.resume(h)
        }
        at::EVENTS_BBB6 => {
            events_bbb6(h, r);
            r.resume(h)
        }
        at::EVENTS_BBC1 => {
            events_bbc1(h, r);
            r.resume(h)
        }
        at::EVENTS_SERVICE_11 => {
            events_service_11(h, r);
            r.resume(h)
        }
        at::EVENTS_BBE7 => {
            events_bbe7(h, r);
            r.resume(h)
        }
        at::EVENTS_BC00 => {
            events_bc00(h, r);
            r.resume(h)
        }
        at::EVENTS_BC15 => {
            events_bc15(h, r);
            r.resume(h)
        }
        at::EVENTS_BC27 => events_bc27(h, r),
        at::EVENTS_BC57 => events_bc57(h, r),
        at::EVENTS_BC8D => {
            events_bc8d(h, r);
            r.resume(h)
        }
        at::EVENTS_BC91 => {
            events_bc91(h, r);
            r.resume(h)
        }
        at::EVENTS_BC96 => {
            events_bc96(h, r);
            r.resume(h)
        }
        at::EVENTS_BCBB => {
            events_bcbb(h, r);
            r.resume(h)
        }
        at::EVENTS_BCE0 => {
            events_bce0(h, r);
            r.resume(h)
        }
        at::EVENTS_BD05 => {
            events_bd05(h, r);
            r.resume(h)
        }
        at::EVENTS_BD2A => {
            events_bd2a(h, r);
            r.resume(h)
        }
        at::EVENTS_BD55 => {
            events_bd55(h, r);
            r.resume(h)
        }
        at::EVENTS_BD68 => {
            events_bd68(h, r);
            r.resume(h)
        }
        at::EVENTS_BD7B => {
            events_bd7b(h, r);
            r.resume(h)
        }
        at::EVENTS_BD7F => {
            events_bd7f(h, r);
            r.resume(h)
        }
        at::EVENTS_BD9B => {
            events_bd9b(h, r);
            r.resume(h)
        }
        at::EVENTS_BD9F => {
            events_bd9f(h, r);
            r.resume(h)
        }
        at::EVENTS_BDB5 => {
            events_bdb5(h, r);
            r.resume(h)
        }
        at::EVENTS_BDB8 => {
            events_bdb8(h, r);
            r.resume(h)
        }
        at::EVENTS_BDBC => {
            events_bdbc(h, r);
            r.resume(h)
        }
        at::EVENTS_BDD2 => {
            events_bdd2(h, r);
            r.resume(h)
        }
        at::EVENTS_BDD5 => {
            events_bdd5(h, r);
            r.resume(h)
        }
        at::EVENTS_BDD9 => {
            events_bdd9(h, r);
            r.resume(h)
        }
        at::EVENTS_BDEC => {
            events_bdec(h, r);
            r.resume(h)
        }
        at::EVENTS_BDEF => {
            events_bdef(h, r);
            r.resume(h)
        }
        at::EVENTS_BDF3 => {
            events_bdf3(h, r);
            r.resume(h)
        }
        at::EVENTS_BE06 => {
            events_be06(h, r);
            r.resume(h)
        }
        at::EVENTS_BE09 => {
            events_be09(h, r);
            r.resume(h)
        }
        at::EVENTS_BE1C => {
            events_be1c(h, r);
            r.resume(h)
        }
        at::EVENTS_BE1D => {
            events_be1d(h, r);
            r.resume(h)
        }
        at::EVENTS_BE21 => {
            events_be21(h, r);
            r.resume(h)
        }
        _ => at::NOWHERE,
    }
}

// Listing: pair 4, A6CB
pub(super) fn events_service_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[HUD_HIDDEN] = 0x80;
    h.ram[SKIP_SPRITE_BUILD] = 0x80;
    r.a = 0x0b;
    r.x = r.nz(0x00);
    r.save_return(h, at::EVENTS_A6DA);
    at::CALL_BANKED
}

// Listing: pair 4, A6DA
pub(super) fn events_a6da(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x09;
    r.x = r.nz(0x00);
    r.save_return(h, at::EVENTS_A6E1);
    at::CALL_BANKED
}

// Listing: pair 4, A6E1
pub(super) fn events_a6e1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_TIME];
    r.compare(r.a, h.ram[PASSWORD]);
    if !r.zero {
        return events_a6f1(h, r);
    }
    r.a = h.ram[BOSS_PART];
    r.compare(r.a, h.ram[PASSWORD + 4]);
    if r.zero {
        return events_a700(h, r);
    }
    events_a6f1(h, r)
}

// Listing: pair 4, A6F1
pub(super) fn events_a6f1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0xd2;
    r.x = 0x09;
    events_a6f5(h, r)
}

// Listing: pair 4, A6F5
pub(super) fn events_a6f5(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[COLLISION_GRID + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        r.a = 0x0a;
        h.ram[COLLISION_GRID + r.x as usize] = r.a;
        return events_a700(h, r);
    }
}

// Listing: pair 4, A700
pub(super) fn events_a700(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.a = 0x00;
    r.x = 0x0f;
    events_a706(h, r)
}

// Listing: pair 4, A706
pub(super) fn events_a706(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[BOSS_PHASE + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[BOSS_RETREAT] = 0x31;
        h.ram[BOSS_SWING] = 0x39;
        h.ram[BOSS_ANGLE] = 0x3b;
        r.a = 0x05;
        r.x = r.nz(r.a);
        r.save_return(h, at::EVENTS_A721);
        return at::CALL_BANKED;
    }
}

// Listing: pair 4, A721
pub(super) fn events_a721(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x04;
    h.ram[SCREEN_NUMBER] = r.a;
    events_service_00(h, r);
}

// Listing: pair 4, A726
pub(super) fn events_service_00(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SCREEN_NUMBER];
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCREEN_SCRIPTS, r.x as u16);
    h.ram[SCRIPT_PTR] = r.a;
    r.a = h.table(tables::SCREEN_SCRIPTS, r.x as u16 + 1);
    h.ram[SCRIPT_PTR + 1] = r.a;
    r.a = h.ram[MODE];
    h.ram[RETURN_MODE] = r.a;
    r.a = h.ram[SUBMODE];
    h.ram[RETURN_SUBMODE] = r.a;
    h.ram[CAMERA_XHI] = 0x40;
    h.ram[MODE] = 0x04;
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
}

// Listing: pair 4, A74D
pub(super) fn events_service_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.carry = true;
    r.add(!0xf0);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::SCREEN_COMMANDS, r.x as u16);
    h.ram[HANDLER_PTR] = r.a;
    r.a = r.nz(h.table(tables::SCREEN_COMMANDS, r.x as u16 + 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    h.ptr(HANDLER_PTR)
}

// Listing: pair 4, A783
pub(super) fn events_a783(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x00;
    r.compare(r.a, 0x0a);
    if !r.carry {
        events_a791(h, r);
        return;
    }
    events_a789(h, r);
}

// Listing: pair 4, A789
pub(super) fn events_a789(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.x = r.x.wrapping_add(1);
        r.carry = true;
        r.add(!0x0a);
        r.compare(r.a, 0x0a);
        if r.carry {
            continue;
        }
        events_a791(h, r);
        return;
    }
}

// Listing: pair 4, A791
pub(super) fn events_a791(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, A792
pub(super) fn screen_command_0a(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::suppress_video(h, r);
    events_a96f(h, r)
}

// Listing: pair 4, A798
pub(super) fn screen_command_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.x = r.nz(r.a);
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[indexed(CHR_BANKS, r.x)] = r.a;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
    events_a96f(h, r)
}

// Listing: pair 4, A7AE
pub(super) fn screen_command_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[FADE_THROUGH_WHITE] = r.a;
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    if r.negative {
        events_a975(h, r);
        return at::COMMON_CA1C;
    }
    events_a975(h, r);
    at::ENTER_FADE_MODE
}

// Listing: pair 4, A7C9
pub(super) fn screen_command_01(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x01);
    h.ram[SUBMODE] = r.a;
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[SCRIPT_WAIT] = r.a;
    events_a975(h, r);
}

// Listing: pair 4, A7D8
pub(super) fn screen_command_0f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[RETURN_MODE];
    h.ram[MODE] = r.a;
    r.a = r.nz(h.ram[RETURN_SUBMODE]);
    h.ram[SUBMODE] = r.a;
}

// Listing: pair 4, A7E3
pub(super) fn screen_command_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.x = h.ram[QUEUE_WRITE];
    r.x = r.x.wrapping_sub(1);
    events_a942(h, r)
}

// Listing: pair 4, A7EC
pub(super) fn screen_command_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a859(h, r);
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    if r.negative {
        r.a = r.a & 0x7f;
        r.x = h.ram[QUEUE_WRITE];
        r.x = r.x.wrapping_sub(1);
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = 0xff;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_add(1));
        h.ram[QUEUE_WRITE] = r.x;
        return events_a96f(h, r);
    }
    events_a783(h, r);
    r.push(h, r.a);
    r.a = r.x;
    r.x = h.ram[QUEUE_WRITE];
    r.x = r.x.wrapping_sub(1);
    if r.a == 0x00 {
        return events_a805(h, r);
    }
    r.carry = false;
    r.add(0xe0);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    events_a805(h, r)
}

// Listing: pair 4, A805
pub(super) fn events_a805(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.carry = false;
    r.add(0xe0);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.nz(r.x.wrapping_add(1));
    h.ram[QUEUE_WRITE] = r.x;
    events_a96f(h, r)
}

// Listing: pair 4, A828
pub(super) fn screen_command_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a859(h, r);
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0xff;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_sub(1);
    r.a = h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16));
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_WRITE] = r.nz(h.ram[QUEUE_WRITE].wrapping_add(1));
    events_a96f(h, r)
}

// Listing: pair 4, A83B
pub(super) fn screen_command_0c(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a859(h, r);
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    events_a783(h, r);
    if r.x == 0x00 {
        return events_a850(h, r);
    }
    r.push(h, r.a);
    r.a = r.x;
    r.carry = false;
    r.add(0xe0);
    let value = r.a;
    h.write(0x2007, value);
    let v = r.pop(h);
    r.a = v;
    events_a850(h, r)
}

// Listing: pair 4, A850
pub(super) fn events_a850(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.carry = false;
    r.add(0xe0);
    let value = r.a;
    h.write(0x2007, value);
    events_a96f(h, r)
}

// Listing: pair 4, A859
pub(super) fn events_a859(h: &mut Hardware, r: &mut Locals) {
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[SPRITE_TABLE_PTR] = r.a;
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
}

// Listing: pair 4, A868
pub(super) fn screen_command_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    if r.negative {
        return events_a878(h, r);
    }
    r.x = r.nz(r.a);
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[indexed(SOUND_EFFECT, r.x)] = r.a;
    events_a878(h, r)
}

// Listing: pair 4, A878
pub(super) fn events_a878(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::finish_vram_queue(h, r);
    events_a975(h, r);
    r.resume(h)
}

// Listing: pair 4, A87E
pub(super) fn screen_command_0d(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    let value = r.a;
    h.write(0x2006, value);
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    let value = r.a;
    h.write(0x2006, value);
    screen_command_0b(h, r)
}

// Listing: pair 4, A88E
pub(super) fn screen_command_0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        events_a975(h, r);
        r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
        r.compare(r.a, 0xff);
        if r.zero {
            return events_a96f(h, r);
        }
        let value = r.a;
        h.write(0x2007, value);
        if !r.zero {
            continue;
        }
        return events_a96f(h, r);
    }
}

// Listing: pair 4, A89F
pub(super) fn screen_command_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    if !(r.a >= 128) {
        r.a = r.a ^ 0x07;
        r.a = r.left(r.a, false);
        r.a = r.left(r.a, false);
        r.x = r.nz(r.a);
        events_a975(h, r);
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
        r.a = h.ram[SCRIPT_PTR];
        r.carry = false;
        r.add(0x04);
        h.ram[SCRIPT_PTR] = r.a;
        if !r.carry {
            return at::EVENTS_SERVICE_01;
        }
        h.ram[SCRIPT_PTR + 1] = h.ram[SCRIPT_PTR + 1].wrapping_add(1);
        return at::EVENTS_SERVICE_01;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        r.save_return(h, at::EVENTS_A903);
        return at::QUEUE_PALETTE;
    }
    r.a = r.a ^ 0x07;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.x = r.nz(r.a);
    events_a975(h, r);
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
    r.a = h.ram[SCRIPT_PTR];
    r.carry = false;
    r.add(0x04);
    h.ram[SCRIPT_PTR] = r.a;
    if !r.carry {
        return at::EVENTS_SERVICE_01;
    }
    h.ram[SCRIPT_PTR + 1] = h.ram[SCRIPT_PTR + 1].wrapping_add(1);
    at::EVENTS_SERVICE_01
}

// Listing: pair 4, A903
pub(super) fn events_a903(h: &mut Hardware, r: &mut Locals) {
    events_a975(h, r);
}

// Listing: pair 4, A906
pub(super) fn screen_command_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[SCROLL_X] = r.a;
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[SCROLL_Y] = r.a;
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    r.compare(r.a, 0xff);
    if r.zero {
        return events_a96f(h, r);
    }
    r.a = h.ram[PPU_CTRL_SHADOW];
    r.a = r.a & 0xfc;
    r.a = r.nz(r.a | h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[PPU_CTRL_SHADOW] = r.a;
    events_a96f(h, r)
}

// Listing: pair 4, A928
pub(super) fn screen_command_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x03;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.nz(r.x.wrapping_add(1));
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.nz(r.x.wrapping_add(1));
    events_a975(h, r);
    events_a942(h, r)
}

// Listing: pair 4, A942
pub(super) fn events_a942(h: &mut Hardware, r: &mut Locals) -> u16 {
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
            return at::EVENTS_SERVICE_01;
        }
        h.ram[SCRIPT_PTR + 1] = h.ram[SCRIPT_PTR + 1].wrapping_add(1);
        return at::EVENTS_SERVICE_01;
    }
}

// Listing: pair 4, A95B
pub(super) fn screen_command_0e(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    r.a = r.nz(h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16)));
    h.ram[WORK61] = r.a;
    events_a975(h, r);
    r.a = h.read(h.ptr(SCRIPT_PTR).wrapping_add(r.y as u16));
    h.ram[FILL_TILE] = r.a;
    r.y = r.nz(h.ram[WORK61]);
    r.save_return(h, at::EVENTS_A96F);
    at::FILL_NAMETABLE_BANKED
}

// Listing: pair 4, A96F
pub(super) fn events_a96f(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_a975(h, r);
    at::EVENTS_SERVICE_01
}

// Listing: pair 4, A975
pub(super) fn events_a975(h: &mut Hardware, r: &mut Locals) {
    h.ram[SCRIPT_PTR] = r.nz(h.ram[SCRIPT_PTR].wrapping_add(1));
    if !r.zero {
        events_a97b(h, r);
        return;
    }
    h.ram[SCRIPT_PTR + 1] = r.nz(h.ram[SCRIPT_PTR + 1].wrapping_add(1));
    events_a97b(h, r);
}

// Listing: pair 4, A97B
pub(super) fn events_a97b(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, A97C
pub(super) fn events_service_02(h: &mut Hardware, r: &mut Locals) {
    h.ram[SCRIPT_WAIT] = r.nz(h.ram[SCRIPT_WAIT].wrapping_sub(1));
    if !r.zero {
        events_a985(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
    events_a985(h, r);
}

// Listing: pair 4, A985
pub(super) fn events_a985(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B290
pub(super) fn events_b290(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = r.x;
    r.a = 0x0a;
    r.x = r.nz(0x02);
    r.save_return(h, at::EVENTS_B299);
    at::CALL_BANKED
}

// Listing: pair 4, B299
pub(super) fn events_b299(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
}

// Listing: pair 4, B29C
pub(super) fn events_b29c(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x05;
    r.x = r.nz(0x02);
    r.save_return(h, at::EVENTS_B2A6);
    at::CALL_BANKED
}

// Listing: pair 4, B2A6
pub(super) fn events_b2a6(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[DEFEAT_CAUSE];
    r.a = r.nz(h.ram[SCREEN_X]);
}

// Listing: pair 4, B2C8
pub(super) fn events_b2c8(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x08;
    r.x = r.nz(0x02);
    r.save_return(h, at::EVENTS_B2D2);
    at::CALL_BANKED
}

// Listing: pair 4, B2D2
pub(super) fn events_b2d2(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[DEFEAT_CAUSE]);
}

// Listing: pair 4, B2D6
pub(super) fn events_b2d6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SKIP_ENEMIES];
    r.push(h, r.a);
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::EVENTS_B2E2);
    at::COMMON_D2AF
}

// Listing: pair 4, B2E2
pub(super) fn events_b2e2(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SKIP_ENEMIES] = r.a;
    r.resume(h)
}

// Listing: pair 4, B2E7
pub(super) fn events_service_0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        h.ram[LIVE_ENEMIES] = r.nz(h.ram[LIVE_ENEMIES].wrapping_sub(1));
        if !r.negative {
            return at::EVENTS_B290;
        }
        r.a = 0x00;
        h.ram[LIVE_ENEMIES] = r.a;
        return at::EVENTS_B290;
    }
    if h.ram[VISIBLE + r.x as usize] != 0 {
        return events_b312(h, r);
    }
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.compare(r.a, h.ram[CAMERA_XHI]);
    if !r.carry {
        events_b379(h, r);
        return r.resume(h);
    }
    if !r.zero {
        return events_b312(h, r);
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[CAMERA_XLO]);
    if !(!r.carry) {
        return events_b312(h, r);
    }
    events_b379(h, r);
    r.resume(h)
}

// Listing: pair 4, B312
pub(super) fn events_b312(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_0B_SCRATCH, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_0B_SCRATCH, r.y as u16 + 4));
    h.ram[PROBE_Y] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::EVENTS_B338);
    at::COMMON_EB22
}

// Listing: pair 4, B338
pub(super) fn events_b338(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    r.a = h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16));
    r.a = r.right(r.a, false);
    if !(!r.carry) {
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_0B_SCRATCH_2, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_0B_SCRATCH_2, r.y as u16 + 4));
    h.ram[PROBE_Y] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::EVENTS_B366);
    at::COMMON_EB22
}

// Listing: pair 4, B366
pub(super) fn events_b366(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    r.a = h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16));
    r.a = r.right(r.a, false);
    if !(!r.carry) {
        r.y = h.ram[OBJ_STATE + r.x as usize];
        r.a = h.table(tables::EVENTS_SERVICE_0B_STATE, r.y as u16);
        h.ram[OBJ_STATE + r.x as usize] = r.a;
        events_b3ca(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_0B_SCRATCH_3, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_0B_SCRATCH_3, r.y as u16 + 4));
    h.ram[PROBE_Y] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::EVENTS_B3B7);
    at::COMMON_EB22
}

// Listing: pair 4, B379
pub(super) fn events_b379(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = 0x80;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[LIVE_ENEMIES] = h.ram[LIVE_ENEMIES].wrapping_sub(1);
    r.a = r.nz(h.ram[LIVE_ENEMIES]);
    if !r.negative {
        events_b390(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[LIVE_ENEMIES] = r.a;
    events_b390(h, r);
}

// Listing: pair 4, B390
pub(super) fn events_b390(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B3B7
pub(super) fn events_b3b7(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    r.a = h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16));
    r.a = r.right(r.a, false);
    if !r.carry {
        events_b379(h, r);
        return;
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.table(tables::EVENTS_SERVICE_0B_STATE, r.y as u16 + 4);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    events_b3ca(h, r);
}

// Listing: pair 4, B3CA
pub(super) fn events_b3ca(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.table(tables::EVENTS_SERVICE_0B_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::EVENTS_SERVICE_0B_POSE, r.y as u16 + 4);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_0B_VELOCITY_X, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::EVENTS_SERVICE_0B_VELOCITY_X, r.y as u16 + 4));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 4, B41B
pub(super) fn events_b41b(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 4, B424
pub(super) fn events_service_0a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    events_b41b(h, r);
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        r.y = h.ram[OBJ_TIMER + r.x as usize];
        h.ram[OBJ_POSE + r.y as usize] = 0x02;
        r.a = 0x05;
        h.ram[COLLISION_FLAGS + r.y as usize] = r.a;
        return at::EVENTS_B290;
    }
    if r.zero {
        events_b448(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_DELAY + r.x as usize];
    if !(r.a == 0) {
        h.ram[OBJ_DELAY + r.x as usize] = r.nz(h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1));
        events_b448(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.nz(h.table(tables::EVENTS_SERVICE_0A_TIMER, r.y as u16));
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.save_return(h, at::EVENTS_B455);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 4, B448
pub(super) fn events_b448(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B455
pub(super) fn events_b455(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        events_b4d5(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::EVENTS_B460);
    at::COMMON_D45E
}

// Listing: pair 4, B460
pub(super) fn events_b460(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x47;
    r.a = h.ram[OBJ_PHASE + r.y as usize];
    r.push(h, r.a);
    r.carry = false;
    r.add(0x01);
    if r.a != 0x0c {
        return events_b472(h, r);
    }
    r.a = 0x00;
    events_b472(h, r)
}

// Listing: pair 4, B472
pub(super) fn events_b472(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_PHASE + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.save_return(h, at::EVENTS_B492);
    at::EVENTS_B2D6
}

// Listing: pair 4, B492
pub(super) fn events_b492(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        return events_b4ad(h, r);
    }
    if !r.zero {
        return events_b4a6(h, r);
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XLO]);
    if !r.carry {
        return events_b4ad(h, r);
    }
    events_b4a6(h, r)
}

// Listing: pair 4, B4A6
pub(super) fn events_b4a6(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_0A_VALUES, r.y as u16);
    if r.a != 0 {
        return events_b4ba(h, r);
    }
    events_b4ad(h, r)
}

// Listing: pair 4, B4AD
pub(super) fn events_b4ad(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x40;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_0A_SCREEN_X, r.y as u16);
    events_b4ba(h, r)
}

// Listing: pair 4, B4BA
pub(super) fn events_b4ba(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SCREEN_X] = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_0A_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x7f;
    r.a = r.a | h.table(tables::EVENTS_SERVICE_0A_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.y = r.nz(h.ram[SCREEN_X]);
    r.save_return(h, at::EVENTS_B4D2);
    at::EVENTS_B2C8
}

// Listing: pair 4, B4D2
pub(super) fn events_b4d2(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[OBJECT_SLOT] = r.a;
    events_b4d5(h, r);
    r.resume(h)
}

// Listing: pair 4, B4D5
pub(super) fn events_b4d5(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B509
pub(super) fn events_service_0d(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    events_b41b(h, r);
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if !(r.a != 0) {
        r.a = h.ram[OBJ_YLO + r.x as usize];
        r.compare(r.a, 0xfa);
        if !r.zero {
            r.a = r.nz(0x02);
            h.ram[VELOCITY_Y + r.x as usize] = r.a;
            events_b544(h, r);
            return;
        }
        r.a = 0xf8;
        h.ram[OBJ_YLO + r.x as usize] = r.a;
        r.y = h.ram[OBJ_STATE + r.x as usize];
        h.ram[OBJ_POSE + r.x as usize] = 0x01;
        h.ram[OBJ_POSE + r.y as usize] = 0x01;
        h.ram[VELOCITY_Y + r.x as usize] = 0x00;
        r.a = h.ram[COLLISION_FLAGS + r.y as usize];
        r.a = r.a & 0xf8;
        r.a = r.a | 0x02;
        h.ram[COLLISION_FLAGS + r.y as usize] = r.a;
        r.a = r.nz(0x70);
        h.ram[OBJ_TYPE + r.y as usize] = r.a;
        return;
    }
    r.compare(r.a, 0x02);
    if !r.carry {
        r.y = h.ram[OBJ_STATE + r.x as usize];
        r.a = h.ram[COLLISION_FLAGS + r.y as usize];
        r.a = r.a & 0xf8;
        r.a = r.nz(r.a | 0x02);
        h.ram[COLLISION_FLAGS + r.y as usize] = r.a;
        return;
    }
    if !r.zero {
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        r.compare(r.a, 0x06);
        if !(r.carry) {
            return;
        }
        events_b58a(h, r);
        return;
    }
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x07);
    if !r.zero {
        events_b544(h, r);
        return;
    }
    h.ram[OBJ_FRAME + r.x as usize] = 0x00;
    r.a = r.nz(0x03);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
}

// Listing: pair 4, B544
pub(super) fn events_b544(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B573
pub(super) fn events_service_0e(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    events_b41b(h, r);
    if h.ram[OBJ_POSE + r.x as usize] != 0 {
        events_b58a(h, r);
        return;
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.compare(r.a, 0x86);
    if r.zero {
        events_b58a(h, r);
        return;
    }
    r.a = r.nz(0xfe);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 4, B58A
pub(super) fn events_b58a(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = r.nz(0x80);
    h.ram[CONTACT + r.x as usize] = r.a;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
}

// Listing: pair 4, B598
pub(super) fn events_service_09(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    if h.ram[VISIBLE + r.x as usize] >= 128 {
        r.a = h.ram[OBJ_PHASE + r.x as usize];
        r.compare(r.a, h.ram[SPRITE_PASS]);
        if r.zero {
            events_b5dc(h, r);
            return;
        }
        r.a = h.ram[OBJ_TIMER + r.x as usize];
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        r.a = h.ram[OBJ_DELAY + r.x as usize];
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        r.a = h.ram[OBJ_POSE + r.x as usize];
        r.a = r.nz(r.a & 0x01);
        h.ram[OBJ_POSE + r.x as usize] = r.a;
        events_b5dc(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = 0x80;
    h.ram[COLLISION_FLAGS + r.x as usize] = 0x80;
    r.a = 0x00;
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x58);
    if !r.carry {
        events_b5bf(h, r);
        return;
    }
    r.compare(r.a, 0x5b);
    if r.carry {
        events_b5bf(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    events_b5bf(h, r);
}

// Listing: pair 4, B5BF
pub(super) fn events_b5bf(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B5DC
pub(super) fn events_b5dc(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B5DD
pub(super) fn events_b5dd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    if !r.zero {
        events_b5e7(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[SPAWN_PHASE]);
    if r.negative {
        r.save_return(h, at::EVENTS_B5EB);
        return at::FIND_FREE_OBJECT_SLOT;
    }
    events_b5e7(h, r);
    r.resume(h)
}

// Listing: pair 4, B5E7
pub(super) fn events_b5e7(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B5EB
pub(super) fn events_b5eb(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        events_b5e7(h, r);
        return r.resume(h);
    }
    if h.ram[PRIORITY_SOUND] != 0 {
        return events_b5f7(h, r);
    }
    r.a = 0x2f;
    h.ram[PRIORITY_SOUND] = r.a;
    events_b5f7(h, r)
}

// Listing: pair 4, B5F7
pub(super) fn events_b5f7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(r.x);
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    r.save_return(h, at::EVENTS_B604);
    at::COMMON_D45E
}

// Listing: pair 4, B604
pub(super) fn events_b604(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SPRITE_PASS];
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x59;
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x40;
    r.a = r.y;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_POSE + r.y as usize];
    if r.a & 0x02 == 0 {
        r.a = h.ram[OBJ_XLO + r.y as usize];
        r.carry = false;
        r.add(0x08);
        h.ram[OBJ_XLO + r.x as usize] = r.a;
        r.a = h.ram[OBJ_XHI + r.y as usize];
        r.add(0x00);
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        r.a = 0x02;
        h.ram[OBJ_POSE + r.x as usize] = r.a;
        if h.ram[OBJ_RENDER_FLAGS + r.y as usize] >= 128 {
            return events_b6a4(h, r);
        }
        r.a = h.ram[OBJ_YLO + r.y as usize];
        r.carry = true;
        r.add(!0x30);
        h.ram[OBJ_YLO + r.x as usize] = r.a;
        r.a = h.ram[OBJ_YHI + r.y as usize];
        r.add(!0x00);
        h.ram[OBJ_YHI + r.x as usize] = r.a;
        r.a = 0xd0;
        if r.a != 0 {
            return events_b6b7(h, r);
        }
        return events_b6a4(h, r);
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x03;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    if r.a & 0x40 != 0 {
        return events_b651(h, r);
    }
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = true;
    r.add(!0x30);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(!0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = 0xd0;
    if r.a != 0 {
        return events_b664(h, r);
    }
    events_b651(h, r)
}

// Listing: pair 4, B651
pub(super) fn events_b651(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = 0x30;
    events_b664(h, r)
}

// Listing: pair 4, B664
pub(super) fn events_b664(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.save_return(h, at::EVENTS_B66F);
    at::EVENTS_B2D6
}

// Listing: pair 4, B66F
pub(super) fn events_b66f(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.nz(r.a);
    r.resume(h)
}

// Listing: pair 4, B6A4
pub(super) fn events_b6a4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = 0x30;
    events_b6b7(h, r)
}

// Listing: pair 4, B6B7
pub(super) fn events_b6b7(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.save_return(h, at::EVENTS_B6C2);
    at::EVENTS_B2D6
}

// Listing: pair 4, B6C2
pub(super) fn events_b6c2(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.nz(r.a);
    r.resume(h)
}

// Listing: pair 4, B6C7
pub(super) fn events_service_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return at::EVENTS_B290;
    }
    r.a = r.nz(h.ram[VISIBLE + r.x as usize]);
    if !r.negative {
        events_b6f9(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::EVENTS_B6F9);
    at::EVENTS_B5DD
}

// Listing: pair 4, B6D1
pub(super) fn events_b6d1(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.a = r.nz(r.a & 0x02);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
}

// Listing: pair 4, B6DA
pub(super) fn events_b6da(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x07);
    if r.zero {
        events_b6d1(h, r);
        return;
    }
    r.compare(r.a, 0x04);
    if !r.zero {
        events_b6f0(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a ^ 0xc0;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    h.ram[OBJ_FRAME + r.x as usize] = r.nz(h.ram[OBJ_FRAME + r.x as usize].wrapping_add(1));
    events_b6f0(h, r);
}

// Listing: pair 4, B6F0
pub(super) fn events_b6f0(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B6F9
pub(super) fn events_b6f9(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.a = r.right(r.a, false);
    if r.carry {
        events_b6da(h, r);
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if !(r.a & 0x02 != 0) {
        r.a = h.ram[OBJ_YLO + r.x as usize];
        r.carry = true;
        r.add(!0x08);
        h.ram[PROBE_X] = r.a;
        r.a = r.nz(h.ram[OBJ_YHI]);
        if r.negative {
            events_b71c(h, r);
            return;
        }
        if !r.zero {
            events_b722(h, r);
            return;
        }
        r.a = h.ram[PROBE_X];
        r.compare(r.a, h.ram[OBJ_YLO]);
        if !r.carry {
            events_b722(h, r);
            return;
        }
        events_b71c(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!0x06);
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(!0x00);
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        events_b755(h, r);
        return;
    }
    if !r.zero {
        events_b74d(h, r);
        return;
    }
    r.a = h.ram[PROBE_X];
    r.compare(r.a, h.ram[OBJ_XLO]);
    if !r.carry {
        events_b755(h, r);
        return;
    }
    events_b74d(h, r);
}

// Listing: pair 4, B71C
pub(super) fn events_b71c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJ_RENDER_FLAGS + r.x as usize]);
    if !(r.negative) {
        return;
    }
    events_b727(h, r);
}

// Listing: pair 4, B722
pub(super) fn events_b722(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJ_RENDER_FLAGS + r.x as usize]);
    if r.negative {
        events_b731(h, r);
        return;
    }
    events_b727(h, r);
}

// Listing: pair 4, B727
pub(super) fn events_b727(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    events_b731(h, r);
}

// Listing: pair 4, B731
pub(super) fn events_b731(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B74D
pub(super) fn events_b74d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a & 0x40);
    if !(!r.zero) {
        return;
    }
    events_b75c(h, r);
}

// Listing: pair 4, B755
pub(super) fn events_b755(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a & 0x40);
    if !r.zero {
        events_b731(h, r);
        return;
    }
    events_b75c(h, r);
}

// Listing: pair 4, B75C
pub(super) fn events_b75c(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.x as usize] = 0x03;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
}

// Listing: pair 4, B767
pub(super) fn events_service_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if r.a >= 128 {
        return events_b79d(h, r);
    }
    r.a = h.ram[CAMERA_XLO];
    r.carry = false;
    r.add(0x10);
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x00);
    r.compare(r.a, h.ram[OBJ_XHI + r.x as usize]);
    if !r.carry {
        events_b789(h, r);
        return r.resume(h);
    }
    if !r.zero {
        return events_b78a(h, r);
    }
    r.a = h.ram[PROBE_X];
    r.compare(r.a, h.ram[OBJ_XLO + r.x as usize]);
    if r.carry {
        return events_b78a(h, r);
    }
    events_b789(h, r);
    r.resume(h)
}

// Listing: pair 4, B789
pub(super) fn events_b789(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, B78A
pub(super) fn events_b78a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_STATE + r.x as usize] = 0x01;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    events_b79d(h, r)
}

// Listing: pair 4, B79D
pub(super) fn events_b79d(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[LIVE_ENEMIES] = r.nz(h.ram[LIVE_ENEMIES].wrapping_sub(1));
    r.save_return(h, at::EVENTS_B7A3);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 4, B7A3
pub(super) fn events_b7a3(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        events_b789(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::EVENTS_B7AE);
    at::COMMON_D45E
}

// Listing: pair 4, B7AE
pub(super) fn events_b7ae(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x5c;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = r.nz(h.ram[OBJ_XHI + r.y as usize]);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.save_return(h, at::EVENTS_B7CE);
    at::EVENTS_B29C
}

// Listing: pair 4, B7CE
pub(super) fn events_b7ce(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[SCREEN_X];
    r.a = h.table(tables::EVENTS_SERVICE_07_VALUES, r.y as u16);
    r.push(h, r.a);
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_07_VELOCITY_X, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_07_VELOCITY_X, r.y as u16 + 4);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = r.a & 0x02;
    r.a = r.left(r.a, false);
    r.a = r.a ^ 0x04;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_07_FLAGS, r.y as u16 + 4));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(h.table(tables::EVENTS_SERVICE_07_FLAGS, r.y as u16 + 5));
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::EVENTS_SERVICE_07_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(h.table(tables::EVENTS_SERVICE_07_Y, r.y as u16 + 1));
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.save_return(h, at::EVENTS_B816);
    at::EVENTS_B2D6
}

// Listing: pair 4, B816
pub(super) fn events_b816(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::EVENTS_SERVICE_07_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    at::EVENTS_B290
}

// Listing: pair 4, B858
pub(super) fn events_service_06(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, 0x07);
    if !(r.zero) {
        r.a = 0x00;
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        h.ram[ANIMATING + r.x as usize] = r.a;
        h.ram[OBJ_POSE + r.x as usize] = r.nz(h.ram[OBJ_POSE + r.x as usize].wrapping_add(1));
        return;
    }
    if !(h.ram[OBJ_FRAME + r.x as usize] != 0) {
        r.a = r.nz(0x01);
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        return;
    }
    if h.ram[BOSS_ACTIVE] >= 128 {
        r.a = r.nz(0xfc);
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        return;
    }
    r.a = r.nz(0xfe);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 4, B889
pub(super) fn events_service_04(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    if h.ram[BOSS_ACTIVE] >= 128 {
        events_b89f(h, r);
        return;
    }
    r.a = h.ram[SPRITE_PASS];
    r.a = r.right(r.a, false);
    if r.carry {
        events_b89f(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 4, B89F
pub(super) fn events_b89f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO];
    r.carry = false;
    r.add(0x1c);
    h.ram[PROBE_X] = r.a;
    if h.ram[OBJ_STATE + r.x as usize] < 128 {
        events_b8b3(h, r);
        return;
    }
    r.a = h.ram[PROBE_X];
    r.carry = true;
    r.add(!0x10);
    h.ram[PROBE_X] = r.a;
    events_b8b3(h, r);
}

// Listing: pair 4, B8B3
pub(super) fn events_b8b3(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[PROBE_X]);
    if r.carry {
        events_b8bf(h, r);
        return;
    }
    r.a = 0x80;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    events_b8bf(h, r);
}

// Listing: pair 4, B8BF
pub(super) fn events_b8bf(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_PHASE + r.x as usize] >= 128 {
        r.y = 0x0d;
        events_b8cc(h, r);
        return;
    }
    r.a = r.nz(0xfc);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 4, B8CC
pub(super) fn events_b8cc(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[OBJ_XLO + r.x as usize];
        r.compare(r.a, h.table(tables::EVENTS_SERVICE_04_VALUES, r.y as u16));
        if !(r.zero) {
            r.y = r.y.wrapping_sub(1);
            if r.y < 128 {
                continue;
            }
            r.a = r.nz(0xfc);
            h.ram[VELOCITY_X + r.x as usize] = r.a;
            return;
        }
        r.a = h.ram[OBJ_POSE + r.x as usize];
        r.compare(r.a, 0x04);
        if !(r.zero) {
            h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
            r.a = r.nz(0x00);
            h.ram[VELOCITY_X + r.x as usize] = r.a;
            return;
        }
        if h.ram[OBJ_RENDER_FLAGS + r.x as usize] < 128 {
            r.a = r.nz(0xfc);
            h.ram[VELOCITY_Y + r.x as usize] = r.a;
            return;
        }
        r.a = r.nz(0x04);
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        return;
    }
}

// Listing: pair 4, B90C
pub(super) fn events_service_03(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    if h.ram[OBJ_YHI + r.x as usize] == 0 {
        events_b923(h, r);
        return;
    }
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
}

// Listing: pair 4, B923
pub(super) fn events_b923(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    if r.a == 0x20 {
        events_b92e(h, r);
        return;
    }
    if r.a != 0xc0 {
        events_b931(h, r);
        return;
    }
    events_b92e(h, r);
}

// Listing: pair 4, B92E
pub(super) fn events_b92e(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    events_b931(h, r);
}

// Listing: pair 4, B931
pub(super) fn events_b931(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.right(r.a, false);
    if !r.carry {
        events_b96a(h, r);
        return;
    }
    r.a = 0xfc;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    if h.ram[OBJ_POSE + r.x as usize] != 0 {
        events_b96f(h, r);
        return;
    }
    events_b944(h, r);
}

// Listing: pair 4, B944
pub(super) fn events_b944(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_RENDER_FLAGS + r.x as usize] >= 128 {
        r.a = r.nz(0xf8);
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        return;
    }
    r.a = r.nz(0x08);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 4, B955
pub(super) fn events_b955(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x04);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = 0xfc;
    r.a = r.nz(0x00);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    if r.zero {
        events_b944(h, r);
        return;
    }
    events_b96a(h, r);
}

// Listing: pair 4, B96A
pub(super) fn events_b96a(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    events_b96f(h, r);
}

// Listing: pair 4, B96F
pub(super) fn events_b96f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if r.a == 0x07 {
        events_b955(h, r);
        return;
    }
    r.compare(r.a, 0x05);
    if !r.zero {
        events_b982(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a ^ 0x80;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    events_b982(h, r);
}

// Listing: pair 4, B982
pub(super) fn events_b982(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 4, B988
pub(super) fn events_service_0f(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[LEVEL];
    r.a = h.table(tables::EVENTS_SERVICE_0F_TIME_2, r.x as u16);
    r.x = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_0F_TIME, r.x as u16);
    h.ram[TIMER_DIGITS] = r.a;
    r.a = h.table(tables::EVENTS_SERVICE_0F_TIME, r.x as u16 + 1);
    h.ram[TIMER_DIGITS + 1] = r.a;
    r.a = r.nz(h.table(tables::EVENTS_SERVICE_0F_TIME, r.x as u16 + 2));
    h.ram[TIMER_DIGITS + 2] = r.a;
}

// Listing: pair 4, BABA
pub(super) fn events_service_10(h: &mut Hardware, r: &mut Locals) {
    events_bb8e(h, r);
    h.ram[BOSS_TIME] = r.a;
    events_bba0(h, r);
    h.ram[BOSS_PART] = r.a;
}

// Listing: pair 4, BAE3
pub(super) fn events_service_12(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_be1d(h, r);
    r.save_return(h, at::EVENTS_BAE9);
    at::EVENTS_BC57
}

// Listing: pair 4, BAE9
pub(super) fn events_bae9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::EVENTS_BAEC);
    at::EVENTS_BC27
}

// Listing: pair 4, BAEC
pub(super) fn events_baec(h: &mut Hardware, r: &mut Locals) {
    events_bc15(h, r);
    events_bc00(h, r);
    events_service_11(h, r);
}

// Listing: pair 4, BAF5
pub(super) fn events_service_13(h: &mut Hardware, r: &mut Locals) {
    events_bbb6(h, r);
    events_bb48(h, r);
    events_bb8e(h, r);
    r.compare(r.a, h.ram[PASSWORD]);
    if !r.zero {
        events_bb19(h, r);
        return;
    }
    events_bba0(h, r);
    r.compare(r.a, h.ram[PASSWORD + 4]);
    if !r.zero {
        events_bb19(h, r);
        return;
    }
    h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
    events_bb53(h, r);
    events_bb1c(h, r);
    events_bb7b(h, r);
    events_bc8d(h, r);
    events_bb19(h, r);
}

// Listing: pair 4, BB19
pub(super) fn events_bb19(h: &mut Hardware, r: &mut Locals) {
    h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
}

// Listing: pair 4, BB1C
pub(super) fn events_bb1c(h: &mut Hardware, r: &mut Locals) {
    h.ram[WEAPON] = 0x00;
    h.ram[GRAVITY_ATTACK] = 0x00;
    h.ram[SHIELD] = 0x00;
    r.a = h.ram[PASSWORD + 5];
    h.ram[LIVES] = r.a;
    r.a = h.ram[PASSWORD + 7];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    h.ram[WEAPON] = r.right(h.ram[WEAPON], r.carry);
    r.a = r.left(r.a, false);
    h.ram[LIVES] = r.left(h.ram[LIVES], r.carry);
    r.a = r.left(r.a, false);
    h.ram[LIVES] = r.left(h.ram[LIVES], r.carry);
    r.a = r.left(r.a, false);
    h.ram[SHIELD] = r.right(h.ram[SHIELD], r.carry);
    r.a = r.left(r.a, false);
    h.ram[GRAVITY_ATTACK] = r.right(h.ram[GRAVITY_ATTACK], r.carry);
}

// Listing: pair 4, BB48
pub(super) fn events_bb48(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    r.y = 0x05;
    events_bb4c(h, r);
}

// Listing: pair 4, BB4C
pub(super) fn events_bb4c(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[PASSWORD_SCORE + r.y as usize] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 4, BB53
pub(super) fn events_bb53(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD + 1];
    h.ram[PASSWORD_WORK + 1] = r.a;
    r.a = h.ram[PASSWORD + 6];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    h.ram[PASSWORD_WORK + 1] = r.left(h.ram[PASSWORD_WORK + 1], r.carry);
    r.a = r.left(r.a, false);
    h.ram[PASSWORD_WORK + 1] = r.left(h.ram[PASSWORD_WORK + 1], r.carry);
    r.a = r.a | h.ram[PASSWORD + 8];
    h.ram[PASSWORD_WORK + 2] = r.a;
    h.ram[PASSWORD_WORK + 1] = r.left(h.ram[PASSWORD_WORK + 1], false);
    r.a = h.ram[PASSWORD + 2];
    r.a = r.right(r.a, false);
    h.ram[PASSWORD_WORK] = r.a;
    h.ram[PASSWORD_WORK + 1] = r.right(h.ram[PASSWORD_WORK + 1], r.carry);
}

// Listing: pair 4, BB7B
pub(super) fn events_bb7b(h: &mut Hardware, r: &mut Locals) {
    h.ram[HEALTH] = 0x00;
    r.a = h.ram[PASSWORD + 3];
    r.a = r.right(r.a, false);
    h.ram[HEALTH] = r.right(h.ram[HEALTH], r.carry);
    r.y = r.a;
    r.a = r.nz(h.table(tables::EVENTS_LEVEL, r.y as u16));
    h.ram[LEVEL] = r.a;
}

// Listing: pair 4, BB8E
pub(super) fn events_bb8e(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD + 9];
    r.carry = false;
    r.add(h.ram[PASSWORD + 5]);
    r.carry = false;
    r.add(h.ram[PASSWORD + 8]);
    r.carry = false;
    r.add(h.ram[PASSWORD + 1]);
    r.a = r.nz(r.a & 0x1f);
}

// Listing: pair 4, BBA0
pub(super) fn events_bba0(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD + 2];
    r.carry = false;
    r.add(h.ram[PASSWORD + 6]);
    r.carry = false;
    r.add(h.ram[PASSWORD + 3]);
    r.carry = false;
    r.add(h.ram[PASSWORD + 7]);
    r.carry = false;
    r.add(h.ram[PASSWORD + 9]);
    r.a = r.nz(r.a & 0x1f);
}

// Listing: pair 4, BBB6
pub(super) fn events_bbb6(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD + 9];
    r.a = r.a & 0x07;
    r.y = r.a;
    r.x = h.table(tables::EVENTS_SERVICE_11_VALUES, r.y as u16);
    r.y = 0x08;
    events_bbc1(h, r);
}

// Listing: pair 4, BBC1
pub(super) fn events_bbc1(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[COLLISION_GRID + r.y as usize];
        r.a = r.a | 0x20;
        r.carry = true;
        r.add(!h.table(tables::EVENTS_SERVICE_11_VALUES_2, r.x as u16));
        r.a = r.a & 0x1f;
        h.ram[PASSWORD + r.y as usize] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.y.wrapping_sub(1);
        if r.y < 128 {
            continue;
        }
        r.a = h.ram[COLLISION_GRID + 9];
        r.a = r.nz(r.a & 0x1f);
        h.ram[PASSWORD + 9] = r.a;
        return;
    }
}

// Listing: pair 4, BBDC
pub(super) fn events_service_11(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD + 9];
    r.a = r.a & 0x07;
    r.y = r.a;
    r.x = h.table(tables::EVENTS_SERVICE_11_VALUES, r.y as u16);
    r.y = 0x08;
    events_bbe7(h, r);
}

// Listing: pair 4, BBE7
pub(super) fn events_bbe7(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[PASSWORD + r.y as usize];
        r.carry = false;
        r.add(h.table(tables::EVENTS_SERVICE_11_VALUES_2, r.x as u16));
        r.a = r.a & 0x1f;
        h.ram[COLLISION_GRID + r.y as usize] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.y.wrapping_sub(1);
        if r.y < 128 {
            continue;
        }
        r.a = h.ram[PASSWORD + 9];
        r.a = r.nz(r.a & 0x1f);
        h.ram[COLLISION_GRID + 9] = r.a;
        return;
    }
}

// Listing: pair 4, BC00
pub(super) fn events_bc00(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[RANDOM_SEED];
    r.a = r.nz(r.a & 0x1f);
    h.ram[PASSWORD + 9] = r.a;
    events_bb8e(h, r);
    h.ram[PASSWORD] = r.a;
    events_bba0(h, r);
    h.ram[PASSWORD + 4] = r.a;
}

// Listing: pair 4, BC15
pub(super) fn events_bc15(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[LEVEL];
    r.a = h.table(tables::EVENTS_VALUES, r.x as u16);
    r.a = r.a & 0x0f;
    h.ram[PASSWORD + 3] = r.a;
    r.a = h.ram[HEALTH];
    r.a = r.left(r.a, false);
    h.ram[PASSWORD + 3] = r.left(h.ram[PASSWORD + 3], r.carry);
}

// Listing: pair 4, BC27
pub(super) fn events_bc27(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LIVES];
    r.push(h, r.a);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.a & 0x1f;
    h.ram[PASSWORD + 5] = r.a;
    r.a = h.ram[WEAPON];
    r.a = r.left(r.a, false);
    h.ram[PASSWORD + 7] = r.left(h.ram[PASSWORD + 7], r.carry);
    h.ram[PASSWORD + 7] = r.left(h.ram[PASSWORD + 7], false);
    h.ram[PASSWORD + 7] = r.left(h.ram[PASSWORD + 7], false);
    let v = r.pop(h);
    r.a = v;
    r.a = r.a & 0x03;
    r.a = r.a | h.ram[PASSWORD + 7];
    h.ram[PASSWORD + 7] = r.a;
    r.a = h.ram[SHIELD];
    r.a = r.left(r.a, false);
    h.ram[PASSWORD + 7] = r.left(h.ram[PASSWORD + 7], r.carry);
    r.a = h.ram[GRAVITY_ATTACK];
    r.a = r.left(r.a, false);
    h.ram[PASSWORD + 7] = r.left(h.ram[PASSWORD + 7], r.carry);
    r.resume(h)
}

// Listing: pair 4, BC57
pub(super) fn events_bc57(h: &mut Hardware, r: &mut Locals) -> u16 {
    events_bd7b(h, r);
    r.a = h.ram[PASSWORD_WORK + 2];
    h.ram[PASSWORD + 6] = r.a;
    r.a = r.a & 0x1f;
    h.ram[PASSWORD + 8] = r.a;
    r.a = h.ram[PASSWORD_WORK + 1];
    r.push(h, r.a);
    r.a = r.a & 0x7f;
    r.a = r.right(r.a, false);
    h.ram[PASSWORD + 6] = r.right(h.ram[PASSWORD + 6], r.carry);
    r.a = r.right(r.a, false);
    h.ram[PASSWORD + 1] = r.a;
    h.ram[PASSWORD + 6] = r.right(h.ram[PASSWORD + 6], r.carry);
    h.ram[PASSWORD + 6] = r.right(h.ram[PASSWORD + 6], false);
    h.ram[PASSWORD + 6] = r.right(h.ram[PASSWORD + 6], false);
    h.ram[PASSWORD + 6] = r.right(h.ram[PASSWORD + 6], false);
    r.a = h.ram[PASSWORD_WORK];
    r.a = r.a & 0x0f;
    h.ram[PASSWORD + 2] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.a = r.left(r.a, false);
    h.ram[PASSWORD + 2] = r.left(h.ram[PASSWORD + 2], r.carry);
    r.resume(h)
}

// Listing: pair 4, BC8D
pub(super) fn events_bc8d(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    r.x = 0x05;
    events_bc91(h, r);
}

// Listing: pair 4, BC91
pub(super) fn events_bc91(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        events_bc96(h, r);
        return;
    }
}

// Listing: pair 4, BC96
pub(super) fn events_bc96(h: &mut Hardware, r: &mut Locals) {
    loop {
        events_bd55(h, r);
        h.ram[SCORE_DIGITS + 5] = h.ram[SCORE_DIGITS + 5].wrapping_add(1);
        r.a = h.ram[PASSWORD_WORK + 2];
        r.carry = true;
        r.add(!0xa0);
        h.ram[PASSWORD_WORK + 2] = r.a;
        r.a = h.ram[PASSWORD_WORK + 1];
        r.add(!0x86);
        h.ram[PASSWORD_WORK + 1] = r.a;
        r.a = h.ram[PASSWORD_WORK];
        r.add(!0x01);
        h.ram[PASSWORD_WORK] = r.a;
        if r.carry {
            continue;
        }
        events_bd68(h, r);
        h.ram[SCORE_DIGITS + 5] = r.nz(h.ram[SCORE_DIGITS + 5].wrapping_sub(1));
        events_bcbb(h, r);
        return;
    }
}

// Listing: pair 4, BCBB
pub(super) fn events_bcbb(h: &mut Hardware, r: &mut Locals) {
    loop {
        events_bd55(h, r);
        h.ram[SCORE_DIGITS + 4] = h.ram[SCORE_DIGITS + 4].wrapping_add(1);
        r.a = h.ram[PASSWORD_WORK + 2];
        r.carry = true;
        r.add(!0x10);
        h.ram[PASSWORD_WORK + 2] = r.a;
        r.a = h.ram[PASSWORD_WORK + 1];
        r.add(!0x27);
        h.ram[PASSWORD_WORK + 1] = r.a;
        r.a = h.ram[PASSWORD_WORK];
        r.add(!0x00);
        h.ram[PASSWORD_WORK] = r.a;
        if r.carry {
            continue;
        }
        events_bd68(h, r);
        h.ram[SCORE_DIGITS + 4] = r.nz(h.ram[SCORE_DIGITS + 4].wrapping_sub(1));
        events_bce0(h, r);
        return;
    }
}

// Listing: pair 4, BCE0
pub(super) fn events_bce0(h: &mut Hardware, r: &mut Locals) {
    loop {
        events_bd55(h, r);
        h.ram[SCORE_DIGITS + 3] = h.ram[SCORE_DIGITS + 3].wrapping_add(1);
        r.a = h.ram[PASSWORD_WORK + 2];
        r.carry = true;
        r.add(!0xe8);
        h.ram[PASSWORD_WORK + 2] = r.a;
        r.a = h.ram[PASSWORD_WORK + 1];
        r.add(!0x03);
        h.ram[PASSWORD_WORK + 1] = r.a;
        r.a = h.ram[PASSWORD_WORK];
        r.add(!0x00);
        h.ram[PASSWORD_WORK] = r.a;
        if r.carry {
            continue;
        }
        events_bd68(h, r);
        h.ram[SCORE_DIGITS + 3] = r.nz(h.ram[SCORE_DIGITS + 3].wrapping_sub(1));
        events_bd05(h, r);
        return;
    }
}

// Listing: pair 4, BD05
pub(super) fn events_bd05(h: &mut Hardware, r: &mut Locals) {
    loop {
        events_bd55(h, r);
        h.ram[SCORE_DIGITS + 2] = h.ram[SCORE_DIGITS + 2].wrapping_add(1);
        r.a = h.ram[PASSWORD_WORK + 2];
        r.carry = true;
        r.add(!0x64);
        h.ram[PASSWORD_WORK + 2] = r.a;
        r.a = h.ram[PASSWORD_WORK + 1];
        r.add(!0x00);
        h.ram[PASSWORD_WORK + 1] = r.a;
        r.a = h.ram[PASSWORD_WORK];
        r.add(!0x00);
        h.ram[PASSWORD_WORK] = r.a;
        if r.carry {
            continue;
        }
        events_bd68(h, r);
        h.ram[SCORE_DIGITS + 2] = r.nz(h.ram[SCORE_DIGITS + 2].wrapping_sub(1));
        events_bd2a(h, r);
        return;
    }
}

// Listing: pair 4, BD2A
pub(super) fn events_bd2a(h: &mut Hardware, r: &mut Locals) {
    loop {
        events_bd55(h, r);
        h.ram[SCORE_DIGITS + 1] = h.ram[SCORE_DIGITS + 1].wrapping_add(1);
        r.a = h.ram[PASSWORD_WORK + 2];
        r.carry = true;
        r.add(!0x0a);
        h.ram[PASSWORD_WORK + 2] = r.a;
        r.a = h.ram[PASSWORD_WORK + 1];
        r.add(!0x00);
        h.ram[PASSWORD_WORK + 1] = r.a;
        r.a = h.ram[PASSWORD_WORK];
        r.add(!0x00);
        h.ram[PASSWORD_WORK] = r.a;
        if r.carry {
            continue;
        }
        events_bd68(h, r);
        h.ram[SCORE_DIGITS + 1] = h.ram[SCORE_DIGITS + 1].wrapping_sub(1);
        r.a = r.nz(h.ram[PASSWORD_WORK + 2]);
        h.ram[SCORE_DIGITS] = r.a;
        return;
    }
}

// Listing: pair 4, BD55
pub(super) fn events_bd55(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD_WORK];
    h.ram[PASSWORD_SCORE] = r.a;
    r.a = h.ram[PASSWORD_WORK + 1];
    h.ram[PASSWORD_SCORE + 1] = r.a;
    r.a = r.nz(h.ram[PASSWORD_WORK + 2]);
    h.ram[PASSWORD_SCORE + 2] = r.a;
}

// Listing: pair 4, BD68
pub(super) fn events_bd68(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD_SCORE];
    h.ram[PASSWORD_WORK] = r.a;
    r.a = h.ram[PASSWORD_SCORE + 1];
    h.ram[PASSWORD_WORK + 1] = r.a;
    r.a = r.nz(h.ram[PASSWORD_SCORE + 2]);
    h.ram[PASSWORD_WORK + 2] = r.a;
}

// Listing: pair 4, BD7B
pub(super) fn events_bd7b(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCORE_DIGITS + 5];
    if r.x == 0 {
        events_bd9b(h, r);
        return;
    }
    events_bd7f(h, r);
}

// Listing: pair 4, BD7F
pub(super) fn events_bd7f(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[PASSWORD_WORK + 2];
        r.carry = false;
        r.add(0xa0);
        h.ram[PASSWORD_WORK + 2] = r.a;
        r.a = h.ram[PASSWORD_WORK + 1];
        r.add(0x86);
        h.ram[PASSWORD_WORK + 1] = r.a;
        r.a = h.ram[PASSWORD_WORK];
        r.add(0x01);
        h.ram[PASSWORD_WORK] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        events_bd9b(h, r);
        return;
    }
}

// Listing: pair 4, BD9B
pub(super) fn events_bd9b(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCORE_DIGITS + 4];
    if r.x == 0 {
        events_bdb8(h, r);
        return;
    }
    events_bd9f(h, r);
}

// Listing: pair 4, BD9F
pub(super) fn events_bd9f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD_WORK + 2];
    r.carry = false;
    r.add(0x10);
    h.ram[PASSWORD_WORK + 2] = r.a;
    r.a = h.ram[PASSWORD_WORK + 1];
    r.add(0x27);
    h.ram[PASSWORD_WORK + 1] = r.a;
    if !r.carry {
        events_bdb5(h, r);
        return;
    }
    h.ram[PASSWORD_WORK] = h.ram[PASSWORD_WORK].wrapping_add(1);
    events_bdb5(h, r);
}

// Listing: pair 4, BDB5
pub(super) fn events_bdb5(h: &mut Hardware, r: &mut Locals) {
    r.x = r.x.wrapping_sub(1);
    if r.x != 0 {
        events_bd9f(h, r);
        return;
    }
    events_bdb8(h, r);
}

// Listing: pair 4, BDB8
pub(super) fn events_bdb8(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCORE_DIGITS + 3];
    if r.x == 0 {
        events_bdd5(h, r);
        return;
    }
    events_bdbc(h, r);
}

// Listing: pair 4, BDBC
pub(super) fn events_bdbc(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD_WORK + 2];
    r.carry = false;
    r.add(0xe8);
    h.ram[PASSWORD_WORK + 2] = r.a;
    r.a = h.ram[PASSWORD_WORK + 1];
    r.add(0x03);
    h.ram[PASSWORD_WORK + 1] = r.a;
    if !r.carry {
        events_bdd2(h, r);
        return;
    }
    h.ram[PASSWORD_WORK] = h.ram[PASSWORD_WORK].wrapping_add(1);
    events_bdd2(h, r);
}

// Listing: pair 4, BDD2
pub(super) fn events_bdd2(h: &mut Hardware, r: &mut Locals) {
    r.x = r.x.wrapping_sub(1);
    if r.x != 0 {
        events_bdbc(h, r);
        return;
    }
    events_bdd5(h, r);
}

// Listing: pair 4, BDD5
pub(super) fn events_bdd5(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCORE_DIGITS + 2];
    if r.x == 0 {
        events_bdef(h, r);
        return;
    }
    events_bdd9(h, r);
}

// Listing: pair 4, BDD9
pub(super) fn events_bdd9(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD_WORK + 2];
    r.carry = false;
    r.add(0x64);
    h.ram[PASSWORD_WORK + 2] = r.a;
    if !r.carry {
        events_bdec(h, r);
        return;
    }
    h.ram[PASSWORD_WORK + 1] = r.nz(h.ram[PASSWORD_WORK + 1].wrapping_add(1));
    if !r.zero {
        events_bdec(h, r);
        return;
    }
    h.ram[PASSWORD_WORK] = h.ram[PASSWORD_WORK].wrapping_add(1);
    events_bdec(h, r);
}

// Listing: pair 4, BDEC
pub(super) fn events_bdec(h: &mut Hardware, r: &mut Locals) {
    r.x = r.x.wrapping_sub(1);
    if r.x != 0 {
        events_bdd9(h, r);
        return;
    }
    events_bdef(h, r);
}

// Listing: pair 4, BDEF
pub(super) fn events_bdef(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCORE_DIGITS + 1];
    if r.x == 0 {
        events_be09(h, r);
        return;
    }
    events_bdf3(h, r);
}

// Listing: pair 4, BDF3
pub(super) fn events_bdf3(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PASSWORD_WORK + 2];
    r.carry = false;
    r.add(0x0a);
    h.ram[PASSWORD_WORK + 2] = r.a;
    if !r.carry {
        events_be06(h, r);
        return;
    }
    h.ram[PASSWORD_WORK + 1] = r.nz(h.ram[PASSWORD_WORK + 1].wrapping_add(1));
    if !r.zero {
        events_be06(h, r);
        return;
    }
    h.ram[PASSWORD_WORK] = h.ram[PASSWORD_WORK].wrapping_add(1);
    events_be06(h, r);
}

// Listing: pair 4, BE06
pub(super) fn events_be06(h: &mut Hardware, r: &mut Locals) {
    r.x = r.x.wrapping_sub(1);
    if r.x != 0 {
        events_bdf3(h, r);
        return;
    }
    events_be09(h, r);
}

// Listing: pair 4, BE09
pub(super) fn events_be09(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SCORE_DIGITS];
    r.carry = false;
    r.add(h.ram[PASSWORD_WORK + 2]);
    h.ram[PASSWORD_WORK + 2] = r.a;
    if !r.carry {
        events_be1c(h, r);
        return;
    }
    h.ram[PASSWORD_WORK + 1] = r.nz(h.ram[PASSWORD_WORK + 1].wrapping_add(1));
    if !r.zero {
        events_be1c(h, r);
        return;
    }
    h.ram[PASSWORD_WORK] = r.nz(h.ram[PASSWORD_WORK].wrapping_add(1));
    events_be1c(h, r);
}

// Listing: pair 4, BE1C
pub(super) fn events_be1c(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 4, BE1D
pub(super) fn events_be1d(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x0f;
    r.a = 0x00;
    events_be21(h, r);
}

// Listing: pair 4, BE21
pub(super) fn events_be21(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[PASSWORD + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}
