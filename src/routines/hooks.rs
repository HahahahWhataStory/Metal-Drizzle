use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::HOOKS_A7C8 => hooks_a7c8(h, r),
        at::HOOKS_A7D4 => hooks_a7d4(h, r),
        at::DISPATCH_BY_OBJECT_TYPE => dispatch_by_object_type(h, r),
        at::OBJECT_HOOKS_17 => {
            object_hooks_17(h, r);
            r.resume(h)
        }
        at::HOOKS_A8F6 => {
            hooks_a8f6(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_21 => {
            object_hooks_21(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_64 => {
            object_hooks_64(h, r);
            r.resume(h)
        }
        at::HOOKS_A902 => {
            hooks_a902(h, r);
            r.resume(h)
        }
        at::HOOKS_A906 => {
            hooks_a906(h, r);
            r.resume(h)
        }
        at::HOOKS_A90A => {
            hooks_a90a(h, r);
            r.resume(h)
        }
        at::HOOKS_A90C => {
            hooks_a90c(h, r);
            r.resume(h)
        }
        at::HOOKS_A91B => {
            hooks_a91b(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_14 => {
            object_hooks_14(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_5A => {
            object_hooks_5a(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_58 => {
            object_hooks_58(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_48 => {
            object_hooks_48(h, r);
            r.resume(h)
        }
        at::HOOKS_A95A => {
            hooks_a95a(h, r);
            r.resume(h)
        }
        at::HOOKS_A986 => {
            hooks_a986(h, r);
            r.resume(h)
        }
        at::HOOKS_A98C => {
            hooks_a98c(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_00 => {
            object_hooks_00(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_4E => object_hooks_4e(h, r),
        at::OBJECT_HOOKS_44 => {
            object_hooks_44(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_41 => {
            object_hooks_41(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_37 => {
            object_hooks_37(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_2F => object_hooks_2f(h, r),
        at::OBJECT_HOOKS_31 => object_hooks_31(h, r),
        at::HOOKS_AA21 => hooks_aa21(h, r),
        at::HOOKS_AA48 => hooks_aa48(h, r),
        at::OBJECT_HOOKS_2C => {
            object_hooks_2c(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_69 => {
            object_hooks_69(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_29 => {
            object_hooks_29(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_11 => object_hooks_11(h, r),
        at::OBJECT_HOOKS_09 => object_hooks_09(h, r),
        at::HOOKS_AA88 => hooks_aa88(h, r),
        at::HOOKS_AA93 => {
            hooks_aa93(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_20 => {
            object_hooks_20(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_24 => {
            object_hooks_24(h, r);
            r.resume(h)
        }
        at::HOOKS_AAB6 => {
            hooks_aab6(h, r);
            r.resume(h)
        }
        at::HOOKS_AAC0 => {
            hooks_aac0(h, r);
            r.resume(h)
        }
        at::HOOKS_AAC9 => {
            hooks_aac9(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_1D => {
            object_hooks_1d(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_1B => {
            object_hooks_1b(h, r);
            r.resume(h)
        }
        at::HOOKS_AB70 => {
            hooks_ab70(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_16 => object_hooks_16(h, r),
        at::HOOKS_AB7E => hooks_ab7e(h, r),
        at::HOOKS_AB85 => hooks_ab85(h, r),
        at::HOOKS_AB97 => hooks_ab97(h, r),
        at::OBJECT_HOOKS_13 => {
            object_hooks_13(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_0D => {
            object_hooks_0d(h, r);
            r.resume(h)
        }
        at::HOOKS_ABAF => {
            hooks_abaf(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_12 => object_hooks_12(h, r),
        at::OBJECT_HOOKS_08 => object_hooks_08(h, r),
        at::HOOKS_ABE7 => {
            hooks_abe7(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_06 => object_hooks_06(h, r),
        at::HOOKS_ABFD => hooks_abfd(h, r),
        at::HOOKS_AC04 => hooks_ac04(h, r),
        at::HOOKS_AC29 => {
            hooks_ac29(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_39 => {
            object_hooks_39(h, r);
            r.resume(h)
        }
        at::HOOKS_AC37 => {
            hooks_ac37(h, r);
            r.resume(h)
        }
        at::HOOKS_AC3F => {
            hooks_ac3f(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_3A => {
            object_hooks_3a(h, r);
            r.resume(h)
        }
        at::HOOKS_AC43 => {
            hooks_ac43(h, r);
            r.resume(h)
        }
        at::HOOKS_AC4F => {
            hooks_ac4f(h, r);
            r.resume(h)
        }
        at::HOOKS_AC55 => {
            hooks_ac55(h, r);
            r.resume(h)
        }
        at::HOOKS_AC59 => {
            hooks_ac59(h, r);
            r.resume(h)
        }
        at::HOOKS_AC5F => {
            hooks_ac5f(h, r);
            r.resume(h)
        }
        at::OBJECT_HOOKS_0E => {
            object_hooks_0e(h, r);
            r.resume(h)
        }
        at::HOOKS_AC74 => {
            hooks_ac74(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_01 => {
            hooks_service_01(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_13 => {
            hooks_service_13(h, r);
            r.resume(h)
        }
        at::HOOKS_AFE3 => {
            hooks_afe3(h, r);
            r.resume(h)
        }
        at::HOOKS_AFEA => {
            hooks_afea(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_12 => hooks_service_12(h, r),
        at::HOOKS_B016 => hooks_b016(h, r),
        at::HOOKS_B01B => hooks_b01b(h, r),
        at::HOOKS_B041 => {
            hooks_b041(h, r);
            r.resume(h)
        }
        at::HOOKS_B049 => {
            hooks_b049(h, r);
            r.resume(h)
        }
        at::HOOKS_B054 => {
            hooks_b054(h, r);
            r.resume(h)
        }
        at::HOOKS_B064 => {
            hooks_b064(h, r);
            r.resume(h)
        }
        at::HOOKS_B08E => {
            hooks_b08e(h, r);
            r.resume(h)
        }
        at::HOOKS_B0A3 => hooks_b0a3(h, r),
        at::HOOKS_B0AA => hooks_b0aa(h, r),
        at::HOOKS_B0DF => {
            hooks_b0df(h, r);
            r.resume(h)
        }
        at::HOOKS_B10E => hooks_b10e(h, r),
        at::HOOKS_B126 => hooks_b126(h, r),
        at::HOOKS_B155 => {
            hooks_b155(h, r);
            r.resume(h)
        }
        at::HOOKS_B17C => {
            hooks_b17c(h, r);
            r.resume(h)
        }
        at::HOOKS_B187 => {
            hooks_b187(h, r);
            r.resume(h)
        }
        at::HOOKS_B18F => {
            hooks_b18f(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_10 => hooks_service_10(h, r),
        at::HOOKS_B371 => hooks_b371(h, r),
        at::HOOKS_B376 => hooks_b376(h, r),
        at::HOOKS_B3B7 => {
            hooks_b3b7(h, r);
            r.resume(h)
        }
        at::HOOKS_B3C8 => {
            hooks_b3c8(h, r);
            r.resume(h)
        }
        at::HOOKS_B3E4 => {
            hooks_b3e4(h, r);
            r.resume(h)
        }
        at::HOOKS_B40C => {
            hooks_b40c(h, r);
            r.resume(h)
        }
        at::HOOKS_B421 => {
            hooks_b421(h, r);
            r.resume(h)
        }
        at::HOOKS_B433 => {
            hooks_b433(h, r);
            r.resume(h)
        }
        at::HOOKS_B455 => hooks_b455(h, r),
        at::HOOKS_B457 => hooks_b457(h, r),
        at::HOOKS_B46F => hooks_b46f(h, r),
        at::HOOKS_B484 => hooks_b484(h, r),
        at::HOOKS_B494 => hooks_b494(h, r),
        at::HOOKS_B498 => hooks_b498(h, r),
        at::HOOKS_SERVICE_0F => hooks_service_0f(h, r),
        at::HOOKS_B4C5 => hooks_b4c5(h, r),
        at::HOOKS_B4E0 => hooks_b4e0(h, r),
        at::HOOKS_B4E3 => hooks_b4e3(h, r),
        at::HOOKS_SERVICE_0E => hooks_service_0e(h, r),
        at::HOOKS_B510 => hooks_b510(h, r),
        at::HOOKS_B523 => hooks_b523(h, r),
        at::HOOKS_B530 => {
            hooks_b530(h, r);
            r.resume(h)
        }
        at::HOOKS_B53F => {
            hooks_b53f(h, r);
            r.resume(h)
        }
        at::HOOKS_B540 => hooks_b540(h, r),
        at::HOOKS_B551 => hooks_b551(h, r),
        at::HOOKS_B569 => hooks_b569(h, r),
        at::HOOKS_B584 => hooks_b584(h, r),
        at::HOOKS_B587 => hooks_b587(h, r),
        at::HOOKS_B58B => hooks_b58b(h, r),
        at::HOOKS_B58F => hooks_b58f(h, r),
        at::HOOKS_B5A3 => hooks_b5a3(h, r),
        at::HOOKS_B5B5 => hooks_b5b5(h, r),
        at::HOOKS_B5E6 => hooks_b5e6(h, r),
        at::HOOKS_B602 => {
            hooks_b602(h, r);
            r.resume(h)
        }
        at::HOOKS_B603 => hooks_b603(h, r),
        at::HOOKS_B606 => hooks_b606(h, r),
        at::HOOKS_B62B => hooks_b62b(h, r),
        at::HOOKS_B6CE => {
            hooks_b6ce(h, r);
            r.resume(h)
        }
        at::HOOKS_B6CF => hooks_b6cf(h, r),
        at::HOOKS_B6D2 => hooks_b6d2(h, r),
        at::HOOKS_B6E1 => hooks_b6e1(h, r),
        at::HOOKS_B70D => hooks_b70d(h, r),
        at::HOOKS_SERVICE_0A => {
            hooks_service_0a(h, r);
            r.resume(h)
        }
        at::HOOKS_B7C1 => {
            hooks_b7c1(h, r);
            r.resume(h)
        }
        at::HOOKS_B7C5 => {
            hooks_b7c5(h, r);
            r.resume(h)
        }
        at::HOOKS_B7E1 => {
            hooks_b7e1(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_0B => hooks_service_0b(h, r),
        at::HOOKS_B811 => hooks_b811(h, r),
        at::HOOKS_B81F => hooks_b81f(h, r),
        at::HOOKS_SERVICE_08 => hooks_service_08(h, r),
        at::HOOKS_B887 => {
            hooks_b887(h, r);
            r.resume(h)
        }
        at::HOOKS_B894 => hooks_b894(h, r),
        at::HOOKS_B8A9 => hooks_b8a9(h, r),
        at::HOOKS_B8D1 => hooks_b8d1(h, r),
        at::HOOKS_B8D5 => hooks_b8d5(h, r),
        at::HOOKS_B8E0 => hooks_b8e0(h, r),
        at::HOOKS_B8E4 => hooks_b8e4(h, r),
        at::HOOKS_B8E6 => hooks_b8e6(h, r),
        at::HOOKS_B8E9 => hooks_b8e9(h, r),
        at::HOOKS_B8FF => hooks_b8ff(h, r),
        at::HOOKS_B913 => hooks_b913(h, r),
        at::HOOKS_B921 => hooks_b921(h, r),
        at::HOOKS_B92C => hooks_b92c(h, r),
        at::HOOKS_B951 => hooks_b951(h, r),
        at::HOOKS_B95D => hooks_b95d(h, r),
        at::HOOKS_B96C => hooks_b96c(h, r),
        at::HOOKS_B975 => {
            hooks_b975(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_09 => hooks_service_09(h, r),
        at::HOOKS_B9A8 => {
            hooks_b9a8(h, r);
            r.resume(h)
        }
        at::HOOKS_B9B3 => {
            hooks_b9b3(h, r);
            r.resume(h)
        }
        at::HOOKS_B9CD => {
            hooks_b9cd(h, r);
            r.resume(h)
        }
        at::HOOKS_B9D8 => {
            hooks_b9d8(h, r);
            r.resume(h)
        }
        at::HOOKS_B9ED => {
            hooks_b9ed(h, r);
            r.resume(h)
        }
        at::HOOKS_B9EE => {
            hooks_b9ee(h, r);
            r.resume(h)
        }
        at::HOOKS_BA2C => hooks_ba2c(h, r),
        at::HOOKS_BA35 => {
            hooks_ba35(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_06 => hooks_service_06(h, r),
        at::HOOKS_BA53 => hooks_ba53(h, r),
        at::HOOKS_BA5E => hooks_ba5e(h, r),
        at::HOOKS_BA78 => hooks_ba78(h, r),
        at::HOOKS_BA7A => hooks_ba7a(h, r),
        at::HOOKS_BA89 => hooks_ba89(h, r),
        at::HOOKS_SERVICE_07 => hooks_service_07(h, r),
        at::HOOKS_BAB3 => hooks_bab3(h, r),
        at::HOOKS_BAF7 => {
            hooks_baf7(h, r);
            r.resume(h)
        }
        at::HOOKS_BAF9 => {
            hooks_baf9(h, r);
            r.resume(h)
        }
        at::HOOKS_BAFC => {
            hooks_bafc(h, r);
            r.resume(h)
        }
        at::HOOKS_BB12 => {
            hooks_bb12(h, r);
            r.resume(h)
        }
        at::HOOKS_BB15 => {
            hooks_bb15(h, r);
            r.resume(h)
        }
        at::HOOKS_BB26 => {
            hooks_bb26(h, r);
            r.resume(h)
        }
        at::HOOKS_BB35 => {
            hooks_bb35(h, r);
            r.resume(h)
        }
        at::HOOKS_BB3B => hooks_bb3b(h, r),
        at::HOOKS_SERVICE_02 => hooks_service_02(h, r),
        at::HOOKS_BB48 => hooks_bb48(h, r),
        at::HOOKS_BB5C => hooks_bb5c(h, r),
        at::HOOKS_BB5F => hooks_bb5f(h, r),
        at::HOOKS_BB65 => hooks_bb65(h, r),
        at::HOOKS_BB6F => hooks_bb6f(h, r),
        at::HOOKS_BB86 => hooks_bb86(h, r),
        at::HOOKS_BB8E => hooks_bb8e(h, r),
        at::HOOKS_BBDD => hooks_bbdd(h, r),
        at::HOOKS_BBF5 => hooks_bbf5(h, r),
        at::HOOKS_BC02 => hooks_bc02(h, r),
        at::HOOKS_BC0B => hooks_bc0b(h, r),
        at::HOOKS_BC14 => hooks_bc14(h, r),
        at::HOOKS_BC17 => {
            hooks_bc17(h, r);
            r.resume(h)
        }
        at::HOOKS_BC1C => {
            hooks_bc1c(h, r);
            r.resume(h)
        }
        at::HOOKS_BC6C => {
            hooks_bc6c(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_03 => hooks_service_03(h, r),
        at::HOOKS_BCD1 => hooks_bcd1(h, r),
        at::HOOKS_BCE8 => hooks_bce8(h, r),
        at::HOOKS_BCED => hooks_bced(h, r),
        at::HOOKS_BCF2 => {
            hooks_bcf2(h, r);
            r.resume(h)
        }
        at::HOOKS_BD10 => {
            hooks_bd10(h, r);
            r.resume(h)
        }
        at::HOOKS_BD26 => {
            hooks_bd26(h, r);
            r.resume(h)
        }
        at::HOOKS_BD3B => {
            hooks_bd3b(h, r);
            r.resume(h)
        }
        at::HOOKS_BD48 => {
            hooks_bd48(h, r);
            r.resume(h)
        }
        at::HOOKS_BD4A => {
            hooks_bd4a(h, r);
            r.resume(h)
        }
        at::HOOKS_BD4D => {
            hooks_bd4d(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_04 => hooks_service_04(h, r),
        at::HOOKS_BD66 => hooks_bd66(h, r),
        at::HOOKS_BD7D => hooks_bd7d(h, r),
        at::HOOKS_BD82 => hooks_bd82(h, r),
        at::HOOKS_BD87 => {
            hooks_bd87(h, r);
            r.resume(h)
        }
        at::HOOKS_BDA5 => {
            hooks_bda5(h, r);
            r.resume(h)
        }
        at::HOOKS_BDBB => {
            hooks_bdbb(h, r);
            r.resume(h)
        }
        at::HOOKS_BDD0 => {
            hooks_bdd0(h, r);
            r.resume(h)
        }
        at::HOOKS_BDDD => {
            hooks_bddd(h, r);
            r.resume(h)
        }
        at::HOOKS_BDDF => {
            hooks_bddf(h, r);
            r.resume(h)
        }
        at::HOOKS_BDE2 => {
            hooks_bde2(h, r);
            r.resume(h)
        }
        at::HOOKS_SERVICE_05 => hooks_service_05(h, r),
        at::HOOKS_BDFB => hooks_bdfb(h, r),
        at::HOOKS_BE0F => hooks_be0f(h, r),
        at::HOOKS_BE14 => hooks_be14(h, r),
        at::HOOKS_BE19 => {
            hooks_be19(h, r);
            r.resume(h)
        }
        at::HOOKS_BE37 => {
            hooks_be37(h, r);
            r.resume(h)
        }
        at::HOOKS_BE4D => {
            hooks_be4d(h, r);
            r.resume(h)
        }
        at::HOOKS_BE62 => {
            hooks_be62(h, r);
            r.resume(h)
        }
        at::HOOKS_BE6D => {
            hooks_be6d(h, r);
            r.resume(h)
        }
        at::HOOKS_BE6F => {
            hooks_be6f(h, r);
            r.resume(h)
        }
        at::HOOKS_BE72 => {
            hooks_be72(h, r);
            r.resume(h)
        }
        at::HOOKS_BEB1 => hooks_beb1(h, r),
        at::HOOKS_BEBB => {
            hooks_bebb(h, r);
            r.resume(h)
        }
        at::HOOKS_BECF => hooks_becf(h, r),
        at::HOOKS_BED9 => {
            hooks_bed9(h, r);
            r.resume(h)
        }
        at::HOOKS_BEEB => hooks_beeb(h, r),
        at::HOOKS_BEF7 => hooks_bef7(h, r),
        _ => at::NOWHERE,
    }
}

// Listing: pair 3, A7C8
pub(super) fn hooks_a7c8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SKIP_ENEMIES];
    r.push(h, r.a);
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::HOOKS_A7D4);
    at::COMMON_D2AF
}

// Listing: pair 3, A7D4
pub(super) fn hooks_a7d4(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SKIP_ENEMIES] = r.a;
    r.resume(h)
}

// Listing: pair 3, A7D9
pub(super) fn dispatch_by_object_type(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[PARENT_SLOT];
    h.ram[OBJECT_SLOT] = r.x;
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::OBJECT_HOOKS, r.y as u16);
    h.ram[HANDLER_PTR] = r.a;
    r.a = r.nz(h.table(tables::OBJECT_HOOKS, r.y as u16 + 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    h.ptr(HANDLER_PTR)
}

// Listing: pair 3, A8F0
pub(super) fn object_hooks_17(h: &mut Hardware, r: &mut Locals) {
    hooks_ac74(h, r);
    hooks_a902(h, r);
}

// Listing: pair 3, A8F6
pub(super) fn hooks_a8f6(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x05;
    if r.y != 0 {
        hooks_a90c(h, r);
        return;
    }
    object_hooks_21(h, r);
}

// Listing: pair 3, A8FA
pub(super) fn object_hooks_21(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x04;
    if r.y != 0 {
        hooks_a90c(h, r);
        return;
    }
    object_hooks_64(h, r);
}

// Listing: pair 3, A8FE
pub(super) fn object_hooks_64(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x03;
    if r.y != 0 {
        hooks_a90c(h, r);
        return;
    }
    hooks_a902(h, r);
}

// Listing: pair 3, A902
pub(super) fn hooks_a902(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x02;
    if r.y != 0 {
        hooks_a90c(h, r);
        return;
    }
    hooks_a906(h, r);
}

// Listing: pair 3, A906
pub(super) fn hooks_a906(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x01;
    if r.y != 0 {
        hooks_a90c(h, r);
        return;
    }
    hooks_a90a(h, r);
}

// Listing: pair 3, A90A
pub(super) fn hooks_a90a(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    hooks_a90c(h, r);
}

// Listing: pair 3, A90C
pub(super) fn hooks_a90c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[BOSS_ACTIVE]);
    if !r.negative {
        hooks_a91b(h, r);
        return;
    }
    r.a = h.ram[HEALTH + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_HEALTH, r.y as u16));
    h.ram[HEALTH + r.x as usize] = r.a;
    hooks_a91b(h, r);
}

// Listing: pair 3, A91B
pub(super) fn hooks_a91b(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, A922
pub(super) fn object_hooks_14(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x40;
    r.a = r.nz(0x00);
    h.ram[VISIBLE + r.x as usize] = r.a;
}

// Listing: pair 3, A92D
pub(super) fn object_hooks_5a(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x02;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    object_hooks_58(h, r);
}

// Listing: pair 3, A932
pub(super) fn object_hooks_58(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[VISIBLE + r.x as usize] = r.a;
    object_hooks_64(h, r);
}

// Listing: pair 3, A942
pub(super) fn object_hooks_48(h: &mut Hardware, r: &mut Locals) {
    h.ram[CHR_BANKS + 4] = 0x10;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.carry = true;
    r.add(!0x48);
    if h.ram[GRAVITY] < 128 {
        hooks_a95a(h, r);
        return;
    }
    r.carry = false;
    r.add(0x06);
    hooks_a95a(h, r);
}

// Listing: pair 3, A95A
pub(super) fn hooks_a95a(h: &mut Hardware, r: &mut Locals) {
    r.y = r.a;
    r.a = h.table(tables::OBJECT_HOOKS_48_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = h.ram[GRAVITY];
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::OBJECT_HOOKS_48_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!0x30);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.y = h.ram[VERTICAL_WRAP];
    if r.y == 0 {
        r.a = h.ram[OBJ_YHI + r.x as usize];
        r.add(!0x00);
        h.ram[OBJ_YHI + r.x as usize] = r.a;
        object_hooks_00(h, r);
        return;
    }
    if r.carry {
        hooks_a986(h, r);
        return;
    }
    r.add(0xf0);
    hooks_a986(h, r);
}

// Listing: pair 3, A986
pub(super) fn hooks_a986(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        hooks_a98c(h, r);
        return;
    }
    r.add(!0xf0);
    hooks_a98c(h, r);
}

// Listing: pair 3, A98C
pub(super) fn hooks_a98c(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 3, A998
pub(super) fn object_hooks_00(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, A999
pub(super) fn object_hooks_4e(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CHR_BANKS + 5] = 0x10;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.carry = true;
    r.add(!0x4e);
    r.y = h.ram[GRAVITY];
    if r.y < 128 {
        hooks_a95a(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(0x06);
    if !(!r.zero) {
        return at::HOOKS_A9B3;
    }
    hooks_a95a(h, r);
    r.resume(h)
}

// Listing: pair 3, A9CB
pub(super) fn object_hooks_44(h: &mut Hardware, r: &mut Locals) {
    h.ram[CHR_BANKS + 4] = 0x11;
    h.ram[CHR_BANKS + 5] = 0x12;
    r.a = 0x80;
    h.ram[CHR_DIRTY] = r.a;
    if h.ram[GRAVITY] >= 128 {
        object_hooks_64(h, r);
        return;
    }
    r.a = 0x06;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    object_hooks_64(h, r);
}

// Listing: pair 3, A9E7
pub(super) fn object_hooks_41(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_X + r.x as usize] = 0xfe;
    r.a = 0x00;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    if h.ram[OBJ_XHI] != 0 {
        hooks_a90a(h, r);
        return;
    }
    r.a = 0x80;
    h.ram[PALETTE_UPLOAD] = r.a;
    hooks_a90a(h, r);
}

// Listing: pair 3, A9FE
pub(super) fn object_hooks_37(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x3b;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    hooks_a906(h, r);
}

// Listing: pair 3, AA06
pub(super) fn object_hooks_2f(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CHR_BANKS + 4] = 0xdb;
    h.ram[CHR_BANKS + 5] = 0xdd;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = 0x11;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 3, AA1C
pub(super) fn object_hooks_31(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(0x15);
    r.save_return(h, at::HOOKS_AA21);
    at::COMMON_D45E
}

// Listing: pair 3, AA21
pub(super) fn hooks_aa21(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + 23];
    h.ram[OBJ_XLO + 21] = r.a;
    r.a = h.ram[OBJ_XHI + 23];
    h.ram[OBJ_XHI + 21] = r.a;
    r.a = h.ram[OBJ_YLO + 23];
    h.ram[OBJ_YLO + 21] = r.a;
    h.ram[OBJ_TYPE + 21] = 0x40;
    h.ram[OBJ_ACTIVE + 21] = 0x40;
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(0x10);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_AA48);
    at::HOOKS_A7C8
}

// Listing: pair 3, AA48
pub(super) fn hooks_aa48(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[HEALTH + r.x as usize];
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[OBJECT_SLOT] = r.a;
    r.resume(h)
}

// Listing: pair 3, AA54
pub(super) fn object_hooks_2c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x40);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 3, AA5D
pub(super) fn object_hooks_69(h: &mut Hardware, r: &mut Locals) {
    object_hooks_2c(h, r);
    object_hooks_29(h, r);
}

// Listing: pair 3, AA60
pub(super) fn object_hooks_29(h: &mut Hardware, r: &mut Locals) {
    h.ram[CHR_BANKS + 5] = 0xcd;
    h.ram[CHR_BANKS + 4] = 0xcb;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = 0x5a;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    hooks_a906(h, r);
}

// Listing: pair 3, AA77
pub(super) fn object_hooks_11(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.left(h.ram[OBJ_RENDER_FLAGS + r.x as usize], false);
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a ^ 0x80;
    hooks_aa88(h, r)
}

// Listing: pair 3, AA82
pub(super) fn object_hooks_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.left(h.ram[OBJ_RENDER_FLAGS + r.x as usize], false);
    r.a = h.ram[OBJ_RENDER_FLAGS];
    hooks_aa88(h, r)
}

// Listing: pair 3, AA88
pub(super) fn hooks_aa88(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] =
        r.right(h.ram[OBJ_RENDER_FLAGS + r.x as usize], r.carry);
    r.a = 0x01;
    r.x = r.nz(0x02);
    r.save_return(h, at::HOOKS_AA93);
    at::CALL_BANKED
}

// Listing: pair 3, AA93
pub(super) fn hooks_aa93(h: &mut Hardware, r: &mut Locals) {
    hooks_a90a(h, r);
}

// Listing: pair 3, AA96
pub(super) fn object_hooks_20(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x0c;
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    hooks_a8f6(h, r);
}

// Listing: pair 3, AA9E
pub(super) fn object_hooks_24(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.a = r.a & 0x0f;
    r.y = r.a;
    r.a = h.table(tables::HIGH_NIBBLES, r.y as u16);
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.a | h.ram[SPRITE_TABLE_PTR];
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.y = 0x07;
    hooks_aab6(h, r);
}

// Listing: pair 3, AAB6
pub(super) fn hooks_aab6(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.compare(r.a, h.ram[BOSS_WORK + r.y as usize]);
        if r.zero {
            h.ram[OBJ_XHI + r.x as usize] = 0x80;
            r.a = r.nz(0x00);
            h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
            return;
        }
        r.y = r.y.wrapping_sub(1);
        if r.y < 128 {
            continue;
        }
        r.y = 0x07;
        hooks_aac0(h, r);
        return;
    }
}

// Listing: pair 3, AAC0
pub(super) fn hooks_aac0(h: &mut Hardware, r: &mut Locals) {
    loop {
        if h.ram[BOSS_WORK + r.y as usize] == 0 {
            hooks_aac9(h, r);
            return;
        }
        r.y = r.y.wrapping_sub(1);
        if r.y < 128 {
            continue;
        }
        r.y = r.y.wrapping_add(1);
        hooks_aac9(h, r);
        return;
    }
}

// Listing: pair 3, AAC9
pub(super) fn hooks_aac9(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SPRITE_TABLE_PTR];
    h.ram[BOSS_WORK + r.y as usize] = r.a;
    r.a = r.y;
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x40;
    r.a = r.nz(0x00);
    h.ram[VISIBLE + r.x as usize] = r.a;
}

// Listing: pair 3, AAF3
pub(super) fn object_hooks_1d(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x05;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    hooks_a902(h, r);
}

// Listing: pair 3, AAFB
pub(super) fn object_hooks_1b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.ram[CAMERA_XLO];
    r.carry = false;
    r.add(h.table(tables::OBJECT_HOOKS_1B_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(h.table(tables::OBJECT_HOOKS_1B_X, r.y as u16 + 1));
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(h.table(tables::OBJECT_HOOKS_1B_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = 0x00;
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.table(tables::OBJECT_HOOKS_1B_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = h.table(tables::OBJECT_HOOKS_1B_STEP, r.y as u16);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    hooks_a90a(h, r);
}

// Listing: pair 3, AB70
pub(super) fn hooks_ab70(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
}

// Listing: pair 3, AB7B
pub(super) fn object_hooks_16(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::HOOKS_AB7E);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 3, AB7E
pub(super) fn hooks_ab7e(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        hooks_ab70(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::HOOKS_AB85);
    at::COMMON_D45E
}

// Listing: pair 3, AB85
pub(super) fn hooks_ab85(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PARENT_SLOT];
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x15;
    r.a = r.nz(h.ram[PARENT_SLOT]);
    r.push(h, r.a);
    r.save_return(h, at::HOOKS_AB97);
    at::HOOKS_A7C8
}

// Listing: pair 3, AB97
pub(super) fn hooks_ab97(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[PARENT_SLOT] = r.a;
    r.x = h.ram[PARENT_SLOT];
    r.a = h.ram[OBJECT_SLOT];
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    hooks_a906(h, r);
    r.resume(h)
}

// Listing: pair 3, ABA6
pub(super) fn object_hooks_13(h: &mut Hardware, r: &mut Locals) {
    hooks_abaf(h, r);
    object_hooks_0d(h, r);
}

// Listing: pair 3, ABA9
pub(super) fn object_hooks_0d(h: &mut Hardware, r: &mut Locals) {
    hooks_ac74(h, r);
    hooks_a906(h, r);
}

// Listing: pair 3, ABAF
pub(super) fn hooks_abaf(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x80);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 3, ABB8
pub(super) fn object_hooks_12(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!0x07);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = 0x01;
    r.a = r.nz(0x08);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    hooks_abaf(h, r);
    r.a = r.a | 0x40;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    object_hooks_08(h, r)
}

// Listing: pair 3, ABD3
pub(super) fn object_hooks_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a | 0x80;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    h.ram[VISIBLE + r.x as usize] = 0x00;
    r.a = 0x01;
    r.x = r.nz(0x02);
    r.save_return(h, at::HOOKS_ABE7);
    at::CALL_BANKED
}

// Listing: pair 3, ABE7
pub(super) fn hooks_abe7(h: &mut Hardware, r: &mut Locals) {
    hooks_a90a(h, r);
}

// Listing: pair 3, ABEA
pub(super) fn object_hooks_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_PHASE + r.x as usize] = 0x1e;
    r.a = r.nz(0x40);
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
    hooks_a902(h, r);
    hooks_ac37(h, r);
    r.save_return(h, at::HOOKS_ABFD);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 3, ABFD
pub(super) fn hooks_abfd(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        hooks_ac3f(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::HOOKS_AC04);
    at::COMMON_D45E
}

// Listing: pair 3, AC04
pub(super) fn hooks_ac04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PARENT_SLOT];
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.y = r.a;
    r.a = r.x;
    h.ram[OBJ_TIMER + r.y as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x07;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = r.nz(h.ram[OBJ_YLO + r.y as usize]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_AC29);
    at::HOOKS_A7C8
}

// Listing: pair 3, AC29
pub(super) fn hooks_ac29(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(0x40);
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
    object_hooks_64(h, r);
}

// Listing: pair 3, AC34
pub(super) fn object_hooks_39(h: &mut Hardware, r: &mut Locals) {
    hooks_ac43(h, r);
    hooks_ac37(h, r);
}

// Listing: pair 3, AC37
pub(super) fn hooks_ac37(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x80);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    hooks_ac3f(h, r);
}

// Listing: pair 3, AC3F
pub(super) fn hooks_ac3f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, AC40
pub(super) fn object_hooks_3a(h: &mut Hardware, r: &mut Locals) {
    hooks_ac4f(h, r);
}

// Listing: pair 3, AC43
pub(super) fn hooks_ac43(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    hooks_ac55(h, r);
}

// Listing: pair 3, AC4F
pub(super) fn hooks_ac4f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(0xc0);
    hooks_ac55(h, r);
}

// Listing: pair 3, AC55
pub(super) fn hooks_ac55(h: &mut Hardware, r: &mut Locals) {
    if !r.carry {
        hooks_ac59(h, r);
        return;
    }
    r.add(!0xf0);
    hooks_ac59(h, r);
}

// Listing: pair 3, AC59
pub(super) fn hooks_ac59(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        hooks_ac5f(h, r);
        return;
    }
    r.add(!0xf0);
    hooks_ac5f(h, r);
}

// Listing: pair 3, AC5F
pub(super) fn hooks_ac5f(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 3, AC63
pub(super) fn object_hooks_0e(h: &mut Hardware, r: &mut Locals) {
    hooks_a906(h, r);
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x04);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        hooks_ac74(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    hooks_ac74(h, r);
}

// Listing: pair 3, AC74
pub(super) fn hooks_ac74(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x2d);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
}

// Listing: pair 3, AC7A
pub(super) fn hooks_service_01(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    h.ram[OBJ_PHASE + r.x as usize] = h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::MOVEMENTS, r.y as u16);
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.a = h.table(tables::MOVEMENTS, r.y as u16 + 1);
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16));
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 3, AFBB
pub(super) fn hooks_service_13(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + 21];
    r.carry = false;
    r.add(0x08);
    r.carry = false;
    r.add(h.table(tables::HOOKS_SERVICE_13_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + 21];
    r.carry = false;
    r.add(0x08);
    r.carry = false;
    r.add(h.table(tables::HOOKS_SERVICE_13_X, r.y as u16 + 40));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.y = r.y.wrapping_add(1);
    if h.ram[BOSS_ACTIVE] < 128 {
        hooks_afe3(h, r);
        return;
    }
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    r.y = r.y.wrapping_add(1);
    hooks_afe3(h, r);
}

// Listing: pair 3, AFE3
pub(super) fn hooks_afe3(h: &mut Hardware, r: &mut Locals) {
    r.a = r.y;
    r.compare(r.a, 0xa0);
    if !r.carry {
        hooks_afea(h, r);
        return;
    }
    r.a = r.nz(0x00);
    hooks_afea(h, r);
}

// Listing: pair 3, AFEA
pub(super) fn hooks_afea(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_STATE + r.x as usize] = r.a;
}

// Listing: pair 3, AFEE
pub(super) fn hooks_service_12(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[MODE];
    r.compare(r.a, 0x02);
    if !(r.zero) {
        if h.ram[OBJ_POSE + r.x as usize] < 128 {
            return hooks_b01b(h, r);
        }
        h.ram[MODE] = 0x06;
        r.a = r.nz(h.ram[STAGE_INDEX]);
        h.ram[SUBMODE] = r.a;
        return r.resume(h);
    }
    if h.ram[OBJ_POSE + r.x as usize] < 128 {
        return hooks_b016(h, r);
    }
    r.a = h.ram[OBJ_DELAY + r.x as usize];
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    h.ram[HEALTH + r.x as usize] = r.a;
    hooks_b016(h, r)
}

// Listing: pair 3, B016
pub(super) fn hooks_b016(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[ATTACKER] = r.a;
    hooks_b01b(h, r)
}

// Listing: pair 3, B01B
pub(super) fn hooks_b01b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[HEALTH + r.x as usize];
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 2];
    if !(r.a == 0) {
        h.ram[BOSS_WORK + 2] = r.nz(h.ram[BOSS_WORK + 2].wrapping_sub(1));
        if !r.zero {
            hooks_b08e(h, r);
            return r.resume(h);
        }
        r.a = h.ram[COLLISION_FLAGS + r.x as usize];
        r.a = r.a | 0x01;
        h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
        r.a = h.ram[BOSS_WORK + 1];
        if r.a >= 0x05 {
            hooks_b041(h, r);
            return r.resume(h);
        }
        r.a = h.ram[BOSS_WORK];
        r.compare(r.a, 0x04);
        if !r.carry {
            hooks_b064(h, r);
            return r.resume(h);
        }
        hooks_b041(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.a = r.a & 0x03;
    r.compare(r.a, 0x02);
    if !(r.zero) {
        if !r.carry {
            return hooks_b0a3(h, r);
        }
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        r.compare(r.a, 0x06);
        if !r.carry {
            hooks_b0df(h, r);
            return r.resume(h);
        }
        if r.carry {
            return hooks_b0aa(h, r);
        }
        return hooks_b0a3(h, r);
    }
    r.a = h.ram[BOSS_WORK + 5];
    r.a = r.left(r.a, false);
    h.ram[WORK5F] = r.a;
    h.ram[BOSS_WORK + 4] = h.ram[BOSS_WORK + 4].wrapping_add(1);
    r.a = h.ram[BOSS_WORK + 4];
    r.a = r.a & 0x01;
    r.carry = false;
    r.add(h.ram[WORK5F]);
    r.y = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_12_MAPPER_VALUE, r.y as u16);
    h.ram[WORK5F] = r.a;
    r.y = h.ram[BOSS_WORK + 7];
    if r.y >= 128 {
        hooks_b155(h, r);
        return r.resume(h);
    }
    r.a = h.table(tables::HOOKS_SERVICE_12_VALUES_4, r.y as u16);
    r.a = r.a | h.ram[BOSS_WORK + 3];
    r.push(h, r.a);
    r.a = h.table(tables::HOOKS_SERVICE_12_VALUES_3, r.y as u16);
    r.a = r.a | h.ram[BOSS_WORK + 3];
    r.y = r.a;
    r.x = h.ram[WORK5F];
    r.a = 0x00;
    hooks_b10e(h, r)
}

// Listing: pair 3, B041
pub(super) fn hooks_b041(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    if h.ram[BOSS_ACTIVE] < 128 {
        hooks_b049(h, r);
        return;
    }
    r.y = r.y.wrapping_add(1);
    hooks_b049(h, r);
}

// Listing: pair 3, B049
pub(super) fn hooks_b049(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK + 5];
    r.compare(r.a, h.table(tables::HOOKS_SERVICE_12_POSE, r.y as u16));
    if r.zero {
        hooks_b054(h, r);
        return;
    }
    h.ram[BOSS_WORK + 5] = h.ram[BOSS_WORK + 5].wrapping_add(1);
    hooks_b054(h, r);
}

// Listing: pair 3, B054
pub(super) fn hooks_b054(h: &mut Hardware, r: &mut Locals) {
    h.ram[BOSS_WORK] = 0x00;
    h.ram[BOSS_WORK + 1] = 0x00;
    r.a = r.nz(0x00);
    h.ram[BOSS_WORK + 3] = r.a;
    h.ram[BOSS_WORK + 4] = r.a;
    hooks_b064(h, r);
}

// Listing: pair 3, B064
pub(super) fn hooks_b064(h: &mut Hardware, r: &mut Locals) {
    hooks_b17c(h, r);
    r.a = h.ram[BOSS_WORK + 6];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.carry = false;
    r.add(h.ram[BOSS_WORK + 7]);
    r.y = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_12_POSE, r.y as u16 + 2);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = 0x00;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    h.ram[BOSS_WORK + 1] = h.ram[BOSS_WORK + 1].wrapping_add(1);
    r.a = h.ram[BOSS_WORK + 7];
    h.ram[BOSS_WORK + 6] = r.a;
    r.a = r.nz(h.table(tables::HOOKS_SERVICE_12_VALUES, r.y as u16));
    h.ram[BOSS_WORK + 7] = r.a;
    hooks_b08e(h, r);
}

// Listing: pair 3, B08E
pub(super) fn hooks_b08e(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B0A3
pub(super) fn hooks_b0a3(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x04);
    if !(!r.carry) {
        return hooks_b0aa(h, r);
    }
    hooks_b0df(h, r);
    r.resume(h)
}

// Listing: pair 3, B0AA
pub(super) fn hooks_b0aa(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.push(h, r.a);
    r.a = r.a & 0x04;
    h.ram[WORK5F] = r.a;
    r.a = 0x00;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.carry = false;
    r.add(0x01);
    r.a = r.a & 0x03;
    r.a = r.a | h.ram[WORK5F];
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = r.nz(r.a & 0x03);
    if !r.zero {
        hooks_b0df(h, r);
        return r.resume(h);
    }
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a & 0xfe;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.y = h.ram[BOSS_WORK + 1];
    r.a = h.table(tables::HOOKS_SERVICE_12_VALUES_2, r.y as u16);
    h.ram[BOSS_WORK + 2] = r.a;
    r.a = r.nz(0x17);
    h.ram[PRIORITY_SOUND] = r.a;
    hooks_b0df(h, r);
    r.resume(h)
}

// Listing: pair 3, B0DF
pub(super) fn hooks_b0df(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B10E
pub(super) fn hooks_b10e(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.carry = false;
        r.add(h.table(tables::HOOKS_SERVICE_12_VALUES_5, r.y as u16));
        r.push(h, r.a);
        r.a = h.table(tables::HOOKS_SERVICE_12_VALUES_7, r.y as u16);
        r.y = r.a;
        let v = r.pop(h);
        r.a = v;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        r.x = h.ram[OBJECT_SLOT];
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        let v = r.pop(h);
        r.a = v;
        r.y = r.a;
        r.x = h.ram[WORK5F];
        r.a = 0x00;
        return hooks_b126(h, r);
    }
}

// Listing: pair 3, B126
pub(super) fn hooks_b126(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.carry = false;
        r.add(h.table(tables::HOOKS_SERVICE_12_VALUES_6, r.y as u16));
        r.push(h, r.a);
        r.a = h.table(tables::HOOKS_SERVICE_12_VALUES_7, r.y as u16);
        r.y = r.a;
        let v = r.pop(h);
        r.a = v;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        r.x = h.ram[OBJECT_SLOT];
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        r.a = r.y;
        r.a = r.a & 0x0f;
        h.ram[BOSS_WORK + 3] = r.a;
        r.a = h.ram[OBJ_XLO + r.x as usize];
        if r.a < 0x38 {
            hooks_b155(h, r);
            return r.resume(h);
        }
        if r.a >= 0xa9 {
            hooks_b155(h, r);
            return r.resume(h);
        }
        r.a = h.ram[OBJ_YLO + r.x as usize];
        if r.a < 0x3e {
            hooks_b155(h, r);
            return r.resume(h);
        }
        r.compare(r.a, 0x93);
        if !(r.carry) {
            return r.resume(h);
        }
        hooks_b155(h, r);
        return r.resume(h);
    }
}

// Listing: pair 3, B155
pub(super) fn hooks_b155(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[BOSS_WORK + 6];
    r.a = h.table(tables::HOOKS_SERVICE_12_X, r.y as u16);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_12_X, r.y as u16 + 4);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = 0x00;
    h.ram[VELOCITY_Y + r.x as usize] = 0x00;
    h.ram[OBJ_FRAME + r.x as usize] = 0x00;
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.carry = false;
    r.add(0x01);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
}

// Listing: pair 3, B17C
pub(super) fn hooks_b17c(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    r.a = h.ram[OBJ_YLO];
    if r.a < 0x68 {
        hooks_b187(h, r);
        return;
    }
    r.y = 0x02;
    hooks_b187(h, r);
}

// Listing: pair 3, B187
pub(super) fn hooks_b187(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO];
    r.compare(r.a, 0x70);
    if !r.carry {
        hooks_b18f(h, r);
        return;
    }
    r.y = r.nz(r.y.wrapping_add(1));
    hooks_b18f(h, r);
}

// Listing: pair 3, B18F
pub(super) fn hooks_b18f(h: &mut Hardware, r: &mut Locals) {
    h.ram[BOSS_WORK + 7] = r.y;
}

// Listing: pair 3, B351
pub(super) fn hooks_service_10(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    hooks_service_01(h, r);
    r.a = h.ram[VELOCITY_X + r.x as usize];
    if r.a != 0x80 {
        return hooks_b376(h, r);
    }
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
    h.ram[OBJ_PHASE + r.x as usize] = 0x00;
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, 0x19);
    if !r.zero {
        return hooks_b371(h, r);
    }
    r.a = 0x15;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    hooks_b371(h, r)
}

// Listing: pair 3, B371
pub(super) fn hooks_b371(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    hooks_service_01(h, r);
    hooks_b376(h, r)
}

// Listing: pair 3, B376
pub(super) fn hooks_b376(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
        r.a = h.ram[BOSS_WORK];
        r.compare(r.a, 0x03);
        if !r.zero {
            return hooks_ba2c(h, r);
        }
        h.ram[MODE] = 0x06;
        r.a = h.ram[STAGE_INDEX];
        h.ram[SUBMODE] = r.a;
        r.a = 0x0f;
        h.ram[PALETTE_BUFFER + 16] = r.a;
        h.ram[PALETTE_BUFFER + 17] = r.a;
        h.ram[PALETTE_BUFFER + 18] = r.a;
        return hooks_ba2c(h, r);
    }
    if r.zero {
        r.a = h.ram[OBJ_DELAY + r.x as usize];
        r.carry = true;
        r.add(!0x01);
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        if r.carry {
            hooks_b3c8(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_TIMER + r.x as usize] = r.nz(h.ram[OBJ_TIMER + r.x as usize].wrapping_sub(1));
        if !(r.negative) {
            hooks_b3c8(h, r);
            return r.resume(h);
        }
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        if r.a & 0x03 != 0 {
            r.a = r.nz(0x00);
            h.ram[OBJ_DELAY + r.x as usize] = r.a;
            h.ram[OBJ_TIMER + r.x as usize] = r.a;
            return r.resume(h);
        }
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        if r.a & 0x04 == 0 {
            hooks_b433(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
        hooks_b433(h, r);
        return r.resume(h);
    }
    r.y = r.a;
    r.compare(r.a, 0x03);
    if !r.carry {
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        r.compare(r.a, 0x07);
        if !r.zero {
            hooks_b3e4(h, r);
            return r.resume(h);
        }
        r.a = h.table(tables::HOOKS_SERVICE_10_POSE, r.y as u16);
        h.ram[OBJ_POSE + r.x as usize] = r.a;
        r.a = h.table(tables::HOOKS_SERVICE_10_FRAME, r.y as u16);
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        r.a = h.ram[COLLISION_FLAGS + r.x as usize];
        r.a = r.nz(r.a & 0xfe);
        h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
        hooks_b3e4(h, r);
        return r.resume(h);
    }
    if !(r.zero) {
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        r.compare(r.a, 0x07);
        if !r.zero {
            hooks_b3b7(h, r);
            return r.resume(h);
        }
        r.a = h.table(tables::HOOKS_SERVICE_10_POSE, r.y as u16);
        h.ram[OBJ_POSE + r.x as usize] = r.a;
        r.a = r.nz(h.table(tables::HOOKS_SERVICE_10_FRAME, r.y as u16));
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        hooks_b3b7(h, r);
        return r.resume(h);
    }
    r.a = h.ram[HEALTH + r.x as usize];
    r.compare(r.a, h.ram[PREVIOUS_HEALTH + r.x as usize]);
    if r.zero {
        hooks_b421(h, r);
        return r.resume(h);
    }
    h.ram[PREVIOUS_HEALTH + r.x as usize] = r.a;
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a | 0x01;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    h.ram[OBJ_TIMER + r.x as usize] = 0x01;
    h.ram[OBJ_DELAY + r.x as usize] = 0x68;
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    if r.a & 0x04 == 0 {
        hooks_b40c(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    hooks_b40c(h, r);
    r.resume(h)
}

// Listing: pair 3, B3B7
pub(super) fn hooks_b3b7(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B3C8
pub(super) fn hooks_b3c8(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B3E4
pub(super) fn hooks_b3e4(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B40C
pub(super) fn hooks_b40c(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.a = r.a & 0x03;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    r.a = r.nz(h.ram[HEALTH + r.x as usize]);
    if !r.zero {
        hooks_b421(h, r);
        return;
    }
    r.a = r.nz(0x3f);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    hooks_b421(h, r);
}

// Listing: pair 3, B421
pub(super) fn hooks_b421(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B433
pub(super) fn hooks_b433(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
}

// Listing: pair 3, B455
pub(super) fn hooks_b455(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x05;
    hooks_b457(h, r)
}

// Listing: pair 3, B457
pub(super) fn hooks_b457(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        if h.ram[OBJ_ACTIVE + r.x as usize] == 0 {
            r.a = h.ram[OBJECT_SLOT];
            r.push(h, r.a);
            r.y = r.nz(r.a);
            h.ram[OBJECT_SLOT] = r.x;
            r.save_return(h, at::HOOKS_B46F);
            return at::COMMON_D45E;
        }
        r.x = r.x.wrapping_add(1);
        r.compare(r.x, 0x0e);
        if !r.zero {
            continue;
        }
        r.x = h.ram[OBJECT_SLOT];
        return hooks_b498(h, r);
    }
}

// Listing: pair 3, B46F
pub(super) fn hooks_b46f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    r.compare(r.a, 0xf0);
    if !r.carry {
        return hooks_b484(h, r);
    }
    r.add(!0xf0);
    hooks_b484(h, r)
}

// Listing: pair 3, B484
pub(super) fn hooks_b484(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = 0x01;
    r.a = r.nz(0x00);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_B494);
    at::HOOKS_BA2C
}

// Listing: pair 3, B494
pub(super) fn hooks_b494(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    hooks_b498(h, r)
}

// Listing: pair 3, B498
pub(super) fn hooks_b498(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_STATE + r.x as usize] = 0x00;
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a & 0x10;
    r.a = r.a | 0x05;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.a = r.nz(0x03);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    hooks_b551(h, r)
}

// Listing: pair 3, B4AF
pub(super) fn hooks_service_0f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[BOSS_WORK];
    if r.x == 0 {
        return hooks_b4e3(h, r);
    }
    h.ram[BOSS_TIMEOUT] = r.nz(h.ram[BOSS_TIMEOUT].wrapping_add(1));
    if !r.zero {
        return hooks_b4e3(h, r);
    }
    h.ram[BOSS_TIMEOUT + 1] = r.nz(h.ram[BOSS_TIMEOUT + 1].wrapping_add(1));
    if !r.zero {
        return hooks_b4e3(h, r);
    }
    r.x = 0x00;
    h.ram[BOSS_WORK] = r.x;
    r.y = 0x04;
    hooks_b4c5(h, r)
}

// Listing: pair 3, B4C5
pub(super) fn hooks_b4c5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_POSE + 19 + r.y as usize];
    if r.a != 0x03 {
        return hooks_b4e0(h, r);
    }
    h.ram[OBJ_POSE + 19 + r.y as usize] = 0x04;
    h.ram[OBJ_TIMER + 19 + r.y as usize] = 0x3c;
    h.ram[HEALTH + 19 + r.y as usize] = 0x14;
    r.a = 0x02;
    h.ram[COLLISION_FLAGS + 19 + r.y as usize] = r.a;
    hooks_b4e0(h, r)
}

// Listing: pair 3, B4E0
pub(super) fn hooks_b4e0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = r.y.wrapping_sub(1);
    if r.y < 128 {
        return at::HOOKS_B4C5;
    }
    hooks_b4e3(h, r)
}

// Listing: pair 3, B4E3
pub(super) fn hooks_b4e3(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[HALF_SECONDS] = h.ram[HALF_SECONDS].wrapping_add(1);
    r.a = h.ram[HALF_SECONDS];
    r.compare(r.a, h.table(tables::HOOKS_SERVICE_0F_VALUES, r.x as u16));
    if !r.zero {
        return hooks_service_0e(h, r);
    }
    r.a = 0x00;
    h.ram[HALF_SECONDS] = r.a;
    h.ram[BOSS_WORK + 1] = h.ram[BOSS_WORK + 1].wrapping_add(1);
    r.a = h.ram[BOSS_WORK + 1];
    r.a = r.a & 0x3f;
    h.ram[BOSS_WORK + 1] = r.a;
    hooks_service_0e(h, r)
}

// Listing: pair 3, B4FE
pub(super) fn hooks_service_0e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !r.negative {
        return hooks_b551(h, r);
    }
    r.a = h.ram[MODE];
    if r.a != 0x02 {
        return hooks_b510(h, r);
    }
    r.a = 0x00;
    h.ram[ATTACKER] = r.a;
    hooks_b510(h, r)
}

// Listing: pair 3, B510
pub(super) fn hooks_b510(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
    r.a = h.ram[BOSS_WORK];
    r.compare(r.a, 0x05);
    if !r.zero {
        return hooks_b523(h, r);
    }
    h.ram[MODE] = 0x06;
    r.a = h.ram[STAGE_INDEX];
    h.ram[SUBMODE] = r.a;
    hooks_b523(h, r)
}

// Listing: pair 3, B523
pub(super) fn hooks_b523(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_TIMEOUT] = 0xe0;
    r.a = 0xe3;
    h.ram[BOSS_TIMEOUT + 1] = r.a;
    at::HOOKS_B455
}

// Listing: pair 3, B530
pub(super) fn hooks_b530(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_TIMER + r.x as usize] = r.nz(h.ram[OBJ_TIMER + r.x as usize].wrapping_sub(1));
    if !r.zero {
        hooks_b53f(h, r);
        return;
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x00;
    r.a = r.nz(0x04);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    hooks_b53f(h, r);
}

// Listing: pair 3, B53F
pub(super) fn hooks_b53f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B540
pub(super) fn hooks_b540(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x06);
    if !r.zero {
        return hooks_b5a3(h, r);
    }
    r.a = r.nz(0x00);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    if r.zero {
        return hooks_b5a3(h, r);
    }
    hooks_b551(h, r)
}

// Listing: pair 3, B551
pub(super) fn hooks_b551(h: &mut Hardware, r: &mut Locals) -> u16 {
    if r.zero {
        if h.ram[HALF_SECONDS] != 0 {
            return hooks_b5a3(h, r);
        }
        r.a = h.ram[OBJECT_SLOT];
        r.carry = true;
        r.add(!0x13);
        r.x = r.a;
        r.y = h.ram[BOSS_WORK + 1];
        if h.ram[BOSS_ACTIVE] >= 128 {
            return hooks_b584(h, r);
        }
        r.a = h.table(tables::HOOKS_SERVICE_0E_VALUES_2, r.y as u16);
        if r.a != 0 {
            return hooks_b587(h, r);
        }
        return hooks_b584(h, r);
    }
    r.compare(r.a, 0x04);
    if r.carry {
        hooks_b530(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x03);
    if r.zero {
        return hooks_b5a3(h, r);
    }
    if r.a == 0x02 {
        return at::HOOKS_B540;
    }
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x05);
    if r.zero {
        return hooks_b603(h, r);
    }
    if r.carry {
        return hooks_b5b5(h, r);
    }
    r.resume(h)
}

// Listing: pair 3, B569
pub(super) fn hooks_b569(h: &mut Hardware, r: &mut Locals) -> u16 {
    hooks_b603(h, r)
}

// Listing: pair 3, B584
pub(super) fn hooks_b584(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::HOOKS_SERVICE_0E_VALUES_3, r.y as u16);
    hooks_b587(h, r)
}

// Listing: pair 3, B587
pub(super) fn hooks_b587(h: &mut Hardware, r: &mut Locals) -> u16 {
    if r.x == 0x00 {
        return hooks_b58f(h, r);
    }
    hooks_b58b(h, r)
}

// Listing: pair 3, B58B
pub(super) fn hooks_b58b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = r.left(r.a, false);
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        return hooks_b58f(h, r);
    }
}

// Listing: pair 3, B58F
pub(super) fn hooks_b58f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    if !r.carry {
        return hooks_b5a3(h, r);
    }
    r.x = h.ram[OBJECT_SLOT];
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    h.ram[OBJ_FRAME + r.x as usize] = 0x00;
    r.a = 0x80;
    h.ram[ANIMATING + r.x as usize] = r.a;
    hooks_b5a3(h, r)
}

// Listing: pair 3, B5A3
pub(super) fn hooks_b5a3(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if !(h.ram[PALETTE_UPLOAD + r.x as usize] < 128) {
        return hooks_b5b5(h, r);
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, 0x03);
    if r.zero {
        return hooks_b5b5(h, r);
    }
    r.resume(h)
}

// Listing: pair 3, B5B5
pub(super) fn hooks_b5b5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    r.a = r.nz(h.ram[OBJ_ACTIVE + r.y as usize]);
    if r.zero {
        hooks_b602(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.carry = true;
    r.add(!0x13);
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.ram[BOSS_TILES + r.y as usize];
    r.carry = true;
    r.add(!0x01);
    h.ram[BOSS_TILES + r.y as usize] = r.a;
    r.a = r.a & 0x1f;
    r.compare(r.a, 0x1f);
    if !r.zero {
        return hooks_b62b(h, r);
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if r.a == 0 {
        return hooks_b5e6(h, r);
    }
    r.compare(r.a, 0x03);
    if r.zero {
        return hooks_b5e6(h, r);
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    r.a = 0x00;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    hooks_b5e6(h, r)
}

// Listing: pair 3, B5E6
pub(super) fn hooks_b5e6(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[ANIMATING + r.x as usize] = 0x80;
    r.a = h.ram[PALETTE_UPLOAD + r.x as usize];
    r.a = r.nz(r.a ^ 0x80);
    h.ram[PALETTE_UPLOAD + r.x as usize] = r.a;
    if r.negative {
        return hooks_b606(h, r);
    }
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    h.ram[OBJ_ACTIVE + r.y as usize] = 0x00;
    r.a = r.nz(0x04);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    hooks_b602(h, r);
    r.resume(h)
}

// Listing: pair 3, B602
pub(super) fn hooks_b602(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B603
pub(super) fn hooks_b603(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::HOOKS_B606);
    at::HOOKS_B6CF
}

// Listing: pair 3, B606
pub(super) fn hooks_b606(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJECT_SLOT];
    r.x = r.a;
    r.carry = true;
    r.add(!0x13);
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_0E_VALUES, r.y as u16);
    h.ram[BOSS_TILES + r.y as usize] = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_0E_VALUES, r.y as u16 + 1);
    h.ram[BOSS_TILES + 1 + r.y as usize] = r.a;
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if r.a == 0x02 {
        return hooks_b62b(h, r);
    }
    h.ram[ANIMATING + r.x as usize] = 0x00;
    r.a = 0x06;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    hooks_b62b(h, r)
}

// Listing: pair 3, B62B
pub(super) fn hooks_b62b(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[PALETTE_UPLOAD + r.x as usize] >= 128) {
        r.x = h.ram[QUEUE_WRITE];
        r.a = 0x04;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = h.ram[BOSS_TILES + 1 + r.y as usize];
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = h.ram[BOSS_TILES + r.y as usize];
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = 0x01;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = 0x3e;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = 0x04;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = h.ram[BOSS_TILES + r.y as usize];
        r.carry = false;
        r.add(0x20);
        h.ram[short(VRAM_QUEUE + 1, r.x)] = r.a;
        r.a = h.ram[BOSS_TILES + 1 + r.y as usize];
        r.add(0x00);
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.x = r.x.wrapping_add(1);
        r.a = 0x01;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = 0x3f;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.a = 0x00;
        h.ram[short(VRAM_QUEUE, r.x)] = r.a;
        h.ram[QUEUE_READ] = r.a;
        h.ram[QUEUE_WRITE] = r.x;
        r.x = r.nz(h.ram[OBJECT_SLOT]);
        return r.resume(h);
    }
    r.x = h.ram[QUEUE_WRITE];
    h.ram[WORK61] = r.y;
    r.a = 0x04;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[BOSS_TILES + 1 + r.y as usize];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[BOSS_TILES + r.y as usize];
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x01;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[BOSS_TILES + r.y as usize];
    r.a = r.a & 0x03;
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_0E_UPLOAD, r.y as u16);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.y = h.ram[WORK61];
    r.a = 0x04;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[BOSS_TILES + r.y as usize];
    r.carry = false;
    r.add(0x20);
    h.ram[short(VRAM_QUEUE + 1, r.x)] = r.a;
    r.a = h.ram[BOSS_TILES + 1 + r.y as usize];
    r.add(0x00);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.x = r.x.wrapping_add(1);
    r.a = 0x01;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.a = h.table(tables::HOOKS_SERVICE_0E_UPLOAD, r.y as u16 + 4);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x00;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_READ] = r.a;
    h.ram[QUEUE_WRITE] = r.x;
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    hooks_b6ce(h, r);
    r.resume(h)
}

// Listing: pair 3, B6CE
pub(super) fn hooks_b6ce(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B6CF
pub(super) fn hooks_b6cf(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::HOOKS_B6D2);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 3, B6D2
pub(super) fn hooks_b6d2(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        hooks_b6ce(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(r.x);
    h.ram[OBJ_TIMER + r.y as usize] = r.a;
    r.save_return(h, at::HOOKS_B6E1);
    at::COMMON_D45E
}

// Listing: pair 3, B6E1
pub(super) fn hooks_b6e1(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x34;
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x40;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_XHI + r.x as usize] = 0x00;
    h.ram[OBJ_YHI + r.x as usize] = 0x00;
    r.a = r.nz(0xf8);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_B70D);
    at::HOOKS_BEEB
}

// Listing: pair 3, B70D
pub(super) fn hooks_b70d(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.a = r.nz(0x15);
    h.ram[PRIORITY_SOUND] = r.a;
    r.resume(h)
}

// Listing: pair 3, B7AD
pub(super) fn hooks_service_0a(h: &mut Hardware, r: &mut Locals) {
    r.a = 0xfc;
    r.x = h.ram[OBJECT_SLOT];
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_sub(1);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    if r.a != 0 {
        hooks_b7c1(h, r);
        return;
    }
    r.a = 0x04;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    hooks_b7c1(h, r);
}

// Listing: pair 3, B7C1
pub(super) fn hooks_b7c1(h: &mut Hardware, r: &mut Locals) {
    if r.a & 0x01 != 0 {
        hooks_b7e1(h, r);
        return;
    }
    hooks_b7c5(h, r);
}

// Listing: pair 3, B7C5
pub(super) fn hooks_b7c5(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_FRAME + r.x as usize] = h.ram[OBJ_FRAME + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.a = r.nz(r.a & 0x07);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    if !r.zero {
        hooks_b7e1(h, r);
        return;
    }
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if r.a < 0x04 {
        hooks_b7e1(h, r);
        return;
    }
    r.a = 0x03;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    hooks_b7e1(h, r);
}

// Listing: pair 3, B7E1
pub(super) fn hooks_b7e1(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x20);
    if !r.zero {
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = r.nz(0x80);
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        return;
    }
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
}

// Listing: pair 3, B800
pub(super) fn hooks_service_0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_sub(1);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, 0xff);
    if !r.zero {
        return hooks_b811(h, r);
    }
    r.a = 0x0f;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    hooks_b811(h, r)
}

// Listing: pair 3, B811
pub(super) fn hooks_b811(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.push(h, r.a);
    r.a = r.nz(r.a & 0x01);
    if !r.zero {
        hooks_b7e1(h, r);
        return hooks_b81f(h, r);
    }
    hooks_b7c5(h, r);
    hooks_b81f(h, r)
}

// Listing: pair 3, B81F
pub(super) fn hooks_b81f(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, 0x03);
    if r.zero {
        r.a = r.nz(0x04);
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        return r.resume(h);
    }
    r.a = h.table(tables::HOOKS_SERVICE_0B_Y, r.y as u16);
    r.carry = false;
    r.add(h.ram[OBJ_YLO + r.x as usize]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(h.table(tables::HOOKS_SERVICE_0B_Y, r.y as u16 + 1));
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    r.resume(h)
}

// Listing: pair 3, B868
pub(super) fn hooks_service_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[MODE];
    r.compare(r.a, 0x02);
    if r.zero {
        r.a = 0x00;
        h.ram[ATTACKER] = r.a;
        return hooks_b894(h, r);
    }
    if h.ram[OBJ_POSE + r.x as usize] < 128 {
        return hooks_b894(h, r);
    }
    h.ram[OBJ_DELAY + r.x as usize] = 0x03;
    r.a = 0x05;
    h.ram[HEALTH + r.x as usize] = r.a;
    r.y = r.nz(0x03);
    hooks_b9ee(h, r);
    r.save_return(h, at::HOOKS_B887);
    at::HOOKS_BA2C
}

// Listing: pair 3, B887
pub(super) fn hooks_b887(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(0x00);
    h.ram[OBJ_VARIANT + r.x as usize] = r.a;
}

// Listing: pair 3, B894
pub(super) fn hooks_b894(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TIMER + r.x as usize] = r.nz(h.ram[OBJ_TIMER + r.x as usize].wrapping_sub(1));
    if !r.zero {
        return hooks_b8d5(h, r);
    }
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
    r.y = h.ram[OBJ_STATE + r.x as usize];
    if r.y < 0x0a {
        return hooks_b8a9(h, r);
    }
    r.a = 0x00;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.y = r.a;
    hooks_b8a9(h, r)
}

// Listing: pair 3, B8A9
pub(super) fn hooks_b8a9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::HOOKS_SERVICE_08_TIMER, r.y as u16);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = r.y;
    if r.a & 0x01 != 0 {
        return hooks_b8e4(h, r);
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    if r.negative {
        return hooks_b8e0(h, r);
    }
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        return hooks_b8e0(h, r);
    }
    if !r.zero {
        return hooks_b8d1(h, r);
    }
    r.a = h.ram[PROBE_X];
    if r.a < h.ram[OBJ_XLO] {
        return hooks_b8e0(h, r);
    }
    hooks_b8d1(h, r)
}

// Listing: pair 3, B8D1
pub(super) fn hooks_b8d1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0xff;
    if r.a != 0 {
        return hooks_b8e6(h, r);
    }
    hooks_b8d5(h, r)
}

// Listing: pair 3, B8D5
pub(super) fn hooks_b8d5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    if r.a >= 0xd8 {
        return at::HOOKS_B8D1;
    }
    if r.a >= 0x02 {
        return hooks_b8e9(h, r);
    }
    hooks_b8e0(h, r)
}

// Listing: pair 3, B8E0
pub(super) fn hooks_b8e0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x01;
    if r.a != 0 {
        return hooks_b8e6(h, r);
    }
    hooks_b8e4(h, r)
}

// Listing: pair 3, B8E4
pub(super) fn hooks_b8e4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    hooks_b8e6(h, r)
}

// Listing: pair 3, B8E6
pub(super) fn hooks_b8e6(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    hooks_b8e9(h, r)
}

// Listing: pair 3, B8E9
pub(super) fn hooks_b8e9(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_DELAY + r.x as usize] = h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1);
    r.y = h.ram[OBJ_DELAY + r.x as usize];
    r.compare(r.y, 0x08);
    if !r.zero {
        return hooks_b8ff(h, r);
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    if !(r.zero) {
        return hooks_b8ff(h, r);
    }
    hooks_b975(h, r);
    r.resume(h)
}

// Listing: pair 3, B8FF
pub(super) fn hooks_b8ff(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.y, 0x00);
    if !r.zero {
        hooks_b975(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_PHASE + r.x as usize] = h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1);
    r.y = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.y, 0x04);
    if !r.carry {
        return hooks_b913(h, r);
    }
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.y = r.a;
    hooks_b913(h, r)
}

// Listing: pair 3, B913
pub(super) fn hooks_b913(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::HOOKS_SERVICE_08_TIMER_2, r.y as u16);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_B921);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 3, B921
pub(super) fn hooks_b921(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        hooks_b975(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::HOOKS_B92C);
    at::COMMON_D45E
}

// Listing: pair 3, B92C
pub(super) fn hooks_b92c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.y;
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if h.ram[OBJ_RENDER_FLAGS + r.y as usize] >= 128 {
        return hooks_b951(h, r);
    }
    h.ram[OBJ_TYPE + r.x as usize] = 0x23;
    h.ram[OBJ_STATE + r.x as usize] = 0x00;
    h.ram[OBJ_YHI + r.x as usize] = 0xff;
    r.a = 0xe8;
    if r.a != 0 {
        return hooks_b95d(h, r);
    }
    hooks_b951(h, r)
}

// Listing: pair 3, B951
pub(super) fn hooks_b951(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x22;
    h.ram[OBJ_STATE + r.x as usize] = 0x04;
    r.a = 0xf8;
    hooks_b95d(h, r)
}

// Listing: pair 3, B95D
pub(super) fn hooks_b95d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.carry = false;
    r.add(h.ram[OBJ_YLO + r.y as usize]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[ANIMATING + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_B96C);
    at::HOOKS_BEEB
}

// Listing: pair 3, B96C
pub(super) fn hooks_b96c(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    r.a = r.nz(0x16);
    h.ram[PRIORITY_SOUND] = r.a;
    hooks_b975(h, r);
    r.resume(h)
}

// Listing: pair 3, B975
pub(super) fn hooks_b975(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B984
pub(super) fn hooks_service_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        h.ram[MODE] = 0x06;
        r.a = h.ram[STAGE_INDEX];
        h.ram[SUBMODE] = r.a;
        return hooks_ba2c(h, r);
    }
    if r.zero {
        hooks_b9a8(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    if r.a < 0x04 {
        hooks_b9a8(h, r);
        return r.resume(h);
    }
    r.a = 0x00;
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    hooks_b9a8(h, r);
    r.resume(h)
}

// Listing: pair 3, B9A8
pub(super) fn hooks_b9a8(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    if r.a < 0x10 {
        hooks_b9b3(h, r);
        return;
    }
    if r.a < 0xd0 {
        hooks_b9cd(h, r);
        return;
    }
    hooks_b9b3(h, r);
}

// Listing: pair 3, B9B3
pub(super) fn hooks_b9b3(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[VELOCITY_X + r.x as usize];
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    h.ram[OBJ_FRAME + r.x as usize] = 0x00;
    r.a = 0x18;
    h.ram[PRIORITY_SOUND] = r.a;
    hooks_b9cd(h, r);
}

// Listing: pair 3, B9CD
pub(super) fn hooks_b9cd(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    if r.a < 0x40 {
        hooks_b9d8(h, r);
        return;
    }
    r.compare(r.a, 0x90);
    if !r.carry {
        hooks_b9ed(h, r);
        return;
    }
    hooks_b9d8(h, r);
}

// Listing: pair 3, B9D8
pub(super) fn hooks_b9d8(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[VELOCITY_Y + r.x as usize];
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    hooks_b9ed(h, r);
}

// Listing: pair 3, B9ED
pub(super) fn hooks_b9ed(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, B9EE
pub(super) fn hooks_b9ee(h: &mut Hardware, r: &mut Locals) {
    r.a = r.y;
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_VALUES, r.y as u16));
    h.ram[SPAWN_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(h.table(tables::HOOKS_VALUES, r.y as u16 + 1));
    h.ram[SPAWN_X + 1] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_VALUES_2, r.y as u16));
    h.ram[SPAWN_Y] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(h.table(tables::HOOKS_VALUES_2, r.y as u16 + 1));
    h.ram[SPAWN_Y + 1] = r.a;
}

// Listing: pair 3, BA2C
pub(super) fn hooks_ba2c(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = r.x;
    r.a = 0x0a;
    r.x = r.nz(0x02);
    r.save_return(h, at::HOOKS_BA35);
    at::CALL_BANKED
}

// Listing: pair 3, BA35
pub(super) fn hooks_ba35(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
}

// Listing: pair 3, BA38
pub(super) fn hooks_service_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[BOSS_ACTIVE] < 128 {
        return hooks_service_07(h, r);
    }
    r.a = h.ram[SPRITE_PASS];
    r.x = h.ram[OBJECT_SLOT];
    if r.a & 0x01 != 0 {
        return hooks_service_07(h, r);
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
    if !r.zero {
        return hooks_service_07(h, r);
    }
    r.a = r.nz(0x2d);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_BA53);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 3, BA53
pub(super) fn hooks_ba53(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return hooks_service_07(h, r);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::HOOKS_BA5E);
    at::COMMON_D45E
}

// Listing: pair 3, BA5E
pub(super) fn hooks_ba5e(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    if h.ram[OBJ_RENDER_FLAGS] < 128 {
        return hooks_ba78(h, r);
    }
    r.a = 0x08;
    if r.a != 0 {
        return hooks_ba7a(h, r);
    }
    hooks_ba78(h, r)
}

// Listing: pair 3, BA78
pub(super) fn hooks_ba78(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x28;
    hooks_ba7a(h, r)
}

// Listing: pair 3, BA7A
pub(super) fn hooks_ba7a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.carry = false;
    r.add(h.ram[OBJ_YLO + r.y as usize]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = r.nz(0xfe);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_BA89);
    at::HOOKS_BEEB
}

// Listing: pair 3, BA89
pub(super) fn hooks_ba89(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    hooks_service_07(h, r)
}

// Listing: pair 3, BA8C
pub(super) fn hooks_service_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        h.ram[BOSS_WORK] = 0x80;
        h.ram[OBJ_DELAY + r.x as usize] = 0x03;
        h.ram[HEALTH + r.x as usize] = 0x05;
        r.a = h.ram[OBJ_TIMER + r.x as usize];
        r.push(h, r.a);
        r.a = 0x80;
        h.ram[SPAWN_X + 1] = r.a;
        r.y = r.nz(0x01);
        hooks_b9ee(h, r);
        r.save_return(h, at::HOOKS_BAB3);
        return at::HOOKS_BA2C;
    }
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    r.a = h.ram[HEALTH + r.x as usize];
    r.compare(r.a, h.ram[HEALTH + r.y as usize]);
    if r.zero {
        hooks_bb15(h, r);
        return r.resume(h);
    }
    if !r.carry {
        hooks_bb12(h, r);
        return r.resume(h);
    }
    r.a = h.ram[HEALTH + r.y as usize];
    h.ram[HEALTH + r.x as usize] = r.a;
    hooks_bb12(h, r);
    r.resume(h)
}

// Listing: pair 3, BAB3
pub(super) fn hooks_bab3(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0f;
    h.ram[PRIORITY_SOUND] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.x = r.a;
    r.y = h.ram[OBJECT_SLOT];
    h.ram[OBJ_TIMER + r.y as usize] = 0x80;
    h.ram[OBJ_VARIANT + r.y as usize] = 0x00;
    h.ram[OBJ_STATE + r.x as usize] = 0x02;
    h.ram[OBJ_PHASE + r.x as usize] = 0x00;
    h.ram[OBJ_TYPE + r.x as usize] = 0x03;
    h.ram[OBJ_DELAY + r.x as usize] = 0x03;
    h.ram[HEALTH + r.x as usize] = 0x07;
    h.ram[OBJ_TIMER + r.x as usize] = 0x80;
    h.ram[OBJ_VARIANT + r.x as usize] = 0x00;
    r.a = h.ram[SPAWN_X + 1];
    if r.a < 128 {
        hooks_bafc(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.compare(r.a, 0xb0);
    if !r.carry {
        hooks_baf7(h, r);
        return r.resume(h);
    }
    r.y = r.nz(0x01);
    if !r.zero {
        hooks_baf9(h, r);
        return r.resume(h);
    }
    hooks_baf7(h, r);
    r.resume(h)
}

// Listing: pair 3, BAF7
pub(super) fn hooks_baf7(h: &mut Hardware, r: &mut Locals) {
    r.y = r.nz(0x00);
    hooks_baf9(h, r);
}

// Listing: pair 3, BAF9
pub(super) fn hooks_baf9(h: &mut Hardware, r: &mut Locals) {
    hooks_b9ee(h, r);
    hooks_bafc(h, r);
}

// Listing: pair 3, BAFC
pub(super) fn hooks_bafc(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
}

// Listing: pair 3, BB12
pub(super) fn hooks_bb12(h: &mut Hardware, r: &mut Locals) {
    h.ram[HEALTH + r.y as usize] = r.a;
    hooks_bb15(h, r);
}

// Listing: pair 3, BB15
pub(super) fn hooks_bb15(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x03;
    r.compare(r.a, 0x01);
    if !r.zero {
        hooks_bb26(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a ^ 0x80;
    h.ram[OBJ_RENDER_FLAGS + r.y as usize] = r.a;
    hooks_bb26(h, r);
}

// Listing: pair 3, BB26
pub(super) fn hooks_bb26(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SPRITE_PASS];
    if r.a & 0x01 != 0 {
        hooks_bb35(h, r);
        return;
    }
    h.ram[OBJ_XLO + r.x as usize] = r.nz(h.ram[OBJ_XLO + r.x as usize].wrapping_add(1));
    if !r.zero {
        hooks_bb35(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    hooks_bb35(h, r);
}

// Listing: pair 3, BB35
pub(super) fn hooks_bb35(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0xff);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 3, BB3B
pub(super) fn hooks_bb3b(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::QUEUE_PALETTE
}

// Listing: pair 3, BB3E
pub(super) fn hooks_service_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    r.x = r.nz(h.ram[DEFEAT_CAUSE]);
    h.ram[WORK5F] = r.a;
    r.save_return(h, at::HOOKS_BB48);
    at::HOOKS_BBF5
}

// Listing: pair 3, BB48
pub(super) fn hooks_bb48(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_WORK + 1] = r.nz(h.ram[BOSS_WORK + 1].wrapping_sub(1));
    if !r.zero {
        return at::QUEUE_PALETTE;
    }
    h.ram[BOSS_WORK + 2] = r.nz(h.ram[BOSS_WORK + 2].wrapping_sub(1));
    if !r.negative {
        return hooks_bb5c(h, r);
    }
    h.ram[BOSS_WORK + 2] = 0x02;
    r.a = r.nz(0x95);
    h.ram[BOSS_WORK + 1] = r.a;
    hooks_bb5c(h, r)
}

// Listing: pair 3, BB5C
pub(super) fn hooks_bb5c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::HOOKS_BB5F);
    at::HOOKS_BEB1
}

// Listing: pair 3, BB5F
pub(super) fn hooks_bb5f(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_WORK + 3] = r.a;
    r.save_return(h, at::HOOKS_BB65);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 3, BB65
pub(super) fn hooks_bb65(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return at::QUEUE_PALETTE;
    }
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::HOOKS_BB6F);
    at::COMMON_D45E
}

// Listing: pair 3, BB6F
pub(super) fn hooks_bb6f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[RANDOM_SEED];
    r.a = r.a & 0x3c;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.y = r.a;
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(h.table(tables::HOOKS_SERVICE_02_SCREEN_X, r.y as u16));
    r.a = r.nz(r.a & 0x0f);
    h.ram[SCREEN_X] = r.a;
    r.push(h, r.a);
    r.save_return(h, at::HOOKS_BB86);
    at::HOOKS_BECF
}

// Listing: pair 3, BB86
pub(super) fn hooks_bb86(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x10);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::HOOKS_BB8E);
    at::HOOKS_BEEB
}

// Listing: pair 3, BB8E
pub(super) fn hooks_bb8e(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[SCREEN_X] = r.a;
    r.y = h.ram[OBJECT_SLOT];
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    h.ram[OBJ_XLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    h.ram[OBJ_XHI + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_YLO + r.y as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 1];
    r.carry = false;
    r.add(0x1e);
    h.ram[BOSS_WORK + 1] = r.a;
    if h.ram[BOSS_ACTIVE] < 128 {
        return hooks_bbdd(h, r);
    }
    r.a = h.ram[BOSS_WORK + 2];
    r.compare(r.a, 0x01);
    if !r.zero {
        return hooks_bbdd(h, r);
    }
    h.ram[OBJ_TYPE + r.y as usize] = 0x6f;
    h.ram[OBJ_TIMER + r.y as usize] = 0x78;
    h.ram[OBJ_POSE + r.y as usize] = 0x02;
    h.ram[COLLISION_FLAGS + r.y as usize] = 0x02;
    r.a = h.ram[SCREEN_X];
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    h.ram[OBJ_PHASE + r.y as usize] = r.a;
    hooks_bbdd(h, r)
}

// Listing: pair 3, BBDD
pub(super) fn hooks_bbdd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x14);
    h.ram[PRIORITY_SOUND] = r.a;
    at::QUEUE_PALETTE
}

// Listing: pair 3, BBF5
pub(super) fn hooks_bbf5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[MODE];
    if r.a != 0x02 {
        return hooks_bc02(h, r);
    }
    r.a = 0x00;
    h.ram[WORK5F] = r.a;
    h.ram[OBJ_FLASH_COUNTER + r.x as usize] = r.a;
    hooks_bc02(h, r)
}

// Listing: pair 3, BC02
pub(super) fn hooks_bc02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_FLASH_COUNTER + r.x as usize]);
    r.push(h, r.a);
    if r.zero {
        return hooks_bc0b(h, r);
    }
    h.ram[OBJ_FLASH_COUNTER + r.x as usize] =
        h.ram[OBJ_FLASH_COUNTER + r.x as usize].wrapping_sub(1);
    hooks_bc0b(h, r)
}

