use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::COMMON_CC5B => common_cc5b(h, r),
        at::COMMON_CC60 => {
            common_cc60(h, r);
            r.resume(h)
        }
        at::COMMON_CCA6 => common_cca6(h, r),
        at::COMMON_CCB6 => common_ccb6(h, r),
        at::COMMON_CCC4 => common_ccc4(h, r),
        at::COMMON_CCD6 => common_ccd6(h, r),
        at::COMMON_CCFF => common_ccff(h, r),
        at::COMMON_CD02 => common_cd02(h, r),
        at::COMMON_CD09 => common_cd09(h, r),
        at::COMMON_CD32 => common_cd32(h, r),
        at::COMMON_CD39 => common_cd39(h, r),
        at::COMMON_CE45 => common_ce45(h, r),
        at::COMMON_CE4B => common_ce4b(h, r),
        at::COMMON_CE4E => common_ce4e(h, r),
        at::COMMON_CE58 => common_ce58(h, r),
        at::COMMON_CE60 => common_ce60(h, r),
        at::COMMON_CE6B => common_ce6b(h, r),
        at::COMMON_CE72 => common_ce72(h, r),
        at::COMMON_CE7F => common_ce7f(h, r),
        at::COMMON_CE9E => common_ce9e(h, r),
        at::COMMON_CEA5 => common_cea5(h, r),
        at::COMMON_CEA8 => common_cea8(h, r),
        at::COMMON_CEC9 => {
            common_cec9(h, r);
            r.resume(h)
        }
        at::COMMON_CECE => common_cece(h, r),
        at::COMMON_CEE1 => common_cee1(h, r),
        at::COMMON_CEE2 => common_cee2(h, r),
        at::COMMON_CEE5 => common_cee5(h, r),
        at::COMMON_CEEC => common_ceec(h, r),
        at::COMMON_CEF8 => common_cef8(h, r),
        at::COMMON_CF04 => common_cf04(h, r),
        at::COMMON_CF2C => {
            common_cf2c(h, r);
            r.resume(h)
        }
        at::COMMON_CF2E => common_cf2e(h, r),
        at::COMMON_D2AF => common_d2af(h, r),
        at::COMMON_D2B7 => common_d2b7(h, r),
        at::COMMON_D2FF => common_d2ff(h, r),
        at::COMMON_D32B => common_d32b(h, r),
        at::COMMON_D33E => common_d33e(h, r),
        at::COMMON_D358 => common_d358(h, r),
        at::COMMON_D35A => common_d35a(h, r),
        at::COMMON_D36D => common_d36d(h, r),
        at::COMMON_D39C => common_d39c(h, r),
        at::COMMON_D3C6 => common_d3c6(h, r),
        at::COMMON_D3E7 => common_d3e7(h, r),
        at::COMMON_D3ED => common_d3ed(h, r),
        at::COMMON_D3FD => common_d3fd(h, r),
        at::COMMON_D427 => common_d427(h, r),
        at::COMMON_D42D => common_d42d(h, r),
        at::COMMON_D43B => common_d43b(h, r),
        at::COMMON_D49F => {
            common_d49f(h, r);
            r.resume(h)
        }
        at::COMMON_D4A1 => {
            common_d4a1(h, r);
            r.resume(h)
        }
        at::COMMON_D4AD => {
            common_d4ad(h, r);
            r.resume(h)
        }
        at::COMMON_D4B4 => {
            common_d4b4(h, r);
            r.resume(h)
        }
        at::COMMON_D4CC => {
            common_d4cc(h, r);
            r.resume(h)
        }
        at::COMMON_D595 => {
            common_d595(h, r);
            r.resume(h)
        }
        at::COMMON_D5A9 => {
            common_d5a9(h, r);
            r.resume(h)
        }
        at::FINISH_VRAM_QUEUE => {
            finish_vram_queue(h, r);
            r.resume(h)
        }
        at::SUPPRESS_VIDEO => {
            suppress_video(h, r);
            r.resume(h)
        }
        at::DISABLE_RENDERING => {
            disable_rendering(h, r);
            r.resume(h)
        }
        at::COMMON_D621 => {
            common_d621(h, r);
            r.resume(h)
        }
        at::COMMON_D625 => {
            common_d625(h, r);
            r.resume(h)
        }
        at::SET_MAPPER_REGISTER => {
            set_mapper_register(h, r);
            r.resume(h)
        }
        at::WRITE_MAPPER_REGISTER => {
            write_mapper_register(h, r);
            r.resume(h)
        }
        at::COMMON_DA71 => {
            common_da71(h, r);
            r.resume(h)
        }
        at::COMMON_DA77 => {
            common_da77(h, r);
            r.resume(h)
        }
        at::COMMON_DA7D => {
            common_da7d(h, r);
            r.resume(h)
        }
        at::COMMON_DA80 => {
            common_da80(h, r);
            r.resume(h)
        }
        at::COMMON_DA86 => {
            common_da86(h, r);
            r.resume(h)
        }
        at::COMMON_DA8C => {
            common_da8c(h, r);
            r.resume(h)
        }
        at::COMMON_DCF7 => common_dcf7(h, r),
        at::COMMON_DCFF => common_dcff(h, r),
        at::COMMON_DD02 => common_dd02(h, r),
        at::COMMON_E2C4 => {
            common_e2c4(h, r);
            r.resume(h)
        }
        at::COMMON_E2D8 => {
            common_e2d8(h, r);
            r.resume(h)
        }
        at::COMMON_E2E6 => {
            common_e2e6(h, r);
            r.resume(h)
        }
        at::COMMON_E2E7 => {
            common_e2e7(h, r);
            r.resume(h)
        }
        at::COMMON_E2FF => {
            common_e2ff(h, r);
            r.resume(h)
        }
        at::COMMON_E309 => {
            common_e309(h, r);
            r.resume(h)
        }
        at::COMMON_E323 => {
            common_e323(h, r);
            r.resume(h)
        }
        at::COMMON_E32A => {
            common_e32a(h, r);
            r.resume(h)
        }
        at::PICKUP_00 => {
            pickup_00(h, r);
            r.resume(h)
        }
        at::PICKUP_01 => {
            pickup_01(h, r);
            r.resume(h)
        }
        at::COMMON_E7E1 => {
            common_e7e1(h, r);
            r.resume(h)
        }
        at::PICKUP_02 => {
            pickup_02(h, r);
            r.resume(h)
        }
        at::PICKUP_03 => {
            pickup_03(h, r);
            r.resume(h)
        }
        at::COMMON_E81A => {
            common_e81a(h, r);
            r.resume(h)
        }
        at::COMMON_E82B => {
            common_e82b(h, r);
            r.resume(h)
        }
        at::PICKUP_04 => pickup_04(h, r),
        at::COMMON_E840 => common_e840(h, r),
        at::COMMON_E843 => common_e843(h, r),
        at::PICKUP_05 => {
            pickup_05(h, r);
            r.resume(h)
        }
        at::COMMON_E858 => {
            common_e858(h, r);
            r.resume(h)
        }
        at::PICKUP_06 => {
            pickup_06(h, r);
            r.resume(h)
        }
        at::PICKUP_07 => {
            pickup_07(h, r);
            r.resume(h)
        }
        at::PICKUP_08 => {
            pickup_08(h, r);
            r.resume(h)
        }
        at::COMMON_E88F => {
            common_e88f(h, r);
            r.resume(h)
        }
        at::COMMON_E8B3 => {
            common_e8b3(h, r);
            r.resume(h)
        }
        at::PICKUP_09 => {
            pickup_09(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_08 => {
            special_draw_handlers_08(h, r);
            r.resume(h)
        }
        at::COMMON_EC26 => {
            common_ec26(h, r);
            r.resume(h)
        }
        at::COMMON_EC68 => {
            common_ec68(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_07 => special_draw_handlers_07(h, r),
        at::COMMON_ECFC => {
            common_ecfc(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_06 => {
            special_draw_handlers_06(h, r);
            r.resume(h)
        }
        at::COMMON_EDEB => {
            common_edeb(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_05 => {
            special_draw_handlers_05(h, r);
            r.resume(h)
        }
        at::COMMON_EE61 => {
            common_ee61(h, r);
            r.resume(h)
        }
        at::COMMON_EEAE => common_eeae(h, r),
        at::COMMON_EEDB => {
            common_eedb(h, r);
            r.resume(h)
        }
        at::COMMON_EF6C => {
            common_ef6c(h, r);
            r.resume(h)
        }
        at::COMMON_EF8B => {
            common_ef8b(h, r);
            r.resume(h)
        }
        at::COMMON_EF9F => {
            common_ef9f(h, r);
            r.resume(h)
        }
        at::COMMON_EFA4 => {
            common_efa4(h, r);
            r.resume(h)
        }
        at::COMMON_EFB2 => {
            common_efb2(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_02 => {
            special_draw_handlers_02(h, r);
            r.resume(h)
        }
        at::COMMON_F0AC => {
            common_f0ac(h, r);
            r.resume(h)
        }
        at::COMMON_F0B2 => {
            common_f0b2(h, r);
            r.resume(h)
        }
        at::COMMON_F0BF => {
            common_f0bf(h, r);
            r.resume(h)
        }
        at::COMMON_F0DC => {
            common_f0dc(h, r);
            r.resume(h)
        }
        at::COMMON_F0DE => {
            common_f0de(h, r);
            r.resume(h)
        }
        at::COMMON_F115 => {
            common_f115(h, r);
            r.resume(h)
        }
        at::COMMON_F147 => {
            common_f147(h, r);
            r.resume(h)
        }
        at::COMMON_F168 => {
            common_f168(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_04 => {
            special_draw_handlers_04(h, r);
            r.resume(h)
        }
        at::COMMON_F1B4 => {
            common_f1b4(h, r);
            r.resume(h)
        }
        at::SPECIAL_DRAW_HANDLERS_01 => {
            special_draw_handlers_01(h, r);
            r.resume(h)
        }
        at::COMMON_F1F3 => {
            common_f1f3(h, r);
            r.resume(h)
        }
        at::COMMON_F239 => {
            common_f239(h, r);
            r.resume(h)
        }
        at::COMMON_F23E => {
            common_f23e(h, r);
            r.resume(h)
        }
        at::COMMON_F274 => {
            common_f274(h, r);
            r.resume(h)
        }
        at::COMMON_F27C => {
            common_f27c(h, r);
            r.resume(h)
        }
        at::COMMON_F27E => {
            common_f27e(h, r);
            r.resume(h)
        }
        at::COMMON_F8E1 => {
            common_f8e1(h, r);
            r.resume(h)
        }
        at::API_FILL_NAMETABLE_BANKED => api_fill_nametable_banked(h, r),
        at::API_DIVIDE_BANKED => api_divide_banked(h, r),
        at::API_MULTIPLY_BANKED => api_multiply_banked(h, r),
        at::API_DECIMAL_BANKED => api_decimal_banked(h, r),
        at::API_PROCESS_VRAM_QUEUE => api_process_vram_queue(h, r),
        at::API_FINISH_VRAM_QUEUE => {
            api_finish_vram_queue(h, r);
            r.resume(h)
        }
        at::API_QUEUE_PALETTE => api_queue_palette(h, r),
        at::API_APPLY_SCROLL => api_apply_scroll(h, r),
        at::API_FF18 => api_ff18(h, r),
        at::API_SUPPRESS_VIDEO => {
            api_suppress_video(h, r);
            r.resume(h)
        }
        _ => at::NOWHERE,
    }
}

// Listing: pair 7, CC5B
pub(super) fn common_cc5b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x03);
    r.save_return(h, at::COMMON_CC60);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, CC60
pub(super) fn common_cc60(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    h.ram[HANDLER_PTR + 1] = r.y;
    r.a = h.ram[LEVEL];
    r.a = r.left(r.a, false);
    h.ram[HANDLER_PTR + 1] = r.left(h.ram[HANDLER_PTR + 1], r.carry);
    r.a = r.left(r.a, false);
    h.ram[HANDLER_PTR + 1] = r.left(h.ram[HANDLER_PTR + 1], r.carry);
    r.a = r.left(r.a, false);
    h.ram[HANDLER_PTR + 1] = r.left(h.ram[HANDLER_PTR + 1], r.carry);
    h.ram[HANDLER_PTR] = r.a;
    r.carry = false;
    r.add(h.table(tables::STAGE_OBJECTS_ROOT, 0));
    h.ram[HANDLER_PTR] = r.a;
    r.a = h.ram[HANDLER_PTR + 1];
    r.add(h.table(tables::STAGE_OBJECTS_ROOT, 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[SPRITE_DEF_PTR] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[SPRITE_DEF_PTR + 1] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[SEQUENCE_PTR] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[SEQUENCE_PTR + 1] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[TILE_LIST_PTR] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = r.nz(h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16)));
    h.ram[TILE_LIST_PTR + 1] = r.a;
}

// Listing: pair 7, CCA6
pub(super) fn common_cca6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[CAMERA_COLUMN];
    r.push(h, r.a);
    r.a = h.ram[PATH_COLUMN];
    h.ram[CAMERA_COLUMN] = r.a;
    r.a = 0x02;
    r.x = r.nz(r.a);
    r.save_return(h, at::COMMON_CCB6);
    at::CALL_BANKED
}

// Listing: pair 7, CCB6
pub(super) fn common_ccb6(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[CAMERA_COLUMN] = r.a;
    r.a = h.ram[ACTIVE_GROUP];
    r.push(h, r.a);
    r.a = r.nz(h.ram[STREAM_COLUMN]);
    r.push(h, r.a);
    r.save_return(h, at::COMMON_CCC4);
    at::COMMON_CC5B
}

// Listing: pair 7, CCC4
pub(super) fn common_ccc4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x80;
    h.ram[SKIP_ENEMIES] = r.a;
    r.y = h.ram[PATH_LAST_COLUMN];
    h.ram[STREAM_COLUMN] = r.y;
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    if r.zero {
        return common_cd02(h, r);
    }
    r.save_return(h, at::COMMON_CCD6);
    at::COMMON_CE60
}

// Listing: pair 7, CCD6
pub(super) fn common_ccd6(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return common_cd02(h, r);
    }
    r.x = h.ram[PARENT_SLOT];
    r.y = h.ram[OBJ_YLO + r.x as usize];
    r.a = h.table(tables::COMMON_Y, r.y as u16);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::COMMON_ROW, r.y as u16);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.table(tables::COMMON_X, r.y as u16);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.table(tables::COMMON_SCREEN, r.y as u16);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.a = 0x01;
    r.x = r.nz(0x02);
    r.save_return(h, at::COMMON_CCFF);
    at::CALL_BANKED
}

// Listing: pair 7, CCFF
pub(super) fn common_ccff(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[PATH_LAST_COLUMN];
    common_cd02(h, r)
}

// Listing: pair 7, CD02
pub(super) fn common_cd02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.read(h.ptr(SEQUENCE_PTR).wrapping_add(r.y as u16)));
    if r.zero {
        return common_cd32(h, r);
    }
    r.save_return(h, at::COMMON_CD09);
    at::COMMON_CEE1
}

// Listing: pair 7, CD09
pub(super) fn common_cd09(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return common_cd32(h, r);
    }
    r.x = h.ram[PARENT_SLOT];
    r.y = h.ram[OBJ_YLO + r.x as usize];
    r.a = h.table(tables::COMMON_Y, r.y as u16);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::COMMON_ROW, r.y as u16);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.table(tables::COMMON_X, r.y as u16);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.table(tables::COMMON_SCREEN, r.y as u16);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.a = 0x01;
    r.x = r.nz(0x02);
    r.save_return(h, at::COMMON_CD32);
    at::CALL_BANKED
}

// Listing: pair 7, CD32
pub(super) fn common_cd32(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[STREAM_COLUMN] = r.a;
    r.save_return(h, at::COMMON_CD39);
    at::QUEUE_PALETTE
}

// Listing: pair 7, CD39
pub(super) fn common_cd39(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, CE45
pub(super) fn common_ce45(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x02;
    r.x = r.nz(r.a);
    r.save_return(h, at::COMMON_CE4B);
    at::CALL_BANKED
}

// Listing: pair 7, CE4B
pub(super) fn common_ce4b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::COMMON_CE4E);
    at::COMMON_CC5B
}

