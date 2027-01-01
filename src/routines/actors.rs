use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::SECONDARY_UPDATES_14 => {
            secondary_updates_14(h, r);
            r.resume(h)
        }
        at::ACTORS_8232 => {
            actors_8232(h, r);
            r.resume(h)
        }
        at::COPY_OBJECT_POSITION => {
            copy_object_position(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_03 => object_updates_03(h, r),
        at::ACTORS_82FC => actors_82fc(h, r),
        at::ACTORS_831E => actors_831e(h, r),
        at::ACTORS_8338 => actors_8338(h, r),
        at::ACTORS_833E => actors_833e(h, r),
        at::ACTORS_8344 => {
            actors_8344(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_09 => {
            actors_service_09(h, r);
            r.resume(h)
        }
        at::ACTORS_8391 => {
            actors_8391(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_6F => object_updates_6f(h, r),
        at::OBJECT_UPDATES_1C => {
            object_updates_1c(h, r);
            r.resume(h)
        }
        at::ACTORS_83D7 => {
            actors_83d7(h, r);
            r.resume(h)
        }
        at::ACTORS_83F6 => {
            actors_83f6(h, r);
            r.resume(h)
        }
        at::ACTORS_8411 => {
            actors_8411(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_10 => object_updates_10(h, r),
        at::ACTORS_842C => {
            actors_842c(h, r);
            r.resume(h)
        }
        at::ACTORS_848F => actors_848f(h, r),
        at::ACTORS_849B => actors_849b(h, r),
        at::SPECIAL_UPDATES_08 => special_updates_08(h, r),
        at::SPECIAL_UPDATES_07 => special_updates_07(h, r),
        at::SPECIAL_UPDATES_06 => special_updates_06(h, r),
        at::SPECIAL_UPDATES_05 => special_updates_05(h, r),
        at::OBJECT_UPDATES_06 => object_updates_06(h, r),
        at::OBJECT_UPDATES_07 => object_updates_07(h, r),
        at::OBJECT_UPDATES_0E => object_updates_0e(h, r),
        at::ACTORS_851A => actors_851a(h, r),
        at::ACTORS_8525 => actors_8525(h, r),
        at::ACTORS_855B => actors_855b(h, r),
        at::ACTORS_8564 => {
            actors_8564(h, r);
            r.resume(h)
        }
        at::ACTORS_8575 => {
            actors_8575(h, r);
            r.resume(h)
        }
        at::ACTORS_8696 => actors_8696(h, r),
        at::ACTORS_86A1 => actors_86a1(h, r),
        at::ACTORS_86C9 => actors_86c9(h, r),
        at::ACTORS_86D4 => actors_86d4(h, r),
        at::ACTORS_8701 => actors_8701(h, r),
        at::ACTORS_8703 => actors_8703(h, r),
        at::ACTORS_8709 => actors_8709(h, r),
        at::SECONDARY_UPDATES_08 => {
            secondary_updates_08(h, r);
            r.resume(h)
        }
        at::ACTORS_8712 => {
            actors_8712(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_08 => object_updates_08(h, r),
        at::ACTORS_8733 => actors_8733(h, r),
        at::ACTORS_874A => {
            actors_874a(h, r);
            r.resume(h)
        }
        at::ACTORS_8775 => actors_8775(h, r),
        at::ACTORS_877A => actors_877a(h, r),
        at::ACTORS_877F => actors_877f(h, r),
        at::ACTORS_87AB => actors_87ab(h, r),
        at::ACTORS_87B0 => actors_87b0(h, r),
        at::ACTORS_87B5 => actors_87b5(h, r),
        at::ACTORS_87E1 => actors_87e1(h, r),
        at::ACTORS_87E6 => actors_87e6(h, r),
        at::ACTORS_87EB => actors_87eb(h, r),
        at::ACTORS_881B => actors_881b(h, r),
        at::ACTORS_8820 => actors_8820(h, r),
        at::ACTORS_8825 => actors_8825(h, r),
        at::ACTORS_8855 => actors_8855(h, r),
        at::ACTORS_885A => actors_885a(h, r),
        at::ACTORS_885F => actors_885f(h, r),
        at::ACTORS_8873 => {
            actors_8873(h, r);
            r.resume(h)
        }
        at::ACTORS_887E => {
            actors_887e(h, r);
            r.resume(h)
        }
        at::ACTORS_88B5 => actors_88b5(h, r),
        at::ACTORS_88BA => actors_88ba(h, r),
        at::ACTORS_88BF => {
            actors_88bf(h, r);
            r.resume(h)
        }
        at::ACTORS_88DC => {
            actors_88dc(h, r);
            r.resume(h)
        }
        at::ACTORS_88E4 => {
            actors_88e4(h, r);
            r.resume(h)
        }
        at::ACTORS_8975 => actors_8975(h, r),
        at::ACTORS_897C => {
            actors_897c(h, r);
            r.resume(h)
        }
        at::ACTORS_8984 => actors_8984(h, r),
        at::ACTORS_898F => actors_898f(h, r),
        at::ACTORS_899C => actors_899c(h, r),
        at::ACTORS_89A7 => actors_89a7(h, r),
        at::ACTORS_89D1 => actors_89d1(h, r),
        at::ACTORS_89E1 => actors_89e1(h, r),
        at::ACTORS_89E3 => actors_89e3(h, r),
        at::ACTORS_89E9 => actors_89e9(h, r),
        at::SECONDARY_UPDATES_09 => {
            secondary_updates_09(h, r);
            r.resume(h)
        }
        at::ACTORS_89F2 => {
            actors_89f2(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_04 => {
            actors_service_04(h, r);
            r.resume(h)
        }
        at::ACTORS_8AAC => {
            actors_8aac(h, r);
            r.resume(h)
        }
        at::ACTORS_8AC0 => {
            actors_8ac0(h, r);
            r.resume(h)
        }
        at::ACTORS_8AC9 => {
            actors_8ac9(h, r);
            r.resume(h)
        }
        at::ACTORS_8ADB => {
            actors_8adb(h, r);
            r.resume(h)
        }
        at::ACTORS_8AEE => {
            actors_8aee(h, r);
            r.resume(h)
        }
        at::ACTORS_8AF3 => {
            actors_8af3(h, r);
            r.resume(h)
        }
        at::ACTORS_8AF9 => {
            actors_8af9(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_0A => actors_service_0a(h, r),
        at::ACTORS_8AFF => actors_8aff(h, r),
        at::ACTORS_8B04 => actors_8b04(h, r),
        at::ACTORS_8B37 => actors_8b37(h, r),
        at::ACTORS_8B3A => {
            actors_8b3a(h, r);
            r.resume(h)
        }
        at::ACTORS_8B60 => {
            actors_8b60(h, r);
            r.resume(h)
        }
        at::ACTORS_8B74 => {
            actors_8b74(h, r);
            r.resume(h)
        }
        at::ACTORS_8B7D => {
            actors_8b7d(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_06 => {
            actors_service_06(h, r);
            r.resume(h)
        }
        at::ACTORS_8C68 => {
            actors_8c68(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_07 => {
            actors_service_07(h, r);
            r.resume(h)
        }
        at::ACTORS_8C89 => {
            actors_8c89(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_08 => {
            actors_service_08(h, r);
            r.resume(h)
        }
        at::ACTORS_8CAA => {
            actors_8caa(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_05 => {
            actors_service_05(h, r);
            r.resume(h)
        }
        at::ACTORS_8D7A => {
            actors_8d7a(h, r);
            r.resume(h)
        }
        at::ACTORS_8D9B => {
            actors_8d9b(h, r);
            r.resume(h)
        }
        at::ACTORS_8DA1 => {
            actors_8da1(h, r);
            r.resume(h)
        }
        at::ACTORS_8DA6 => {
            actors_8da6(h, r);
            r.resume(h)
        }
        at::ACTORS_8DB6 => {
            actors_8db6(h, r);
            r.resume(h)
        }
        at::ACTORS_8DCB => {
            actors_8dcb(h, r);
            r.resume(h)
        }
        at::ACTORS_8DDC => {
            actors_8ddc(h, r);
            r.resume(h)
        }
        at::ACTORS_8DFD => {
            actors_8dfd(h, r);
            r.resume(h)
        }
        at::ACTORS_8E0F => {
            actors_8e0f(h, r);
            r.resume(h)
        }
        at::ACTORS_8E16 => {
            actors_8e16(h, r);
            r.resume(h)
        }
        at::ACTORS_8E29 => {
            actors_8e29(h, r);
            r.resume(h)
        }
        at::ACTORS_8E31 => {
            actors_8e31(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_22 => object_updates_22(h, r),
        at::OBJECT_UPDATES_23 => object_updates_23(h, r),
        at::OBJECT_UPDATES_20 => object_updates_20(h, r),
        at::OBJECT_UPDATES_21 => object_updates_21(h, r),
        at::OBJECT_UPDATES_31 => {
            object_updates_31(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_40 => object_updates_40(h, r),
        at::ACTORS_9448 => actors_9448(h, r),
        at::ACTORS_9464 => actors_9464(h, r),
        at::ACTORS_946A => actors_946a(h, r),
        at::ACTORS_9487 => actors_9487(h, r),
        at::ACTORS_948F => actors_948f(h, r),
        at::ACTORS_949A => actors_949a(h, r),
        at::ACTORS_94C1 => actors_94c1(h, r),
        at::ACTORS_94C5 => {
            actors_94c5(h, r);
            r.resume(h)
        }
        at::ACTORS_94CA => {
            actors_94ca(h, r);
            r.resume(h)
        }
        at::ACTORS_94ED => {
            actors_94ed(h, r);
            r.resume(h)
        }
        at::ACTORS_9515 => {
            actors_9515(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_2F => object_updates_2f(h, r),
        at::OBJECT_UPDATES_1E => object_updates_1e(h, r),
        at::ACTORS_954E => actors_954e(h, r),
        at::ACTORS_9586 => {
            actors_9586(h, r);
            r.resume(h)
        }
        at::ACTORS_958D => {
            actors_958d(h, r);
            r.resume(h)
        }
        at::ACTORS_9594 => {
            actors_9594(h, r);
            r.resume(h)
        }
        at::ACTORS_9599 => {
            actors_9599(h, r);
            r.resume(h)
        }
        at::ACTORS_95C1 => {
            actors_95c1(h, r);
            r.resume(h)
        }
        at::ACTORS_95C6 => {
            actors_95c6(h, r);
            r.resume(h)
        }
        at::ACTORS_95CB => {
            actors_95cb(h, r);
            r.resume(h)
        }
        at::ACTORS_95DC => {
            actors_95dc(h, r);
            r.resume(h)
        }
        at::ACTORS_95E1 => {
            actors_95e1(h, r);
            r.resume(h)
        }
        at::ACTORS_95E6 => {
            actors_95e6(h, r);
            r.resume(h)
        }
        at::ACTORS_9607 => actors_9607(h, r),
        at::ACTORS_9629 => {
            actors_9629(h, r);
            r.resume(h)
        }
        at::ACTORS_963A => {
            actors_963a(h, r);
            r.resume(h)
        }
        at::ACTORS_963D => {
            actors_963d(h, r);
            r.resume(h)
        }
        at::ACTORS_969A => actors_969a(h, r),
        at::ACTORS_96A5 => actors_96a5(h, r),
        at::ACTORS_96D4 => actors_96d4(h, r),
        at::ACTORS_96D8 => {
            actors_96d8(h, r);
            r.resume(h)
        }
        at::ACTORS_96D9 => {
            actors_96d9(h, r);
            r.resume(h)
        }
        at::ACTORS_96E3 => {
            actors_96e3(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_1D => object_updates_1d(h, r),
        at::ACTORS_97B6 => actors_97b6(h, r),
        at::ACTORS_97C1 => actors_97c1(h, r),
        at::ACTORS_97E4 => actors_97e4(h, r),
        at::ACTORS_97EF => actors_97ef(h, r),
        at::ACTORS_9825 => actors_9825(h, r),
        at::ACTORS_982C => {
            actors_982c(h, r);
            r.resume(h)
        }
        at::ACTORS_9848 => {
            actors_9848(h, r);
            r.resume(h)
        }
        at::ACTORS_9871 => actors_9871(h, r),
        at::ACTORS_9874 => actors_9874(h, r),
        at::ACTORS_9876 => {
            actors_9876(h, r);
            r.resume(h)
        }
        at::ACTORS_987C => actors_987c(h, r),
        at::ACTORS_988F => actors_988f(h, r),
        at::ACTORS_98AC => actors_98ac(h, r),
        at::ACTORS_98AF => actors_98af(h, r),
        at::ACTORS_98B6 => actors_98b6(h, r),
        at::ACTORS_98DD => actors_98dd(h, r),
        at::ACTORS_98E4 => actors_98e4(h, r),
        at::ACTORS_98EF => {
            actors_98ef(h, r);
            r.resume(h)
        }
        at::ACTORS_9901 => {
            actors_9901(h, r);
            r.resume(h)
        }
        at::ACTORS_9913 => {
            actors_9913(h, r);
            r.resume(h)
        }
        at::ACTORS_994F => {
            actors_994f(h, r);
            r.resume(h)
        }
        at::ACTORS_9972 => {
            actors_9972(h, r);
            r.resume(h)
        }
        at::ACTORS_9990 => {
            actors_9990(h, r);
            r.resume(h)
        }
        at::ACTORS_99B5 => actors_99b5(h, r),
        at::OBJECT_UPDATES_1B => object_updates_1b(h, r),
        at::ACTORS_99E6 => {
            actors_99e6(h, r);
            r.resume(h)
        }
        at::ACTORS_99F4 => {
            actors_99f4(h, r);
            r.resume(h)
        }
        at::ACTORS_9A19 => {
            actors_9a19(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_18 => object_updates_18(h, r),
        at::OBJECT_UPDATES_17 => object_updates_17(h, r),
        at::ACTORS_9A7F => {
            actors_9a7f(h, r);
            r.resume(h)
        }
        at::ACTORS_9A8F => actors_9a8f(h, r),
        at::ACTORS_9AB7 => actors_9ab7(h, r),
        at::ACTORS_9ABA => {
            actors_9aba(h, r);
            r.resume(h)
        }
        at::ACTORS_9ADA => actors_9ada(h, r),
        at::ACTORS_9ADD => actors_9add(h, r),
        at::ACTORS_9AE8 => actors_9ae8(h, r),
        at::ACTORS_9B20 => actors_9b20(h, r),
        at::ACTORS_9B24 => {
            actors_9b24(h, r);
            r.resume(h)
        }
        at::ACTORS_9B35 => {
            actors_9b35(h, r);
            r.resume(h)
        }
        at::ACTORS_9B5B => {
            actors_9b5b(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_15 => object_updates_15(h, r),
        at::ACTORS_9B8A => {
            actors_9b8a(h, r);
            r.resume(h)
        }
        at::ACTORS_9BAF => {
            actors_9baf(h, r);
            r.resume(h)
        }
        at::ACTORS_9BB0 => {
            actors_9bb0(h, r);
            r.resume(h)
        }
        at::ACTORS_9BC0 => {
            actors_9bc0(h, r);
            r.resume(h)
        }
        at::ACTORS_9BCC => {
            actors_9bcc(h, r);
            r.resume(h)
        }
        at::ACTORS_9BCD => {
            actors_9bcd(h, r);
            r.resume(h)
        }
        at::ACTORS_9BDD => {
            actors_9bdd(h, r);
            r.resume(h)
        }
        at::ACTORS_9BE9 => {
            actors_9be9(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_16 => object_updates_16(h, r),
        at::ACTORS_9C17 => {
            actors_9c17(h, r);
            r.resume(h)
        }
        at::ACTORS_9C23 => {
            actors_9c23(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_25 => object_updates_25(h, r),
        at::ACTORS_9C68 => {
            actors_9c68(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_26 => object_updates_26(h, r),
        at::ACTORS_9CA4 => {
            actors_9ca4(h, r);
            r.resume(h)
        }
        at::ACTORS_9CB0 => {
            actors_9cb0(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_27 => object_updates_27(h, r),
        at::ACTORS_9CF4 => {
            actors_9cf4(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_33 => object_updates_33(h, r),
        at::OBJECT_UPDATES_32 => object_updates_32(h, r),
        at::OBJECT_UPDATES_6E => {
            object_updates_6e(h, r);
            r.resume(h)
        }
        at::ACTORS_9E16 => {
            actors_9e16(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_6D => {
            object_updates_6d(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_6C => {
            object_updates_6c(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_6B => {
            object_updates_6b(h, r);
            r.resume(h)
        }
        at::ACTORS_9E66 => {
            actors_9e66(h, r);
            r.resume(h)
        }
        at::ACTORS_9E72 => {
            actors_9e72(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_2E => {
            object_updates_2e(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_2C => {
            object_updates_2c(h, r);
            r.resume(h)
        }
        at::ACTORS_9EBE => {
            actors_9ebe(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_2B => {
            object_updates_2b(h, r);
            r.resume(h)
        }
        at::ACTORS_9EDC => {
            actors_9edc(h, r);
            r.resume(h)
        }
        at::ACTORS_9F08 => {
            actors_9f08(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_2D => {
            object_updates_2d(h, r);
            r.resume(h)
        }
        at::ACTORS_9F2F => {
            actors_9f2f(h, r);
            r.resume(h)
        }
        at::ACTORS_9F41 => {
            actors_9f41(h, r);
            r.resume(h)
        }
        at::ACTORS_9F59 => {
            actors_9f59(h, r);
            r.resume(h)
        }
        at::ACTORS_9F5A => {
            actors_9f5a(h, r);
            r.resume(h)
        }
        at::ACTORS_9F5D => {
            actors_9f5d(h, r);
            r.resume(h)
        }
        at::ACTORS_9F6F => {
            actors_9f6f(h, r);
            r.resume(h)
        }
        at::ACTORS_9F87 => {
            actors_9f87(h, r);
            r.resume(h)
        }
        at::ACTORS_9F88 => {
            actors_9f88(h, r);
            r.resume(h)
        }
        at::ACTORS_9FA4 => {
            actors_9fa4(h, r);
            r.resume(h)
        }
        at::ACTORS_9FBC => {
            actors_9fbc(h, r);
            r.resume(h)
        }
        at::ACTORS_9FDD => {
            actors_9fdd(h, r);
            r.resume(h)
        }
        at::ACTORS_9FE1 => {
            actors_9fe1(h, r);
            r.resume(h)
        }
        at::ACTORS_9FEA => {
            actors_9fea(h, r);
            r.resume(h)
        }
        at::ACTORS_9FEC => {
            actors_9fec(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_2A => object_updates_2a(h, r),
        at::ACTORS_A005 => {
            actors_a005(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_6A => object_updates_6a(h, r),
        at::ACTORS_A022 => {
            actors_a022(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_29 => object_updates_29(h, r),
        at::ACTORS_A08B => actors_a08b(h, r),
        at::ACTORS_A08D => actors_a08d(h, r),
        at::ACTORS_A095 => {
            actors_a095(h, r);
            r.resume(h)
        }
        at::ACTORS_A0A4 => actors_a0a4(h, r),
        at::ACTORS_A0AF => actors_a0af(h, r),
        at::ACTORS_A0B5 => actors_a0b5(h, r),
        at::ACTORS_A0C0 => actors_a0c0(h, r),
        at::ACTORS_A0CD => actors_a0cd(h, r),
        at::ACTORS_A0D7 => actors_a0d7(h, r),
        at::ACTORS_A104 => actors_a104(h, r),
        at::OBJECT_UPDATES_3E => object_updates_3e(h, r),
        at::OBJECT_UPDATES_0F => object_updates_0f(h, r),
        at::OBJECT_UPDATES_3B => {
            object_updates_3b(h, r);
            r.resume(h)
        }
        at::ACTORS_A15B => {
            actors_a15b(h, r);
            r.resume(h)
        }
        at::ACTORS_A161 => {
            actors_a161(h, r);
            r.resume(h)
        }
        at::ACTORS_A170 => {
            actors_a170(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_3C => {
            object_updates_3c(h, r);
            r.resume(h)
        }
        at::ACTORS_A189 => {
            actors_a189(h, r);
            r.resume(h)
        }
        at::ACTORS_A18F => {
            actors_a18f(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_3D => {
            object_updates_3d(h, r);
            r.resume(h)
        }
        at::ACTORS_A1A2 => {
            actors_a1a2(h, r);
            r.resume(h)
        }
        at::ACTORS_A1A8 => {
            actors_a1a8(h, r);
            r.resume(h)
        }
        at::ACTORS_A1AB => {
            actors_a1ab(h, r);
            r.resume(h)
        }
        at::ACTORS_A1C1 => {
            actors_a1c1(h, r);
            r.resume(h)
        }
        at::ACTORS_A1D3 => {
            actors_a1d3(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_39 => object_updates_39(h, r),
        at::OBJECT_UPDATES_3A => object_updates_3a(h, r),
        at::ACTORS_A1EE => actors_a1ee(h, r),
        at::ACTORS_A1F2 => actors_a1f2(h, r),
        at::ACTORS_A1F8 => actors_a1f8(h, r),
        at::ACTORS_A218 => actors_a218(h, r),
        at::ACTORS_A227 => actors_a227(h, r),
        at::ACTORS_A247 => actors_a247(h, r),
        at::ACTORS_A24D => actors_a24d(h, r),
        at::ACTORS_A253 => actors_a253(h, r),
        at::ACTORS_A271 => {
            actors_a271(h, r);
            r.resume(h)
        }
        at::ACTORS_A272 => {
            actors_a272(h, r);
            r.resume(h)
        }
        at::ACTORS_A275 => {
            actors_a275(h, r);
            r.resume(h)
        }
        at::ACTORS_A2A3 => actors_a2a3(h, r),
        at::ACTORS_A2B2 => actors_a2b2(h, r),
        at::ACTORS_A2D2 => actors_a2d2(h, r),
        at::ACTORS_A2D8 => actors_a2d8(h, r),
        at::ACTORS_A2DE => actors_a2de(h, r),
        at::ACTORS_A2FD => {
            actors_a2fd(h, r);
            r.resume(h)
        }
        at::ACTORS_A312 => {
            actors_a312(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_38 => {
            object_updates_38(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_37 => object_updates_37(h, r),
        at::ACTORS_A32F => {
            actors_a32f(h, r);
            r.resume(h)
        }
        at::ACTORS_A34C => {
            actors_a34c(h, r);
            r.resume(h)
        }
        at::ACTORS_A360 => {
            actors_a360(h, r);
            r.resume(h)
        }
        at::ACTORS_A37E => actors_a37e(h, r),
        at::ACTORS_A397 => actors_a397(h, r),
        at::ACTORS_A3A5 => actors_a3a5(h, r),
        at::ACTORS_A3CE => actors_a3ce(h, r),
        at::ACTORS_A3D5 => actors_a3d5(h, r),
        at::ACTORS_A3D8 => actors_a3d8(h, r),
        at::ACTORS_A3DC => {
            actors_a3dc(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_35 => {
            object_updates_35(h, r);
            r.resume(h)
        }
        at::ACTORS_A3F2 => {
            actors_a3f2(h, r);
            r.resume(h)
        }
        at::ACTORS_A40A => {
            actors_a40a(h, r);
            r.resume(h)
        }
        at::ACTORS_A410 => {
            actors_a410(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_56 => object_updates_56(h, r),
        at::OBJECT_UPDATES_55 => object_updates_55(h, r),
        at::OBJECT_UPDATES_54 => {
            object_updates_54(h, r);
            r.resume(h)
        }
        at::ACTORS_A44B => {
            actors_a44b(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_48 => {
            object_updates_48(h, r);
            r.resume(h)
        }
        at::ACTORS_A472 => {
            actors_a472(h, r);
            r.resume(h)
        }
        at::ACTORS_A47F => {
            actors_a47f(h, r);
            r.resume(h)
        }
        at::ACTORS_A497 => {
            actors_a497(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_4C => {
            object_updates_4c(h, r);
            r.resume(h)
        }
        at::ACTORS_A4FB => {
            actors_a4fb(h, r);
            r.resume(h)
        }
        at::ACTORS_A513 => {
            actors_a513(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_44 => object_updates_44(h, r),
        at::OBJECT_UPDATES_45 => object_updates_45(h, r),
        at::OBJECT_UPDATES_46 => object_updates_46(h, r),
        at::OBJECT_UPDATES_41 => object_updates_41(h, r),
        at::OBJECT_UPDATES_5D => {
            object_updates_5d(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_5C => {
            object_updates_5c(h, r);
            r.resume(h)
        }
        at::ACTORS_A57C => {
            actors_a57c(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_5B => object_updates_5b(h, r),
        at::OBJECT_UPDATES_59 => object_updates_59(h, r),
        at::OBJECT_UPDATES_58 => object_updates_58(h, r),
        at::OBJECT_UPDATES_57 => {
            object_updates_57(h, r);
            r.resume(h)
        }
        at::ACTORS_A59A => {
            actors_a59a(h, r);
            r.resume(h)
        }
        at::ACTORS_A5B1 => {
            actors_a5b1(h, r);
            r.resume(h)
        }
        at::ACTORS_A5C4 => {
            actors_a5c4(h, r);
            r.resume(h)
        }
        at::ACTORS_A5D9 => {
            actors_a5d9(h, r);
            r.resume(h)
        }
        at::ACTORS_A5FA => {
            actors_a5fa(h, r);
            r.resume(h)
        }
        at::ACTORS_A5FF => {
            actors_a5ff(h, r);
            r.resume(h)
        }
        at::ACTORS_A618 => {
            actors_a618(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_70 => object_updates_70(h, r),
        at::OBJECT_UPDATES_14 => {
            object_updates_14(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_67 => object_updates_67(h, r),
        at::ACTORS_A64E => actors_a64e(h, r),
        at::ACTORS_A654 => actors_a654(h, r),
        at::OBJECT_UPDATES_66 => object_updates_66(h, r),
        at::OBJECT_UPDATES_24 => {
            object_updates_24(h, r);
            r.resume(h)
        }
        at::ACTORS_A68B => {
            actors_a68b(h, r);
            r.resume(h)
        }
        at::ACTORS_A6A2 => {
            actors_a6a2(h, r);
            r.resume(h)
        }
        at::ACTORS_A6A3 => {
            actors_a6a3(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_60 => object_updates_60(h, r),
        at::OBJECT_UPDATES_61 => object_updates_61(h, r),
        at::OBJECT_UPDATES_62 => object_updates_62(h, r),
        at::OBJECT_UPDATES_5E => object_updates_5e(h, r),
        at::OBJECT_UPDATES_5F => object_updates_5f(h, r),
        at::OBJECT_UPDATES_65 => {
            object_updates_65(h, r);
            r.resume(h)
        }
        at::ACTORS_A6E3 => {
            actors_a6e3(h, r);
            r.resume(h)
        }
        at::ACTORS_A6E4 => actors_a6e4(h, r),
        at::ACTORS_A70C => {
            actors_a70c(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_64 => object_updates_64(h, r),
        at::ACTORS_A723 => actors_a723(h, r),
        at::ACTORS_A755 => actors_a755(h, r),
        at::ACTORS_A799 => actors_a799(h, r),
        at::ACTORS_A79C => {
            actors_a79c(h, r);
            r.resume(h)
        }
        at::ACTORS_A7B7 => actors_a7b7(h, r),
        at::ACTORS_A7D0 => actors_a7d0(h, r),
        at::ACTORS_A7DA => actors_a7da(h, r),
        at::ACTORS_A7EB => actors_a7eb(h, r),
        at::ACTORS_A7F5 => {
            actors_a7f5(h, r);
            r.resume(h)
        }
        at::ACTORS_A7F6 => {
            actors_a7f6(h, r);
            r.resume(h)
        }
        at::ACTORS_A814 => actors_a814(h, r),
        at::ACTORS_A817 => actors_a817(h, r),
        at::ACTORS_A825 => actors_a825(h, r),
        at::ACTORS_A849 => actors_a849(h, r),
        at::ACTORS_A855 => actors_a855(h, r),
        at::ACTORS_A861 => {
            actors_a861(h, r);
            r.resume(h)
        }
        at::ACTORS_A876 => {
            actors_a876(h, r);
            r.resume(h)
        }
        at::ACTORS_A88D => {
            actors_a88d(h, r);
            r.resume(h)
        }
        at::ACTORS_A89B => {
            actors_a89b(h, r);
            r.resume(h)
        }
        at::OBJECT_UPDATES_63 => object_updates_63(h, r),
        at::ACTORS_A8D0 => actors_a8d0(h, r),
        at::ACTORS_A8DA => {
            actors_a8da(h, r);
            r.resume(h)
        }
        at::ACTORS_A8ED => {
            actors_a8ed(h, r);
            r.resume(h)
        }
        at::ACTORS_A91B => {
            actors_a91b(h, r);
            r.resume(h)
        }
        at::ACTORS_A950 => {
            actors_a950(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_02 => actors_service_02(h, r),
        at::ACTORS_AB58 => {
            actors_ab58(h, r);
            r.resume(h)
        }
        at::ACTORS_AC2F => {
            actors_ac2f(h, r);
            r.resume(h)
        }
        at::EVENT_START_1E => event_start_1e(h, r),
        at::ACTORS_AC3D => actors_ac3d(h, r),
        at::ACTORS_AC4C => actors_ac4c(h, r),
        at::ACTORS_AC78 => actors_ac78(h, r),
        at::ACTORS_AC85 => actors_ac85(h, r),
        at::ACTORS_AC8C => actors_ac8c(h, r),
        at::ACTORS_ACBC => actors_acbc(h, r),
        at::ACTORS_ACBF => actors_acbf(h, r),
        at::ACTORS_ACC6 => actors_acc6(h, r),
        at::ACTORS_ACDD => {
            actors_acdd(h, r);
            r.resume(h)
        }
        at::EVENT_START_0E => event_start_0e(h, r),
        at::ACTORS_ACF4 => actors_acf4(h, r),
        at::ACTORS_ACFB => actors_acfb(h, r),
        at::ACTORS_AD03 => actors_ad03(h, r),
        at::ACTORS_AD33 => {
            actors_ad33(h, r);
            r.resume(h)
        }
        at::ACTORS_AD39 => actors_ad39(h, r),
        at::ACTORS_AD41 => actors_ad41(h, r),
        at::ACTORS_AD44 => actors_ad44(h, r),
        at::ACTORS_AD56 => {
            actors_ad56(h, r);
            r.resume(h)
        }
        at::ACTORS_AD6A => actors_ad6a(h, r),
        at::ACTORS_AD78 => actors_ad78(h, r),
        at::ACTORS_AD7B => actors_ad7b(h, r),
        at::ACTORS_AD8D => {
            actors_ad8d(h, r);
            r.resume(h)
        }
        at::ACTORS_AD99 => {
            actors_ad99(h, r);
            r.resume(h)
        }
        at::ACTORS_ADAC => {
            actors_adac(h, r);
            r.resume(h)
        }
        at::EVENT_START_08 => event_start_08(h, r),
        at::ACTORS_ADC0 => actors_adc0(h, r),
        at::ACTORS_ADC3 => actors_adc3(h, r),
        at::ACTORS_ADCA => actors_adca(h, r),
        at::ACTORS_ADE4 => actors_ade4(h, r),
        at::ACTORS_ADF5 => actors_adf5(h, r),
        at::ACTORS_ADF9 => {
            actors_adf9(h, r);
            r.resume(h)
        }
        at::EVENT_START_07 => event_start_07(h, r),
        at::ACTORS_ADFD => actors_adfd(h, r),
        at::ACTORS_AE04 => actors_ae04(h, r),
        at::ACTORS_AE17 => actors_ae17(h, r),
        at::EVENT_START_06 => event_start_06(h, r),
        at::ACTORS_AE50 => {
            actors_ae50(h, r);
            r.resume(h)
        }
        at::ACTORS_AE59 => actors_ae59(h, r),
        at::ACTORS_AE69 => actors_ae69(h, r),
        at::EVENT_START_05 => event_start_05(h, r),
        at::ACTORS_AE88 => actors_ae88(h, r),
        at::ACTORS_AE94 => actors_ae94(h, r),
        at::ACTORS_AEA9 => actors_aea9(h, r),
        at::ACTORS_AEAC => actors_aeac(h, r),
        at::ACTORS_AEB8 => actors_aeb8(h, r),
        at::ACTORS_AED9 => actors_aed9(h, r),
        at::ACTORS_AEF0 => actors_aef0(h, r),
        at::ACTORS_AEF4 => {
            actors_aef4(h, r);
            r.resume(h)
        }
        at::EVENT_START_01 => {
            event_start_01(h, r);
            r.resume(h)
        }
        at::EVENT_START_03 => {
            event_start_03(h, r);
            r.resume(h)
        }
        at::STAGE_EVENT_00 => {
            stage_event_00(h, r);
            r.resume(h)
        }
        at::ACTORS_AF30 => actors_af30(h, r),
        at::ACTORS_AF48 => {
            actors_af48(h, r);
            r.resume(h)
        }
        at::ACTORS_AF6D => {
            actors_af6d(h, r);
            r.resume(h)
        }
        at::STAGE_EVENT_09 => stage_event_09(h, r),
        at::ACTORS_AF9C => {
            actors_af9c(h, r);
            r.resume(h)
        }
        at::ACTORS_AFA7 => actors_afa7(h, r),
        at::ACTORS_AFBD => actors_afbd(h, r),
        at::ACTORS_AFC0 => actors_afc0(h, r),
        at::ACTORS_AFD1 => actors_afd1(h, r),
        at::STAGE_EVENT_01 => stage_event_01(h, r),
        at::ACTORS_AFF4 => {
            actors_aff4(h, r);
            r.resume(h)
        }
        at::ACTORS_AFFF => actors_afff(h, r),
        at::ACTORS_B018 => actors_b018(h, r),
        at::ACTORS_B01B => actors_b01b(h, r),
        at::STAGE_EVENT_0A => stage_event_0a(h, r),
        at::ACTORS_B03E => actors_b03e(h, r),
        at::ACTORS_B048 => actors_b048(h, r),
        at::ACTORS_B04F => {
            actors_b04f(h, r);
            r.resume(h)
        }
        at::STAGE_EVENT_22 => stage_event_22(h, r),
        at::ACTORS_B057 => {
            actors_b057(h, r);
            r.resume(h)
        }
        at::ACTORS_B06F => {
            actors_b06f(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_0B => {
            actors_service_0b(h, r);
            r.resume(h)
        }
        at::ACTORS_BB41 => {
            actors_bb41(h, r);
            r.resume(h)
        }
        at::ACTORS_SERVICE_0D => {
            actors_service_0d(h, r);
            r.resume(h)
        }
        at::ACTORS_BC0D => {
            actors_bc0d(h, r);
            r.resume(h)
        }
        at::ACTORS_BC19 => {
            actors_bc19(h, r);
            r.resume(h)
        }
        _ => at::NOWHERE,
    }
}

// Listing: pair 2, 8224
pub(super) fn secondary_updates_14(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x04);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        actors_8232(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = r.nz(h.ram[OBJ_XHI + r.x as usize].wrapping_add(1));
    actors_8232(h, r);
}

// Listing: pair 2, 8232
pub(super) fn actors_8232(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 82C4
pub(super) fn copy_object_position(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    h.ram[OBJ_XLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    h.ram[OBJ_XHI + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    h.ram[OBJ_YLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    h.ram[OBJ_YHI + r.y as usize] = r.a;
    r.a = r.nz(0x40);
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
}

// Listing: pair 2, 82E5
pub(super) fn object_updates_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_STATE + r.x as usize] = 0x04;
    h.ram[OBJ_PHASE + r.x as usize] = 0x00;
    r.a = h.ram[HEALTH + r.x as usize];
    h.ram[HEALTH + r.x as usize] = r.nz(h.ram[HEALTH + r.x as usize].wrapping_sub(1));
    if !r.negative {
        return actors_82fc(h, r);
    }
    r.a = 0x00;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    actors_82fc(h, r)
}

// Listing: pair 2, 82FC
pub(super) fn actors_82fc(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = r.a;
    r.a = h.ram[SPAWN_X + 1];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[SPAWN_Y];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[SPAWN_Y + 1];
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[SPAWN_X];
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_03_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        return actors_831e(h, r);
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    actors_831e(h, r)
}

// Listing: pair 2, 831E
pub(super) fn actors_831e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_03_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.y = h.ram[VERTICAL_WRAP];
    if r.y >= 128 {
        if !r.carry {
            return actors_8338(h, r);
        }
        r.add(!0xf0);
        return actors_8338(h, r);
    }
    if !r.carry {
        return actors_8b04(h, r);
    }
    h.ram[OBJ_YHI + r.x as usize] = h.ram[OBJ_YHI + r.x as usize].wrapping_add(1);
    actors_8b04(h, r)
}

// Listing: pair 2, 8338
pub(super) fn actors_8338(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0xf0);
    if !r.carry {
        return actors_833e(h, r);
    }
    r.add(!0xf0);
    actors_833e(h, r)
}

// Listing: pair 2, 833E
pub(super) fn actors_833e(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_8344);
    at::ACTORS_8AFF
}

// Listing: pair 2, 8344
pub(super) fn actors_8344(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(0x8a);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
}

// Listing: pair 2, 8364
pub(super) fn actors_service_09(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!0x20);
    h.ram[SPAWN_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(!0x00);
    h.ram[SPAWN_X + 1] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!0x20);
    h.ram[SPAWN_Y] = r.a;
    r.y = h.ram[VERTICAL_WRAP];
    if !(r.y >= 128) {
        r.a = h.ram[OBJ_YHI + r.x as usize];
        r.add(!0x00);
        h.ram[SPAWN_Y + 1] = r.a;
        return;
    }
    if r.carry {
        actors_8391(h, r);
        return;
    }
    r.add(0xf0);
    actors_8391(h, r);
}

// Listing: pair 2, 8391
pub(super) fn actors_8391(h: &mut Hardware, r: &mut Locals) {
    h.ram[SPAWN_Y] = r.a;
    r.a = r.nz(0x00);
    h.ram[SPAWN_Y + 1] = r.a;
}

// Listing: pair 2, 839A
pub(super) fn object_updates_6f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return actors_8aff(h, r);
    }
    h.ram[TURN_MASK] = 0x07;
    r.a = 0x03;
    h.ram[THINK_MASK] = r.a;
    r.y = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    actors_8c68(h, r);
    r.a = h.ram[SPRITE_PASS];
    if r.a & h.ram[TURN_MASK] != 0 {
        actors_83d7(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_83d7(h, r);
        return r.resume(h);
    }
    r.carry = false;
    r.add(h.ram[OBJ_DELAY + r.x as usize]);
    r.a = r.a & 0x0f;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    actors_83d7(h, r);
    r.resume(h)
}

// Listing: pair 2, 83B5
pub(super) fn object_updates_1c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, 83D7
pub(super) fn actors_83d7(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[NMI_COUNT];
    r.a = r.nz(r.a & h.ram[THINK_MASK]);
    if !r.zero {
        actors_83f6(h, r);
        return;
    }
    actors_8d7a(h, r);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    h.ram[SCREEN_X] = r.a;
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.a | h.ram[SCREEN_X];
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_1C_TIMER, r.y as u16);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    actors_83f6(h, r);
}

// Listing: pair 2, 83F6
pub(super) fn actors_83f6(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_TIMER + r.x as usize] = r.nz(h.ram[OBJ_TIMER + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_8411(h, r);
        return;
    }
    h.ram[VELOCITY_X + r.x as usize] = 0x00;
    h.ram[VELOCITY_Y + r.x as usize] = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = 0x00;
    h.ram[OBJ_STATE + r.x as usize] = 0x00;
    h.ram[OBJ_DELAY + r.x as usize] = 0x00;
    r.a = r.nz(0x83);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    actors_8411(h, r);
}

// Listing: pair 2, 8411
pub(super) fn actors_8411(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8412
pub(super) fn object_updates_10(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return actors_8aff(h, r);
    }
    r.a = r.nz(h.ram[VELOCITY_X + r.x as usize]);
    if !r.zero {
        actors_842c(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[VELOCITY_Y + r.x as usize]);
    if !r.zero {
        actors_842c(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    actors_842c(h, r);
    r.resume(h)
}

// Listing: pair 2, 842C
pub(super) fn actors_842c(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 848F
pub(super) fn actors_848f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SKIP_ENEMIES];
    r.push(h, r.a);
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::ACTORS_849B);
    at::COMMON_D2AF
}

// Listing: pair 2, 849B
pub(super) fn actors_849b(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SKIP_ENEMIES] = r.a;
    r.resume(h)
}

// Listing: pair 2, 84A0
pub(super) fn special_updates_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x02;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 84AA
pub(super) fn special_updates_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x03;
    r.x = r.nz(r.a);
    at::CALL_BANKED
}

// Listing: pair 2, 84B3
pub(super) fn special_updates_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x04;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 84BD
pub(super) fn special_updates_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[DEFEAT_CAUSE] = r.x;
    r.a = 0x05;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 84E5
pub(super) fn object_updates_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x06;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 84EC
pub(super) fn object_updates_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x07;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 84F3
pub(super) fn object_updates_0e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        return actors_8aff(h, r);
    }
    object_updates_1c(h, r);
    r.a = h.ram[SPRITE_PASS];
    if r.a & 0x01 != 0 {
        actors_8564(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_TIMER + r.x as usize] = r.nz(h.ram[OBJ_TIMER + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_8564(h, r);
        return r.resume(h);
    }
    h.ram[PARENT_SLOT] = r.x;
    h.ram[OBJ_TIMER + r.x as usize] = 0x4b;
    r.a = r.nz(h.ram[VISIBLE + r.x as usize]);
    if !r.negative {
        actors_8564(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_851A);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 851A
pub(super) fn actors_851a(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_8564(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_8525);
    at::COMMON_D45E
}

// Listing: pair 2, 8525
pub(super) fn actors_8525(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.push(h, r.a);
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.push(h, r.a);
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.push(h, r.a);
    r.a = h.ram[OBJ_STATE + r.y as usize];
    r.y = r.a;
    let v = r.pop(h);
    r.a = v;
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_0E_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_0E_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    actors_8c89(h, r);
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    r.a = r.nz(0x01);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_855B);
    at::ACTORS_848F
}

// Listing: pair 2, 855B
pub(super) fn actors_855b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x27;
    h.ram[PRIORITY_SOUND] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    actors_8564(h, r);
    r.resume(h)
}

// Listing: pair 2, 8564
pub(super) fn actors_8564(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_8575(h, r);
        return;
    }
    r.carry = false;
    r.add(h.ram[OBJ_DELAY + r.x as usize]);
    r.a = r.nz(r.a & 0x0f);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    actors_8575(h, r);
}

// Listing: pair 2, 8575
pub(super) fn actors_8575(h: &mut Hardware, r: &mut Locals) {
    actors_8d7a(h, r);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.a | h.ram[OBJ_STATE + r.x as usize];
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_1C_TIMER, r.y as u16);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.table(tables::ACTORS_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.nz(r.a | h.table(tables::ACTORS_FLAGS, r.y as u16));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 2, 8696
pub(super) fn actors_8696(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        return actors_8aff(h, r);
    }
    r.save_return(h, at::ACTORS_86A1);
    at::ACTORS_8733
}

// Listing: pair 2, 86A1
pub(super) fn actors_86a1(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_8712(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_PHASE + r.x as usize] = h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.zero {
        actors_8712(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.a = r.a & 0xfc;
    h.ram[WORK5F] = r.a;
    r.a = h.ram[OBJ_XLO];
    r.a = r.a & 0xfc;
    r.compare(r.a, h.ram[WORK5F]);
    if !r.zero {
        actors_8712(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[VISIBLE + r.x as usize]);
    if !r.negative {
        actors_8712(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_86C9);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 86C9
pub(super) fn actors_86c9(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_8712(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_86D4);
    at::COMMON_D45E
}

// Listing: pair 2, 86D4
pub(super) fn actors_86d4(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.compare(r.a, h.ram[OBJ_YLO]);
    if r.carry {
        return actors_8701(h, r);
    }
    r.a = r.nz(0x02);
    if !r.zero {
        return actors_8703(h, r);
    }
    actors_8701(h, r)
}

// Listing: pair 2, 8701
pub(super) fn actors_8701(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0xfe);
    actors_8703(h, r)
}

// Listing: pair 2, 8703
pub(super) fn actors_8703(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_8709);
    at::ACTORS_848F
}

// Listing: pair 2, 8709
pub(super) fn actors_8709(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    secondary_updates_08(h, r);
    r.resume(h)
}

// Listing: pair 2, 870D
pub(super) fn secondary_updates_08(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x78);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    actors_8712(h, r);
}

// Listing: pair 2, 8712
pub(super) fn actors_8712(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8713
pub(super) fn object_updates_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x7f;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a & 0x7f;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    if !(h.ram[BOSS_ACTIVE] < 128) {
        return at::ACTORS_8696;
    }
    if h.ram[OBJ_POSE + r.x as usize] < 128 {
        return actors_8733(h, r);
    }
    actors_8aff(h, r)
}

// Listing: pair 2, 8733
pub(super) fn actors_8733(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[VISIBLE + r.x as usize];
    if !(r.a >= 128) {
        r.a = r.nz(h.ram[OBJ_TIMER + r.x as usize]);
        if r.zero {
            actors_874a(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = r.nz(0x80);
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        h.ram[CONTACT + r.x as usize] = r.a;
        actors_874a(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_5, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_6, r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if r.zero {
        return actors_8775(h, r);
    }
    super::common::common_da71(h, r);
    r.a = r.nz(0x00);
    if r.zero {
        return actors_877a(h, r);
    }
    actors_8775(h, r)
}

// Listing: pair 2, 874A
pub(super) fn actors_874a(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8775
pub(super) fn actors_8775(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    actors_877a(h, r)
}

// Listing: pair 2, 877A
pub(super) fn actors_877a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_877F);
    at::ACTORS_8975
}

// Listing: pair 2, 877F
pub(super) fn actors_877f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(!r.negative) {
        actors_8873(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_7, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_8, r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if r.zero {
        return actors_87ab(h, r);
    }
    super::common::common_da71(h, r);
    r.a = r.nz(0x00);
    if r.zero {
        return actors_87b0(h, r);
    }
    actors_87ab(h, r)
}

// Listing: pair 2, 87AB
pub(super) fn actors_87ab(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    actors_87b0(h, r)
}

// Listing: pair 2, 87B0
pub(super) fn actors_87b0(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_87B5);
    at::ACTORS_8975
}

// Listing: pair 2, 87B5
pub(super) fn actors_87b5(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(!r.negative) {
        actors_8873(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_2, r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if r.zero {
        return actors_87e1(h, r);
    }
    super::common::common_da71(h, r);
    r.a = r.nz(0x00);
    if r.zero {
        return actors_87e6(h, r);
    }
    actors_87e1(h, r)
}

// Listing: pair 2, 87E1
pub(super) fn actors_87e1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    actors_87e6(h, r)
}

// Listing: pair 2, 87E6
pub(super) fn actors_87e6(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_87EB);
    at::COMMON_EB22
}

// Listing: pair 2, 87EB
pub(super) fn actors_87eb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    if !(h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) < 128) {
        actors_887e(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_3, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_4, r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if r.zero {
        return actors_881b(h, r);
    }
    super::common::common_da71(h, r);
    r.a = r.nz(0x00);
    if r.zero {
        return actors_8820(h, r);
    }
    actors_881b(h, r)
}

// Listing: pair 2, 881B
pub(super) fn actors_881b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    actors_8820(h, r)
}

// Listing: pair 2, 8820
pub(super) fn actors_8820(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_8825);
    at::COMMON_EB22
}

// Listing: pair 2, 8825
pub(super) fn actors_8825(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    if !(h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) < 128) {
        actors_887e(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_9, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_10, r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if r.zero {
        return actors_8855(h, r);
    }
    super::common::common_da71(h, r);
    r.a = r.nz(0x00);
    if r.zero {
        return actors_885a(h, r);
    }
    actors_8855(h, r)
}

// Listing: pair 2, 8855
pub(super) fn actors_8855(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    actors_885a(h, r)
}

// Listing: pair 2, 885A
pub(super) fn actors_885a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_885F);
    at::COMMON_EB22
}

// Listing: pair 2, 885F
pub(super) fn actors_885f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    if h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) >= 128 {
        actors_887e(h, r);
        return r.resume(h);
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    h.ram[WORK61] = r.y;
    r.a = h.table(tables::ACTORS_STATE_2, r.y as u16);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_11, r.y as u16));
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SCRATCH_12, r.y as u16));
    h.ram[PROBE_Y] = r.a;
    r.a = r.nz(h.ram[VERTICAL_WRAP]);
    if r.zero {
        return actors_88b5(h, r);
    }
    super::common::common_da71(h, r);
    r.a = r.nz(0x00);
    if r.zero {
        return actors_88ba(h, r);
    }
    actors_88b5(h, r)
}

// Listing: pair 2, 8873
pub(super) fn actors_8873(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    h.ram[WORK61] = r.y;
    r.a = h.table(tables::ACTORS_STATE, r.y as u16);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    actors_887e(h, r);
}

// Listing: pair 2, 887E
pub(super) fn actors_887e(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.table(tables::ACTORS_VELOCITY_X, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_VELOCITY_Y, r.y as u16));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, 88B5
pub(super) fn actors_88b5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    actors_88ba(h, r)
}

// Listing: pair 2, 88BA
pub(super) fn actors_88ba(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_88BF);
    at::COMMON_EB22
}

// Listing: pair 2, 88BF
pub(super) fn actors_88bf(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    if h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) >= 128 {
        actors_887e(h, r);
        return;
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.table(tables::ACTORS_VELOCITY_X, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = h.table(tables::ACTORS_VELOCITY_Y, r.y as u16);
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    r.a = h.table(tables::ACTORS_VALUES, r.y as u16);
    if r.a == 0 {
        actors_88dc(h, r);
        return;
    }
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_88dc(h, r);
}

// Listing: pair 2, 88DC
pub(super) fn actors_88dc(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.table(tables::ACTORS_VALUES_2, r.y as u16));
    if r.zero {
        actors_88e4(h, r);
        return;
    }
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    actors_88e4(h, r);
}

// Listing: pair 2, 88E4
pub(super) fn actors_88e4(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8975
pub(super) fn actors_8975(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[ROWS_LEFT]);
    if r.negative {
        r.a = r.nz(0x00);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_897C);
    at::COMMON_EB22
}

// Listing: pair 2, 897C
pub(super) fn actors_897c(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    r.a = r.nz(h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)));
}

// Listing: pair 2, 8984
pub(super) fn actors_8984(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        return actors_8aff(h, r);
    }
    r.save_return(h, at::ACTORS_898F);
    at::ACTORS_8A09
}

// Listing: pair 2, 898F
pub(super) fn actors_898f(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_89f2(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[VISIBLE + r.x as usize]);
    if !r.negative {
        secondary_updates_09(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_899C);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 899C
pub(super) fn actors_899c(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        secondary_updates_09(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_89A7);
    at::COMMON_D45E
}

// Listing: pair 2, 89A7
pub(super) fn actors_89a7(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x0c);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    if h.ram[OBJ_RENDER_FLAGS + r.y as usize] < 128 {
        return actors_89d1(h, r);
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    actors_89d1(h, r)
}

// Listing: pair 2, 89D1
pub(super) fn actors_89d1(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    if r.a & 0x40 == 0 {
        return actors_89e1(h, r);
    }
    r.a = r.nz(0x02);
    if !r.zero {
        return actors_89e3(h, r);
    }
    actors_89e1(h, r)
}

// Listing: pair 2, 89E1
pub(super) fn actors_89e1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0xfe);
    actors_89e3(h, r)
}

// Listing: pair 2, 89E3
pub(super) fn actors_89e3(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_89E9);
    at::ACTORS_848F
}

// Listing: pair 2, 89E9
pub(super) fn actors_89e9(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    secondary_updates_09(h, r);
    r.resume(h)
}

// Listing: pair 2, 89ED
pub(super) fn secondary_updates_09(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x78);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    actors_89f2(h, r);
}

// Listing: pair 2, 89F2
pub(super) fn actors_89f2(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8A9C
pub(super) fn actors_service_04(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        actors_8aac(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    actors_8aac(h, r);
}

// Listing: pair 2, 8AAC
pub(super) fn actors_8aac(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    if h.ram[VERTICAL_WRAP] >= 128 {
        actors_8ac0(h, r);
        return;
    }
    if !r.carry {
        actors_8ac9(h, r);
        return;
    }
    h.ram[OBJ_YHI + r.x as usize] = h.ram[OBJ_YHI + r.x as usize].wrapping_add(1);
    if r.carry {
        actors_8ac9(h, r);
        return;
    }
    actors_8ac0(h, r);
}

// Listing: pair 2, 8AC0
pub(super) fn actors_8ac0(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_8ac9(h, r);
        return;
    }
    r.add(!0xf0);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    actors_8ac9(h, r);
}

// Listing: pair 2, 8AC9
pub(super) fn actors_8ac9(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_TYPE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!h.table(tables::ACTORS_SERVICE_04_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if r.carry {
        actors_8adb(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_sub(1);
    actors_8adb(h, r);
}

// Listing: pair 2, 8ADB
pub(super) fn actors_8adb(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!h.table(tables::ACTORS_SERVICE_04_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.y = r.nz(h.ram[VERTICAL_WRAP]);
    if r.negative {
        if r.carry {
            actors_8af3(h, r);
            return;
        }
        r.add(0x10);
        actors_8af3(h, r);
        return;
    }
    if r.carry {
        actors_8aee(h, r);
        return;
    }
    h.ram[OBJ_YHI + r.x as usize] = r.nz(h.ram[OBJ_YHI + r.x as usize].wrapping_sub(1));
    actors_8aee(h, r);
}

// Listing: pair 2, 8AEE
pub(super) fn actors_8aee(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8AF3
pub(super) fn actors_8af3(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_8af9(h, r);
        return;
    }
    r.add(!0xf0);
    actors_8af9(h, r);
}

// Listing: pair 2, 8AF9
pub(super) fn actors_8af9(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 2, 8AFD
pub(super) fn actors_service_0a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    actors_8aff(h, r)
}

// Listing: pair 2, 8AFF
pub(super) fn actors_8aff(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0e;
    h.ram[PRIORITY_SOUND] = r.a;
    actors_8b04(h, r)
}

// Listing: pair 2, 8B04
pub(super) fn actors_8b04(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_POSE + r.x as usize] = 0x00;
    h.ram[OBJ_TIMER + r.x as usize] = 0x00;
    r.a = h.ram[OBJ_VARIANT + r.x as usize];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.y = r.nz(r.a);
    super::common::common_d621(h, r);
    r.a = h.table(tables::ACTORS_DIGIT_SCRATCH, r.y as u16 + 5);
    h.ram[DIGIT_SCRATCH] = r.a;
    r.a = h.table(tables::ACTORS_DIGIT_SCRATCH, r.y as u16 + 4);
    h.ram[PLAYER_DRIFT] = r.a;
    r.a = h.table(tables::ACTORS_DIGIT_SCRATCH, r.y as u16 + 3);
    h.ram[CAMERA_DY] = r.a;
    r.a = h.table(tables::ACTORS_DIGIT_SCRATCH, r.y as u16 + 2);
    h.ram[TARGET_DX] = r.a;
    r.a = h.table(tables::ACTORS_DIGIT_SCRATCH, r.y as u16 + 1);
    h.ram[TARGET_DY] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_DIGIT_SCRATCH, r.y as u16));
    h.ram[PREVIOUS_TARGET_DY] = r.a;
    r.save_return(h, at::ACTORS_8B37);
    at::ADD_SCORE_DIGITS
}

// Listing: pair 2, 8B37
pub(super) fn actors_8b37(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_8B3A);
    at::COMMON_D607
}

// Listing: pair 2, 8B3A
pub(super) fn actors_8b3a(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.a = r.a & 0x7f;
    r.y = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x83;
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a & 0x10;
    r.a = r.a | 0x05;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SERVICE_04_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        actors_8b60(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    actors_8b60(h, r);
}

// Listing: pair 2, 8B60
pub(super) fn actors_8b60(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::ACTORS_SERVICE_04_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.y = r.nz(h.ram[VERTICAL_WRAP]);
    if !r.negative {
        if !r.carry {
            actors_8b7d(h, r);
            return;
        }
        h.ram[OBJ_YHI + r.x as usize] = r.nz(h.ram[OBJ_YHI + r.x as usize].wrapping_add(1));
        actors_8b7d(h, r);
        return;
    }
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_8b74(h, r);
        return;
    }
    r.add(!0xf0);
    actors_8b74(h, r);
}

// Listing: pair 2, 8B74
pub(super) fn actors_8b74(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 2, 8B7D
pub(super) fn actors_8b7d(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 8C54
pub(super) fn actors_service_06(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[SCREEN_X];
    r.x = h.ram[DEFEAT_CAUSE];
    actors_8c68(h, r);
}

// Listing: pair 2, 8C68
pub(super) fn actors_8c68(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::ACTORS_VELOCITY_X_2, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_VELOCITY_Y_2, r.y as u16));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, 8C75
pub(super) fn actors_service_07(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[SCREEN_X];
    r.x = h.ram[DEFEAT_CAUSE];
    actors_8c89(h, r);
}

// Listing: pair 2, 8C89
pub(super) fn actors_8c89(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::ACTORS_VELOCITY_X_3, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_VELOCITY_Y_3, r.y as u16));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, 8C96
pub(super) fn actors_service_08(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[SCREEN_X];
    r.x = h.ram[DEFEAT_CAUSE];
    actors_8caa(h, r);
}

// Listing: pair 2, 8CAA
pub(super) fn actors_8caa(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::ACTORS_SERVICE_08_VELOCITY_X, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_SERVICE_08_VELOCITY_Y, r.y as u16));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, 8D77
pub(super) fn actors_service_05(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[DEFEAT_CAUSE];
    actors_8d7a(h, r);
}

// Listing: pair 2, 8D7A
pub(super) fn actors_8d7a(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO];
    r.carry = false;
    r.add(0x0c);
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[OBJ_YLO];
    r.carry = false;
    r.add(0x10);
    h.ram[PROBE_Y] = r.a;
    if h.ram[VERTICAL_WRAP] == 0 {
        actors_8da1(h, r);
        return;
    }
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_8d9b(h, r);
        return;
    }
    r.add(!0xf0);
    actors_8d9b(h, r);
}

// Listing: pair 2, 8D9B
pub(super) fn actors_8d9b(h: &mut Hardware, r: &mut Locals) {
    h.ram[PROBE_Y] = r.a;
    r.a = 0x00;
    if r.a == 0 {
        actors_8da6(h, r);
        return;
    }
    actors_8da1(h, r);
}

// Listing: pair 2, 8DA1
pub(super) fn actors_8da1(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YHI];
    r.add(!0x00);
    actors_8da6(h, r);
}

// Listing: pair 2, 8DA6
pub(super) fn actors_8da6(h: &mut Hardware, r: &mut Locals) {
    h.ram[PROBE_Y + 1] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    if r.a >= 128 {
        actors_8dcb(h, r);
        return;
    }
    r.compare(r.a, h.ram[ROWS_LEFT]);
    if !r.zero {
        actors_8db6(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[PROBE_X]);
    actors_8db6(h, r);
}

// Listing: pair 2, 8DB6
pub(super) fn actors_8db6(h: &mut Hardware, r: &mut Locals) {
    if !r.carry {
        actors_8dcb(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!h.ram[PROBE_X]);
    h.ram[SCREEN_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(!h.ram[ROWS_LEFT]);
    h.ram[SUPPORT_TILES] = r.a;
    r.a = 0x01;
    if r.a != 0 {
        actors_8ddc(h, r);
        return;
    }
    actors_8dcb(h, r);
}

// Listing: pair 2, 8DCB
pub(super) fn actors_8dcb(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PROBE_X];
    r.carry = true;
    r.add(!h.ram[OBJ_XLO + r.x as usize]);
    h.ram[SCREEN_X] = r.a;
    r.a = h.ram[ROWS_LEFT];
    r.add(!h.ram[OBJ_XHI + r.x as usize]);
    h.ram[SUPPORT_TILES] = r.a;
    r.a = 0x00;
    actors_8ddc(h, r);
}

// Listing: pair 2, 8DDC
pub(super) fn actors_8ddc(h: &mut Hardware, r: &mut Locals) {
    h.ram[DIRECTION_MASK] = r.a;
    if h.ram[VERTICAL_WRAP] == 0 {
        actors_8e16(h, r);
        return;
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    if r.a < h.ram[CAMERA_YLO] {
        actors_8e0f(h, r);
        return;
    }
    r.a = h.ram[PROBE_Y];
    if r.a >= h.ram[CAMERA_YLO] {
        actors_8e16(h, r);
        return;
    }
    r.carry = true;
    r.add(!h.ram[OBJ_YLO + r.x as usize]);
    r.carry = true;
    r.add(!0x10);
    h.ram[SCREEN_Y] = r.a;
    actors_8e31(h, r);
}

// Listing: pair 2, 8DFD
pub(super) fn actors_8dfd(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.add(!h.ram[PROBE_Y]);
    r.carry = true;
    r.add(!0x10);
    h.ram[SCREEN_Y] = r.a;
    r.a = 0x02;
    r.a = r.nz(r.a | h.ram[DIRECTION_MASK]);
    h.ram[DIRECTION_MASK] = r.a;
    if !r.zero {
        actors_8e31(h, r);
        return;
    }
    actors_8e0f(h, r);
}

// Listing: pair 2, 8E0F
pub(super) fn actors_8e0f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PROBE_Y];
    r.compare(r.a, h.ram[CAMERA_YLO]);
    if r.carry {
        actors_8dfd(h, r);
        return;
    }
    actors_8e16(h, r);
}

// Listing: pair 2, 8E16
pub(super) fn actors_8e16(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.compare(r.a, h.ram[PROBE_Y]);
    if !r.carry {
        actors_8e29(h, r);
        return;
    }
    r.add(!h.ram[PROBE_Y]);
    h.ram[SCREEN_Y] = r.a;
    r.a = h.ram[DIRECTION_MASK];
    r.a = r.nz(r.a | 0x02);
    h.ram[DIRECTION_MASK] = r.a;
    if !r.zero {
        actors_8e31(h, r);
        return;
    }
    actors_8e29(h, r);
}

// Listing: pair 2, 8E29
pub(super) fn actors_8e29(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PROBE_Y];
    r.carry = true;
    r.add(!h.ram[OBJ_YLO + r.x as usize]);
    h.ram[SCREEN_Y] = r.a;
    actors_8e31(h, r);
}

// Listing: pair 2, 8E31
pub(super) fn actors_8e31(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SCREEN_Y];
    r.a = r.a & 0xf0;
    h.ram[SCREEN_Y] = r.a;
    r.a = h.ram[SCREEN_X];
    h.ram[SUPPORT_TILES] = r.right(h.ram[SUPPORT_TILES], false);
    r.a = r.right(r.a, r.carry);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.a | h.ram[SCREEN_Y];
    r.y = r.a;
    r.a = h.ram[DIRECTION_MASK];
    r.carry = false;
    r.add(h.table(tables::AIM_ROOT, 1));
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.a = h.table(tables::AIM_ROOT, 0);
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    h.ram[SCREEN_X] = r.a;
}

// Listing: pair 2, 93F5
pub(super) fn object_updates_22(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0a;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 93FC
pub(super) fn object_updates_23(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0b;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 9403
pub(super) fn object_updates_20(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x08;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 940A
pub(super) fn object_updates_21(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x09;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 9411
pub(super) fn object_updates_31(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[VELOCITY_X + 23];
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = h.ram[VELOCITY_Y + 23];
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + 23];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + 23];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = r.nz(h.ram[OBJ_YLO + 23]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
}

// Listing: pair 2, 9430
pub(super) fn object_updates_40(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[OBJ_POSE + r.x as usize] < 128 {
        return actors_9448(h, r);
    }
    h.ram[MODE] = 0x06;
    r.a = h.ram[STAGE_INDEX];
    h.ram[SUBMODE] = r.a;
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = 0x80;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    actors_9448(h, r)
}

// Listing: pair 2, 9448
pub(super) fn actors_9448(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + 23];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + 23];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + 23];
    r.carry = false;
    r.add(h.ram[OBJ_STATE + r.x as usize]);
    if !r.carry {
        return actors_9464(h, r);
    }
    r.add(!0xf0);
    actors_9464(h, r)
}

// Listing: pair 2, 9464
pub(super) fn actors_9464(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0xf0);
    if !r.carry {
        return actors_946a(h, r);
    }
    r.add(!0xf0);
    actors_946a(h, r)
}

// Listing: pair 2, 946A
pub(super) fn actors_946a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 1];
    if r.a < 128 {
        actors_94c5(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_DELAY + r.x as usize] = r.nz(h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_94ca(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0xff);
    if !r.zero {
        return actors_9487(h, r);
    }
    h.ram[BOSS_WORK + 1] = 0x00;
    r.a = r.nz(0x80);
    h.ram[BOSS_WORK] = r.a;
    if !(!r.zero) {
        return actors_9487(h, r);
    }
    actors_94ca(h, r);
    r.resume(h)
}

// Listing: pair 2, 9487
pub(super) fn actors_9487(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0xff);
    h.ram[BOSS_WORK + 1] = r.a;
    r.save_return(h, at::ACTORS_948F);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 948F
pub(super) fn actors_948f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_94ca(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_949A);
    at::COMMON_D45E
}

// Listing: pair 2, 949A
pub(super) fn actors_949a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    r.a = r.nz(0x05);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    actors_8d7a(h, r);
    r.y = r.nz(h.ram[SCREEN_X]);
    actors_8c89(h, r);
    r.save_return(h, at::ACTORS_94C1);
    at::ACTORS_848F
}

// Listing: pair 2, 94C1
pub(super) fn actors_94c1(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    actors_94c5(h, r);
    r.resume(h)
}

// Listing: pair 2, 94C5
pub(super) fn actors_94c5(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x3c;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    actors_94ca(h, r);
}

// Listing: pair 2, 94CA
pub(super) fn actors_94ca(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.y = h.ram[OBJ_PHASE + r.x as usize];
    if r.y == 0 {
        actors_94ed(h, r);
        return;
    }
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_40_STATE, r.y as u16));
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    if r.a != h.table(tables::OBJECT_UPDATES_40_STATE, r.y as u16 + 3) {
        actors_94ed(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x00;
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.a & 0xfe;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    actors_94ed(h, r);
}

// Listing: pair 2, 94ED
pub(super) fn actors_94ed(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[HEALTH + r.x as usize];
    r.compare(r.a, h.ram[OBJ_TIMER + r.x as usize]);
    if r.zero {
        actors_9515(h, r);
        return;
    }
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = 0x06;
    h.ram[OBJ_FLASH_COUNTER + 21] = r.a;
    h.ram[OBJ_FLASH_COUNTER + 22] = r.a;
    h.ram[OBJ_FLASH_COUNTER + 23] = r.a;
    if h.ram[OBJ_STATE + r.x as usize] < 128 {
        h.ram[OBJ_PHASE + r.x as usize] = 0x01;
        r.a = h.ram[COLLISION_FLAGS + r.x as usize];
        r.a = r.nz(r.a | 0x01);
        h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = 0x02;
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x01);
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    actors_9515(h, r);
}

// Listing: pair 2, 9515
pub(super) fn actors_9515(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 952A
pub(super) fn object_updates_2f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0d;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 9531
pub(super) fn object_updates_1e(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
        r.a = h.ram[BOSS_WORK];
        if r.a != 0x04 {
            return at::ACTORS_8AFF;
        }
        r.a = h.ram[MODE];
        if r.a != 0x02 {
            return actors_954e(h, r);
        }
        r.a = 0x00;
        h.ram[HEALTH] = r.a;
        h.ram[OBJ_TYPE] = r.a;
        return actors_954e(h, r);
    }
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, 0xc9);
    if r.carry {
        r.a = r.nz(0xc8);
        h.ram[OBJ_XLO + r.x as usize] = r.a;
        if !r.zero {
            actors_9599(h, r);
            return r.resume(h);
        }
        actors_9586(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x18);
    if !r.carry {
        actors_9586(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.compare(r.a, 0xa9);
    if r.carry {
        actors_958d(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x28);
    if !r.carry {
        actors_9594(h, r);
        return r.resume(h);
    }
    actors_96d9(h, r);
    r.y = h.ram[OBJ_STATE + r.x as usize];
    if h.ram[BOSS_ACTIVE] >= 128 {
        r.a = r.nz(h.table(tables::OBJECT_UPDATES_1E_VALUES_2, r.y as u16));
        return actors_9607(h, r);
    }
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_1E_VALUES, r.y as u16));
    actors_9607(h, r)
}

// Listing: pair 2, 954E
pub(super) fn actors_954e(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[MODE] = 0x06;
    r.a = h.ram[STAGE_INDEX];
    h.ram[SUBMODE] = r.a;
    at::ACTORS_8AFF
}

// Listing: pair 2, 9586
pub(super) fn actors_9586(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x18);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.zero {
        actors_9599(h, r);
        return;
    }
    actors_958d(h, r);
}

// Listing: pair 2, 958D
pub(super) fn actors_958d(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0xa8);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    if !r.zero {
        actors_9599(h, r);
        return;
    }
    actors_9594(h, r);
}

// Listing: pair 2, 9594
pub(super) fn actors_9594(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x28;
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    actors_9599(h, r);
}

// Listing: pair 2, 9599
pub(super) fn actors_9599(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::OBJECT_UPDATES_1E_TIMER, r.y as u16);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.y = r.a;
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.a = r.a ^ 0x01;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::OBJECT_UPDATES_1E_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_1E_VELOCITY_X, r.y as u16));
    if r.zero {
        actors_95cb(h, r);
        return;
    }
    if !r.negative {
        actors_95c1(h, r);
        return;
    }
    r.a = r.nz(h.ram[SAVED_VELOCITY_Y + r.x as usize]);
    if r.negative {
        actors_95cb(h, r);
        return;
    }
    if !r.negative {
        actors_95c6(h, r);
        return;
    }
    actors_95c1(h, r);
}

// Listing: pair 2, 95C1
pub(super) fn actors_95c1(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SAVED_VELOCITY_Y + r.x as usize];
    if r.a < 128 {
        actors_95cb(h, r);
        return;
    }
    actors_95c6(h, r);
}

// Listing: pair 2, 95C6
pub(super) fn actors_95c6(h: &mut Hardware, r: &mut Locals) {
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    actors_95cb(h, r);
}

// Listing: pair 2, 95CB
pub(super) fn actors_95cb(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_1E_VELOCITY_Y, r.y as u16));
    if r.zero {
        actors_95e6(h, r);
        return;
    }
    if !r.negative {
        actors_95dc(h, r);
        return;
    }
    r.a = r.nz(h.ram[OBJ_DELAY + r.x as usize]);
    if r.negative {
        actors_95e6(h, r);
        return;
    }
    if !r.negative {
        actors_95e1(h, r);
        return;
    }
    actors_95dc(h, r);
}

// Listing: pair 2, 95DC
pub(super) fn actors_95dc(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_DELAY + r.x as usize];
    if r.a < 128 {
        actors_95e6(h, r);
        return;
    }
    actors_95e1(h, r);
}

// Listing: pair 2, 95E1
pub(super) fn actors_95e1(h: &mut Hardware, r: &mut Locals) {
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    actors_95e6(h, r);
}

// Listing: pair 2, 95E6
pub(super) fn actors_95e6(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    h.ram[SAVED_VELOCITY_Y + r.x as usize] = r.a;
    r.a = r.nz(h.ram[VELOCITY_X + r.x as usize]);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
}

// Listing: pair 2, 9607
pub(super) fn actors_9607(h: &mut Hardware, r: &mut Locals) -> u16 {
    if r.zero {
        r.a = r.nz(h.ram[BOSS_WORK + 5]);
        if !r.zero {
            actors_963d(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_STATE + r.x as usize] = r.nz(h.ram[OBJ_STATE + r.x as usize].wrapping_add(1));
        actors_9629(h, r);
        r.y = h.ram[OBJ_TIMER + r.x as usize];
        r.a = h.ram[OBJ_DELAY + r.x as usize];
        r.carry = false;
        r.add(h.table(tables::OBJECT_UPDATES_1E_VELOCITY_X, r.y as u16));
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        r.a = h.ram[SAVED_VELOCITY_Y + r.x as usize];
        r.carry = false;
        r.add(h.table(tables::OBJECT_UPDATES_1E_VELOCITY_Y, r.y as u16));
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        h.ram[SAVED_VELOCITY_Y + r.x as usize] = r.a;
        return r.resume(h);
    }
    r.compare(r.a, 0x01);
    if r.zero {
        r.a = r.nz(h.ram[BOSS_WORK + 5]);
        if !r.zero {
            actors_963d(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
        actors_9629(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x02);
    if r.zero {
        r.a = r.nz(h.ram[BOSS_WORK + 5]);
        if !r.zero {
            actors_963d(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_STATE + r.x as usize] = r.nz(h.ram[OBJ_STATE + r.x as usize].wrapping_add(1));
        actors_9629(h, r);
        r.y = h.ram[OBJ_TIMER + r.x as usize];
        r.a = h.ram[OBJ_DELAY + r.x as usize];
        r.carry = true;
        r.add(!h.table(tables::OBJECT_UPDATES_1E_VELOCITY_X, r.y as u16));
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        r.a = h.ram[SAVED_VELOCITY_Y + r.x as usize];
        r.carry = true;
        r.add(!h.table(tables::OBJECT_UPDATES_1E_VELOCITY_Y, r.y as u16));
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        h.ram[SAVED_VELOCITY_Y + r.x as usize] = r.a;
        return r.resume(h);
    }
    r.compare(r.a, 0x03);
    if r.zero {
        r.a = r.nz(h.ram[BOSS_WORK + 5]);
        if !r.zero {
            actors_96d8(h, r);
            return r.resume(h);
        }
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        h.ram[SAVED_VELOCITY_Y + r.x as usize] = r.a;
        r.a = h.ram[OBJ_POSE + r.x as usize];
        r.a = r.a & 0x01;
        h.ram[OBJ_POSE + r.x as usize] = r.a;
        h.ram[OBJ_STATE + r.x as usize] = r.nz(h.ram[OBJ_STATE + r.x as usize].wrapping_add(1));
        actors_9629(h, r);
        r.save_return(h, at::ACTORS_969A);
        return at::FIND_FREE_OBJECT_SLOT;
    }
    r.compare(r.a, 0x05);
    if r.zero {
        r.a = h.ram[OBJ_POSE + r.x as usize];
        r.a = r.a | 0x02;
        h.ram[OBJ_POSE + r.x as usize] = r.a;
        r.a = 0x00;
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
        actors_9629(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[BOSS_WORK + 5]);
    if !r.zero {
        actors_963d(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    r.a = r.a ^ 0x04;
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    actors_9629(h, r);
    r.resume(h)
}

// Listing: pair 2, 9629
pub(super) fn actors_9629(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    if h.ram[BOSS_ACTIVE] >= 128 {
        r.a = r.nz(h.table(tables::ACTORS_STEP, r.y as u16));
        actors_963a(h, r);
        return;
    }
    r.a = r.nz(h.table(tables::ACTORS_VALUES_3, r.y as u16));
    actors_963a(h, r);
}

// Listing: pair 2, 963A
pub(super) fn actors_963a(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    actors_963d(h, r);
}

// Listing: pair 2, 963D
pub(super) fn actors_963d(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 969A
pub(super) fn actors_969a(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_96d8(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_96A5);
    at::COMMON_D45E
}

// Listing: pair 2, 96A5
pub(super) fn actors_96a5(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    h.ram[OBJ_POSE + r.x as usize] = 0x04;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_TIMER + r.y as usize];
    r.y = r.a;
    r.a = h.table(tables::ACTORS_VELOCITY_X_4, r.y as u16);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_VELOCITY_Y_4, r.y as u16));
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_96D4);
    at::ACTORS_848F
}

// Listing: pair 2, 96D4
pub(super) fn actors_96d4(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.nz(r.a);
    actors_96d8(h, r);
    r.resume(h)
}

// Listing: pair 2, 96D8
pub(super) fn actors_96d8(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 96D9
pub(super) fn actors_96d9(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_96e3(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1);
    r.a = r.nz(0x80);
    actors_96e3(h, r);
}

// Listing: pair 2, 96E3
pub(super) fn actors_96e3(h: &mut Hardware, r: &mut Locals) {
    h.ram[BOSS_WORK + 5] = r.a;
}

// Listing: pair 2, 9793
pub(super) fn object_updates_1d(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        r.a = r.nz(h.ram[OBJ_TIMER + r.x as usize]);
        r.push(h, r.a);
        r.save_return(h, at::ACTORS_99B5);
        return at::ACTORS_8AFF;
    }
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.compare(r.a, 0xff);
    if !r.zero {
        return actors_97b6(h, r);
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, 0xc0);
    if r.carry {
        return actors_97b6(h, r);
    }
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = 0x80;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[CONTACT + r.x as usize] = r.a;
    actors_97b6(h, r)
}

// Listing: pair 2, 97B6
pub(super) fn actors_97b6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_TIMER + r.x as usize]);
    if !r.zero {
        return actors_97c1(h, r);
    }
    h.ram[PARENT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_97C1);
    at::ACTORS_9871
}

// Listing: pair 2, 97C1
pub(super) fn actors_97c1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, 0x05);
    if !(!r.zero) {
        object_updates_1c(h, r);
        return r.resume(h);
    }
    actors_9a19(h, r);
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    r.a = h.ram[OBJ_STATE + r.y as usize];
    r.carry = true;
    r.add(!0x01);
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    if !r.negative {
        actors_982c(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x78);
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    r.save_return(h, at::ACTORS_97E4);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 97E4
pub(super) fn actors_97e4(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_982c(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_97EF);
    at::COMMON_D45E
}

// Listing: pair 2, 97EF
pub(super) fn actors_97ef(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_STATE + r.y as usize];
    r.y = r.nz(r.a);
    actors_8c89(h, r);
    r.save_return(h, at::ACTORS_9825);
    at::ACTORS_848F
}

// Listing: pair 2, 9825
pub(super) fn actors_9825(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    actors_982c(h, r);
    r.resume(h)
}

// Listing: pair 2, 982C
pub(super) fn actors_982c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    h.ram[OBJ_XLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    h.ram[OBJ_XHI + r.y as usize] = r.a;
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x28);
    if !r.zero {
        actors_9901(h, r);
        actors_9848(h, r);
        return;
    }
    actors_98ef(h, r);
    actors_9848(h, r);
}

// Listing: pair 2, 9848
pub(super) fn actors_9848(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + r.y as usize] = 0x80;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    r.a = r.a & 0x03;
    r.compare(r.a, 0x01);
    if !r.zero {
        object_updates_1c(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0xfc;
    r.a = r.a | 0x01;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = h.ram[OBJ_TIMER + r.y as usize];
    r.y = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    r.a = r.a & 0xfc;
    r.a = r.a | 0x01;
    h.ram[OBJ_RENDER_FLAGS + r.y as usize] = r.a;
    object_updates_1c(h, r);
}

// Listing: pair 2, 9871
pub(super) fn actors_9871(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_9874);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 9874
pub(super) fn actors_9874(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(r.carry) {
        actors_9876(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_987C);
    at::COMMON_D45E
}

// Listing: pair 2, 9876
pub(super) fn actors_9876(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 987C
pub(super) fn actors_987c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[PARENT_SLOT];
    r.a = r.x;
    h.ram[OBJ_TIMER + r.y as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x1c;
    r.a = r.nz(h.ram[PARENT_SLOT]);
    r.push(h, r.a);
    r.save_return(h, at::ACTORS_988F);
    at::ACTORS_848F
}

// Listing: pair 2, 988F
pub(super) fn actors_988f(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[PARENT_SLOT] = r.a;
    r.y = r.a;
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x28);
    if !r.zero {
        actors_994f(h, r);
        return actors_98ac(h, r);
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x80);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    actors_9913(h, r);
    actors_98ac(h, r)
}

// Listing: pair 2, 98AC
pub(super) fn actors_98ac(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_98AF);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 98AF
pub(super) fn actors_98af(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_9876(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_98B6);
    at::COMMON_D45E
}

// Listing: pair 2, 98B6
pub(super) fn actors_98b6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PARENT_SLOT];
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.y = r.a;
    r.a = h.ram[OBJ_TIMER + r.y as usize];
    r.y = r.a;
    r.a = r.x;
    h.ram[OBJ_TIMER + r.y as usize] = r.a;
    r.y = h.ram[PARENT_SLOT];
    h.ram[OBJ_TYPE + r.x as usize] = 0x1d;
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x28);
    if !r.zero {
        actors_9990(h, r);
        return actors_98dd(h, r);
    }
    actors_9972(h, r);
    actors_98dd(h, r)
}

// Listing: pair 2, 98DD
pub(super) fn actors_98dd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[PARENT_SLOT]);
    r.push(h, r.a);
    r.save_return(h, at::ACTORS_98E4);
    at::ACTORS_848F
}

// Listing: pair 2, 98E4
pub(super) fn actors_98e4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[PARENT_SLOT] = r.a;
    r.x = r.nz(r.a);
    r.resume(h)
}

// Listing: pair 2, 98EF
pub(super) fn actors_98ef(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(0x20);
    h.ram[OBJ_YLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.y as usize] = r.a;
}

// Listing: pair 2, 9901
pub(super) fn actors_9901(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!0x10);
    h.ram[OBJ_YLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.x as usize];
    r.add(!0x00);
    h.ram[OBJ_YHI + r.y as usize] = r.a;
}

// Listing: pair 2, 9913
pub(super) fn actors_9913(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = true;
    r.add(!0x0c);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(!0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x20);
    h.ram[OBJ_YLO + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.y as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    r.a = r.a | 0x80;
    h.ram[OBJ_RENDER_FLAGS + r.y as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = true;
    r.add(!0x28);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(!0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
}

// Listing: pair 2, 994F
pub(super) fn actors_994f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = true;
    r.add(!0x0c);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(!0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
}

// Listing: pair 2, 9972
pub(super) fn actors_9972(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = true;
    r.add(!0x20);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(!0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
}

// Listing: pair 2, 9990
pub(super) fn actors_9990(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
}

// Listing: pair 2, 99B5
pub(super) fn actors_99b5(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.x = r.a;
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    h.ram[OBJ_ACTIVE + r.y as usize] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[OBJ_XHI + r.y as usize] = r.a;
    r.resume(h)
}

// Listing: pair 2, 99CB
pub(super) fn object_updates_1b(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return at::ACTORS_8AFF;
    }
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    if r.y == 0 {
        h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
        if !r.zero {
            actors_99f4(h, r);
            return r.resume(h);
        }
        h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
        actors_99f4(h, r);
        return r.resume(h);
    }
    r.compare(r.y, 0x1e);
    if !r.carry {
        h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
        r.a = 0x00;
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        actors_9a19(h, r);
        return r.resume(h);
    }
    if !r.zero {
        actors_99e6(h, r);
        return r.resume(h);
    }
    r.a = 0x2d;
    h.ram[PRIORITY_SOUND] = r.a;
    h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
    actors_99e6(h, r);
    r.resume(h)
}

// Listing: pair 2, 99E6
pub(super) fn actors_99e6(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    actors_8caa(h, r);
}

// Listing: pair 2, 99F4
pub(super) fn actors_99f4(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    if r.a & 0x40 != 0 {
        h.ram[VELOCITY_X + r.x as usize] = 0x01;
        r.a = r.nz(0x00);
        h.ram[OBJ_STATE + r.x as usize] = r.a;
        return;
    }
    h.ram[OBJ_STATE + r.x as usize] = 0x08;
    r.a = r.nz(0xff);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 2, 9A19
pub(super) fn actors_9a19(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_8575(h, r);
        return;
    }
    r.carry = false;
    r.add(h.ram[OBJ_DELAY + r.x as usize]);
    r.a = r.nz(r.a & 0x0f);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    actors_8575(h, r);
}

// Listing: pair 2, 9A2D
pub(super) fn object_updates_18(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return at::ACTORS_8AFF;
    }
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.a & 0x1e;
    r.a = r.right(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_18_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.nz(r.a | h.table(tables::OBJECT_UPDATES_18_FLAGS, r.y as u16));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.resume(h)
}

// Listing: pair 2, 9A71
pub(super) fn object_updates_17(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if !(r.a < 128) {
        r.a = r.nz(h.ram[OBJ_TYPE + r.x as usize]);
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        r.save_return(h, at::ACTORS_9A7F);
        return at::ACTORS_8AFF;
    }
    r.compare(r.a, 0x05);
    if r.carry {
        return actors_9a8f(h, r);
    }
    r.a = h.ram[SPRITE_PASS];
    if r.a & 0x01 != 0 {
        actors_9b24(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_TIMER + r.x as usize] = r.nz(h.ram[OBJ_TIMER + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_9b24(h, r);
        return r.resume(h);
    }
    h.ram[PARENT_SLOT] = r.x;
    r.a = 0x00;
    r.x = r.nz(0x03);
    r.save_return(h, at::ACTORS_9ADA);
    at::CALL_BANKED
}

// Listing: pair 2, 9A7F
pub(super) fn actors_9a7f(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_TIMER + r.x as usize] = 0x05;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x7f;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    object_updates_1c(h, r);
}

// Listing: pair 2, 9A8F
pub(super) fn actors_9a8f(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    r.compare(r.a, 0xb4);
    if r.zero {
        return actors_9ab7(h, r);
    }
    r.compare(r.a, 0x78);
    if !r.carry {
        object_updates_1c(h, r);
        return r.resume(h);
    }
    r.a = r.right(r.a, false);
    r.a = r.a & 0x01;
    r.carry = false;
    r.add(0x05);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = 0x00;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.nz(r.a | 0x40);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    if !(!r.zero) {
        return actors_9ab7(h, r);
    }
    object_updates_1c(h, r);
    r.resume(h)
}

// Listing: pair 2, 9AB7
pub(super) fn actors_9ab7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_9ABA);
    at::ACTORS_848F
}

// Listing: pair 2, 9ABA
pub(super) fn actors_9aba(h: &mut Hardware, r: &mut Locals) {
    actors_8575(h, r);
    object_updates_1c(h, r);
}

// Listing: pair 2, 9ADA
pub(super) fn actors_9ada(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_9ADD);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, 9ADD
pub(super) fn actors_9add(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_9b24(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_9AE8);
    at::COMMON_D45E
}

// Listing: pair 2, 9AE8
pub(super) fn actors_9ae8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.push(h, r.a);
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.push(h, r.a);
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.push(h, r.a);
    r.a = h.ram[OBJ_STATE + r.y as usize];
    r.y = r.a;
    let v = r.pop(h);
    r.a = v;
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_17_Y, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = 0x00;
    r.add(0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_17_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    actors_8c89(h, r);
    r.a = r.nz(0x18);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_9B20);
    at::ACTORS_848F
}

// Listing: pair 2, 9B20
pub(super) fn actors_9b20(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.a;
    actors_9b24(h, r);
    r.resume(h)
}

// Listing: pair 2, 9B24
pub(super) fn actors_9b24(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_9b35(h, r);
        return;
    }
    r.carry = false;
    r.add(h.ram[OBJ_DELAY + r.x as usize]);
    r.a = r.nz(r.a & 0x0f);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    actors_9b35(h, r);
}

// Listing: pair 2, 9B35
pub(super) fn actors_9b35(h: &mut Hardware, r: &mut Locals) {
    actors_8575(h, r);
    object_updates_1c(h, r);
}

// Listing: pair 2, 9B5B
pub(super) fn actors_9b5b(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.y as usize] = 0x80;
    h.ram[JUMP_TIME + r.y as usize] = 0x00;
    h.ram[VELOCITY_X + r.y as usize] = 0x00;
    h.ram[VELOCITY_Y + r.y as usize] = 0x00;
    r.a = r.nz(0x10);
    h.ram[COLLISION_FLAGS + r.y as usize] = r.a;
}

// Listing: pair 2, 9B71
pub(super) fn object_updates_15(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if !(r.a < 128) {
        r.y = r.nz(h.ram[OBJ_STATE + r.x as usize]);
        actors_9b5b(h, r);
        return at::ACTORS_8AFF;
    }
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = 0x40;
    h.ram[OBJ_ACTIVE + r.y as usize] = r.a;
    object_updates_1c(h, r);
    r.resume(h)
}

// Listing: pair 2, 9B8A
pub(super) fn actors_9b8a(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = r.nz(h.ram[OBJ_ACTIVE + r.y as usize]);
    if !r.zero {
        actors_9baf(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
    actors_9baf(h, r);
}

// Listing: pair 2, 9BAF
pub(super) fn actors_9baf(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9BB0
pub(super) fn actors_9bb0(h: &mut Hardware, r: &mut Locals) {
    if !r.negative {
        actors_9bc0(h, r);
        return;
    }
    r.carry = false;
    r.add(h.ram[OBJ_XLO + r.x as usize]);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if r.carry {
        actors_9bcc(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = r.nz(h.ram[OBJ_XHI + r.x as usize].wrapping_sub(1));
    if !r.carry {
        actors_9bcc(h, r);
        return;
    }
    actors_9bc0(h, r);
}

// Listing: pair 2, 9BC0
pub(super) fn actors_9bc0(h: &mut Hardware, r: &mut Locals) {
    r.carry = false;
    r.add(h.ram[OBJ_XLO + r.x as usize]);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        actors_9bcc(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = r.nz(h.ram[OBJ_XHI + r.x as usize].wrapping_add(1));
    actors_9bcc(h, r);
}

// Listing: pair 2, 9BCC
pub(super) fn actors_9bcc(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9BCD
pub(super) fn actors_9bcd(h: &mut Hardware, r: &mut Locals) {
    if !r.negative {
        actors_9bdd(h, r);
        return;
    }
    r.carry = false;
    r.add(h.ram[OBJ_YLO + r.x as usize]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    if r.carry {
        actors_9be9(h, r);
        return;
    }
    h.ram[OBJ_YHI + r.x as usize] = r.nz(h.ram[OBJ_YHI + r.x as usize].wrapping_sub(1));
    if !r.carry {
        actors_9be9(h, r);
        return;
    }
    actors_9bdd(h, r);
}

// Listing: pair 2, 9BDD
pub(super) fn actors_9bdd(h: &mut Hardware, r: &mut Locals) {
    r.carry = false;
    r.add(h.ram[OBJ_YLO + r.x as usize]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    if !r.carry {
        actors_9be9(h, r);
        return;
    }
    h.ram[OBJ_YHI + r.x as usize] = r.nz(h.ram[OBJ_YHI + r.x as usize].wrapping_add(1));
    actors_9be9(h, r);
}

// Listing: pair 2, 9BE9
pub(super) fn actors_9be9(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9BEA
pub(super) fn object_updates_16(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x15);
    if !(r.zero) {
        h.ram[OBJ_STATE + r.x as usize] = 0x01;
        r.a = 0x00;
        h.ram[OBJ_PHASE + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        return at::ACTORS_8AFF;
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1));
    actors_9b8a(h, r);
    r.y = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.y, 0x60);
    if !r.carry {
        actors_9c17(h, r);
        return r.resume(h);
    }
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.y = r.a;
    actors_9c17(h, r);
    r.resume(h)
}

// Listing: pair 2, 9C17
pub(super) fn actors_9c17(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_16_VALUES, r.y as u16));
    actors_9bb0(h, r);
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_16_VALUES, r.y as u16 + 24));
    actors_9bcd(h, r);
    actors_9c23(h, r);
}

// Listing: pair 2, 9C23
pub(super) fn actors_9c23(h: &mut Hardware, r: &mut Locals) {
    r.a = r.y;
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_16_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::OBJECT_UPDATES_16_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    object_updates_1c(h, r);
}

// Listing: pair 2, 9C3B
pub(super) fn object_updates_25(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x15);
    if !(r.zero) {
        h.ram[OBJ_STATE + r.x as usize] = 0x01;
        r.a = 0x00;
        h.ram[OBJ_PHASE + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        return at::ACTORS_8AFF;
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
    actors_9b8a(h, r);
    r.y = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.y, 0xff);
    if !r.carry {
        actors_9c68(h, r);
        return r.resume(h);
    }
    r.a = 0x5f;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.y = r.a;
    actors_9c68(h, r);
    r.resume(h)
}

// Listing: pair 2, 9C68
pub(super) fn actors_9c68(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_16_VALUES, r.y as u16));
    actors_9bb0(h, r);
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_16_VALUES, r.y as u16 + 24));
    actors_9bcd(h, r);
    actors_9c23(h, r);
}

// Listing: pair 2, 9C77
pub(super) fn object_updates_26(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x15);
    if !(r.zero) {
        h.ram[OBJ_STATE + r.x as usize] = 0x01;
        r.a = 0x00;
        h.ram[OBJ_PHASE + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        return at::ACTORS_8AFF;
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1));
    actors_9b8a(h, r);
    r.y = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.y, 0x30);
    if !r.carry {
        actors_9ca4(h, r);
        return r.resume(h);
    }
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.y = r.a;
    actors_9ca4(h, r);
    r.resume(h)
}

// Listing: pair 2, 9CA4
pub(super) fn actors_9ca4(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_26_VALUES, r.y as u16));
    actors_9bb0(h, r);
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_26_VALUES, r.y as u16 + 12));
    actors_9bcd(h, r);
    actors_9cb0(h, r);
}

// Listing: pair 2, 9CB0
pub(super) fn actors_9cb0(h: &mut Hardware, r: &mut Locals) {
    r.a = r.y;
    r.a = r.right(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_16_POSE, r.y as u16);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::OBJECT_UPDATES_16_FLAGS, r.y as u16);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    object_updates_1c(h, r);
}

// Listing: pair 2, 9CC7
pub(super) fn object_updates_27(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_TYPE + r.y as usize];
    r.compare(r.a, 0x15);
    if !(r.zero) {
        h.ram[OBJ_STATE + r.x as usize] = 0x01;
        r.a = 0x00;
        h.ram[OBJ_PHASE + r.x as usize] = r.a;
        h.ram[OBJ_DELAY + r.x as usize] = r.a;
        return at::ACTORS_8AFF;
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
    actors_9b8a(h, r);
    r.y = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.y, 0xff);
    if !r.carry {
        actors_9cf4(h, r);
        return r.resume(h);
    }
    r.a = 0x2f;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.y = r.a;
    actors_9cf4(h, r);
    r.resume(h)
}

// Listing: pair 2, 9CF4
pub(super) fn actors_9cf4(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_26_VALUES, r.y as u16));
    actors_9bb0(h, r);
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_26_VALUES, r.y as u16 + 12));
    actors_9bcd(h, r);
    actors_9cb0(h, r);
}

// Listing: pair 2, 9DE8
pub(super) fn object_updates_33(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0f;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 9DEF
pub(super) fn object_updates_32(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0e;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, 9DF6
pub(super) fn object_updates_6e(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0x60;
    r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    if !(r.negative) {
        actors_9f2f(h, r);
        actors_9e66(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9e16(h, r);
        return;
    }
    r.a = 0xfe;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9E16
pub(super) fn actors_9e16(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
}

// Listing: pair 2, 9E1A
pub(super) fn object_updates_6d(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0x60;
    r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    if !(r.negative) {
        actors_9f5d(h, r);
        actors_9e66(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9e16(h, r);
        return;
    }
    r.a = 0x02;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9E3A
pub(super) fn object_updates_6c(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0xc0;
    r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    if !(r.negative) {
        actors_9f2f(h, r);
        actors_9e66(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9ebe(h, r);
        return;
    }
    r.a = 0xfc;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9E5A
pub(super) fn object_updates_6b(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0xc0;
    r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    if !(r.negative) {
        actors_9f5d(h, r);
        actors_9e66(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9ebe(h, r);
        return;
    }
    r.a = 0x04;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9E66
pub(super) fn actors_9e66(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.a, 0x1e);
    if !r.zero {
        actors_9e72(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    actors_9e72(h, r);
}

// Listing: pair 2, 9E72
pub(super) fn actors_9e72(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9E84
pub(super) fn object_updates_2e(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0xc0;
    r.a = h.ram[OBJ_STATE + r.x as usize];
    if !(r.a >= 128) {
        actors_9f2f(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9ebe(h, r);
        return;
    }
    r.a = 0xfc;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9EA1
pub(super) fn object_updates_2c(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0x60;
    r.a = h.ram[OBJ_STATE + r.x as usize];
    if !(r.a >= 128) {
        actors_9f2f(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9ebe(h, r);
        return;
    }
    r.a = 0xfe;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9EBE
pub(super) fn actors_9ebe(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_PHASE + r.x as usize] = r.nz(h.ram[OBJ_PHASE + r.x as usize].wrapping_sub(1));
}

// Listing: pair 2, 9EC2
pub(super) fn object_updates_2b(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0x60;
    r.a = h.ram[OBJ_STATE + r.x as usize];
    if !(r.a >= 128) {
        actors_9f5d(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9ebe(h, r);
        return;
    }
    r.a = 0x02;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9EDC
pub(super) fn actors_9edc(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY + r.x as usize] = r.nz(h.ram[OBJ_DELAY + r.x as usize].wrapping_sub(1));
    if !r.zero {
        actors_9f08(h, r);
        return;
    }
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, 0xff);
    if r.zero {
        r.a = r.nz(0x00);
        h.ram[OBJ_STATE + r.x as usize] = r.a;
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        return;
    }
    h.ram[OBJ_STATE + r.x as usize] = 0xff;
    h.ram[PRIORITY_SOUND] = 0x29;
    r.a = h.ram[WORK5F];
    r.a = r.right(r.a, false);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    if !(h.ram[VELOCITY_X + r.x as usize] >= 128) {
        r.a = r.nz(0xff);
        h.ram[VELOCITY_X + r.x as usize] = r.a;
        return;
    }
    r.a = r.nz(0x01);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9f08(h, r);
}

// Listing: pair 2, 9F08
pub(super) fn actors_9f08(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9F12
pub(super) fn object_updates_2d(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = 0xc0;
    r.a = h.ram[OBJ_STATE + r.x as usize];
    if !(r.a >= 128) {
        actors_9f5d(h, r);
        return;
    }
    r.compare(r.a, 0xff);
    if r.zero {
        actors_9edc(h, r);
        return;
    }
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    if r.a != 0 {
        actors_9ebe(h, r);
        return;
    }
    r.a = 0x04;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    actors_9edc(h, r);
}

// Listing: pair 2, 9F2F
pub(super) fn actors_9f2f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        actors_9f59(h, r);
        return;
    }
    if !r.zero {
        actors_9f41(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XLO]);
    if !r.carry {
        actors_9f59(h, r);
        return;
    }
    actors_9f41(h, r);
}

// Listing: pair 2, 9F41
pub(super) fn actors_9f41(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!h.ram[WORK5F]);
    r.y = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(!0x00);
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        actors_9f88(h, r);
        return;
    }
    if !r.zero {
        actors_9f59(h, r);
        return;
    }
    r.compare(r.y, h.ram[OBJ_XLO]);
    if !r.carry {
        actors_9f88(h, r);
        return;
    }
    actors_9f59(h, r);
}

// Listing: pair 2, 9F59
pub(super) fn actors_9f59(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9F5A
pub(super) fn actors_9f5a(h: &mut Hardware, r: &mut Locals) {
    actors_9f88(h, r);
}

// Listing: pair 2, 9F5D
pub(super) fn actors_9f5d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        actors_9f6f(h, r);
        return;
    }
    if !r.zero {
        actors_9f87(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XLO]);
    if r.carry {
        actors_9f87(h, r);
        return;
    }
    actors_9f6f(h, r);
}

// Listing: pair 2, 9F6F
pub(super) fn actors_9f6f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(h.ram[WORK5F]);
    r.y = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    r.compare(r.a, h.ram[OBJ_XHI]);
    if !r.carry {
        actors_9f87(h, r);
        return;
    }
    if !r.zero {
        actors_9f88(h, r);
        return;
    }
    r.compare(r.y, h.ram[OBJ_XLO]);
    if r.carry {
        actors_9f88(h, r);
        return;
    }
    actors_9f87(h, r);
}

// Listing: pair 2, 9F87
pub(super) fn actors_9f87(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, 9F88
pub(super) fn actors_9f88(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO];
    r.carry = false;
    r.add(0x10);
    r.compare(r.a, h.ram[OBJ_YLO + r.x as usize]);
    if !r.carry {
        actors_9f87(h, r);
        return;
    }
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = false;
    r.add(0x20);
    if r.carry {
        actors_9fa4(h, r);
        return;
    }
    r.compare(r.a, h.ram[OBJ_DELAY + r.x as usize]);
    if !(r.carry) {
        return;
    }
    actors_9fa4(h, r);
}

// Listing: pair 2, 9FA4
pub(super) fn actors_9fa4(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_STATE + r.x as usize] = 0x80;
    h.ram[OBJ_PHASE + r.x as usize] = 0x1e;
    r.a = r.nz(0x19);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
}

// Listing: pair 2, 9FBC
pub(super) fn actors_9fbc(h: &mut Hardware, r: &mut Locals) {
    if !(h.ram[VISIBLE + r.x as usize] >= 128) {
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = r.nz(0x80);
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        h.ram[CONTACT + r.x as usize] = r.a;
        return;
    }
    if h.ram[OBJ_POSE + r.x as usize] != 0 {
        actors_9fe1(h, r);
        return;
    }
    if h.ram[OBJ_RENDER_FLAGS + r.x as usize] >= 128 {
        actors_9fdd(h, r);
        return;
    }
    r.a = r.nz(0x02);
    if !r.zero {
        actors_9fec(h, r);
        return;
    }
    actors_9fdd(h, r);
}

// Listing: pair 2, 9FDD
pub(super) fn actors_9fdd(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0xfe);
    if !r.zero {
        actors_9fec(h, r);
        return;
    }
    actors_9fe1(h, r);
}

// Listing: pair 2, 9FE1
pub(super) fn actors_9fe1(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_RENDER_FLAGS + r.x as usize] < 128 {
        actors_9fea(h, r);
        return;
    }
    r.a = r.nz(0xff);
    if !r.zero {
        actors_9fec(h, r);
        return;
    }
    actors_9fea(h, r);
}

// Listing: pair 2, 9FEA
pub(super) fn actors_9fea(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x01);
    actors_9fec(h, r);
}

// Listing: pair 2, 9FEC
pub(super) fn actors_9fec(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, 9FF0
pub(super) fn object_updates_2a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        return at::ACTORS_8AFF;
    }
    actors_9fbc(h, r);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, 0x26);
    if r.carry {
        actors_a005(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
    actors_a005(h, r);
    r.resume(h)
}

// Listing: pair 2, A005
pub(super) fn actors_a005(h: &mut Hardware, r: &mut Locals) {
    r.y = r.a;
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_2A_VELOCITY_X, r.y as u16));
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 2, A00D
pub(super) fn object_updates_6a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if !(!r.negative) {
        return at::ACTORS_8AFF;
    }
    actors_9fbc(h, r);
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.compare(r.a, 0x26);
    if r.carry {
        actors_a022(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_STATE + r.x as usize] = h.ram[OBJ_STATE + r.x as usize].wrapping_add(1);
    actors_a022(h, r);
    r.resume(h)
}

// Listing: pair 2, A022
pub(super) fn actors_a022(h: &mut Hardware, r: &mut Locals) {
    r.y = r.a;
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_6A_VELOCITY_X, r.y as u16));
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 2, A078
pub(super) fn object_updates_29(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return at::ACTORS_8AFF;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    if r.a & 0x40 != 0 {
        return actors_a08b(h, r);
    }
    r.a = 0xff;
    if r.a != 0 {
        return actors_a08d(h, r);
    }
    actors_a08b(h, r)
}

// Listing: pair 2, A08B
pub(super) fn actors_a08b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x01;
    actors_a08d(h, r)
}

// Listing: pair 2, A08D
pub(super) fn actors_a08d(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = r.nz(h.ram[OBJ_STATE + r.x as usize].wrapping_sub(1));
    if !(r.zero) {
        actors_a095(h, r);
        return r.resume(h);
    }
    h.ram[PARENT_SLOT] = r.x;
    h.ram[OBJ_PHASE + r.x as usize] = h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1);
    r.a = r.nz(0x78);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_A0A4);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, A095
pub(super) fn actors_a095(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A0A4
pub(super) fn actors_a0a4(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_a095(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_A0AF);
    at::ACTORS_A0CD
}

// Listing: pair 2, A0AF
pub(super) fn actors_a0af(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[OBJECT_SLOT] = r.a;
    r.save_return(h, at::ACTORS_A0B5);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, A0B5
pub(super) fn actors_a0b5(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_a095(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_A0C0);
    at::ACTORS_A0CD
}

// Listing: pair 2, A0C0
pub(super) fn actors_a0c0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x80;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.nz(r.a);
    r.resume(h)
}

// Listing: pair 2, A0CD
pub(super) fn actors_a0cd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    r.a = r.nz(r.a & 0x40);
    if !r.zero {
        r.save_return(h, at::ACTORS_A104);
        return at::COMMON_D45E;
    }
    r.save_return(h, at::ACTORS_A0D7);
    at::COMMON_D45E
}

// Listing: pair 2, A0D7
pub(super) fn actors_a0d7(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x2a;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x30);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_PHASE + r.y as usize];
    r.a = r.a & 0x01;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    at::ACTORS_848F
}

// Listing: pair 2, A104
pub(super) fn actors_a104(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x6a;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(!0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_PHASE + r.y as usize];
    r.a = r.a & 0x01;
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    at::ACTORS_848F
}

// Listing: pair 2, A12E
pub(super) fn object_updates_3e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x10;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, A135
pub(super) fn object_updates_0f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[VERTICAL_WRAP] == 0 {
        return at::OBJECT_UPDATES_10;
    }
    r.a = h.ram[OBJ_YLO + r.x as usize];
    r.carry = true;
    r.add(!h.ram[CAMERA_YLO]);
    r.compare(r.a, 0xe8);
    if !r.carry {
        return at::OBJECT_UPDATES_10;
    }
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = 0x80;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    at::OBJECT_UPDATES_10
}

// Listing: pair 2, A151
pub(super) fn object_updates_3b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(0x80);
    if !r.carry {
        actors_a15b(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a15b(h, r);
}

// Listing: pair 2, A15B
pub(super) fn actors_a15b(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_a161(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a161(h, r);
}

// Listing: pair 2, A161
pub(super) fn actors_a161(h: &mut Hardware, r: &mut Locals) {
    h.ram[WORK5F] = r.a;
    r.carry = true;
    r.add(!h.ram[OBJ_YLO + r.x as usize]);
    if !r.negative {
        if r.carry {
            actors_a170(h, r);
            return;
        }
        r.add(0xf0);
        h.ram[VELOCITY_Y + r.x as usize] = r.a;
        return;
    }
    r.compare(r.a, 0xf0);
    if r.carry {
        actors_a170(h, r);
        return;
    }
    r.carry = false;
    r.add(0x10);
    actors_a170(h, r);
}

// Listing: pair 2, A170
pub(super) fn actors_a170(h: &mut Hardware, r: &mut Locals) {
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
}

// Listing: pair 2, A17C
pub(super) fn object_updates_3c(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x20);
    if !r.carry {
        actors_a189(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a189(h, r);
}

// Listing: pair 2, A189
pub(super) fn actors_a189(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_a18f(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a18f(h, r);
}

// Listing: pair 2, A18F
pub(super) fn actors_a18f(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    actors_a1ab(h, r);
}

// Listing: pair 2, A195
pub(super) fn object_updates_3d(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = true;
    r.add(!0xb0);
    if r.carry {
        actors_a1a2(h, r);
        return;
    }
    r.add(0xf0);
    actors_a1a2(h, r);
}

// Listing: pair 2, A1A2
pub(super) fn actors_a1a2(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_a1a8(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a1a8(h, r);
}

// Listing: pair 2, A1A8
pub(super) fn actors_a1a8(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    actors_a1ab(h, r);
}

// Listing: pair 2, A1AB
pub(super) fn actors_a1ab(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, 0x05);
    if !(r.carry) {
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        r.compare(r.a, 0x03);
        if !r.carry {
            actors_a1c1(h, r);
            return;
        }
        h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
        r.a = r.nz(0x00);
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        actors_a1c1(h, r);
        return;
    }
    r.a = r.nz(h.ram[OBJ_FRAME + r.x as usize]);
    if !r.zero {
        actors_a1c1(h, r);
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x08);
    if !r.carry {
        actors_a1d3(h, r);
        return;
    }
    r.a = 0x05;
    actors_a1d3(h, r);
}

// Listing: pair 2, A1C1
pub(super) fn actors_a1c1(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A1D3
pub(super) fn actors_a1d3(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
}

// Listing: pair 2, A1DC
pub(super) fn object_updates_39(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(0x10);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    actors_a1ee(h, r)
}

// Listing: pair 2, A1E8
pub(super) fn object_updates_3a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(0xc0);
    actors_a1ee(h, r)
}

// Listing: pair 2, A1EE
pub(super) fn actors_a1ee(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        return actors_a1f2(h, r);
    }
    r.add(!0xf0);
    actors_a1f2(h, r)
}

// Listing: pair 2, A1F2
pub(super) fn actors_a1f2(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0xf0);
    if !r.carry {
        return actors_a1f8(h, r);
    }
    r.add(!0xf0);
    actors_a1f8(h, r)
}

// Listing: pair 2, A1F8
pub(super) fn actors_a1f8(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    if !(h.ram[OBJ_POSE + r.x as usize] < 128) {
        return at::ACTORS_8AFF;
    }
    if h.ram[OBJ_RENDER_FLAGS + r.x as usize] >= 128 {
        if h.ram[GRAVITY] >= 128 {
            actors_a275(h, r);
            return r.resume(h);
        }
        r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
        if !r.zero {
            actors_a2fd(h, r);
            return r.resume(h);
        }
        r.save_return(h, at::ACTORS_A218);
        return at::FIND_FREE_OBJECT_SLOT;
    }
    if h.ram[GRAVITY] < 128 {
        actors_a275(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[OBJ_STATE + r.x as usize]);
    if !r.zero {
        actors_a2fd(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_A2A3);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, A218
pub(super) fn actors_a218(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_a271(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(r.x);
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    r.save_return(h, at::ACTORS_A227);
    at::COMMON_D45E
}

// Listing: pair 2, A227
pub(super) fn actors_a227(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x3c;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x20);
    if !r.carry {
        return actors_a247(h, r);
    }
    r.add(!0xf0);
    actors_a247(h, r)
}

// Listing: pair 2, A247
pub(super) fn actors_a247(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0xf0);
    if !r.carry {
        return actors_a24d(h, r);
    }
    r.add(!0xf0);
    actors_a24d(h, r)
}

// Listing: pair 2, A24D
pub(super) fn actors_a24d(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_A253);
    at::ACTORS_848F
}

// Listing: pair 2, A253
pub(super) fn actors_a253(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJECT_SLOT];
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    r.x = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x80;
    r.a = r.a | h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    h.ram[OBJ_RENDER_FLAGS + r.y as usize] = r.a;
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    actors_a271(h, r);
    r.resume(h)
}

// Listing: pair 2, A271
pub(super) fn actors_a271(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A272
pub(super) fn actors_a272(h: &mut Hardware, r: &mut Locals) {
    actors_a2fd(h, r);
}

// Listing: pair 2, A275
pub(super) fn actors_a275(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_STATE + r.x as usize];
    if r.y == 0 {
        actors_a2fd(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.y as usize] = 0x80;
    r.a = 0x00;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    if h.ram[OBJ_POSE + r.x as usize] == 0 {
        actors_a2fd(h, r);
        return;
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    r.a = 0x80;
    h.ram[ANIMATING + r.x as usize] = r.a;
    actors_a2fd(h, r);
}

// Listing: pair 2, A2A3
pub(super) fn actors_a2a3(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_a271(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(r.x);
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    r.save_return(h, at::ACTORS_A2B2);
    at::COMMON_D45E
}

// Listing: pair 2, A2B2
pub(super) fn actors_a2b2(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x3d;
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = true;
    r.add(!0xb0);
    if r.carry {
        return actors_a2d2(h, r);
    }
    r.add(0xf0);
    actors_a2d2(h, r)
}

// Listing: pair 2, A2D2
pub(super) fn actors_a2d2(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0xf0);
    if !r.carry {
        return actors_a2d8(h, r);
    }
    r.add(!0xf0);
    actors_a2d8(h, r)
}

// Listing: pair 2, A2D8
pub(super) fn actors_a2d8(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_A2DE);
    at::ACTORS_848F
}

// Listing: pair 2, A2DE
pub(super) fn actors_a2de(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[OBJECT_SLOT];
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    h.ram[OBJ_STATE + r.y as usize] = r.a;
    r.x = r.a;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x80;
    r.a = r.a | h.ram[OBJ_RENDER_FLAGS + r.y as usize];
    h.ram[OBJ_RENDER_FLAGS + r.y as usize] = r.a;
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    r.resume(h)
}

// Listing: pair 2, A2FD
pub(super) fn actors_a2fd(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJ_POSE + r.x as usize]);
    if r.zero {
        actors_a312(h, r);
        return;
    }
    if r.a == 0x01 {
        r.a = h.ram[OBJ_FRAME + r.x as usize];
        r.compare(r.a, 0x04);
        if !r.zero {
            actors_a312(h, r);
            return;
        }
        r.a = r.nz(0x00);
        h.ram[ANIMATING + r.x as usize] = r.a;
        return;
    }
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x07);
    if !r.zero {
        actors_a312(h, r);
        return;
    }
    r.a = r.nz(0x00);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    actors_a312(h, r);
}

// Listing: pair 2, A312
pub(super) fn actors_a312(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A320
pub(super) fn object_updates_38(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A321
pub(super) fn object_updates_37(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    if !(r.a < 128) {
        return at::ACTORS_8AFF;
    }
    h.ram[OBJ_STATE + r.x as usize] = r.nz(h.ram[OBJ_STATE + r.x as usize].wrapping_add(1));
    r.save_return(h, at::ACTORS_A32F);
    at::ACTORS_A37E
}

// Listing: pair 2, A32F
pub(super) fn actors_a32f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.y = r.a;
    r.a = r.nz(h.table(tables::OBJECT_UPDATES_37_VELOCITY_X, r.y as u16));
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    if !r.zero {
        actors_a34c(h, r);
        return;
    }
    if !(h.ram[OBJ_POSE + r.x as usize] != 0) {
        h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
        r.a = r.nz(0x00);
        h.ram[OBJ_FRAME + r.x as usize] = r.a;
        actors_a34c(h, r);
        return;
    }
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x04);
    if !r.carry {
        actors_a360(h, r);
        return;
    }
    r.compare(r.a, 0x07);
    if r.zero {
        h.ram[OBJ_POSE + r.x as usize] = 0x00;
        h.ram[OBJ_FRAME + r.x as usize] = 0x00;
        r.a = r.nz(0x60);
        h.ram[OBJ_STATE + r.x as usize] = r.a;
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x40);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    actors_a360(h, r);
}

// Listing: pair 2, A34C
pub(super) fn actors_a34c(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A360
pub(super) fn actors_a360(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A37E
pub(super) fn actors_a37e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a & 0x40);
    if r.zero {
        actors_a3dc(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_PHASE + r.x as usize] = h.ram[OBJ_PHASE + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_PHASE + r.x as usize];
    r.compare(r.a, 0x3c);
    if !r.carry {
        actors_a3dc(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x00);
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_A397);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, A397
pub(super) fn actors_a397(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_a3dc(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    r.y = r.nz(r.a);
    h.ram[DEFEAT_CAUSE] = r.x;
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_A3A5);
    at::COMMON_D45E
}

// Listing: pair 2, A3A5
pub(super) fn actors_a3a5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO + r.y as usize];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YHI + r.y as usize];
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x0f;
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    r.a = 0x05;
    r.x = r.nz(0x02);
    r.save_return(h, at::ACTORS_A3CE);
    at::CALL_BANKED
}

// Listing: pair 2, A3CE
pub(super) fn actors_a3ce(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x07;
    r.x = r.nz(0x02);
    r.save_return(h, at::ACTORS_A3D5);
    at::CALL_BANKED
}

// Listing: pair 2, A3D5
pub(super) fn actors_a3d5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_A3D8);
    at::ACTORS_848F
}

// Listing: pair 2, A3D8
pub(super) fn actors_a3d8(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.nz(r.a);
    actors_a3dc(h, r);
    r.resume(h)
}

// Listing: pair 2, A3DC
pub(super) fn actors_a3dc(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A3DD
pub(super) fn object_updates_35(h: &mut Hardware, r: &mut Locals) {
    actors_a3f2(h, r);
    r.a = h.ram[OBJ_XLO];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
}

// Listing: pair 2, A3F2
pub(super) fn actors_a3f2(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY + r.x as usize] = h.ram[OBJ_DELAY + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_DELAY + r.x as usize];
    r.a = r.a & 0x01;
    r.a = r.left(r.a, false);
    r.a = r.a | h.ram[OBJ_TIMER + r.x as usize];
    r.y = r.a;
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(h.table(tables::ACTORS_FLAGS_2, r.y as u16));
    if !r.carry {
        actors_a40a(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a40a(h, r);
}

// Listing: pair 2, A40A
pub(super) fn actors_a40a(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        actors_a410(h, r);
        return;
    }
    r.add(!0xf0);
    actors_a410(h, r);
}

// Listing: pair 2, A410
pub(super) fn actors_a410(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_FLAGS_2, r.y as u16 + 4));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 2, A422
pub(super) fn object_updates_56(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x13;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, A429
pub(super) fn object_updates_55(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x12;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, A430
pub(super) fn object_updates_54(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_STATE + r.x as usize] < 128 {
        actors_a44b(h, r);
        return;
    }
    if h.ram[OBJ_XHI + r.x as usize] < 128 {
        actors_a44b(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, 0xc0);
    if !r.zero {
        actors_a44b(h, r);
        return;
    }
    h.ram[OBJ_XLO + r.x as usize] = 0x60;
    r.a = 0x00;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    actors_a44b(h, r);
}

// Listing: pair 2, A44B
pub(super) fn actors_a44b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.a = r.nz(r.a ^ 0x01);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
}

// Listing: pair 2, A454
pub(super) fn object_updates_48(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[GRAVITY];
    r.compare(r.a, h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_a47f(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    h.ram[COLLISION_FLAGS + r.x as usize] = 0x03;
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.carry = true;
    r.add(!0x48);
    if h.ram[GRAVITY] < 128 {
        actors_a472(h, r);
        return;
    }
    r.carry = false;
    r.add(0x0c);
    actors_a472(h, r);
}

// Listing: pair 2, A472
pub(super) fn actors_a472(h: &mut Hardware, r: &mut Locals) {
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_48_TIMER, r.y as u16);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_48_TIMER_2, r.y as u16);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    actors_a47f(h, r);
}

// Listing: pair 2, A47F
pub(super) fn actors_a47f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[GAME_TICK];
    if r.a & 0x03 != 0 {
        actors_a497(h, r);
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, h.ram[OBJ_DELAY + r.x as usize]);
    if r.zero {
        r.a = r.nz(0x21);
        h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.carry = false;
    r.add(h.ram[OBJ_TIMER + r.x as usize]);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    actors_a497(h, r);
}

// Listing: pair 2, A497
pub(super) fn actors_a497(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_POSE + r.x as usize];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x7f;
    r.a = r.nz(r.a | h.table(tables::OBJECT_UPDATES_48_TIMER_3, r.y as u16 + 4));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 2, A4DC
pub(super) fn object_updates_4c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[GRAVITY];
    r.compare(r.a, h.ram[OBJ_PHASE + r.x as usize]);
    if r.zero {
        actors_a4fb(h, r);
        return;
    }
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, r.carry);
    r.y = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_48_TIMER_3, r.y as u16);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.a = h.table(tables::OBJECT_UPDATES_48_TIMER_3, r.y as u16 + 2);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = 0x03;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    actors_a4fb(h, r);
}

// Listing: pair 2, A4FB
pub(super) fn actors_a4fb(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[GAME_TICK];
    if r.a & 0x03 != 0 {
        actors_a513(h, r);
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.compare(r.a, h.ram[OBJ_DELAY + r.x as usize]);
    if r.zero {
        r.a = r.nz(0x21);
        h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.carry = false;
    r.add(h.ram[OBJ_TIMER + r.x as usize]);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    actors_a513(h, r);
}

// Listing: pair 2, A513
pub(super) fn actors_a513(h: &mut Hardware, r: &mut Locals) {
    r.y = h.ram[OBJ_POSE + r.x as usize];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x7f;
    r.a = r.nz(r.a | h.table(tables::OBJECT_UPDATES_48_TIMER_3, r.y as u16 + 4));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 2, A534
pub(super) fn object_updates_44(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0c;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A53B
pub(super) fn object_updates_45(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0d;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A542
pub(super) fn object_updates_46(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0e;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A549
pub(super) fn object_updates_41(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0b;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A550
pub(super) fn object_updates_5d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_FRAME + r.x as usize];
    r.compare(r.a, 0x06);
    if !(r.zero) {
        return;
    }
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[CONTACT + r.x as usize] = r.a;
}

// Listing: pair 2, A566
pub(super) fn object_updates_5c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJ_FRAME + r.x as usize]);
    if r.zero {
        actors_a57c(h, r);
        return;
    }
    r.a = h.ram[OBJ_POSE + r.x as usize];
    r.a = r.a & 0x03;
    r.compare(r.a, 0x03);
    if r.zero {
        actors_a57c(h, r);
        return;
    }
    h.ram[OBJ_POSE + r.x as usize] = h.ram[OBJ_POSE + r.x as usize].wrapping_add(1);
    r.a = r.nz(0x00);
    h.ram[OBJ_FRAME + r.x as usize] = r.a;
    actors_a57c(h, r);
}

// Listing: pair 2, A57C
pub(super) fn actors_a57c(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A57D
pub(super) fn object_updates_5b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x07;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A584
pub(super) fn object_updates_59(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x09;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A58B
pub(super) fn object_updates_58(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x08;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A592
pub(super) fn object_updates_57(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x00;
    if h.ram[BOSS_ACTIVE] < 128 {
        actors_a59a(h, r);
        return;
    }
    r.y = r.y.wrapping_add(1);
    actors_a59a(h, r);
}

// Listing: pair 2, A59A
pub(super) fn actors_a59a(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_STATE + r.x as usize];
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_57_STATE, r.y as u16));
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.add(0x00);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        actors_a5b1(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_add(1);
    actors_a5b1(h, r);
}

// Listing: pair 2, A5B1
pub(super) fn actors_a5b1(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x17;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x0c);
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[OBJ_XHI + r.x as usize];
    r.add(0x00);
    h.ram[ROWS_LEFT] = r.a;
    if r.negative {
        actors_a5ff(h, r);
        return;
    }
    actors_a5c4(h, r);
}

// Listing: pair 2, A5C4
pub(super) fn actors_a5c4(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_ACTIVE + r.y as usize] == 0 {
        actors_a5fa(h, r);
        return;
    }
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.compare(r.a, h.ram[ROWS_LEFT]);
    if !r.carry {
        actors_a5d9(h, r);
        return;
    }
    if !r.zero {
        actors_a5fa(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.y as usize];
    if r.a >= h.ram[PROBE_X] {
        actors_a5fa(h, r);
        return;
    }
    actors_a5d9(h, r);
}

// Listing: pair 2, A5D9
pub(super) fn actors_a5d9(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[COLLISION_FLAGS + r.y as usize];
    r.a = r.right(r.a, false);
    if r.carry {
        actors_a5fa(h, r);
        return;
    }
    h.ram[OBJ_POSE + r.y as usize] = 0x80;
    h.ram[OBJ_STATE + r.y as usize] = 0x01;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.y as usize] = r.a;
    h.ram[OBJ_DELAY + r.y as usize] = r.a;
    h.ram[VELOCITY_X + r.y as usize] = r.a;
    h.ram[VELOCITY_Y + r.y as usize] = r.a;
    h.ram[OBJ_VARIANT + r.y as usize] = r.a;
    actors_a5fa(h, r);
}

// Listing: pair 2, A5FA
pub(super) fn actors_a5fa(h: &mut Hardware, r: &mut Locals) {
    r.y = r.y.wrapping_sub(1);
    r.compare(r.y, 0x03);
    if !r.zero {
        actors_a5c4(h, r);
        return;
    }
    actors_a5ff(h, r);
}

// Listing: pair 2, A5FF
pub(super) fn actors_a5ff(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[HALF_SECOND_TICK]);
    if !r.negative {
        actors_a618(h, r);
        return;
    }
    r.a = h.ram[HALF_SECONDS];
    r.compare(r.a, 0x03);
    if !r.zero {
        actors_a618(h, r);
        return;
    }
    h.ram[HALF_SECONDS] = 0x00;
    r.a = h.ram[SPAWN_PHASE];
    r.a = r.nz(r.a ^ 0x80);
    h.ram[SPAWN_PHASE] = r.a;
    actors_a618(h, r);
}

// Listing: pair 2, A618
pub(super) fn actors_a618(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A61B
pub(super) fn object_updates_70(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x44;
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    at::OBJECT_UPDATES_44
}

// Listing: pair 2, A623
pub(super) fn object_updates_14(h: &mut Hardware, r: &mut Locals) {
    if !(h.ram[VISIBLE + r.x as usize] >= 128) {
        object_updates_1c(h, r);
        return;
    }
    r.a = 0x80;
    h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
    object_updates_1c(h, r);
}

// Listing: pair 2, A633
pub(super) fn object_updates_67(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TIMER + r.x as usize] = h.ram[OBJ_TIMER + r.x as usize].wrapping_add(1);
    r.a = h.ram[OBJ_TIMER + r.x as usize];
    r.a = r.a & 0x01;
    r.y = r.a;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.left(h.ram[OBJ_RENDER_FLAGS + r.x as usize], false);
    r.a = r.right(r.a, false);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] =
        r.right(h.ram[OBJ_RENDER_FLAGS + r.x as usize], r.carry);
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(h.table(tables::OBJECT_UPDATES_67_VALUES, r.y as u16));
    if !r.carry {
        return actors_a64e(h, r);
    }
    r.add(!0xf0);
    actors_a64e(h, r)
}

// Listing: pair 2, A64E
pub(super) fn actors_a64e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0xf0);
    if !r.carry {
        return actors_a654(h, r);
    }
    r.add(!0xf0);
    actors_a654(h, r)
}

// Listing: pair 2, A654
pub(super) fn actors_a654(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    object_updates_66(h, r)
}

// Listing: pair 2, A657
pub(super) fn object_updates_66(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PALETTE_BUFFER + 16];
    r.push(h, r.a);
    r.a = h.ram[PALETTE_BUFFER + 17];
    h.ram[PALETTE_BUFFER + 16] = r.a;
    r.a = h.ram[PALETTE_BUFFER + 18];
    h.ram[PALETTE_BUFFER + 17] = r.a;
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[PALETTE_BUFFER + 18] = r.a;
    at::QUEUE_PALETTE
}

// Listing: pair 2, A66A
pub(super) fn object_updates_24(h: &mut Hardware, r: &mut Locals) {
    object_updates_1c(h, r);
    if h.ram[VISIBLE + r.x as usize] >= 128 {
        actors_a6a3(h, r);
        return;
    }
    if h.ram[OBJ_YHI + r.x as usize] != 0 {
        actors_a68b(h, r);
        return;
    }
    r.a = h.ram[OBJ_XHI + r.x as usize];
    if r.a >= 128 {
        actors_a68b(h, r);
        return;
    }
    r.compare(r.a, h.ram[CAMERA_XHI]);
    if !r.carry {
        actors_a68b(h, r);
        return;
    }
    if !r.zero {
        actors_a6a3(h, r);
        return;
    }
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[CAMERA_XLO]);
    if r.carry {
        actors_a6a3(h, r);
        return;
    }
    actors_a68b(h, r);
}

// Listing: pair 2, A68B
pub(super) fn actors_a68b(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJ_DELAY + r.x as usize]);
    if !r.negative {
        actors_a6a2(h, r);
        return;
    }
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = 0x80;
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    r.a = r.nz(0x00);
    h.ram[BOSS_WORK + r.y as usize] = r.a;
    actors_a6a2(h, r);
}

// Listing: pair 2, A6A2
pub(super) fn actors_a6a2(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A6A3
pub(super) fn actors_a6a3(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x80);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
}

// Listing: pair 2, A6A9
pub(super) fn object_updates_60(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x03;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A6B0
pub(super) fn object_updates_61(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x04;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A6B7
pub(super) fn object_updates_62(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x06;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 2, A6BE
pub(super) fn object_updates_5e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x06;
    r.x = r.nz(0x05);
    at::CALL_BANKED
}

// Listing: pair 2, A6C5
pub(super) fn object_updates_5f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x07;
    r.x = r.nz(0x05);
    at::CALL_BANKED
}

// Listing: pair 2, A6CC
pub(super) fn object_updates_65(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = r.nz(h.ram[OBJ_XHI + r.x as usize]);
    if r.zero {
        actors_a6e3(h, r);
        return;
    }
    r.y = h.ram[OBJ_TIMER + r.x as usize];
    h.ram[BOSS_WORK + 1 + r.y as usize] = 0x00;
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    actors_a6e3(h, r);
}

// Listing: pair 2, A6E3
pub(super) fn actors_a6e3(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A6E4
pub(super) fn actors_a6e4(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::common_f8e1(h, r);
    h.ram[TIMER_PAUSED] = 0x80;
    r.a = h.ram[BOSS_PART];
    r.compare(r.a, 0xff);
    if !r.zero {
        actors_a70c(h, r);
        return r.resume(h);
    }
    if h.ram[BOSS_SWING] >= 128 {
        r.a = r.nz(0x08);
        h.ram[MODE] = r.a;
        h.ram[SUBMODE] = r.a;
        return r.resume(h);
    }
    h.ram[BOSS_PHASE] = 0x80;
    h.ram[PRIORITY_SOUND] = 0x1b;
    h.ram[BOSS_DELAY] = 0x0a;
    r.a = r.nz(0x02);
    h.ram[COLLISION_FLAGS + 23] = r.a;
    actors_a70c(h, r);
    r.resume(h)
}

// Listing: pair 2, A70C
pub(super) fn actors_a70c(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A714
pub(super) fn object_updates_64(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_PART];
    r.compare(r.a, 0xff);
    if r.zero {
        return actors_a723(h, r);
    }
    r.a = r.nz(0x05);
    h.ram[COLLISION_FLAGS + 23] = r.a;
    r.save_return(h, at::ACTORS_A723);
    at::ACTORS_A6E4
}

// Listing: pair 2, A723
pub(super) fn actors_a723(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if h.ram[OBJ_POSE + r.x as usize] < 128 {
        r.a = r.nz(h.ram[BOSS_PHASE]);
        if !r.negative {
            return actors_a7b7(h, r);
        }
        actors_a876(h, r);
        h.ram[BOSS_DELAY] = r.nz(h.ram[BOSS_DELAY].wrapping_sub(1));
        if !r.zero {
            return actors_a7b7(h, r);
        }
        r.a = 0x00;
        h.ram[BOSS_PHASE] = r.a;
        h.ram[TIMER_PAUSED] = r.a;
        return actors_a7b7(h, r);
    }
    r.a = 0x0a;
    h.ram[HEALTH + r.x as usize] = r.a;
    h.ram[BOSS_WORK] = h.ram[BOSS_WORK].wrapping_add(1);
    r.a = h.ram[BOSS_WORK];
    r.carry = false;
    r.add(0x01);
    h.ram[BOSS_PART] = r.a;
    actors_a7f6(h, r);
    h.ram[BOSS_PHASE] = 0x40;
    r.a = h.ram[BOSS_WORK];
    r.compare(r.a, 0x04);
    if r.zero {
        return actors_a799(h, r);
    }
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.x = r.nz(0x04);
    r.save_return(h, at::ACTORS_A755);
    at::COMMON_D45E
}

// Listing: pair 2, A755
pub(super) fn actors_a755(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x83;
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.y = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_XLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[OBJ_YLO + r.y as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[OBJ_XHI + r.y as usize];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = 0x01;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = false;
    r.add(0x28);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if !r.carry {
        return actors_a799(h, r);
    }
    h.ram[OBJ_XHI + r.x as usize] = r.nz(h.ram[OBJ_XHI + r.x as usize].wrapping_add(1));
    actors_a799(h, r)
}

// Listing: pair 2, A799
pub(super) fn actors_a799(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_A79C);
    at::ACTORS_8AFF
}

// Listing: pair 2, A79C
pub(super) fn actors_a79c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
}

// Listing: pair 2, A7B7
pub(super) fn actors_a7b7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[BOSS_ACTIVE]);
    if !r.negative {
        actors_a7f5(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[BOSS_PHASE]);
    if !r.zero {
        actors_a7f5(h, r);
        return r.resume(h);
    }
    if h.ram[BOSS_WORK] == 0 {
        return actors_a7da(h, r);
    }
    r.a = h.ram[BOSS_WORK + 1];
    if r.a != 0 {
        return actors_a7d0(h, r);
    }
    r.y = r.nz(0x00);
    r.save_return(h, at::ACTORS_A7D0);
    at::ACTORS_A814
}

// Listing: pair 2, A7D0
pub(super) fn actors_a7d0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_WORK + 2];
    if r.a != 0 {
        return actors_a7da(h, r);
    }
    r.y = r.nz(0x01);
    r.save_return(h, at::ACTORS_A7DA);
    at::ACTORS_A814
}

// Listing: pair 2, A7DA
pub(super) fn actors_a7da(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_WORK];
    r.compare(r.a, 0x02);
    if !r.carry {
        actors_a7f5(h, r);
        return r.resume(h);
    }
    r.a = h.ram[BOSS_WORK + 3];
    if r.a != 0 {
        return actors_a7eb(h, r);
    }
    r.y = r.nz(0x02);
    r.save_return(h, at::ACTORS_A7EB);
    at::ACTORS_A814
}

// Listing: pair 2, A7EB
pub(super) fn actors_a7eb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[BOSS_WORK + 4]);
    if !r.zero {
        actors_a7f5(h, r);
        return r.resume(h);
    }
    r.y = r.nz(0x03);
    r.save_return(h, at::ACTORS_A7F5);
    at::ACTORS_A814
}

// Listing: pair 2, A7F5
pub(super) fn actors_a7f5(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A7F6
pub(super) fn actors_a7f6(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.table(tables::ACTORS_VALUES_4, r.y as u16);
    h.ram[BOSS_MOVING] = r.a;
    r.a = r.nz(h.table(tables::ACTORS_VALUES_4, r.y as u16 + 1));
    h.ram[BOSS_TIME] = r.a;
}

// Listing: pair 2, A814
pub(super) fn actors_a814(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_A817);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, A817
pub(super) fn actors_a817(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_a861(h, r);
        return r.resume(h);
    }
    r.a = h.ram[OBJECT_SLOT];
    r.push(h, r.a);
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(r.x);
    h.ram[BOSS_WORK + 1 + r.y as usize] = r.a;
    r.save_return(h, at::ACTORS_A825);
    at::COMMON_D45E
}

// Listing: pair 2, A825
pub(super) fn actors_a825(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x65;
    r.a = h.table(tables::ACTORS_Y, r.y as u16);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 5];
    r.carry = false;
    r.add(h.table(tables::ACTORS_Y, r.y as u16 + 4));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[BOSS_WORK + 6];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = r.nz(r.y);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_A849);
    at::ACTORS_848F
}

// Listing: pair 2, A849
pub(super) fn actors_a849(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.compare(r.a, h.ram[OBJ_XLO]);
    if !(!r.carry) {
        r.a = 0xfd;
        return actors_a855(h, r);
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x40;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = r.nz(0x03);
    if !r.zero {
        return actors_a855(h, r);
    }
    at::ACTORS_A86E
}

// Listing: pair 2, A855
pub(super) fn actors_a855(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = 0x03;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    let v = r.pop(h);
    r.a = v;
    h.ram[OBJECT_SLOT] = r.a;
    r.x = r.nz(r.a);
    actors_a861(h, r);
    r.resume(h)
}

// Listing: pair 2, A861
pub(super) fn actors_a861(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A876
pub(super) fn actors_a876(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK + 7];
    r.carry = false;
    r.add(0x04);
    h.ram[BOSS_WORK + 7] = r.a;
    r.a = h.ram[BOSS_WORK + 5];
    r.carry = true;
    r.add(!0x04);
    h.ram[BOSS_WORK + 5] = r.a;
    if r.carry {
        actors_a88d(h, r);
        return;
    }
    h.ram[BOSS_WORK + 6] = h.ram[BOSS_WORK + 6].wrapping_sub(1);
    actors_a88d(h, r);
}

// Listing: pair 2, A88D
pub(super) fn actors_a88d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!0x04);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if r.carry {
        actors_a89b(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = r.nz(h.ram[OBJ_XHI + r.x as usize].wrapping_sub(1));
    actors_a89b(h, r);
}

// Listing: pair 2, A89B
pub(super) fn actors_a89b(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, A89C
pub(super) fn object_updates_63(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[BOSS_WORK + 7];
    h.ram[SCROLL_X] = r.a;
    r.y = 0x00;
    h.ram[CAMERA_END + 1] = r.y;
    h.ram[STAGE_END + 1] = r.y;
    r.y = r.y.wrapping_add(1);
    h.ram[STAGE_WIDTH] = r.y;
    r.a = 0xe4;
    h.ram[STAGE_END] = r.a;
    if h.ram[BOSS_RETREAT] >= 128 {
        return actors_a8d0(h, r);
    }
    h.ram[BOSS_RETREAT] = 0x80;
    h.ram[OBJ_XHI + 23] = 0x01;
    h.ram[OBJ_XLO + 23] = 0x00;
    h.ram[HUD_HIDDEN] = 0x00;
    r.a = 0x50;
    h.ram[OBJ_YLO + 23] = r.a;
    actors_a8d0(h, r)
}

// Listing: pair 2, A8D0
pub(super) fn actors_a8d0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_PART];
    r.compare(r.a, 0xff);
    if r.zero {
        actors_a8ed(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_A8DA);
    at::ACTORS_A6E4
}

// Listing: pair 2, A8DA
pub(super) fn actors_a8da(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK];
    if r.a != 0x04 {
        actors_a8ed(h, r);
        return;
    }
    r.a = h.ram[BOSS_PART];
    if r.a != 0xff {
        actors_a8ed(h, r);
        return;
    }
    r.a = 0x28;
    h.ram[BOSS_DELAY] = r.a;
    actors_a8ed(h, r);
}

// Listing: pair 2, A8ED
pub(super) fn actors_a8ed(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK];
    r.compare(r.a, 0x04);
    if !r.zero {
        actors_a91b(h, r);
        return;
    }
    r.a = 0x01;
    h.ram[MUSIC_REQUEST] = r.a;
    if h.ram[BOSS_PHASE] < 128 {
        actors_a91b(h, r);
        return;
    }
    h.ram[BOSS_WORK + 7] = h.ram[BOSS_WORK + 7].wrapping_add(1);
    r.x = h.ram[OBJECT_SLOT];
    h.ram[BOSS_DELAY] = r.nz(h.ram[BOSS_DELAY].wrapping_sub(1));
    if !r.zero {
        actors_a91b(h, r);
        return;
    }
    h.ram[BOSS_PHASE] = 0x00;
    h.ram[MODE] = 0x06;
    r.a = h.ram[STAGE_INDEX];
    h.ram[SUBMODE] = r.a;
    r.a = 0x1c;
    h.ram[PRIORITY_SOUND] = r.a;
    actors_a91b(h, r);
}

// Listing: pair 2, A91B
pub(super) fn actors_a91b(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[TIMER_DIGITS + 1]);
    if !r.zero {
        actors_a950(h, r);
        return;
    }
    r.a = h.ram[TIMER_DIGITS];
    r.compare(r.a, 0x01);
    if !r.zero {
        actors_a950(h, r);
        return;
    }
    r.a = h.ram[TIMER_DIVIDER];
    r.compare(r.a, 0x01);
    if !r.zero {
        actors_a950(h, r);
        return;
    }
    h.ram[MUSIC_REQUEST] = 0x01;
    h.ram[TIMER_DIGITS] = 0x00;
    h.ram[TIMER_PAUSED] = 0x80;
    h.ram[BOSS_SWING] = 0x80;
    r.a = r.nz(0x06);
    h.ram[BOSS_PART] = r.a;
    h.ram[TIMER_DIVIDER] = r.a;
    actors_a7f6(h, r);
    h.ram[COLLISION_FLAGS + 23] = 0x05;
    r.a = r.nz(0x40);
    h.ram[BOSS_PHASE] = r.a;
    actors_a950(h, r);
}

// Listing: pair 2, A950
pub(super) fn actors_a950(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AB28
pub(super) fn actors_service_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LEVEL];
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::EVENT_COLUMNS, r.x as u16);
    h.ram[SPRITE_TABLE_PTR] = r.a;
    r.a = h.table(tables::EVENT_COLUMNS, r.x as u16 + 1);
    h.ram[SPRITE_TABLE_PTR + 1] = r.a;
    r.y = h.ram[CAMERA_COLUMN];
    r.a = r.nz(h.read(h.ptr(SPRITE_TABLE_PTR).wrapping_add(r.y as u16)));
    if r.zero {
        h.ram[STAGE_EVENT] = r.a;
        actors_ab58(h, r);
        return r.resume(h);
    }
    r.compare(r.a, h.ram[STAGE_EVENT]);
    if r.zero {
        actors_ab58(h, r);
        return r.resume(h);
    }
    h.ram[STAGE_EVENT] = r.a;
    r.y = r.a;
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::EVENT_STARTS, r.x as u16);
    h.ram[HANDLER_PTR] = r.a;
    r.a = r.nz(h.table(tables::EVENT_STARTS, r.x as u16 + 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    h.ptr(HANDLER_PTR)
}

// Listing: pair 2, AB58
pub(super) fn actors_ab58(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AC2F
pub(super) fn actors_ac2f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AC30
pub(super) fn event_start_1e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[CAMERA_COLUMN]);
    h.ram[WORK5F] = r.a;
    super::common::common_d49f(h, r);
    if !r.carry {
        actors_ac2f(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_AC3D);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, AC3D
pub(super) fn actors_ac3d(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_ac2f(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x2c);
    h.ram[PRIORITY_SOUND] = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    h.ram[LIVE_ENEMIES] = r.x;
    r.save_return(h, at::ACTORS_AC4C);
    at::COMMON_D45E
}

// Listing: pair 2, AC4C
pub(super) fn actors_ac4c(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x44;
    r.a = h.ram[CAMERA_COLUMN];
    h.ram[CONTACT + r.x as usize] = r.a;
    r.y = h.ram[STAGE_EVENT];
    r.a = h.table(tables::EVENT_START_03_X, r.y as u16);
    r.carry = false;
    r.add(h.ram[CAMERA_XLO]);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[ROWS_LEFT] = r.a;
    r.a = r.nz(0x68);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AC78);
    at::ACTORS_848F
}

// Listing: pair 2, AC78
pub(super) fn actors_ac78(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.nz(r.a & 0xfd);
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AC85);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, AC85
pub(super) fn actors_ac85(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_acdd(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_AC8C);
    at::COMMON_D45E
}

// Listing: pair 2, AC8C
pub(super) fn actors_ac8c(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x45;
    r.a = h.ram[PROBE_X];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[ROWS_LEFT];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[ROWS_LEFT] = r.a;
    h.ram[OBJ_YLO + r.x as usize] = 0xa0;
    h.ram[OBJ_YHI + r.x as usize] = 0xff;
    r.a = h.ram[LIVE_ENEMIES];
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.y = r.a;
    r.a = r.nz(r.x);
    h.ram[OBJ_TIMER + r.y as usize] = r.a;
    r.save_return(h, at::ACTORS_ACBC);
    at::ACTORS_848F
}

// Listing: pair 2, ACBC
pub(super) fn actors_acbc(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_ACBF);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, ACBF
pub(super) fn actors_acbf(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_acdd(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_ACC6);
    at::COMMON_D45E
}

// Listing: pair 2, ACC6
pub(super) fn actors_acc6(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x46;
    r.a = h.ram[PROBE_X];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[ROWS_LEFT];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = r.nz(0xe0);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_ACDD);
    at::ACTORS_848F
}

// Listing: pair 2, ACDD
pub(super) fn actors_acdd(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, ACDE
pub(super) fn event_start_0e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[STAGE_EVENT];
    r.carry = true;
    r.add(!0x0e);
    h.ram[LIVE_ENEMIES] = r.a;
    r.a = r.nz(h.ram[CAMERA_COLUMN]);
    h.ram[WORK5F] = r.a;
    super::common::common_d49f(h, r);
    if !r.carry {
        actors_ad33(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_ACF4);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, ACF4
pub(super) fn actors_acf4(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_ad33(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_ACFB);
    at::COMMON_D45E
}

// Listing: pair 2, ACFB
pub(super) fn actors_acfb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x43);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AD03);
    at::ACTORS_848F
}

// Listing: pair 2, AD03
pub(super) fn actors_ad03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[CAMERA_COLUMN];
    h.ram[CONTACT + r.x as usize] = r.a;
    r.y = h.ram[STAGE_EVENT];
    r.a = h.table(tables::EVENT_START_03_X, r.y as u16);
    r.carry = false;
    r.add(h.ram[CAMERA_XLO]);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[LIVE_ENEMIES];
    r.compare(r.a, 0x08);
    if !r.carry {
        if h.ram[GRAVITY] >= 128 {
            return actors_ad6a(h, r);
        }
        return actors_ad39(h, r);
    }
    if h.ram[GRAVITY] >= 128 {
        return actors_ad39(h, r);
    }
    actors_ad6a(h, r)
}

// Listing: pair 2, AD33
pub(super) fn actors_ad33(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AD39
pub(super) fn actors_ad39(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y + 1] = 0x00;
    r.a = r.nz(0xe0);
    h.ram[PROBE_Y] = r.a;
    actors_ad41(h, r)
}

// Listing: pair 2, AD41
pub(super) fn actors_ad41(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_AD44);
    at::COMMON_EB22
}

// Listing: pair 2, AD44
pub(super) fn actors_ad44(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    if h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) < 128 {
        actors_ad56(h, r);
        return r.resume(h);
    }
    r.a = h.ram[PROBE_Y];
    r.carry = true;
    r.add(!0x10);
    if !r.carry {
        actors_ad56(h, r);
        return r.resume(h);
    }
    h.ram[PROBE_Y] = r.a;
    at::ACTORS_AD41
}

// Listing: pair 2, AD56
pub(super) fn actors_ad56(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[PROBE_Y];
    r.carry = true;
    r.add(!0x10);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[PROBE_Y + 1];
    r.add(!0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    actors_ad99(h, r);
}

// Listing: pair 2, AD6A
pub(super) fn actors_ad6a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PROBE_Y] = 0x00;
    h.ram[PROBE_Y + 1] = 0x00;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.nz(r.a | 0x80);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    actors_ad78(h, r)
}

// Listing: pair 2, AD78
pub(super) fn actors_ad78(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_AD7B);
    at::COMMON_EB22
}

// Listing: pair 2, AD7B
pub(super) fn actors_ad7b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x00;
    if h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) < 128 {
        actors_ad8d(h, r);
        return r.resume(h);
    }
    r.a = h.ram[PROBE_Y];
    r.carry = false;
    r.add(0x10);
    if r.carry {
        actors_ad8d(h, r);
        return r.resume(h);
    }
    h.ram[PROBE_Y] = r.a;
    at::ACTORS_AD78
}

// Listing: pair 2, AD8D
pub(super) fn actors_ad8d(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[PROBE_Y];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[PROBE_Y + 1];
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    actors_ad99(h, r);
}

// Listing: pair 2, AD99
pub(super) fn actors_ad99(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_DELAY + r.x as usize] = 0x80;
    r.a = h.ram[OBJ_XLO + r.x as usize];
    r.carry = true;
    r.add(!0x04);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    if r.carry {
        actors_adac(h, r);
        return;
    }
    h.ram[OBJ_XHI + r.x as usize] = h.ram[OBJ_XHI + r.x as usize].wrapping_sub(1);
    actors_adac(h, r);
}

// Listing: pair 2, ADAC
pub(super) fn actors_adac(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_STATE + r.x as usize] = 0x03;
    h.ram[OBJ_TYPE + r.x as usize] = 0x89;
    r.a = r.nz(0x05);
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
}

// Listing: pair 2, ADBC
pub(super) fn event_start_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x03);
    h.ram[WORK5F] = r.a;
    actors_adc0(h, r)
}

// Listing: pair 2, ADC0
pub(super) fn actors_adc0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_ADC3);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, ADC3
pub(super) fn actors_adc3(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_adf9(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_ADCA);
    at::COMMON_D45E
}

// Listing: pair 2, ADCA
pub(super) fn actors_adca(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LEVEL];
    r.a = r.a & 0x07;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.carry = false;
    r.add(h.ram[WORK5F]);
    r.y = r.a;
    r.a = h.table(tables::EVENT_START_08_VALUES, r.y as u16);
    if r.a >= 128 {
        return actors_adf5(h, r);
    }
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.a = r.nz(0x1b);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_ADE4);
    at::ACTORS_848F
}

// Listing: pair 2, ADE4
pub(super) fn actors_ade4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x80;
    h.ram[PALETTE_UPLOAD] = r.a;
    r.x = h.ram[OBJECT_SLOT];
    h.ram[PARENT_SLOT] = r.x;
    r.a = 0x00;
    r.x = r.nz(0x03);
    r.save_return(h, at::ACTORS_ADF5);
    at::CALL_BANKED
}

// Listing: pair 2, ADF5
pub(super) fn actors_adf5(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK5F] = r.nz(h.ram[WORK5F].wrapping_sub(1));
    if !r.negative {
        return at::ACTORS_ADC0;
    }
    actors_adf9(h, r);
    r.resume(h)
}

// Listing: pair 2, ADF9
pub(super) fn actors_adf9(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, ADFA
pub(super) fn event_start_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_ADFD);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, ADFD
pub(super) fn actors_adfd(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_adf9(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::ACTORS_AE04);
    at::COMMON_D45E
}

// Listing: pair 2, AE04
pub(super) fn actors_ae04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LEVEL];
    r.a = r.a & 0x07;
    r.y = r.a;
    r.a = h.table(tables::EVENT_START_07_STATE, r.y as u16);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.a = r.nz(0x1b);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AE17);
    at::ACTORS_848F
}

// Listing: pair 2, AE17
pub(super) fn actors_ae17(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    h.ram[PARENT_SLOT] = r.x;
    r.a = 0x00;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, AE4B
pub(super) fn event_start_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[BOSS_WORK]);
    if !(r.zero) {
        actors_ae50(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x40);
    h.ram[BOSS_WORK] = r.a;
    r.save_return(h, at::ACTORS_AE59);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, AE50
pub(super) fn actors_ae50(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AE59
pub(super) fn actors_ae59(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_ae50(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.y = h.ram[STAGE_EVENT];
    r.a = r.nz(h.table(tables::STAGE_EVENT_01_TYPE, r.y as u16));
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AE69);
    at::COMMON_D45E
}

// Listing: pair 2, AE69
pub(super) fn actors_ae69(h: &mut Hardware, r: &mut Locals) -> u16 {
    event_start_03(h, r);
    r.a = h.ram[EVENT_COUNTERS];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[EVENT_COUNTERS + 1];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[EVENT_COUNTERS + 2];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = 0x00;
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    at::ACTORS_848F
}

// Listing: pair 2, AE86
pub(super) fn event_start_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x17;
    actors_ae88(h, r)
}

// Listing: pair 2, AE88
pub(super) fn actors_ae88(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    r.compare(r.a, 0x0a);
    if !r.zero {
        return actors_ae94(h, r);
    }
    r.a = r.nz(h.ram[OBJ_ACTIVE + r.x as usize]);
    if !(r.negative) {
        return actors_ae94(h, r);
    }
    actors_aef4(h, r);
    r.resume(h)
}

// Listing: pair 2, AE94
pub(super) fn actors_ae94(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.x.wrapping_sub(1);
    if r.x != 0 {
        return at::ACTORS_AE88;
    }
    r.a = 0x1e;
    h.ram[LIVE_ENEMIES] = r.a;
    h.ram[EVENT_COUNTERS] = r.a;
    h.ram[EVENT_COUNTERS + 1] = r.a;
    h.ram[EVENT_COUNTERS + 2] = r.a;
    r.y = r.nz(0x03);
    h.ram[SCREEN_X] = r.y;
    actors_aea9(h, r)
}

// Listing: pair 2, AEA9
pub(super) fn actors_aea9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_AEAC);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, AEAC
pub(super) fn actors_aeac(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_aef4(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.a = r.nz(0x0a);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AEB8);
    at::COMMON_D45E
}

// Listing: pair 2, AEB8
pub(super) fn actors_aeb8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[SCREEN_X];
    r.a = h.ram[CAMERA_XLO];
    r.carry = false;
    r.add(h.table(tables::EVENT_START_05_X, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[CAMERA_YLO];
    r.carry = false;
    r.add(h.table(tables::EVENT_START_05_X, r.y as u16 + 4));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AED9);
    at::ACTORS_848F
}

// Listing: pair 2, AED9
pub(super) fn actors_aed9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.y = h.ram[SCREEN_X];
    r.a = h.table(tables::EVENT_START_05_TIMER, r.y as u16 + 4);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = r.y;
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::EVENT_START_05_TIMER, r.y as u16));
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AEF0);
    at::DISPATCH_SECONDARY_OBJECT
}

// Listing: pair 2, AEF0
pub(super) fn actors_aef0(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SCREEN_X] = r.nz(h.ram[SCREEN_X].wrapping_sub(1));
    if !r.negative {
        return at::ACTORS_AEA9;
    }
    actors_aef4(h, r);
    r.resume(h)
}

