use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::BOSS_02 => boss_02(h, r),
        at::EFFECTS_B573 => effects_b573(h, r),
        at::EFFECTS_B5A5 => effects_b5a5(h, r),
        at::EFFECTS_B5BD => effects_b5bd(h, r),
        at::EFFECTS_B5C7 => effects_b5c7(h, r),
        at::EFFECTS_B5F7 => effects_b5f7(h, r),
        at::EFFECTS_B607 => {
            effects_b607(h, r);
            r.resume(h)
        }
        at::EFFECTS_B608 => effects_b608(h, r),
        at::EFFECTS_B610 => effects_b610(h, r),
        at::EFFECTS_B61C => effects_b61c(h, r),
        at::EFFECTS_B652 => effects_b652(h, r),
        at::EFFECTS_B66B => effects_b66b(h, r),
        at::EFFECTS_B675 => effects_b675(h, r),
        at::EFFECTS_B6A3 => effects_b6a3(h, r),
        at::EFFECTS_B6B4 => {
            effects_b6b4(h, r);
            r.resume(h)
        }
        at::EFFECTS_B6C3 => {
            effects_b6c3(h, r);
            r.resume(h)
        }
        at::EFFECTS_B6F7 => effects_b6f7(h, r),
        at::EFFECTS_B720 => effects_b720(h, r),
        at::EFFECTS_B72A => effects_b72a(h, r),
        at::EFFECTS_B758 => effects_b758(h, r),
        at::EFFECTS_B779 => {
            effects_b779(h, r);
            r.resume(h)
        }
        at::BOSS_04 => boss_04(h, r),
        at::EFFECTS_B7CF => effects_b7cf(h, r),
        at::EFFECTS_B7DF => effects_b7df(h, r),
        at::EFFECTS_B814 => effects_b814(h, r),
        at::EFFECTS_B824 => effects_b824(h, r),
        at::EFFECTS_B827 => effects_b827(h, r),
        at::EFFECTS_B835 => effects_b835(h, r),
        at::EFFECTS_B862 => effects_b862(h, r),
        at::EFFECTS_B877 => effects_b877(h, r),
        at::EFFECTS_B880 => effects_b880(h, r),
        at::EFFECTS_B88B => effects_b88b(h, r),
        at::EFFECTS_B894 => effects_b894(h, r),
        at::EFFECTS_B89B => effects_b89b(h, r),
        at::EFFECTS_B8AB => effects_b8ab(h, r),
        at::EFFECTS_B91A => effects_b91a(h, r),
        at::EFFECTS_B921 => effects_b921(h, r),
        at::EFFECTS_B92F => effects_b92f(h, r),
        at::EFFECTS_B946 => {
            effects_b946(h, r);
            r.resume(h)
        }
        at::EFFECTS_B96D => {
            effects_b96d(h, r);
            r.resume(h)
        }
        at::EFFECTS_B994 => effects_b994(h, r),
        at::EFFECTS_B9CC => {
            effects_b9cc(h, r);
            r.resume(h)
        }
        at::EFFECTS_B9CD => {
            effects_b9cd(h, r);
            r.resume(h)
        }
        at::EFFECTS_B9D0 => {
            effects_b9d0(h, r);
            r.resume(h)
        }
        at::EFFECTS_B9DB => effects_b9db(h, r),
        at::EFFECTS_B9F3 => {
            effects_b9f3(h, r);
            r.resume(h)
        }
        at::EFFECTS_B9FF => {
            effects_b9ff(h, r);
            r.resume(h)
        }
        at::EFFECTS_BA0A => {
            effects_ba0a(h, r);
            r.resume(h)
        }
        at::EFFECTS_BA19 => {
            effects_ba19(h, r);
            r.resume(h)
        }
        at::EFFECTS_BA28 => {
            effects_ba28(h, r);
            r.resume(h)
        }
        at::BOSS_05 => {
            boss_05(h, r);
            r.resume(h)
        }
        at::EFFECTS_BA70 => {
            effects_ba70(h, r);
            r.resume(h)
        }
        at::EFFECTS_BA75 => {
            effects_ba75(h, r);
            r.resume(h)
        }
        at::EFFECTS_BAC1 => {
            effects_bac1(h, r);
            r.resume(h)
        }
        at::EFFECTS_BAE5 => {
            effects_bae5(h, r);
            r.resume(h)
        }
        at::EFFECTS_BC5B => effects_bc5b(h, r),
        at::EFFECTS_BCAE => {
            effects_bcae(h, r);
            r.resume(h)
        }
        at::EFFECTS_BCB6 => effects_bcb6(h, r),
        at::EFFECTS_BCB8 => effects_bcb8(h, r),
        at::EFFECTS_BD6F => effects_bd6f(h, r),
        at::EFFECTS_BD7B => effects_bd7b(h, r),
        _ => at::NOWHERE,
    }
}