// Listing: pair 3, BC0B
pub(super) fn hooks_bc0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    if r.a & 0x04 != 0 {
        return hooks_bc14(h, r);
    }
    let v = r.pop(h);
    r.a = v;
    r.a = 0x00;
    if !(r.a == 0) {
        return hooks_bc14(h, r);
    }
    hooks_bc17(h, r);
    r.resume(h)
}

// Listing: pair 3, BC14
pub(super) fn hooks_bc14(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.a = r.a & 0x01;
    hooks_bc17(h, r);
    r.resume(h)
}

// Listing: pair 3, BC17
pub(super) fn hooks_bc17(h: &mut Hardware, r: &mut Locals) {
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.x = 0x03;
    hooks_bc1c(h, r);
}

// Listing: pair 3, BC1C
pub(super) fn hooks_bc1c(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::HOOKS_VALUES_3, r.y as u16);
        h.ram[short(PALETTE_BUFFER + 4, r.x)] = r.a;
        r.a = h.table(tables::HOOKS_PALETTE, r.y as u16);
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        r.a = h.table(tables::HOOKS_VALUES_4, r.y as u16);
        h.ram[short(PALETTE_BUFFER + 24, r.x)] = r.a;
        r.a = h.table(tables::HOOKS_VALUES_5, r.y as u16);
        h.ram[short(PALETTE_BUFFER + 16, r.x)] = r.a;
        r.y = r.y.wrapping_add(1);
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.x = h.ram[OBJECT_SLOT];
        r.a = h.ram[BOSS_WORK];
        r.carry = true;
        r.add(!h.ram[WORK5F]);
        if !(r.negative) {
            h.ram[BOSS_WORK] = r.a;
            return;
        }
        h.ram[MODE] = 0x06;
        r.a = r.nz(h.ram[STAGE_INDEX]);
        h.ram[SUBMODE] = r.a;
        return;
    }
}