// Listing: pair 2, AEF4
pub(super) fn actors_aef4(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AF05
pub(super) fn event_start_01(h: &mut Hardware, r: &mut Locals) {
    event_start_03(h, r);
    r.a = r.nz(0x01);
    h.ram[EVENT_DELAY] = r.a;
}

// Listing: pair 2, AF0E
pub(super) fn event_start_03(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::EVENT_START_03_VALUES, r.y as u16);
    r.carry = false;
    r.add(h.ram[CAMERA_YLO]);
    h.ram[EVENT_COUNTERS + 2] = r.a;
    r.a = h.table(tables::EVENT_START_03_X, r.y as u16);
    r.carry = false;
    r.add(h.ram[CAMERA_XLO]);
    h.ram[EVENT_COUNTERS] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x00);
    h.ram[EVENT_COUNTERS + 1] = r.a;
    r.a = r.nz(0x00);
    h.ram[LIVE_ENEMIES] = r.a;
    stage_event_00(h, r);
}

// Listing: pair 2, AF2F
pub(super) fn stage_event_00(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AF30
pub(super) fn actors_af30(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[CAMERA_XLO];
    r.carry = false;
    r.add(0x08);
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x01);
    h.ram[ROWS_LEFT] = r.a;
    r.a = r.nz(0x00);
    h.ram[PROBE_Y] = r.a;
    h.ram[PROBE_Y + 1] = r.a;
    r.save_return(h, at::ACTORS_AF48);
    at::COMMON_EB22
}