// Listing: pair 5, B51E
pub(super) fn boss_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[MODE] = 0x05;
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
    at::COMMON_CA1C
}

// Listing: pair 5, B573
pub(super) fn effects_b573(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x60;
    r.a = 0x19;
    h.ram[PRIORITY_SOUND] = r.a;
    h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
    r.a = h.ram[BOSS_COUNTER];
    r.a = r.a & 0x02;
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    r.carry = false;
    r.add(h.table(tables::BOSS_02_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::BOSS_02_Y, r.y as u16 + 1);
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(0x14);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::EFFECTS_B5A5);
    at::EFFECTS_BD6F
}

// Listing: pair 5, B5A5
pub(super) fn effects_b5a5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | h.table(tables::BOSS_02_Y_2, r.y as u16 + 4);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.a = r.nz(h.ram[BOSS_WORK + 5]);
    if !r.negative {
        effects_b607(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::EFFECTS_B5BD);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 5, B5BD
pub(super) fn effects_b5bd(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        effects_b607(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::EFFECTS_B5C7);
    at::COMMON_D45E
}

// Listing: pair 5, B5C7
pub(super) fn effects_b5c7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x60;
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
    h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
    r.a = h.ram[BOSS_COUNTER];
    r.a = r.a & 0x02;
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    r.carry = false;
    r.add(h.table(tables::BOSS_02_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::BOSS_02_Y, r.y as u16 + 1);
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(0x14);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::EFFECTS_B5F7);
    at::EFFECTS_BD6F
}

// Listing: pair 5, B5F7
pub(super) fn effects_b5f7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | h.table(tables::BOSS_02_Y_2, r.y as u16 + 4);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[OBJECT_SLOT] = r.a;
    effects_b607(h, r);
    r.resume(h)
}

// Listing: pair 5, B607
pub(super) fn effects_b607(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 5, B608
pub(super) fn effects_b608(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::EFFECTS_B610);
    at::COMMON_D45E
}

// Listing: pair 5, B610
pub(super) fn effects_b610(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_WORK + 1];
    r.compare(r.a, 0x01);
    if !r.carry {
        return at::EFFECTS_B573;
    }
    if !r.zero {
        h.ram[OBJ_TYPE + r.x as usize] = 0x62;
        h.ram[PRIORITY_SOUND] = 0x1f;
        r.a = h.ram[BOSS_COUNTER];
        h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
        r.a = r.a & 0x01;
        r.a = r.left(r.a, false);
        r.push(h, r.a);
        r.y = r.a;
        r.a = h.ram[BOSS_WORK + 4];
        r.carry = false;
        r.add(h.table(tables::BOSS_02_Y_2, r.y as u16));
        h.ram[OBJ_YLO + r.x as usize] = r.a;
        r.a = h.table(tables::BOSS_02_Y_2, r.y as u16 + 1);
        r.add(0x00);
        h.ram[OBJ_YHI + r.x as usize] = r.a;
        r.a = h.ram[BOSS_WORK + 3];
        r.carry = false;
        r.add(0x28);
        h.ram[OBJ_XLO + r.x as usize] = r.a;
        r.save_return(h, at::EFFECTS_B652);
        return at::EFFECTS_BD6F;
    }
    h.ram[OBJ_TYPE + r.x as usize] = 0x61;
    h.ram[PRIORITY_SOUND] = 0x19;
    r.a = h.ram[BOSS_COUNTER];
    h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
    r.a = r.a & 0x01;
    r.a = r.left(r.a, false);
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    r.carry = false;
    r.add(h.table(tables::BOSS_02_Y, r.y as u16 + 4));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::BOSS_02_Y, r.y as u16 + 5);
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(0x14);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::EFFECTS_B6F7);
    at::EFFECTS_BD6F
}