// Listing: pair 7, CE4E
pub(super) fn common_ce4e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[STREAM_COLUMN];
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    if r.zero {
        return common_ce58(h, r);
    }
    r.save_return(h, at::COMMON_CE58);
    at::COMMON_CE60
}

// Listing: pair 7, CE58
pub(super) fn common_ce58(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.read(h.ptr(SEQUENCE_PTR).wrapping_add(r.y as u16)));
    if r.zero {
        return r.resume(h);
    }
    r.push(h, r.a);
    r.a = r.y;
    r.a = r.nz(r.a | 0x80);
    h.ram[WORK5F] = r.a;
    common_d49f(h, r);
    if !r.carry {
        return common_cf2e(h, r);
    }
    if r.carry {
        return common_cee2(h, r);
    }
    common_cee1(h, r)
}

// Listing: pair 7, CE60
pub(super) fn common_ce60(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.push(h, r.a);
    h.ram[WORK5F] = r.y;
    common_d49f(h, r);
    if !r.carry {
        return common_cece(h, r);
    }
    r.save_return(h, at::COMMON_CE6B);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 7, CE6B
pub(super) fn common_ce6b(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return common_cece(h, r);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::COMMON_CE72);
    at::COMMON_D45E
}

// Listing: pair 7, CE72
pub(super) fn common_ce72(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    if !r.negative {
        return common_cea5(h, r);
    }
    r.push(h, r.a);
    r.a = r.a & 0x0f;
    if r.a < 0x08 {
        return common_ce7f(h, r);
    }
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    common_ce7f(h, r)
}