// Listing: pair 3, BC6C
pub(super) fn hooks_bc6c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_BUTTON_LATCH, r.y as u16));
    h.ram[PLAYER_LEFT] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[PLAYER_LEFT + 1] = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_BUTTON_LATCH, r.y as u16 + 3));
    h.ram[PLAYER_RIGHT] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[PLAYER_RIGHT + 1] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_BUTTON_LATCH, r.y as u16 + 6));
    h.ram[PLAYER_TOP] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::HOOKS_VALUES_6, r.y as u16));
    h.ram[PLAYER_BOTTOM] = r.a;
    r.a = r.nz(0x00);
    h.ram[PLAYER_TOP + 1] = r.a;
    h.ram[PLAYER_BOTTOM + 1] = r.a;
}

// Listing: pair 3, BCB9
pub(super) fn hooks_service_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[DEFEAT_CAUSE];
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a == 0 {
        hooks_bcf2(h, r);
        return r.resume(h);
    }
    r.a = h.ram[HEALTH + r.x as usize];
    r.push(h, r.a);
    r.y = 0x00;
    r.a = r.nz(h.ram[MODE]);
    if !r.zero {
        return hooks_bce8(h, r);
    }
    hooks_bc6c(h, r);
    r.save_return(h, at::HOOKS_BCD1);
    at::COMMON_E338
}