// Listing: pair 5, B61C
pub(super) fn effects_b61c(h: &mut Hardware, r: &mut Locals) -> u16 {
    at::EFFECTS_B573
}

// Listing: pair 5, B652
pub(super) fn effects_b652(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | h.table(tables::BOSS_02_FLAGS, r.y as u16 + 4);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    r.a = r.nz(h.ram[BOSS_WORK + 5]);
    if !r.negative {
        effects_b6b4(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::EFFECTS_B66B);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 5, B66B
pub(super) fn effects_b66b(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        effects_b6b4(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::EFFECTS_B675);
    at::COMMON_D45E
}

// Listing: pair 5, B675
pub(super) fn effects_b675(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x62;
    r.a = h.ram[BOSS_COUNTER];
    h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
    r.a = r.a & 0x01;
    r.a = r.left(r.a, false);
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    r.carry = false;
    r.add(h.table(tables::BOSS_02_Y_2, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::BOSS_02_Y_2, r.y as u16 + 1);
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(0x28);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::EFFECTS_B6A3);
    at::EFFECTS_BD6F
}

// Listing: pair 5, B6A3
pub(super) fn effects_b6a3(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | h.table(tables::BOSS_02_FLAGS, r.y as u16 + 4);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    effects_b6b4(h, r);
    r.resume(h)
}

// Listing: pair 5, B6B4
pub(super) fn effects_b6b4(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[BOSS_WAITING]);
    if !r.negative {
        effects_b6c3(h, r);
        return;
    }
    h.ram[BOSS_WORK + 5] = 0x80;
    r.a = r.nz(0x00);
    h.ram[BOSS_WAITING] = r.a;
    effects_b6c3(h, r);
}

// Listing: pair 5, B6C3
pub(super) fn effects_b6c3(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 5, B6F7
pub(super) fn effects_b6f7(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | h.table(tables::BOSS_02_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = 0xfc;
    r.a = h.ram[BOSS_COUNTER];
    r.a = r.a & 0x03;
    r.y = r.a;
    r.a = h.table(tables::BOSS_02_STATE, r.y as u16);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.a = r.nz(h.ram[BOSS_WORK + 5]);
    if !r.negative {
        effects_b779(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::EFFECTS_B720);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 5, B720
pub(super) fn effects_b720(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        effects_b779(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::EFFECTS_B72A);
    at::COMMON_D45E
}

// Listing: pair 5, B72A
pub(super) fn effects_b72a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x61;
    r.a = h.ram[BOSS_COUNTER];
    h.ram[BOSS_COUNTER] = h.ram[BOSS_COUNTER].wrapping_add(1);
    r.a = r.a & 0x01;
    r.a = r.left(r.a, false);
    r.push(h, r.a);
    r.y = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    r.carry = false;
    r.add(h.table(tables::BOSS_02_Y, r.y as u16 + 4));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::BOSS_02_Y, r.y as u16 + 5);
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(0x14);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.save_return(h, at::EFFECTS_B758);
    at::EFFECTS_BD6F
}

// Listing: pair 5, B758
pub(super) fn effects_b758(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.y = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | h.table(tables::BOSS_02_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = 0xfc;
    r.a = h.ram[BOSS_COUNTER];
    r.a = r.a & 0x03;
    r.y = r.a;
    r.a = h.table(tables::BOSS_02_STATE, r.y as u16);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[OBJECT_SLOT] = r.a;
    effects_b779(h, r);
    r.resume(h)
}

// Listing: pair 5, B779
pub(super) fn effects_b779(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 5, B796
pub(super) fn boss_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    boss_05(h, r);
    if h.ram[BOSS_PART] >= 128 {
        if h.ram[BOSS_WORK + 5] >= 128 {
            if h.ram[BOSS_WORK + 7] < 128 {
                return effects_b814(h, r);
            }
            r.a = h.ram[OBJ_TIMER + 21];
            r.compare(r.a, 0x13);
            if !r.carry {
                return effects_b827(h, r);
            }
            h.ram[BOSS_WORK + 7] = 0x00;
            r.a = h.ram[BOSS_WORK + 2];
            h.ram[BOSS_WORK + 1] = r.a;
            r.a = r.nz(0x1d);
            h.ram[PRIORITY_SOUND] = r.a;
            effects_b9ff(h, r);
            r.save_return(h, at::EFFECTS_B814);
            return at::QUEUE_PALETTE;
        }
        if h.ram[BOSS_WORK + 7] < 128 {
            return effects_b7cf(h, r);
        }
        r.a = h.ram[OBJ_TIMER + 21];
        r.compare(r.a, 0x13);
        if !r.carry {
            return effects_b7df(h, r);
        }
        h.ram[BOSS_WORK + 7] = 0x00;
        r.a = h.ram[BOSS_WORK + 2];
        h.ram[BOSS_WORK + 1] = r.a;
        h.ram[BOSS_FLASH] = 0x80;
        r.a = r.nz(0x1d);
        h.ram[PRIORITY_SOUND] = r.a;
        effects_b9ff(h, r);
        r.save_return(h, at::EFFECTS_B7CF);
        return at::QUEUE_PALETTE;
    }
    r.a = h.ram[BOSS_WORK + 3];
    if r.a == 0xc4 {
        h.ram[BOSS_TIME] = h.ram[BOSS_TIME].wrapping_add(1);
        r.a = h.ram[BOSS_TIME];
        r.compare(r.a, 0x3c);
        if !r.carry {
            effects_bcae(h, r);
            return r.resume(h);
        }
        h.ram[BOSS_TIME] = 0x00;
        h.ram[BOSS_PART] = 0x80;
        r.a = r.nz(0x02);
        h.ram[COLLISION_FLAGS + 21] = r.a;
        effects_b946(h, r);
        r.a = r.nz(h.ram[BOSS_WORK + 4]);
        h.ram[BOSS_GOAL] = r.a;
        effects_bcae(h, r);
        return r.resume(h);
    }
    h.ram[BOSS_WORK + 3] = h.ram[BOSS_WORK + 3].wrapping_add(1);
    h.ram[BOSS_WORK + 3] = h.ram[BOSS_WORK + 3].wrapping_add(1);
    if !(r.a >= 0x63) {
        r.compare(r.a, 0x40);
        if !(r.carry) {
            r.y = 0x03;
            return effects_bc5b(h, r);
        }
        if !r.zero {
            return effects_bcb6(h, r);
        }
        r.a = 0x1e;
        h.ram[PRIORITY_SOUND] = r.a;
        return effects_bcb6(h, r);
    }
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = true;
    r.add(!0x63);
    r.a = r.right(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::BOSS_05_VALUES, r.y as u16);
    h.ram[OBJ_STATE + 21] = r.a;
    r.a = r.y;
    r.carry = false;
    r.add(0x08);
    r.y = r.a;
    r.a = h.table(tables::BOSS_05_VALUES, r.y as u16);
    h.ram[OBJ_STATE + 22] = r.a;
    r.a = r.y;
    r.carry = false;
    r.add(0x08);
    r.y = r.a;
    r.a = r.nz(h.table(tables::BOSS_05_VALUES, r.y as u16));
    h.ram[OBJ_STATE + 23] = r.a;
    r.resume(h)
}

// Listing: pair 5, B7CF
pub(super) fn effects_b7cf(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[BOSS_MOVING] < 128) {
        return effects_b92f(h, r);
    }
    if h.ram[BOSS_PHASE] < 128 {
        return effects_b7df(h, r);
    }
    effects_b8ab(h, r)
}

// Listing: pair 5, B7DF
pub(super) fn effects_b7df(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_TIME];
    if !(r.a == 0) {
        h.ram[BOSS_TIME] = r.nz(h.ram[BOSS_TIME].wrapping_sub(1));
        return r.resume(h);
    }
    r.a = h.ram[BOSS_RETREAT];
    r.compare(r.a, 0x08);
    if !r.carry {
        return effects_b994(h, r);
    }
    effects_b835(h, r)
}

// Listing: pair 5, B814
pub(super) fn effects_b814(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[BOSS_MOVING] < 128) {
        return effects_b92f(h, r);
    }
    if h.ram[BOSS_PHASE] < 128 {
        return effects_b827(h, r);
    }
    effects_b8ab(h, r)
}

// Listing: pair 5, B824
pub(super) fn effects_b824(h: &mut Hardware, r: &mut Locals) -> u16 {
    effects_b994(h, r)
}

// Listing: pair 5, B827
pub(super) fn effects_b827(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_TIME];
    if !(r.a == 0) {
        h.ram[BOSS_TIME] = r.nz(h.ram[BOSS_TIME].wrapping_sub(1));
        return r.resume(h);
    }
    if h.ram[BOSS_RETREAT] != 0 {
        return effects_b994(h, r);
    }
    effects_b835(h, r)
}