// Listing: pair 7, CE7F
pub(super) fn common_ce7f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.a & 0x07;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    r.a = 0x24;
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.a = r.a & 0xf0;
    if r.a != 0x90 {
        return common_ce9e(h, r);
    }
    h.ram[OBJ_TYPE + r.x as usize] = 0x68;
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.carry = false;
    r.add(0x02);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    common_ce9e(h, r)
}

// Listing: pair 7, CE9E
pub(super) fn common_ce9e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[ANIMATING + r.x as usize] = r.a;
    if r.zero {
        return common_cea8(h, r);
    }
    common_cea5(h, r)
}

// Listing: pair 7, CEA5
pub(super) fn common_cea5(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    common_cea8(h, r)
}

// Listing: pair 7, CEA8
pub(super) fn common_cea8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.read(h.ptr(SPRITE_DEF_PTR).wrapping_add(r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[STREAM_COLUMN];
    h.ram[CONTACT + r.x as usize] = r.a;
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::COMMON_CEC9);
    at::COMMON_D2AF
}

// Listing: pair 7, CEC9
pub(super) fn common_cec9(h: &mut Hardware, r: &mut Locals) {
    r.y = r.nz(h.ram[STREAM_COLUMN]);
    r.carry = true;
}

// Listing: pair 7, CECE
pub(super) fn common_cece(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.nz(h.ram[STREAM_COLUMN]);
    r.carry = false;
    r.resume(h)
}

// Listing: pair 7, CEE1
pub(super) fn common_cee1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.push(h, r.a);
    common_cee2(h, r)
}

// Listing: pair 7, CEE2
pub(super) fn common_cee2(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::COMMON_CEE5);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 7, CEE5
pub(super) fn common_cee5(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return common_cf2e(h, r);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::COMMON_CEEC);
    at::COMMON_D45E
}

// Listing: pair 7, CEEC
pub(super) fn common_ceec(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    if !r.negative {
        return common_cf04(h, r);
    }
    r.a = r.a & 0x0f;
    if r.a < 0x08 {
        return common_cef8(h, r);
    }
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    common_cef8(h, r)
}

// Listing: pair 7, CEF8
pub(super) fn common_cef8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.a & 0x07;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    h.ram[ANIMATING + r.x as usize] = 0x00;
    r.a = 0x24;
    common_cf04(h, r)
}