// Listing: pair 2, AF48
pub(super) fn actors_af48(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.y = 0x00;
        r.a = h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16));
        r.a = r.right(r.a, false);
        if r.carry {
            actors_af6d(h, r);
            return;
        }
        r.a = h.ram[PROBE_Y];
        r.carry = false;
        r.add(0x10);
        h.ram[PROBE_Y] = r.a;
        r.a = h.ram[COLLISION_CELL_PTR];
        r.carry = false;
        r.add(0x14);
        h.ram[COLLISION_CELL_PTR] = r.a;
        r.a = h.ram[COLLISION_CELL_PTR + 1];
        r.add(0x00);
        h.ram[COLLISION_CELL_PTR + 1] = r.a;
        if r.a != 0x04 {
            continue;
        }
        r.a = h.ram[COLLISION_CELL_PTR];
        if r.a < 0x2c {
            continue;
        }
        actors_af6d(h, r);
        return;
    }
}

// Listing: pair 2, AF6D
pub(super) fn actors_af6d(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[PARENT_SLOT];
    r.a = h.ram[PROBE_X];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[ROWS_LEFT];
    r.add(!0x00);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[PROBE_Y];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = 0x00;
    r.add(!0x00);
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    r.a = r.nz(0x02);
    h.ram[OBJ_STATE + r.x as usize] = r.a;
}