// Listing: pair 5, B835
pub(super) fn effects_b835(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_WORK + 4];
    if !(r.a == h.ram[BOSS_GOAL]) {
        r.a = h.ram[BOSS_WORK + 4];
        r.carry = false;
        r.add(h.ram[BOSS_STEP]);
        h.ram[BOSS_WORK + 4] = r.a;
        return r.resume(h);
    }
    r.a = h.ram[BOSS_SWING];
    r.carry = false;
    r.add(0x01);
    r.a = r.a & 0x1f;
    h.ram[BOSS_SWING] = r.a;
    r.y = r.a;
    if h.ram[BOSS_WORK + 5] >= 128 {
        r.a = h.table(tables::BOSS_04_VALUES_3, r.y as u16);
        return effects_b862(h, r);
    }
    r.a = h.table(tables::BOSS_04_VALUES_2, r.y as u16 + 4);
    effects_b862(h, r)
}

// Listing: pair 5, B862
pub(super) fn effects_b862(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = r.a;
    r.a = h.table(tables::BOSS_04_VALUES, r.y as u16);
    h.ram[BOSS_GOAL] = r.a;
    r.compare(r.a, h.ram[BOSS_WORK + 4]);
    if r.carry {
        return effects_b880(h, r);
    }
    if h.ram[BOSS_WORK + 5] >= 128 {
        return effects_b877(h, r);
    }
    r.a = 0xfe;
    if r.a != 0 {
        return effects_b89b(h, r);
    }
    effects_b877(h, r)
}