// Listing: pair 7, CF04
pub(super) fn common_cf04(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.a = h.read(h.ptr(TILE_LIST_PTR).wrapping_add(r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[STREAM_COLUMN];
    r.a = r.a | 0x80;
    h.ram[CONTACT + r.x as usize] = r.a;
    r.a = r.a & 0x7f;
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    r.a = r.left(r.a, false);
    h.ram[OBJ_XHI + r.x as usize] = r.left(h.ram[OBJ_XHI + r.x as usize], r.carry);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::COMMON_CF2C);
    at::COMMON_D2AF
}

// Listing: pair 7, CF2C
pub(super) fn common_cf2c(h: &mut Hardware, r: &mut Locals) {
    r.carry = true;
}

// Listing: pair 7, CF2E
pub(super) fn common_cf2e(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    r.carry = false;
    r.resume(h)
}

// Listing: pair 7, D2AF
pub(super) fn common_d2af(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[ACTIVE_GROUP];
    r.push(h, r.a);
    r.a = r.nz(0x06);
    r.save_return(h, at::COMMON_D2B7);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, D2B7
pub(super) fn common_d2b7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::SPRITES_ROOT, 0);
    h.ram[HANDLER_PTR] = r.a;
    r.a = h.table(tables::SPRITES_ROOT, 1);
    h.ram[HANDLER_PTR + 1] = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[ATTRIBUTE_PTR] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
    h.ram[ATTRIBUTE_PTR + 1] = r.a;
    r.y = 0x00;
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = r.a & 0x03;
    h.ram[FLIP_ATTRIBUTES] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    h.ram[SPRITE_ATTRIBUTES] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    h.ram[HEALTH + r.x as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    h.ram[OBJ_VARIANT + r.x as usize] = r.a;
    r.x = h.ram[OBJECT_SLOT];
    h.ram[PARENT_SLOT] = r.x;
    r.a = 0x00;
    r.x = r.nz(0x03);
    r.save_return(h, at::COMMON_D2FF);
    at::CALL_BANKED
}

// Listing: pair 7, D2FF
pub(super) fn common_d2ff(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    h.ram[HANDLER_PTR + 1] = 0x00;
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    h.ram[HANDLER_PTR + 1] = r.left(h.ram[HANDLER_PTR + 1], r.carry);
    r.a = r.left(r.a, false);
    h.ram[HANDLER_PTR + 1] = r.left(h.ram[HANDLER_PTR + 1], r.carry);
    r.carry = false;
    r.add(h.table(tables::OBJECT_PALETTES_ROOT, 0));
    h.ram[HANDLER_PTR] = r.a;
    r.a = h.ram[HANDLER_PTR + 1];
    r.add(h.table(tables::OBJECT_PALETTES_ROOT, 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    r.a = h.ram[FLIP_ATTRIBUTES];
    r.a = r.a & 0x03;
    if r.a < 0x02 {
        return common_d33e(h, r);
    }
    r.a = r.a ^ 0x03;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.y = 0x00;
    common_d32b(h, r)
}

// Listing: pair 7, D32B
pub(super) fn common_d32b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.y = r.y.wrapping_add(1);
        r.x = r.x.wrapping_add(1);
        if r.y != 0x04 {
            continue;
        }
        r.x = r.x.wrapping_sub(1);
        r.a = h.ram[BACKDROP_COLOR];
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        return common_d33e(h, r);
    }
}

// Listing: pair 7, D33E
pub(super) fn common_d33e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SPRITE_ATTRIBUTES];
    r.compare(r.a, 0x02);
    if !r.carry {
        return common_d36d(h, r);
    }
    r.compare(r.a, h.ram[FLIP_ATTRIBUTES]);
    if r.zero {
        return common_d36d(h, r);
    }
    r.a = r.a ^ 0x03;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.ram[HANDLER_PTR];
    r.carry = false;
    r.add(0x04);
    h.ram[HANDLER_PTR] = r.a;
    if !r.carry {
        return common_d358(h, r);
    }
    h.ram[HANDLER_PTR + 1] = h.ram[HANDLER_PTR + 1].wrapping_add(1);
    common_d358(h, r)
}

// Listing: pair 7, D358
pub(super) fn common_d358(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    common_d35a(h, r)
}

// Listing: pair 7, D35A
pub(super) fn common_d35a(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.read(h.ptr(HANDLER_PTR).wrapping_add(r.y as u16));
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.y = r.y.wrapping_add(1);
        r.x = r.x.wrapping_add(1);
        r.compare(r.y, 0x04);
        if !r.zero {
            continue;
        }
        r.x = r.x.wrapping_sub(1);
        r.a = h.ram[BACKDROP_COLOR];
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        return common_d36d(h, r);
    }
}

// Listing: pair 7, D36D
pub(super) fn common_d36d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if h.ram[SKIP_ENEMIES] >= 128 {
        return common_d3e7(h, r);
    }
    if h.ram[COLLISION_FLAGS + r.x as usize] < 128 {
        return common_d3e7(h, r);
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    h.ram[WORK5F] = r.a;
    if h.ram[OBJ_RENDER_FLAGS + r.x as usize] >= 128 {
        r.a = h.ram[WORK5F];
        r.carry = true;
        r.add(!0x01);
        if r.carry {
            return common_d3c6(h, r);
        }
        r.a = 0xef;
        return common_d3c6(h, r);
    }
    r.y = 0x5e;
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    r.carry = false;
    r.add(h.ram[WORK5F]);
    h.ram[WORK5F] = r.a;
    r.y = 0x60;
    r.a = h.read(h.ptr(ATTRIBUTE_PTR).wrapping_add(r.y as u16));
    r.carry = false;
    r.add(h.ram[WORK5F]);
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0xf0);
    if !r.carry {
        return common_d39c(h, r);
    }
    r.add(!0xf0);
    common_d39c(h, r)
}

// Listing: pair 7, D39C
pub(super) fn common_d39c(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK5F] = r.a;
    r.a = r.a & 0xf0;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    h.ram[WORK61] = r.a;
    r.y = h.ram[STREAM_COLUMN];
    r.a = h.table(tables::GRID_COLUMNS, r.y as u16);
    r.y = h.ram[WORK61];
    r.carry = false;
    r.add(h.table(tables::GRID_STARTS, r.y as u16));
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = h.table(tables::GRID_STARTS, r.y as u16 + 1);
    r.add(0x03);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    r.y = 0x00;
    common_d3ed(h, r)
}

// Listing: pair 7, D3C6
pub(super) fn common_d3c6(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK5F] = r.a;
    r.a = r.a & 0xf0;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    h.ram[WORK61] = r.a;
    r.y = h.ram[STREAM_COLUMN];
    r.a = h.table(tables::GRID_COLUMNS, r.y as u16);
    r.y = h.ram[WORK61];
    r.carry = false;
    r.add(h.table(tables::GRID_STARTS, r.y as u16));
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = h.table(tables::GRID_STARTS, r.y as u16 + 1);
    r.add(0x03);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    r.y = 0x00;
    common_d42d(h, r)
}

// Listing: pair 7, D3E7
pub(super) fn common_d3e7(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, D3ED
pub(super) fn common_d3ed(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)));
    if r.negative {
        common_d4b4(h, r);
        return common_d427(h, r);
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(0x10);
    r.compare(r.a, 0xf0);
    if !r.carry {
        return common_d3fd(h, r);
    }
    r.add(!0xf0);
    common_d3fd(h, r)
}

// Listing: pair 7, D3FD
pub(super) fn common_d3fd(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[COLLISION_CELL_PTR];
    r.carry = false;
    r.add(0x14);
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = h.ram[COLLISION_CELL_PTR + 1];
    r.add(0x00);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    r.compare(r.a, 0x04);
    if !r.carry {
        return at::COMMON_D3ED;
    }
    r.a = h.ram[COLLISION_CELL_PTR];
    r.compare(r.a, 0x2c);
    if !r.carry {
        return at::COMMON_D3ED;
    }
    r.add(!0x2c);
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = h.ram[COLLISION_CELL_PTR + 1];
    r.add(!0x01);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    at::COMMON_D3ED
}

// Listing: pair 7, D427
pub(super) fn common_d427(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, D42D
pub(super) fn common_d42d(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) >= 128 {
        return at::COMMON_D427;
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!0x10);
    if r.carry {
        return common_d43b(h, r);
    }
    r.add(0xf0);
    common_d43b(h, r)
}

// Listing: pair 7, D43B
pub(super) fn common_d43b(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[COLLISION_CELL_PTR];
    r.carry = true;
    r.add(!0x14);
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = h.ram[COLLISION_CELL_PTR + 1];
    r.add(!0x00);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    r.compare(r.a, 0x03);
    if r.carry {
        return at::COMMON_D42D;
    }
    r.a = h.ram[COLLISION_CELL_PTR];
    r.add(0x2c);
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = h.ram[COLLISION_CELL_PTR + 1];
    r.add(0x01);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    at::COMMON_D42D
}

// Listing: pair 7, D49F
pub(super) fn common_d49f(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x14;
    common_d4a1(h, r);
}