// Listing: pair 2, AF94
pub(super) fn stage_event_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[EVENT_DELAY];
    if !(r.x == 0) {
        h.ram[EVENT_DELAY] = r.nz(h.ram[EVENT_DELAY].wrapping_sub(1));
        actors_af9c(h, r);
        return r.resume(h);
    }
    r.a = h.ram[LIVE_ENEMIES];
    r.compare(r.a, 0x0a);
    if r.carry {
        actors_af9c(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_AFA7);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, AF9C
pub(super) fn actors_af9c(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AFA7
pub(super) fn actors_afa7(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_af9c(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.y = h.ram[STAGE_EVENT];
    r.a = h.table(tables::STAGE_EVENT_01_TYPE, r.y as u16);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::STAGE_EVENT_01_VALUES, r.y as u16));
    h.ram[EVENT_DELAY] = r.a;
    r.save_return(h, at::ACTORS_AFBD);
    at::COMMON_D45E
}

// Listing: pair 2, AFBD
pub(super) fn actors_afbd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_AFC0);
    at::DISPATCH_SECONDARY_OBJECT
}

// Listing: pair 2, AFC0
pub(super) fn actors_afc0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.y = h.ram[LIVE_ENEMIES];
    h.ram[LIVE_ENEMIES] = h.ram[LIVE_ENEMIES].wrapping_add(1);
    r.a = r.nz(h.table(tables::STAGE_EVENT_09_STATE, r.y as u16));
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.save_return(h, at::ACTORS_AFD1);
    at::ACTORS_848F
}