// Listing: pair 5, B877
pub(super) fn effects_b877(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_PHASE] = 0x80;
    r.a = r.nz(0xf8);
    if !r.zero {
        return effects_b89b(h, r);
    }
    effects_b880(h, r)
}

// Listing: pair 5, B880
pub(super) fn effects_b880(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.zero {
        return effects_b88b(h, r);
    }
    h.ram[BOSS_PHASE] = 0x00;
    r.a = 0x00;
    if r.a == 0 {
        return effects_b89b(h, r);
    }
    effects_b88b(h, r)
}

// Listing: pair 5, B88B
pub(super) fn effects_b88b(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[BOSS_WORK + 5] >= 128 {
        return effects_b894(h, r);
    }
    r.a = 0x02;
    if r.a != 0 {
        return effects_b89b(h, r);
    }
    effects_b894(h, r)
}

// Listing: pair 5, B894
pub(super) fn effects_b894(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_PHASE] = 0x80;
    r.a = 0x08;
    effects_b89b(h, r)
}

// Listing: pair 5, B89B
pub(super) fn effects_b89b(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_STEP] = r.a;
    r.a = r.y;
    r.a = r.a & 0x03;
    r.y = r.a;
    r.a = h.table(tables::BOSS_04_VALUES_2, r.y as u16);
    h.ram[BOSS_TIME] = r.a;
    h.ram[BOSS_TIME] = 0x1e;
    r.a = r.nz(h.ram[BOSS_WORK + 5]);
    if !(!r.negative) {
        r.save_return(h, at::EFFECTS_B9F3);
        return at::EFFECTS_B8AB;
    }
    r.a = r.nz(0x04);
    h.ram[BOSS_RETREAT] = r.a;
    r.resume(h)
}