// Listing: pair 7, D4A1
pub(super) fn common_d4a1(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_ACTIVE + 3 + r.x as usize];
    if r.a == 0 {
        common_d4ad(h, r);
        return;
    }
    r.a = h.ram[CONTACT + 3 + r.x as usize];
    r.compare(r.a, h.ram[WORK5F]);
    if r.zero {
        r.carry = false;
        return;
    }
    common_d4ad(h, r);
}

// Listing: pair 7, D4AD
pub(super) fn common_d4ad(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(r.x.wrapping_sub(1));
    if !r.zero {
        common_d4a1(h, r);
        return;
    }
    r.carry = true;
}

// Listing: pair 7, D4B4
pub(super) fn common_d4b4(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[WORK5F];
    r.a = r.a & 0x0f;
    h.ram[WORK5F] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!h.ram[WORK5F]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if !(!r.zero) {
        if r.carry {
            common_d4cc(h, r);
            return;
        }
        h.ram[OBJ_YHI + r.x as usize] = r.nz(h.ram[OBJ_YHI + r.x as usize].wrapping_sub(1));
        common_d4cc(h, r);
        return;
    }
    r.a = r.nz(h.ram[OBJ_YLO + r.x as usize]);
    if r.carry {
        common_d4cc(h, r);
        return;
    }
    r.add(0xf0);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 7, D4CC
pub(super) fn common_d4cc(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, D595
pub(super) fn common_d595(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[BACKDROP_COLOR]);
    h.ram[PALETTE_BUFFER + 3] = r.a;
    h.ram[PALETTE_BUFFER + 7] = r.a;
    h.ram[PALETTE_BUFFER + 11] = r.a;
    h.ram[PALETTE_BUFFER + 15] = r.a;
    h.ram[PALETTE_BUFFER + 19] = r.a;
    h.ram[PALETTE_BUFFER + 23] = r.a;
    h.ram[PALETTE_BUFFER + 27] = r.a;
    h.ram[PALETTE_BUFFER + 31] = r.a;
}

// Listing: pair 7, D5A9
pub(super) fn common_d5a9(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[BACKDROP_COLOR]);
    h.ram[PALETTE_BACKUP + 3] = r.a;
    h.ram[PALETTE_BACKUP + 7] = r.a;
    h.ram[PALETTE_BACKUP + 11] = r.a;
    h.ram[PALETTE_BACKUP + 15] = r.a;
    h.ram[PALETTE_BACKUP + 19] = r.a;
    h.ram[PALETTE_BACKUP + 23] = r.a;
    h.ram[PALETTE_BACKUP + 27] = r.a;
    h.ram[PALETTE_BACKUP + 31] = r.a;
}

// Listing: pair 7, D5D9
pub(super) fn finish_vram_queue(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[QUEUE_WRITE];
    r.a = r.nz(0x00);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_READ] = r.a;
}

// Listing: pair 7, D5E2
pub(super) fn suppress_video(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x80;
    h.ram[SKIP_VIDEO] = r.a;
    disable_rendering(h, r);
}

// Listing: pair 7, D5E6
pub(super) fn disable_rendering(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PPU_MASK_SHADOW];
    r.a = r.nz(r.a & 0x01);
    h.ram[PPU_MASK_SHADOW] = r.a;
    let value = r.a;
    h.write(0x2001, value);
}

// Listing: pair 7, D621
pub(super) fn common_d621(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x05;
    r.a = 0x00;
    common_d625(h, r);
}

// Listing: pair 7, D625
pub(super) fn common_d625(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[short(DIGIT_SCRATCH, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 7, D77C
pub(super) fn set_mapper_register(h: &mut Hardware, r: &mut Locals) {
    h.ram[MAPPER_REG] = r.a;
    h.ram[MAPPER_VALUE] = r.x;
    write_mapper_register(h, r);
}

// Listing: pair 7, D7AF
pub(super) fn write_mapper_register(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[MAPPER_REG];
    let value = r.a;
    h.select_bank(value);
    r.a = r.nz(h.ram[MAPPER_VALUE]);
    let value = r.a;
    h.set_bank(value);
}

// Listing: pair 7, DA71
pub(super) fn common_da71(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PROBE_Y];
    if !r.carry {
        common_da77(h, r);
        return;
    }
    r.add(!0xf0);
    common_da77(h, r);
}

// Listing: pair 7, DA77
pub(super) fn common_da77(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        common_da7d(h, r);
        return;
    }
    r.add(!0xf0);
    common_da7d(h, r);
}

// Listing: pair 7, DA7D
pub(super) fn common_da7d(h: &mut Hardware, r: &mut Locals) {
    h.ram[PROBE_Y] = r.a;
}

// Listing: pair 7, DA80
pub(super) fn common_da80(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PROBE_Y];
    if r.carry {
        common_da86(h, r);
        return;
    }
    r.add(0x10);
    common_da86(h, r);
}

// Listing: pair 7, DA86
pub(super) fn common_da86(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        common_da8c(h, r);
        return;
    }
    r.add(!0xf0);
    common_da8c(h, r);
}

// Listing: pair 7, DA8C
pub(super) fn common_da8c(h: &mut Hardware, r: &mut Locals) {
    h.ram[PROBE_Y] = r.a;
}

// Listing: pair 7, DCF7
pub(super) fn common_dcf7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[ACTIVE_GROUP];
    r.push(h, r.a);
    r.a = r.nz(0x06);
    r.save_return(h, at::COMMON_DCFF);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, DCFF
pub(super) fn common_dcff(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::COMMON_DD02);
    at::COMMON_DD06
}

// Listing: pair 7, DD02
pub(super) fn common_dd02(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    at::MAP_PRG_PAIR
}

// Listing: pair 7, E2C4
pub(super) fn common_e2c4(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[VELOCITY_X + r.y as usize]);
    if r.zero {
        common_e2d8(h, r);
        return;
    }
    if !r.negative {
        r.a = h.ram[PROBE_X];
        r.a = r.a & 0xf0;
        r.carry = true;
        r.add(!0x01);
        h.ram[PROBE_X] = r.a;
        if r.carry {
            common_e2e6(h, r);
            return;
        }
        h.ram[ROWS_LEFT] = r.nz(h.ram[ROWS_LEFT].wrapping_sub(1));
        common_e2e6(h, r);
        return;
    }
    r.a = h.ram[PROBE_X];
    r.a = r.a | 0x0f;
    r.carry = false;
    r.add(0x01);
    h.ram[PROBE_X] = r.a;
    if !r.carry {
        common_e2d8(h, r);
        return;
    }
    h.ram[ROWS_LEFT] = r.nz(h.ram[ROWS_LEFT].wrapping_add(1));
    common_e2d8(h, r);
}