// Listing: pair 2, AFD1
pub(super) fn actors_afd1(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    h.ram[PARENT_SLOT] = r.x;
    h.ram[PALETTE_UPLOAD] = 0x80;
    r.a = 0x00;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, AFEC
pub(super) fn stage_event_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[EVENT_DELAY];
    if !(r.x == 0) {
        h.ram[EVENT_DELAY] = r.nz(h.ram[EVENT_DELAY].wrapping_sub(1));
        actors_aff4(h, r);
        return r.resume(h);
    }
    r.a = h.ram[LIVE_ENEMIES];
    r.compare(r.a, 0x04);
    if r.carry {
        actors_aff4(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::ACTORS_AFFF);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 2, AFF4
pub(super) fn actors_aff4(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, AFFF
pub(super) fn actors_afff(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        actors_aff4(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    h.ram[LIVE_ENEMIES] = h.ram[LIVE_ENEMIES].wrapping_add(1);
    r.y = h.ram[STAGE_EVENT];
    r.a = h.table(tables::STAGE_EVENT_01_TYPE, r.y as u16);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.a = r.nz(h.table(tables::STAGE_EVENT_01_VALUES, r.y as u16));
    h.ram[EVENT_DELAY] = r.a;
    r.save_return(h, at::ACTORS_B018);
    at::COMMON_D45E
}

// Listing: pair 2, B018
pub(super) fn actors_b018(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::ACTORS_B01B);
    at::DISPATCH_SECONDARY_OBJECT
}

// Listing: pair 2, B01B
pub(super) fn actors_b01b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[EVENT_COUNTERS];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[EVENT_COUNTERS + 1];
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = h.ram[EVENT_COUNTERS + 2];
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = 0x00;
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    at::ACTORS_848F
}

// Listing: pair 2, B037
pub(super) fn stage_event_0a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[OBJECT_SLOT] = r.a;
    r.save_return(h, at::ACTORS_B03E);
    at::STAGE_EVENT_01
}

// Listing: pair 2, B03E
pub(super) fn actors_b03e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    if r.zero {
        actors_b04f(h, r);
        return r.resume(h);
    }
    h.ram[PARENT_SLOT] = r.a;
    r.save_return(h, at::ACTORS_B048);
    at::ACTORS_AF30
}