// Listing: pair 3, BCD1
pub(super) fn hooks_bcd1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[ATTACKER] = r.a;
    h.ram[DEFEAT_CAUSE] = r.a;
    if h.ram[MODE] == 0 {
        return hooks_bce8(h, r);
    }
    let v = r.pop(h);
    r.a = v;
    h.ram[HEALTH + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    if r.zero {
        return hooks_bced(h, r);
    }
    hooks_bce8(h, r)
}

// Listing: pair 3, BCE8
pub(super) fn hooks_bce8(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.carry = true;
    r.add(!h.ram[HEALTH + r.x as usize]);
    hooks_bced(h, r)
}

// Listing: pair 3, BCED
pub(super) fn hooks_bced(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK5F] = r.a;
    r.save_return(h, at::HOOKS_BCF2);
    at::HOOKS_BBF5
}

// Listing: pair 3, BCF2
pub(super) fn hooks_bcf2(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY + r.x as usize] = r.nz(h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1));
    if !r.negative {
        hooks_bd4d(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    if h.ram[OBJ_PHASE + r.x as usize] >= 128 {
        hooks_bd10(h, r);
        return;
    }
    h.ram[OBJ_YLO + r.x as usize] = 0xef;
    h.ram[OBJ_XLO + r.x as usize] = 0x70;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    hooks_bd10(h, r);
}

// Listing: pair 3, BD10
pub(super) fn hooks_bd10(h: &mut Hardware, r: &mut Locals) {
    if h.ram[HALF_SECOND_TICK] < 128 {
        hooks_bd48(h, r);
        return;
    }
    r.a = 0x0f;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.y = h.ram[HALF_SECONDS];
    if r.y < 0x39 {
        hooks_bd26(h, r);
        return;
    }
    r.y = 0x00;
    h.ram[HALF_SECONDS] = r.y;
    hooks_bd26(h, r);
}

// Listing: pair 3, BD26
pub(super) fn hooks_bd26(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::HOOKS_SERVICE_03_VALUES, r.y as u16);
    r.compare(r.a, 0x02);
    if !r.zero {
        hooks_bd3b(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x80;
    h.ram[OBJ_YLO + r.x as usize] = 0x58;
    r.a = r.nz(0x01);
    if !r.zero {
        hooks_bd4a(h, r);
        return;
    }
    hooks_bd3b(h, r);
}

// Listing: pair 3, BD3B
pub(super) fn hooks_bd3b(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x82);
    if !r.zero {
        hooks_bd48(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x01;
    r.a = r.nz(0xff);
    if !r.zero {
        hooks_bd4a(h, r);
        return;
    }
    hooks_bd48(h, r);
}

// Listing: pair 3, BD48
pub(super) fn hooks_bd48(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    hooks_bd4a(h, r);
}

// Listing: pair 3, BD4A
pub(super) fn hooks_bd4a(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    hooks_bd4d(h, r);
}

// Listing: pair 3, BD4D
pub(super) fn hooks_bd4d(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, BD4E
pub(super) fn hooks_service_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[DEFEAT_CAUSE];
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a == 0 {
        hooks_bd87(h, r);
        return r.resume(h);
    }
    r.a = h.ram[HEALTH + r.x as usize];
    r.push(h, r.a);
    r.y = 0x01;
    r.a = r.nz(h.ram[MODE]);
    if !r.zero {
        return hooks_bd7d(h, r);
    }
    hooks_bc6c(h, r);
    r.save_return(h, at::HOOKS_BD66);
    at::COMMON_E338
}

// Listing: pair 3, BD66
pub(super) fn hooks_bd66(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[ATTACKER] = r.a;
    h.ram[DEFEAT_CAUSE] = r.a;
    if h.ram[MODE] == 0 {
        return hooks_bd7d(h, r);
    }
    let v = r.pop(h);
    r.a = v;
    h.ram[HEALTH + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    if r.zero {
        return hooks_bd82(h, r);
    }
    hooks_bd7d(h, r)
}

// Listing: pair 3, BD7D
pub(super) fn hooks_bd7d(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.carry = true;
    r.add(!h.ram[HEALTH + r.x as usize]);
    hooks_bd82(h, r)
}

// Listing: pair 3, BD82
pub(super) fn hooks_bd82(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK5F] = r.a;
    r.save_return(h, at::HOOKS_BD87);
    at::HOOKS_BBF5
}

// Listing: pair 3, BD87
pub(super) fn hooks_bd87(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY + r.x as usize] = r.nz(h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1));
    if !r.negative {
        hooks_bde2(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    if h.ram[OBJ_PHASE + r.x as usize] >= 128 {
        hooks_bda5(h, r);
        return;
    }
    h.ram[OBJ_YLO + r.x as usize] = 0xef;
    h.ram[OBJ_XLO + r.x as usize] = 0xa0;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    hooks_bda5(h, r);
}

// Listing: pair 3, BDA5
pub(super) fn hooks_bda5(h: &mut Hardware, r: &mut Locals) {
    if h.ram[HALF_SECOND_TICK] < 128 {
        hooks_bddd(h, r);
        return;
    }
    r.a = 0x0f;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.y = h.ram[HALF_SECONDS];
    if r.y < 0x39 {
        hooks_bdbb(h, r);
        return;
    }
    r.y = 0x00;
    h.ram[HALF_SECONDS] = r.y;
    hooks_bdbb(h, r);
}

// Listing: pair 3, BDBB
pub(super) fn hooks_bdbb(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::HOOKS_SERVICE_03_VALUES, r.y as u16);
    r.compare(r.a, 0x03);
    if !r.zero {
        hooks_bdd0(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x80;
    h.ram[OBJ_YLO + r.x as usize] = 0x38;
    r.a = r.nz(0x01);
    if !r.zero {
        hooks_bddf(h, r);
        return;
    }
    hooks_bdd0(h, r);
}

// Listing: pair 3, BDD0
pub(super) fn hooks_bdd0(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x83);
    if !r.zero {
        hooks_bddd(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x01;
    r.a = r.nz(0xff);
    if !r.zero {
        hooks_bddf(h, r);
        return;
    }
    hooks_bddd(h, r);
}

// Listing: pair 3, BDDD
pub(super) fn hooks_bddd(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    hooks_bddf(h, r);
}

// Listing: pair 3, BDDF
pub(super) fn hooks_bddf(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    hooks_bde2(h, r);
}

// Listing: pair 3, BDE2
pub(super) fn hooks_bde2(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 3, BDE3
pub(super) fn hooks_service_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[DEFEAT_CAUSE];
    if h.ram[OBJ_PHASE + r.x as usize] == 0 {
        hooks_be19(h, r);
        return r.resume(h);
    }
    r.a = h.ram[HEALTH + r.x as usize];
    r.push(h, r.a);
    r.y = 0x02;
    r.a = r.nz(h.ram[MODE]);
    if !r.zero {
        return hooks_be0f(h, r);
    }
    hooks_bc6c(h, r);
    r.save_return(h, at::HOOKS_BDFB);
    at::COMMON_E338
}

// Listing: pair 3, BDFB
pub(super) fn hooks_bdfb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[ATTACKER] = r.a;
    if h.ram[MODE] == 0 {
        return hooks_be0f(h, r);
    }
    let v = r.pop(h);
    r.a = v;
    h.ram[HEALTH + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    if r.zero {
        return hooks_be14(h, r);
    }
    hooks_be0f(h, r)
}

// Listing: pair 3, BE0F
pub(super) fn hooks_be0f(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.carry = true;
    r.add(!h.ram[HEALTH + r.x as usize]);
    hooks_be14(h, r)
}

// Listing: pair 3, BE14
pub(super) fn hooks_be14(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK5F] = r.a;
    r.save_return(h, at::HOOKS_BE19);
    at::HOOKS_BBF5
}

// Listing: pair 3, BE19
pub(super) fn hooks_be19(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY + r.x as usize] = r.nz(h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1));
    if !r.negative {
        hooks_be72(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    if h.ram[OBJ_PHASE + r.x as usize] >= 128 {
        hooks_be37(h, r);
        return;
    }
    h.ram[OBJ_YLO + r.x as usize] = 0xef;
    h.ram[OBJ_XLO + r.x as usize] = 0x50;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    hooks_be37(h, r);
}

// Listing: pair 3, BE37
pub(super) fn hooks_be37(h: &mut Hardware, r: &mut Locals) {
    if h.ram[HALF_SECOND_TICK] < 128 {
        hooks_be6d(h, r);
        return;
    }
    r.a = 0x0f;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.y = h.ram[HALF_SECONDS];
    if r.y < 0x39 {
        hooks_be4d(h, r);
        return;
    }
    r.y = 0x00;
    h.ram[HALF_SECONDS] = r.y;
    hooks_be4d(h, r);
}

// Listing: pair 3, BE4D
pub(super) fn hooks_be4d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::HOOKS_SERVICE_03_VALUES, r.y as u16);
    r.compare(r.a, 0x01);
    if !r.zero {
        hooks_be62(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x80;
    h.ram[OBJ_YLO + r.x as usize] = 0x38;
    r.a = 0xff;
    if r.a != 0 {
        hooks_be6f(h, r);
        return;
    }
    hooks_be62(h, r);
}

// Listing: pair 3, BE62
pub(super) fn hooks_be62(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x81);
    if !r.zero {
        hooks_be6d(h, r);
        return;
    }
    r.a = r.nz(0x01);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    if !r.zero {
        hooks_be6f(h, r);
        return;
    }
    hooks_be6d(h, r);
}

// Listing: pair 3, BE6D
pub(super) fn hooks_be6d(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    hooks_be6f(h, r);
}

// Listing: pair 3, BE6F
pub(super) fn hooks_be6f(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    hooks_be72(h, r);
}

// Listing: pair 3, BE72
pub(super) fn hooks_be72(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[DEFEAT_CAUSE] = r.a;
}

// Listing: pair 3, BEB1
pub(super) fn hooks_beb1(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x05;
    r.x = r.nz(0x02);
    r.save_return(h, at::HOOKS_BEBB);
    at::CALL_BANKED
}

// Listing: pair 3, BEBB
pub(super) fn hooks_bebb(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[DEFEAT_CAUSE];
    r.a = r.nz(h.ram[SCREEN_X]);
}

// Listing: pair 3, BECF
pub(super) fn hooks_becf(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x07;
    r.x = r.nz(0x02);
    r.save_return(h, at::HOOKS_BED9);
    at::CALL_BANKED
}

// Listing: pair 3, BED9
pub(super) fn hooks_bed9(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[DEFEAT_CAUSE]);
}

// Listing: pair 3, BEEB
pub(super) fn hooks_beeb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SKIP_ENEMIES];
    r.push(h, r.a);
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::HOOKS_BEF7);
    at::COMMON_D2AF
}

// Listing: pair 3, BEF7
pub(super) fn hooks_bef7(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SKIP_ENEMIES] = r.a;
    r.resume(h)
}