// Listing: pair 7, E2D8
pub(super) fn common_e2d8(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, E2E6
pub(super) fn common_e2e6(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, E2E7
pub(super) fn common_e2e7(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[VELOCITY_Y + r.y as usize]);
    if r.zero {
        common_e2ff(h, r);
        return;
    }
    if !r.negative {
        r.a = h.ram[PROBE_Y];
        r.a = r.a & 0xf0;
        r.carry = true;
        r.add(!0x01);
        h.ram[PROBE_Y] = r.a;
        r.y = r.nz(h.ram[VERTICAL_WRAP]);
        if !r.zero {
            common_e309(h, r);
            return;
        }
        if r.carry {
            common_e323(h, r);
            return;
        }
        h.ram[PROBE_Y + 1] = r.nz(h.ram[PROBE_Y + 1].wrapping_sub(1));
        common_e323(h, r);
        return;
    }
    r.a = h.ram[PROBE_Y];
    r.a = r.a | 0x0f;
    r.carry = false;
    r.add(0x01);
    h.ram[PROBE_Y] = r.a;
    r.y = r.nz(h.ram[VERTICAL_WRAP]);
    if !(!r.zero) {
        if !r.carry {
            common_e2ff(h, r);
            return;
        }
        h.ram[PROBE_Y + 1] = r.nz(h.ram[PROBE_Y + 1].wrapping_add(1));
        common_e2ff(h, r);
        return;
    }
    r.compare(r.a, 0xf0);
    if !r.carry {
        common_e2ff(h, r);
        return;
    }
    r.add(!0xf0);
    h.ram[PROBE_Y] = r.a;
}

// Listing: pair 7, E2FF
pub(super) fn common_e2ff(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, E309
pub(super) fn common_e309(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        common_e2ff(h, r);
        return;
    }
    r.add(!0x10);
    h.ram[PROBE_Y] = r.a;
}

// Listing: pair 7, E323
pub(super) fn common_e323(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, E32A
pub(super) fn common_e32a(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, E7B3
pub(super) fn pickup_00(h: &mut Hardware, r: &mut Locals) {
    h.ram[WEAPON] = 0x80;
    h.ram[OBJ_XHI + 1] = 0x80;
    r.a = 0x00;
    h.ram[SHIELD] = r.a;
    h.ram[GRAVITY_ATTACK] = r.a;
    h.ram[OBJ_ACTIVE + 1] = r.a;
    common_e7e1(h, r);
}

// Listing: pair 7, E7C9
pub(super) fn pickup_01(h: &mut Hardware, r: &mut Locals) {
    h.ram[SHIELD] = 0x80;
    r.a = h.ram[FACING];
    h.ram[SHIELD_DIRECTION] = r.a;
    h.ram[SHIELD_TURN_DELAY] = 0x02;
    r.a = 0x00;
    h.ram[GRAVITY_ATTACK] = r.a;
    h.ram[WEAPON] = r.a;
    common_e7e1(h, r);
}

// Listing: pair 7, E7E1
pub(super) fn common_e7e1(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE];
    r.compare(r.a, 0x05);
    if !r.zero {
        r.a = r.nz(0x0a);
        h.ram[PRIORITY_SOUND] = r.a;
        return;
    }
    r.a = r.nz(0x04);
    h.ram[OBJ_POSE] = r.a;
}

// Listing: pair 7, E7F4
pub(super) fn pickup_02(h: &mut Hardware, r: &mut Locals) {
    h.ram[GRAVITY_ATTACK] = 0x80;
    h.ram[OBJ_XHI + 1] = 0x80;
    h.ram[SHIELD] = 0x00;
    h.ram[WEAPON] = 0x00;
    h.ram[OBJ_ACTIVE + 1] = 0x00;
    r.a = r.nz(0x0a);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 7, E80D
pub(super) fn pickup_03(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[TIMER_DIGITS + 1];
    r.carry = false;
    r.add(0x02);
    r.compare(r.a, 0x0a);
    if !r.carry {
        common_e81a(h, r);
        return;
    }
    r.add(!0x0a);
    h.ram[TIMER_DIGITS + 2] = h.ram[TIMER_DIGITS + 2].wrapping_add(1);
    common_e81a(h, r);
}

// Listing: pair 7, E81A
pub(super) fn common_e81a(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS + 1] = r.a;
    r.a = h.ram[TIMER_DIGITS + 2];
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x0a);
    if !r.carry {
        common_e82b(h, r);
        return;
    }
    r.a = 0x09;
    h.ram[TIMER_DIGITS] = r.a;
    h.ram[TIMER_DIGITS + 1] = r.a;
    common_e82b(h, r);
}

// Listing: pair 7, E82B
pub(super) fn common_e82b(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS + 2] = r.a;
    r.a = r.nz(0x0b);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 7, E833
pub(super) fn pickup_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[TARGET_DX]);
    r.push(h, r.a);
    common_d621(h, r);
    r.a = r.nz(0x04);
    h.ram[TARGET_DX] = r.a;
    r.save_return(h, at::COMMON_E840);
    at::ADD_SCORE_DIGITS
}

// Listing: pair 7, E840
pub(super) fn common_e840(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::COMMON_E843);
    at::COMMON_D607
}

// Listing: pair 7, E843
pub(super) fn common_e843(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[TARGET_DX] = r.a;
    r.a = r.nz(0x0b);
    h.ram[PRIORITY_SOUND] = r.a;
    r.resume(h)
}

// Listing: pair 7, E84C
pub(super) fn pickup_05(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LIVES];
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x64);
    if !r.carry {
        common_e858(h, r);
        return;
    }
    r.a = 0x64;
    common_e858(h, r);
}

// Listing: pair 7, E858
pub(super) fn common_e858(h: &mut Hardware, r: &mut Locals) {
    h.ram[LIVES] = r.a;
    r.a = r.nz(0x0c);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 7, E861
pub(super) fn pickup_06(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY] = 0x80;
    h.ram[OBJ_ACTIVE] = 0x80;
    h.ram[SLOT_ZERO_MASK] = 0x00;
    h.ram[BLINK_TIME] = 0xb4;
    r.a = r.nz(0x0b);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 7, E878
pub(super) fn pickup_07(h: &mut Hardware, r: &mut Locals) {
    h.ram[PRIORITY_SOUND] = 0x0a;
    h.ram[FREEZE] = 0x80;
    h.ram[FREEZE_TIME] = 0xa8;
    r.a = r.nz(0xfd);
    h.ram[FREEZE_TIME + 1] = r.a;
}

// Listing: pair 7, E88D
pub(super) fn pickup_08(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x17;
    common_e88f(h, r);
}

// Listing: pair 7, E88F
pub(super) fn common_e88f(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_ACTIVE + r.x as usize] < 128 {
        common_e8b3(h, r);
        return;
    }
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    if r.a & 0x01 != 0 {
        common_e8b3(h, r);
        return;
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x80;
    h.ram[OBJ_STATE + r.x as usize] = 0x01;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    common_e8b3(h, r);
}

// Listing: pair 7, E8B3
pub(super) fn common_e8b3(h: &mut Hardware, r: &mut Locals) {
    r.x = r.x.wrapping_sub(1);
    r.compare(r.x, 0x03);
    if !r.zero {
        common_e88f(h, r);
        return;
    }
    r.a = r.nz(0x0b);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 7, E8BE
pub(super) fn pickup_09(h: &mut Hardware, r: &mut Locals) {
    h.ram[HEALTH] = 0x80;
    h.ram[OBJ_TYPE] = 0x30;
    r.a = r.nz(0x0a);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 7, EC0B
pub(super) fn special_draw_handlers_08(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = h.ram[GAME_TICK];
    if r.a & 0x03 != 0 {
        common_ec26(h, r);
        return;
    }
    if h.ram[MODE] != 0 {
        common_ec26(h, r);
        return;
    }
    h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    if r.a < 0x0a {
        common_ec26(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    common_ec26(h, r);
}

// Listing: pair 7, EC26
pub(super) fn common_ec26(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    r.x = r.a;
    r.a = h.table(tables::SPECIAL_DRAW_HANDLERS_08_SPRITE_Y, r.x as u16);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.a = h.table(tables::SPECIAL_DRAW_HANDLERS_08_SPRITE_TILE, r.x as u16);
    h.ram[OAM_TILE + r.y as usize] = r.a;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.a;
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ec68(h, r);
        return;
    }
    r.a = h.ram[SCREEN_X];
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.a = h.table(tables::SPECIAL_DRAW_HANDLERS_08_SPRITE_TILE, r.x as u16 + 1);
    h.ram[OAM_TILE + r.y as usize] = r.a;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.a;
    common_ec68(h, r);
}

// Listing: pair 7, EC68
pub(super) fn common_ec68(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK61] = r.y;
    r.x = r.nz(h.ram[OBJECT_SLOT]);
}

// Listing: pair 7, EC83
pub(super) fn special_draw_handlers_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[WORK61];
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x91;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x08);
    r.push(h, r.a);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x93;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x08);
    r.push(h, r.a);
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x95;
    r.a = 0x22;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x97;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if !(!r.zero) {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x10);
    h.ram[SCREEN_Y] = r.a;
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x99;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x08);
    r.push(h, r.a);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x9b;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x08);
    r.push(h, r.a);
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x9d;
    r.a = 0x23;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ecfc(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x9f;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    h.ram[WORK61] = r.y;
    r.resume(h)
}