// Listing: pair 2, B048
pub(super) fn actors_b048(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    r.x = r.nz(0x03);
    at::CALL_BANKED
}

// Listing: pair 2, B04F
pub(super) fn actors_b04f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 2, B050
pub(super) fn stage_event_22(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[OBJECT_SLOT] = r.a;
    r.save_return(h, at::ACTORS_B057);
    at::STAGE_EVENT_01
}

// Listing: pair 2, B057
pub(super) fn actors_b057(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[OBJECT_SLOT]);
    if r.zero {
        actors_b04f(h, r);
        return;
    }
    h.ram[PARENT_SLOT] = r.a;
    r.x = r.a;
    r.a = h.table(tables::STAGE_EVENT_22_Y, 0);
    h.ram[EVENT_DELAY] = r.a;
    r.y = h.ram[EVENT_COUNTERS + 2];
    r.y = r.y.wrapping_add(1);
    if r.y != 0x0a {
        actors_b06f(h, r);
        return;
    }
    r.y = 0x00;
    actors_b06f(h, r);
}

// Listing: pair 2, B06F
pub(super) fn actors_b06f(h: &mut Hardware, r: &mut Locals) {
    h.ram[EVENT_COUNTERS + 2] = r.y;
    r.a = h.table(tables::STAGE_EVENT_22_Y, r.y as u16 + 2);
    r.y = r.a;
    r.a = h.table(tables::STAGE_EVENT_22_Y_2, r.y as u16);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.ram[CAMERA_XLO];
    r.carry = false;
    r.add(0x08);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[CAMERA_XHI];
    r.add(0x01);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    r.a = r.nz(0xfe);
    h.ram[VELOCITY_X + r.x as usize] = r.a;
}