// Listing: pair 5, B8AB
pub(super) fn effects_b8ab(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_PHASE] = 0x00;
    h.ram[OBJ_TIMER + 21] = 0x00;
    h.ram[OBJ_TIMER + 22] = 0x00;
    h.ram[OBJ_TIMER + 23] = 0x00;
    h.ram[BOSS_ANGLE] = 0x00;
    h.ram[BOSS_COUNTER] = 0x00;
    r.a = 0x1a;
    h.ram[PRIORITY_SOUND] = r.a;
    r.y = h.ram[OBJ_STATE + 21];
    r.a = h.table(tables::BOSSES_VALUES_5, r.y as u16);
    h.ram[OBJ_PHASE + 21] = r.a;
    r.y = h.ram[OBJ_STATE + 22];
    r.a = h.table(tables::BOSSES_VALUES_5, r.y as u16);
    h.ram[OBJ_PHASE + 22] = r.a;
    r.y = h.ram[OBJ_STATE + 23];
    r.a = h.table(tables::BOSSES_VALUES_5, r.y as u16);
    h.ram[OBJ_PHASE + 23] = r.a;
    if h.ram[BOSS_WORK + 5] >= 128 {
        h.ram[BOSS_DELAY] = h.ram[BOSS_DELAY].wrapping_add(1);
        r.a = h.ram[BOSS_DELAY];
        if r.a < 0x06 {
            return effects_b91a(h, r);
        }
        r.a = 0x00;
        h.ram[BOSS_DELAY] = r.a;
        return effects_b91a(h, r);
    }
    r.a = h.ram[BOSS_WORK + 1];
    if r.a < 0x02 {
        r.carry = false;
        r.add(0x01);
        h.ram[BOSS_WORK + 2] = r.a;
        return effects_b921(h, r);
    }
    h.ram[BOSS_WAITING] = 0x80;
    h.ram[BOSS_SWING] = 0x1f;
    h.ram[BOSS_DELAY] = 0x05;
    r.a = 0x00;
    h.ram[BOSS_WORK + 2] = r.a;
    at::EFFECTS_B835
}

// Listing: pair 5, B91A
pub(super) fn effects_b91a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = r.a;
    r.a = h.table(tables::BOSSES_VALUES_3, r.y as u16);
    h.ram[BOSS_WORK + 2] = r.a;
    effects_b921(h, r)
}

// Listing: pair 5, B921
pub(super) fn effects_b921(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[BOSS_WORK + 1];
    r.carry = false;
    r.add(h.table(tables::BOSSES_VALUES_4, r.y as u16));
    r.y = r.a;
    r.a = h.table(tables::BOSSES_VALUES_2, r.y as u16);
    h.ram[BOSS_WORK + 6] = r.a;
    effects_b92f(h, r)
}

// Listing: pair 5, B92F
pub(super) fn effects_b92f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[BOSS_RETREAT] == 0) {
        r.a = 0x80;
        h.ram[BOSS_MOVING] = r.a;
        return effects_b994(h, r);
    }
    h.ram[BOSS_WORK + 7] = 0x80;
    r.a = 0x00;
    h.ram[BOSS_MOVING] = r.a;
    effects_b946(h, r);
    r.resume(h)
}

// Listing: pair 5, B946
pub(super) fn effects_b946(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[COLLISION_FLAGS + 21];
    r.a = r.a | 0x01;
    h.ram[COLLISION_FLAGS + 21] = r.a;
    h.ram[COLLISION_FLAGS + 22] = r.a;
    h.ram[COLLISION_FLAGS + 23] = r.a;
    r.a = h.ram[OBJ_POSE + 21];
    r.a = r.a | 0x04;
    h.ram[OBJ_POSE + 21] = r.a;
    r.a = h.ram[OBJ_POSE + 22];
    r.a = r.a | 0x04;
    h.ram[OBJ_POSE + 22] = r.a;
    r.a = h.ram[OBJ_POSE + 23];
    r.a = r.nz(r.a | 0x04);
    h.ram[OBJ_POSE + 23] = r.a;
}

// Listing: pair 5, B96D
pub(super) fn effects_b96d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE + 21];
    r.a = r.a & 0xfb;
    h.ram[OBJ_POSE + 21] = r.a;
    r.a = h.ram[OBJ_POSE + 22];
    r.a = r.a & 0xfb;
    h.ram[OBJ_POSE + 22] = r.a;
    r.a = h.ram[OBJ_POSE + 23];
    r.a = r.a & 0xfb;
    h.ram[OBJ_POSE + 23] = r.a;
    r.a = h.ram[COLLISION_FLAGS + 21];
    r.a = r.nz(r.a & 0xfe);
    h.ram[COLLISION_FLAGS + 21] = r.a;
    h.ram[COLLISION_FLAGS + 22] = r.a;
    h.ram[COLLISION_FLAGS + 23] = r.a;
}