// Listing: pair 7, ECFC
pub(super) fn common_ecfc(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK61] = r.y;
}

// Listing: pair 7, ED78
pub(super) fn special_draw_handlers_06(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x89;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_edeb(h, r);
        return;
    }
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x8b;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_edeb(h, r);
        return;
    }
    r.carry = false;
    r.add(0x10);
    h.ram[SCREEN_Y] = r.a;
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x8d;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_edeb(h, r);
        return;
    }
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x8f;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    common_edeb(h, r);
}

// Listing: pair 7, EDEB
pub(super) fn common_edeb(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK61] = r.y;
}

// Listing: pair 7, EDEE
pub(super) fn special_draw_handlers_05(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x81;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ee61(h, r);
        return;
    }
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x83;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ee61(h, r);
        return;
    }
    r.carry = false;
    r.add(0x10);
    h.ram[SCREEN_Y] = r.a;
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x85;
    h.ram[OAM_ATTR + r.y as usize] = 0x23;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_ee61(h, r);
        return;
    }
    r.carry = false;
    r.add(0x08);
    h.ram[OAM_X + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x87;
    h.ram[OAM_ATTR + r.y as usize] = 0x22;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    common_ee61(h, r);
}

// Listing: pair 7, EE61
pub(super) fn common_ee61(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK61] = r.y;
}

// Listing: pair 7, EEAE
pub(super) fn common_eeae(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_DELAY + r.x as usize];
    if !(r.a != 0) {
        h.ram[OBJ_XHI + r.x as usize] = 0x80;
        h.ram[CONTACT + r.x as usize] = 0x80;
        r.a = 0x00;
        h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
        h.ram[VISIBLE + r.x as usize] = r.a;
        r.y = r.nz(h.ram[WORK61]);
        return r.resume(h);
    }
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_TIMER + r.x as usize] = 0x00;
    r.a = 0x04;
    r.x = r.nz(0x02);
    r.save_return(h, at::COMMON_EEDB);
    at::CALL_BANKED
}

// Listing: pair 7, EEDB
pub(super) fn common_eedb(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.y = r.nz(h.ram[WORK61]);
}

// Listing: pair 7, EF6C
pub(super) fn common_ef6c(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_TYPE + r.x as usize] = 0x43;
    h.ram[OBJ_STATE + r.x as usize] = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = 0x00;
    r.a = h.ram[OBJ_XHI];
    r.compare(r.a, h.ram[OBJ_XHI + r.x as usize]);
    if !r.carry {
        common_ef9f(h, r);
        return;
    }
    if !r.zero {
        common_ef8b(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO];
    if r.a < h.ram[OBJ_XLO + r.x as usize] {
        common_ef9f(h, r);
        return;
    }
    common_ef8b(h, r);
}

// Listing: pair 7, EF8B
pub(super) fn common_ef8b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x40;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    h.ram[OBJ_TIMER + r.x as usize] = 0x80;
    r.a = r.nz(0x02);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    if !r.zero {
        common_efa4(h, r);
        return;
    }
    common_ef9f(h, r);
}

// Listing: pair 7, EF9F
pub(super) fn common_ef9f(h: &mut Hardware, r: &mut Locals) {
    r.a = 0xfe;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    common_efa4(h, r);
}

// Listing: pair 7, EFA4
pub(super) fn common_efa4(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x04);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        common_efb2(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    common_efb2(h, r);
}

// Listing: pair 7, EFB2
pub(super) fn common_efb2(h: &mut Hardware, r: &mut Locals) {
    r.a = 0xc2;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.y = r.nz(h.ram[WORK61]);
}

// Listing: pair 7, F066
pub(super) fn special_draw_handlers_02(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = 0x80;
    h.ram[VISIBLE + r.x as usize] = r.a;
    if h.ram[OBJ_POSE + r.x as usize] != 0 {
        r.a = r.nz(h.ram[DIRECTION_MASK]);
        if !r.zero {
            common_f0de(h, r);
            return;
        }
        if h.ram[SUPPORT_TILES] != 0 {
            common_f115(h, r);
            return;
        }
        r.a = h.ram[SCREEN_Y];
        h.ram[OAM_Y + r.y as usize] = r.a;
        h.ram[OAM_TILE + r.y as usize] = 0x1d;
        r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
        r.a = r.a & 0xb8;
        r.a = r.a | 0x01;
        h.ram[OAM_ATTR + r.y as usize] = r.a;
        r.a = h.ram[SCREEN_X];
        h.ram[OAM_X + r.y as usize] = r.a;
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
        r.y = r.a;
        r.compare(r.y, h.ram[OAM_BOUNDARY]);
        if r.zero {
            common_f0dc(h, r);
            return;
        }
        h.ram[WORK61] = r.y;
        r.a = h.ram[SCREEN_X];
        r.carry = false;
        r.add(0x08);
        h.ram[SCREEN_X] = r.a;
        if !r.carry {
            common_f115(h, r);
            return;
        }
        h.ram[SUPPORT_TILES] = h.ram[SUPPORT_TILES].wrapping_add(1);
        common_f115(h, r);
        return;
    }
    r.a = r.nz(h.ram[SUPPORT_TILES]);
    if !r.zero {
        common_f0de(h, r);
        return;
    }
    if h.ram[DIRECTION_MASK] != 0 {
        common_f0bf(h, r);
        return;
    }
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x1b;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x70;
    r.a = r.a | 0x01;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_f0dc(h, r);
        return;
    }
    h.ram[WORK61] = r.y;
    r.a = h.ram[SCREEN_Y];
    r.carry = false;
    r.add(0x10);
    h.ram[SCREEN_Y] = r.a;
    r.y = h.ram[VERTICAL_WRAP];
    if !(r.y == 0) {
        if !r.carry {
            common_f0ac(h, r);
            return;
        }
        r.add(!0xf0);
        common_f0ac(h, r);
        return;
    }
    r.a = h.ram[DIRECTION_MASK];
    r.add(0x00);
    h.ram[DIRECTION_MASK] = r.a;
    if !r.zero {
        common_f0de(h, r);
        return;
    }
    common_f0bf(h, r);
}