// Listing: pair 2, BB39
pub(super) fn actors_service_0b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        actors_bb41(h, r);
        return;
    }
    r.add(!0x21);
    actors_bb41(h, r);
}

// Listing: pair 2, BB41
pub(super) fn actors_bb41(h: &mut Hardware, r: &mut Locals) {
    r.y = r.a;
    r.a = r.nz(h.table(tables::ACTORS_SERVICE_0B_MUSIC, r.y as u16));
    h.ram[MUSIC_REQUEST] = r.a;
}

// Listing: pair 2, BC09
pub(super) fn actors_service_0d(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x00;
    r.a = 0xf0;
    actors_bc0d(h, r);
}

// Listing: pair 2, BC0D
pub(super) fn actors_bc0d(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_add(1);
        if r.x != 0 {
            continue;
        }
        h.ram[SUBMODE] = r.x;
        r.a = 0x00;
        r.x = 0x0d;
        actors_bc19(h, r);
        return;
    }
}

// Listing: pair 2, BC19
pub(super) fn actors_bc19(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[LEVEL] = r.a;
        r.a = h.ram[GRAVITY];
        if r.a >= 128 {
            h.ram[MODE] = r.nz(h.ram[MODE].wrapping_sub(1));
            return;
        }
        r.a = r.nz(0x05);
        h.ram[MODE] = r.a;
        return;
    }
}