// Listing: pair 5, B994
pub(super) fn effects_b994(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SPRITE_PASS];
    r.a = r.nz(r.a & 0x03);
    if !r.zero {
        effects_b9cc(h, r);
        return r.resume(h);
    }
    r.a = h.ram[BOSS_RETREAT];
    r.carry = false;
    r.add(0x01);
    r.a = r.a & 0x0f;
    h.ram[BOSS_RETREAT] = r.a;
    r.a = h.ram[BOSS_WORK + 1];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.carry = false;
    r.add(h.ram[BOSS_RETREAT]);
    r.y = r.a;
    r.a = h.table(tables::BOSSES_VALUES, r.y as u16);
    h.ram[CHR_BANKS + 4] = r.a;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = h.ram[BOSS_RETREAT];
    r.compare(r.a, 0x05);
    if r.zero {
        r.a = r.nz(h.ram[BOSS_FLASH]);
        if !(r.negative) {
            r.save_return(h, at::EFFECTS_B9DB);
            return at::FIND_FREE_OBJECT_SLOT;
        }
        r.a = r.nz(0x00);
        h.ram[BOSS_FLASH] = r.a;
        return r.resume(h);
    }
    r.compare(r.a, 0x02);
    if r.zero {
        effects_b96d(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x0e);
    if r.zero {
        effects_b946(h, r);
        return r.resume(h);
    }
    effects_b9cc(h, r);
    r.resume(h)
}

// Listing: pair 5, B9CC
pub(super) fn effects_b9cc(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 5, B9CD
pub(super) fn effects_b9cd(h: &mut Hardware, r: &mut Locals) {
    effects_b946(h, r);
}

// Listing: pair 5, B9D0
pub(super) fn effects_b9d0(h: &mut Hardware, r: &mut Locals) {
    effects_b96d(h, r);
}

// Listing: pair 5, B9DB
pub(super) fn effects_b9db(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(!r.carry) {
        return at::EFFECTS_B608;
    }
    effects_b9cc(h, r);
    r.resume(h)
}

// Listing: pair 5, B9F3
pub(super) fn effects_b9f3(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x01);
    h.ram[BOSS_RETREAT] = r.a;
}

// Listing: pair 5, B9FF
pub(super) fn effects_b9ff(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK + 1];
    r.compare(r.a, 0x01);
    if !r.carry {
        r.y = 0x03;
        effects_ba19(h, r);
        return;
    }
    if !r.zero {
        r.y = 0x03;
        effects_ba28(h, r);
        return;
    }
    r.y = 0x03;
    effects_ba0a(h, r);
}

// Listing: pair 5, BA0A
pub(super) fn effects_ba0a(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::BOSS_05_VALUES_2, r.y as u16 + 4);
        h.ram[PALETTE_BUFFER + 4 + r.y as usize] = r.a;
        h.ram[indexed(PALETTE_BACKUP + 4, r.y)] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 5, BA19
pub(super) fn effects_ba19(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::BOSS_05_VALUES_2, r.y as u16);
        h.ram[PALETTE_BUFFER + 4 + r.y as usize] = r.a;
        h.ram[indexed(PALETTE_BACKUP + 4, r.y)] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 5, BA28
pub(super) fn effects_ba28(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::BOSSES_VALUES_6, r.y as u16);
        h.ram[PALETTE_BUFFER + 4 + r.y as usize] = r.a;
        h.ram[indexed(PALETTE_BACKUP + 4, r.y)] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 5, BA35
pub(super) fn boss_05(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[MODE];
    r.compare(r.a, 0x02);
    if !(r.zero) {
        if h.ram[OBJ_POSE + r.x as usize] < 128 {
            effects_ba75(h, r);
            return;
        }
        h.ram[MODE] = 0x06;
        r.a = h.ram[STAGE_INDEX];
        h.ram[SUBMODE] = r.a;
        h.ram[BOSS_WORK] = 0xff;
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = r.nz(0x80);
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        return;
    }
    if h.ram[OBJ_POSE + r.x as usize] < 128 {
        effects_ba70(h, r);
        return;
    }
    r.a = r.x;
    r.carry = true;
    r.add(!0x15);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = r.nz(h.ram[BOSS_WORK]);
    h.ram[HEALTH + r.x as usize] = r.a;
    effects_b96d(h, r);
    effects_ba70(h, r);
}