// Listing: pair 7, F0AC
pub(super) fn common_f0ac(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        common_f0b2(h, r);
        return;
    }
    r.add(!0xf0);
    common_f0b2(h, r);
}

// Listing: pair 7, F0B2
pub(super) fn common_f0b2(h: &mut Hardware, r: &mut Locals) {
    h.ram[SCREEN_Y] = r.a;
    common_f0bf(h, r);
}

// Listing: pair 7, F0BF
pub(super) fn common_f0bf(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x1b;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x81;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    common_f0dc(h, r);
}

// Listing: pair 7, F0DC
pub(super) fn common_f0dc(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK61] = r.y;
    common_f0de(h, r);
}

// Listing: pair 7, F0DE
pub(super) fn common_f0de(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, F115
pub(super) fn common_f115(h: &mut Hardware, r: &mut Locals) {
    if h.ram[SUPPORT_TILES] != 0 {
        common_f147(h, r);
        return;
    }
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x1f;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0xb8;
    r.a = r.a | 0x01;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.a;
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_f0dc(h, r);
        return;
    }
    h.ram[WORK61] = r.y;
    r.a = h.ram[SCREEN_X];
    r.carry = false;
    r.add(0x08);
    h.ram[SCREEN_X] = r.a;
    if !r.carry {
        common_f147(h, r);
        return;
    }
    h.ram[SUPPORT_TILES] = h.ram[SUPPORT_TILES].wrapping_add(1);
    common_f147(h, r);
}

// Listing: pair 7, F147
pub(super) fn common_f147(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[SUPPORT_TILES]);
    if !r.zero {
        common_f168(h, r);
        return;
    }
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x1d;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x41;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    h.ram[WORK61] = r.y;
    common_f168(h, r);
}

// Listing: pair 7, F168
pub(super) fn common_f168(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, F169
pub(super) fn special_draw_handlers_04(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = r.nz(h.ram[SUPPORT_TILES]);
    if !r.zero {
        common_f168(h, r);
        return;
    }
    r.a = r.nz(h.ram[DIRECTION_MASK]);
    if !r.zero {
        common_f168(h, r);
        return;
    }
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x3f;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0xb0;
    r.a = r.a | 0x03;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.a;
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_f1b4(h, r);
        return;
    }
    r.a = h.ram[SCREEN_X];
    r.carry = false;
    r.add(0x08);
    if r.carry {
        common_f1b4(h, r);
        return;
    }
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x3f;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x43;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    common_f1b4(h, r);
}

// Listing: pair 7, F1B4
pub(super) fn common_f1b4(h: &mut Hardware, r: &mut Locals) {
    common_f274(h, r);
    h.ram[WORK61] = r.y;
}

// Listing: pair 7, F1BA
pub(super) fn special_draw_handlers_01(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[WORK61];
    r.a = r.nz(h.ram[OBJ_DELAY + r.x as usize]);
    if !r.zero {
        common_f1f3(h, r);
        return;
    }
    h.ram[VISIBLE + r.x as usize] = 0x80;
    r.a = r.nz(h.ram[DIRECTION_MASK]);
    if !r.zero {
        common_f23e(h, r);
        return;
    }
    if !(h.ram[VELOCITY_X + r.x as usize] == 0) {
        r.a = r.nz(h.ram[SUPPORT_TILES]);
        if !r.zero {
            common_f23e(h, r);
            return;
        }
        r.a = h.ram[SCREEN_Y];
        h.ram[OAM_Y + r.y as usize] = r.a;
        h.ram[OAM_TILE + r.y as usize] = 0x5f;
        r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
        r.a = r.a | 0x01;
        h.ram[OAM_ATTR + r.y as usize] = r.a;
        r.a = h.ram[SCREEN_X];
        h.ram[OAM_X + r.y as usize] = r.a;
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
        r.y = r.nz(r.a);
        common_f274(h, r);
        h.ram[WORK61] = r.y;
        common_f1f3(h, r);
        return;
    }
    r.a = r.nz(h.ram[SUPPORT_TILES]);
    if !r.zero {
        common_f23e(h, r);
        return;
    }
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x7f;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0xb0;
    r.a = r.a | 0x01;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.a;
    r.compare(r.y, h.ram[OAM_BOUNDARY]);
    if r.zero {
        common_f239(h, r);
        return;
    }
    r.a = h.ram[SCREEN_X];
    r.carry = false;
    r.add(0x08);
    if r.carry {
        common_f239(h, r);
        return;
    }
    h.ram[OAM_X + r.y as usize] = r.a;
    r.a = h.ram[SCREEN_Y];
    h.ram[OAM_Y + r.y as usize] = r.a;
    h.ram[OAM_TILE + r.y as usize] = 0x7f;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x41;
    h.ram[OAM_ATTR + r.y as usize] = r.a;
    r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.y as u16);
    r.y = r.nz(r.a);
    common_f239(h, r);
}

// Listing: pair 7, F1F3
pub(super) fn common_f1f3(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, F239
pub(super) fn common_f239(h: &mut Hardware, r: &mut Locals) {
    common_f274(h, r);
    h.ram[WORK61] = r.y;
    common_f23e(h, r);
}

// Listing: pair 7, F23E
pub(super) fn common_f23e(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 7, F274
pub(super) fn common_f274(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.y, h.ram[WORK61]);
    if !r.zero {
        common_f27c(h, r);
        return;
    }
    r.a = r.nz(0x00);
    if r.zero {
        common_f27e(h, r);
        return;
    }
    common_f27c(h, r);
}

// Listing: pair 7, F27C
pub(super) fn common_f27c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x80);
    common_f27e(h, r);
}

// Listing: pair 7, F27E
pub(super) fn common_f27e(h: &mut Hardware, r: &mut Locals) {
    h.ram[VISIBLE + r.x as usize] = r.a;
}

// Listing: pair 7, F8E1
pub(super) fn common_f8e1(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0xff);
    h.ram[BOSS_PART] = r.a;
}

// Listing: pair 7, FF00
pub(super) fn api_fill_nametable_banked(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::FILL_NAMETABLE_BANKED
}

// Listing: pair 7, FF03
pub(super) fn api_divide_banked(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::DIVIDE_BANKED
}

// Listing: pair 7, FF06
pub(super) fn api_multiply_banked(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::MULTIPLY_BANKED
}

// Listing: pair 7, FF09
pub(super) fn api_decimal_banked(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::DECIMAL_BANKED
}

// Listing: pair 7, FF0C
pub(super) fn api_process_vram_queue(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::PROCESS_VRAM_QUEUE
}

// Listing: pair 7, FF0F
pub(super) fn api_finish_vram_queue(h: &mut Hardware, r: &mut Locals) {
    finish_vram_queue(h, r);
}

// Listing: pair 7, FF12
pub(super) fn api_queue_palette(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::QUEUE_PALETTE
}

// Listing: pair 7, FF15
pub(super) fn api_apply_scroll(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::APPLY_SCROLL
}

// Listing: pair 7, FF18
pub(super) fn api_ff18(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::COMMON_CAF9
}

// Listing: pair 7, FF1B
pub(super) fn api_suppress_video(h: &mut Hardware, r: &mut Locals) {
    suppress_video(h, r);
}