// Listing: pair 5, BA70
pub(super) fn effects_ba70(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[ATTACKER] = r.a;
    effects_ba75(h, r);
}

// Listing: pair 5, BA75
pub(super) fn effects_ba75(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[HEALTH + r.x as usize];
    if r.a >= h.ram[BOSS_WORK] {
        r.a = h.ram[BOSS_WORK];
        h.ram[HEALTH + r.x as usize] = r.a;
        effects_bac1(h, r);
        return;
    }
    r.a = h.ram[OBJ_FLASH_COUNTER + r.x as usize];
    h.ram[OBJ_FLASH_COUNTER + 21] = r.a;
    h.ram[OBJ_FLASH_COUNTER + 22] = r.a;
    h.ram[OBJ_FLASH_COUNTER + 23] = r.a;
    r.a = h.ram[BOSS_WORK];
    r.carry = true;
    r.add(!h.ram[HEALTH + r.x as usize]);
    r.carry = false;
    r.add(h.ram[BOSS_ANGLE]);
    h.ram[BOSS_ANGLE] = r.a;
    r.a = h.ram[HEALTH + r.x as usize];
    h.ram[BOSS_WORK] = r.a;
    r.a = h.ram[BOSS_ANGLE];
    if r.a < 0x1e {
        effects_bac1(h, r);
        return;
    }
    if h.ram[BOSS_WORK + 5] >= 128 {
        effects_bac1(h, r);
        return;
    }
    if h.ram[BOSS_WORK + 7] >= 128 {
        effects_bac1(h, r);
        return;
    }
    h.ram[BOSS_PHASE] = 0x80;
    r.a = 0x00;
    h.ram[BOSS_ANGLE] = r.a;
    effects_bac1(h, r);
}

// Listing: pair 5, BAC1
pub(super) fn effects_bac1(h: &mut Hardware, r: &mut Locals) {
    if h.ram[BOSS_WORK + 7] < 128 {
        effects_bae5(h, r);
        return;
    }
    h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    r.carry = false;
    r.add(h.ram[OBJ_TIMER + r.x as usize]);
    r.y = r.a;
    if h.ram[BOSS_WORK + 6] >= 128 {
        r.a = h.table(tables::BOSS_05_STATE_2, r.y as u16);
        h.ram[OBJ_STATE + r.x as usize] = r.a;
        effects_bae5(h, r);
        return;
    }
    r.a = h.table(tables::BOSS_05_STATE, r.y as u16);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    effects_bae5(h, r);
}

// Listing: pair 5, BAE5
pub(super) fn effects_bae5(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[BOSS_WORK + 3];
    r.carry = false;
    r.add(h.table(tables::BOSS_05_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    r.carry = false;
    r.add(h.table(tables::BOSS_05_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 5, BC5B
pub(super) fn effects_bc5b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::BOSS_05_PALETTE, r.y as u16);
        h.ram[indexed(PALETTE_BACKUP + 28, r.y)] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return at::COMMON_CA94;
    }
}

// Listing: pair 5, BCAE
pub(super) fn effects_bcae(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 5, BCB6
pub(super) fn effects_bcb6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x03;
    effects_bcb8(h, r)
}

// Listing: pair 5, BCB8
pub(super) fn effects_bcb8(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::BOSS_05_PALETTE, r.y as u16 + 4);
        h.ram[indexed(PALETTE_BACKUP, r.y)] = r.a;
        r.a = h.table(tables::BOSS_05_VALUES_2, r.y as u16);
        h.ram[indexed(PALETTE_BACKUP + 4, r.y)] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return at::COMMON_CA94;
    }
}

// Listing: pair 5, BD6F
pub(super) fn effects_bd6f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SKIP_ENEMIES];
    r.push(h, r.a);
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::EFFECTS_BD7B);
    at::COMMON_D2AF
}

// Listing: pair 5, BD7B
pub(super) fn effects_bd7b(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SKIP_ENEMIES] = r.a;
    r.resume(h)
}
