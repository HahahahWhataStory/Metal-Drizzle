use super::{at, tables, Hardware, Locals};
use crate::ram::*;
pub(super) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::MODES_8310 => {
            modes_8310(h, r);
            r.resume(h)
        }
        at::MODES_8312 => {
            modes_8312(h, r);
            r.resume(h)
        }
        at::MODES_832A => {
            modes_832a(h, r);
            r.resume(h)
        }
        at::MODES_832B => modes_832b(h, r),
        at::MODES_8333 => modes_8333(h, r),
        at::MODES_8338 => modes_8338(h, r),
        at::MODES_834D => modes_834d(h, r),
        at::MODES_8355 => modes_8355(h, r),
        at::MODES_835A => modes_835a(h, r),
        at::MODES_837B => modes_837b(h, r),
        at::STAGE_HOOKS_05 => stage_hooks_05(h, r),
        at::MODES_839A => modes_839a(h, r),
        at::MODES_83E5 => modes_83e5(h, r),
        at::MODES_83E8 => modes_83e8(h, r),
        at::MODES_8408 => {
            modes_8408(h, r);
            r.resume(h)
        }
        at::MODES_8432 => {
            modes_8432(h, r);
            r.resume(h)
        }
        at::MODES_8434 => {
            modes_8434(h, r);
            r.resume(h)
        }
        at::MODES_843D => modes_843d(h, r),
        at::MODES_8454 => modes_8454(h, r),
        at::STAGE_SETUP_08 => stage_setup_08(h, r),
        at::MODES_848E => modes_848e(h, r),
        at::MODES_8491 => modes_8491(h, r),
        at::MODES_849A => modes_849a(h, r),
        at::MODES_849D => {
            modes_849d(h, r);
            r.resume(h)
        }
        at::STAGE_SETUP_07 => stage_setup_07(h, r),
        at::MODES_84E7 => modes_84e7(h, r),
        at::MODES_84EC => modes_84ec(h, r),
        at::MODES_84EF => modes_84ef(h, r),
        at::STAGE_SETUP_06 => stage_setup_06(h, r),
        at::MODES_8550 => modes_8550(h, r),
        at::MODES_8555 => modes_8555(h, r),
        at::MODES_8558 => modes_8558(h, r),
        at::STAGE_SETUP_05 => stage_setup_05(h, r),
        at::MODES_85B9 => modes_85b9(h, r),
        at::MODES_85BE => modes_85be(h, r),
        at::MODES_85D2 => modes_85d2(h, r),
        at::MODES_85F9 => {
            modes_85f9(h, r);
            r.resume(h)
        }
        at::MODES_865C => {
            modes_865c(h, r);
            r.resume(h)
        }
        at::MODES_8660 => {
            modes_8660(h, r);
            r.resume(h)
        }
        at::MODES_8668 => {
            modes_8668(h, r);
            r.resume(h)
        }
        at::STAGE_SETUP_01 => stage_setup_01(h, r),
        at::MODES_8680 => modes_8680(h, r),
        at::MODES_8685 => modes_8685(h, r),
        at::MODES_868D => modes_868d(h, r),
        at::MODES_869D => modes_869d(h, r),
        at::MODES_86C3 => {
            modes_86c3(h, r);
            r.resume(h)
        }
        at::STAGE_SETUP_02 => stage_setup_02(h, r),
        at::MODES_86D4 => modes_86d4(h, r),
        at::MODES_86DB => modes_86db(h, r),
        at::MODES_86EB => modes_86eb(h, r),
        at::MODES_86FB => modes_86fb(h, r),
        at::STAGE_SETUP_03 => stage_setup_03(h, r),
        at::MODES_8721 => modes_8721(h, r),
        at::MODES_8728 => modes_8728(h, r),
        at::MODES_872B => modes_872b(h, r),
        at::STAGE_SETUP_00 => stage_setup_00(h, r),
        at::MODES_8783 => modes_8783(h, r),
        at::MODES_8786 => modes_8786(h, r),
        at::MODES_87A8 => modes_87a8(h, r),
        at::MODES_87AA => modes_87aa(h, r),
        at::MODES_87C8 => modes_87c8(h, r),
        at::MODES_87E8 => modes_87e8(h, r),
        at::MODES_87F4 => modes_87f4(h, r),
        at::MODES_87F9 => modes_87f9(h, r),
        at::MODES_87FC => {
            modes_87fc(h, r);
            r.resume(h)
        }
        at::NO_SCROLL_EFFECT => {
            no_scroll_effect(h, r);
            r.resume(h)
        }
        at::SCROLL_EFFECTS_02 => {
            scroll_effects_02(h, r);
            r.resume(h)
        }
        at::SCROLL_EFFECTS_03 => {
            scroll_effects_03(h, r);
            r.resume(h)
        }
        at::SCROLL_EFFECTS_10 => {
            scroll_effects_10(h, r);
            r.resume(h)
        }
        at::MODES_891D => {
            modes_891d(h, r);
            r.resume(h)
        }
        at::MODES_8933 => {
            modes_8933(h, r);
            r.resume(h)
        }
        at::MODES_8945 => {
            modes_8945(h, r);
            r.resume(h)
        }
        at::MODES_894F => {
            modes_894f(h, r);
            r.resume(h)
        }
        at::MODES_895F => {
            modes_895f(h, r);
            r.resume(h)
        }
        at::MODES_8969 => {
            modes_8969(h, r);
            r.resume(h)
        }
        at::MODES_896B => {
            modes_896b(h, r);
            r.resume(h)
        }
        at::SCROLL_EFFECTS_04 => {
            scroll_effects_04(h, r);
            r.resume(h)
        }
        at::SCROLL_EFFECTS_09 => {
            scroll_effects_09(h, r);
            r.resume(h)
        }
        at::MODES_89B1 => {
            modes_89b1(h, r);
            r.resume(h)
        }
        at::MODES_8BF9 => modes_8bf9(h, r),
        at::MODES_8C38 => modes_8c38(h, r),
        at::MODES_8C3F => modes_8c3f(h, r),
        at::MODES_8C44 => modes_8c44(h, r),
        at::MODES_8C4C => modes_8c4c(h, r),
        at::MODES_8C56 => modes_8c56(h, r),
        at::MODES_8C6D => modes_8c6d(h, r),
        at::MODES_8C97 => modes_8c97(h, r),
        at::MODES_8CBC => modes_8cbc(h, r),
        at::MODES_8CD3 => modes_8cd3(h, r),
        at::MODES_8CD6 => modes_8cd6(h, r),
        at::MODES_8CEA => modes_8cea(h, r),
        at::MODES_8CFF => modes_8cff(h, r),
        at::MODES_8D13 => {
            modes_8d13(h, r);
            r.resume(h)
        }
        at::MODES_8D14 => modes_8d14(h, r),
        at::MODES_8D67 => {
            modes_8d67(h, r);
            r.resume(h)
        }
        at::MODES_8D74 => modes_8d74(h, r),
        at::MODES_8D7C => modes_8d7c(h, r),
        at::MODES_8D91 => modes_8d91(h, r),
        at::MODES_8DB0 => modes_8db0(h, r),
        at::MODES_8DDC => {
            modes_8ddc(h, r);
            r.resume(h)
        }
        at::MODES_8E2E => modes_8e2e(h, r),
        at::MODES_8E33 => modes_8e33(h, r),
        at::MODES_8E3A => modes_8e3a(h, r),
        at::MODES_8E4D => {
            modes_8e4d(h, r);
            r.resume(h)
        }
        at::MODES_8E56 => modes_8e56(h, r),
        at::MODES_8E73 => modes_8e73(h, r),
        at::MODES_8E87 => {
            modes_8e87(h, r);
            r.resume(h)
        }
        at::MODES_8E96 => modes_8e96(h, r),
        at::MODES_8EB5 => modes_8eb5(h, r),
        at::MODES_8EC9 => {
            modes_8ec9(h, r);
            r.resume(h)
        }
        at::MODES_8EE2 => {
            modes_8ee2(h, r);
            r.resume(h)
        }
        at::MODES_8EEC => {
            modes_8eec(h, r);
            r.resume(h)
        }
        at::MODES_8EF6 => {
            modes_8ef6(h, r);
            r.resume(h)
        }
        at::MODES_8EFE => {
            modes_8efe(h, r);
            r.resume(h)
        }
        at::MODES_8F0B => {
            modes_8f0b(h, r);
            r.resume(h)
        }
        at::MODES_8F11 => {
            modes_8f11(h, r);
            r.resume(h)
        }
        at::MODES_8F23 => {
            modes_8f23(h, r);
            r.resume(h)
        }
        at::MODES_8F48 => {
            modes_8f48(h, r);
            r.resume(h)
        }
        at::MODES_8F6B => {
            modes_8f6b(h, r);
            r.resume(h)
        }
        at::MODES_8F95 => {
            modes_8f95(h, r);
            r.resume(h)
        }
        at::MODES_8F9A => {
            modes_8f9a(h, r);
            r.resume(h)
        }
        at::MODES_8FA1 => {
            modes_8fa1(h, r);
            r.resume(h)
        }
        at::MODES_8FAA => {
            modes_8faa(h, r);
            r.resume(h)
        }
        at::MODES_8FB3 => {
            modes_8fb3(h, r);
            r.resume(h)
        }
        at::MODES_8FD9 => {
            modes_8fd9(h, r);
            r.resume(h)
        }
        at::MODES_8FDF => {
            modes_8fdf(h, r);
            r.resume(h)
        }
        at::MODES_8FED => {
            modes_8fed(h, r);
            r.resume(h)
        }
        at::MODES_9013 => {
            modes_9013(h, r);
            r.resume(h)
        }
        at::MODES_901E => {
            modes_901e(h, r);
            r.resume(h)
        }
        at::MODES_902C => modes_902c(h, r),
        at::MODES_9046 => modes_9046(h, r),
        at::MODES_9050 => modes_9050(h, r),
        at::MODES_905E => modes_905e(h, r),
        at::MODES_9064 => {
            modes_9064(h, r);
            r.resume(h)
        }
        at::MODES_9066 => {
            modes_9066(h, r);
            r.resume(h)
        }
        at::MODES_9068 => {
            modes_9068(h, r);
            r.resume(h)
        }
        at::MODES_907B => {
            modes_907b(h, r);
            r.resume(h)
        }
        at::PLAY_04 => play_04(h, r),
        at::PLAY_02 => play_02(h, r),
        at::MODES_90CA => modes_90ca(h, r),
        at::MODES_90DB => modes_90db(h, r),
        at::MODES_90DE => modes_90de(h, r),
        at::MODES_90E0 => modes_90e0(h, r),
        at::MODES_90E8 => modes_90e8(h, r),
        at::MODES_90F4 => modes_90f4(h, r),
        at::MODES_90FD => modes_90fd(h, r),
        at::MODES_910F => {
            modes_910f(h, r);
            r.resume(h)
        }
        at::MODES_911B => {
            modes_911b(h, r);
            r.resume(h)
        }
        at::MODES_911D => {
            modes_911d(h, r);
            r.resume(h)
        }
        at::PLAY_05 => play_05(h, r),
        at::MODES_9133 => modes_9133(h, r),
        at::MODES_913B => {
            modes_913b(h, r);
            r.resume(h)
        }
        at::MODES_9170 => {
            modes_9170(h, r);
            r.resume(h)
        }
        at::PLAY_03 => play_03(h, r),
        at::MODES_9174 => {
            modes_9174(h, r);
            r.resume(h)
        }
        at::PLAY_01 => play_01(h, r),
        at::MODES_917D => modes_917d(h, r),
        at::MODES_918D => modes_918d(h, r),
        at::MODES_9196 => modes_9196(h, r),
        at::MODES_919E => modes_919e(h, r),
        at::MODES_91A7 => modes_91a7(h, r),
        at::MODES_91DC => modes_91dc(h, r),
        at::MODES_91E3 => {
            modes_91e3(h, r);
            r.resume(h)
        }
        at::MODES_9202 => modes_9202(h, r),
        at::MODES_920F => {
            modes_920f(h, r);
            r.resume(h)
        }
        at::MODES_9210 => {
            modes_9210(h, r);
            r.resume(h)
        }
        at::MODES_9214 => {
            modes_9214(h, r);
            r.resume(h)
        }
        at::INTRO_04 => intro_04(h, r),
        at::MODES_9225 => {
            modes_9225(h, r);
            r.resume(h)
        }
        at::MODES_9241 => modes_9241(h, r),
        at::MODES_9244 => modes_9244(h, r),
        at::MODES_924C => {
            modes_924c(h, r);
            r.resume(h)
        }
        at::MODES_9251 => {
            modes_9251(h, r);
            r.resume(h)
        }
        at::INTRO_00 => intro_00(h, r),
        at::MODES_9255 => modes_9255(h, r),
        at::MODES_925B => modes_925b(h, r),
        at::MODES_9278 => modes_9278(h, r),
        at::INTRO_02 => intro_02(h, r),
        at::MODES_928F => modes_928f(h, r),
        at::MODES_92A1 => modes_92a1(h, r),
        at::MODES_92AC => modes_92ac(h, r),
        at::MODES_92AF => modes_92af(h, r),
        at::MODES_92B4 => modes_92b4(h, r),
        at::MODES_92BE => modes_92be(h, r),
        at::MODES_92C9 => modes_92c9(h, r),
        at::MODES_92E6 => modes_92e6(h, r),
        at::MODES_92F2 => {
            modes_92f2(h, r);
            r.resume(h)
        }
        at::MODES_92F8 => modes_92f8(h, r),
        at::MODES_92FC => modes_92fc(h, r),
        at::INTRO_01 => intro_01(h, r),
        at::MODES_9315 => modes_9315(h, r),
        at::MODES_931A => modes_931a(h, r),
        at::MODES_9329 => modes_9329(h, r),
        at::MODES_9353 => modes_9353(h, r),
        at::MODES_9357 => modes_9357(h, r),
        at::MODES_935C => modes_935c(h, r),
        at::MODES_935F => modes_935f(h, r),
        at::MODES_936E => modes_936e(h, r),
        at::MODES_9371 => modes_9371(h, r),
        at::MODES_938F => modes_938f(h, r),
        at::MODES_93AA => modes_93aa(h, r),
        at::MODES_93B2 => modes_93b2(h, r),
        at::MODES_93D7 => modes_93d7(h, r),
        at::MODES_93DC => modes_93dc(h, r),
        at::MODES_93ED => modes_93ed(h, r),
        at::MODES_93F0 => modes_93f0(h, r),
        at::MODES_9405 => modes_9405(h, r),
        at::MODES_9410 => modes_9410(h, r),
        at::MODES_9430 => {
            modes_9430(h, r);
            r.resume(h)
        }
        at::MODES_9431 => {
            modes_9431(h, r);
            r.resume(h)
        }
        at::MODES_9435 => {
            modes_9435(h, r);
            r.resume(h)
        }
        at::MODES_943C => {
            modes_943c(h, r);
            r.resume(h)
        }
        at::MODES_944A => {
            modes_944a(h, r);
            r.resume(h)
        }
        at::MODES_946B => {
            modes_946b(h, r);
            r.resume(h)
        }
        at::MODES_947A => {
            modes_947a(h, r);
            r.resume(h)
        }
        at::MODES_9486 => {
            modes_9486(h, r);
            r.resume(h)
        }
        at::MODES_948A => {
            modes_948a(h, r);
            r.resume(h)
        }
        at::MODES_9495 => {
            modes_9495(h, r);
            r.resume(h)
        }
        at::MODES_94AC => modes_94ac(h, r),
        at::MODES_94B0 => modes_94b0(h, r),
        at::MODES_94B8 => modes_94b8(h, r),
        at::MODES_94D5 => modes_94d5(h, r),
        at::MODES_9513 => modes_9513(h, r),
        at::MODES_952D => modes_952d(h, r),
        at::MODES_9536 => {
            modes_9536(h, r);
            r.resume(h)
        }
        at::MODES_9548 => {
            modes_9548(h, r);
            r.resume(h)
        }
        at::MODES_955F => {
            modes_955f(h, r);
            r.resume(h)
        }
        at::MODES_9567 => {
            modes_9567(h, r);
            r.resume(h)
        }
        at::MODES_957D => {
            modes_957d(h, r);
            r.resume(h)
        }
        at::LOST_LIFE_00 => lost_life_00(h, r),
        at::MODES_9595 => modes_9595(h, r),
        at::MODES_95A0 => modes_95a0(h, r),
        at::MODES_95AA => {
            modes_95aa(h, r);
            r.resume(h)
        }
        at::MODES_95E0 => modes_95e0(h, r),
        at::MODES_9602 => modes_9602(h, r),
        at::MODES_9604 => modes_9604(h, r),
        at::MODES_961A => modes_961a(h, r),
        at::LOST_LIFE_01 => {
            lost_life_01(h, r);
            r.resume(h)
        }
        at::MODES_965B => {
            modes_965b(h, r);
            r.resume(h)
        }
        at::MODES_965D => {
            modes_965d(h, r);
            r.resume(h)
        }
        at::MODES_9663 => {
            modes_9663(h, r);
            r.resume(h)
        }
        at::MODES_9666 => {
            modes_9666(h, r);
            r.resume(h)
        }
        at::MODES_966A => {
            modes_966a(h, r);
            r.resume(h)
        }
        at::MODES_966C => {
            modes_966c(h, r);
            r.resume(h)
        }
        at::MODES_9698 => {
            modes_9698(h, r);
            r.resume(h)
        }
        at::MODES_96B1 => {
            modes_96b1(h, r);
            r.resume(h)
        }
        at::MODES_96B7 => {
            modes_96b7(h, r);
            r.resume(h)
        }
        at::MODES_96BF => {
            modes_96bf(h, r);
            r.resume(h)
        }
        at::LOST_LIFE_02 => {
            lost_life_02(h, r);
            r.resume(h)
        }
        at::MODES_9724 => {
            modes_9724(h, r);
            r.resume(h)
        }
        at::LOST_LIFE_03 => lost_life_03(h, r),
        at::MODES_977D => modes_977d(h, r),
        at::LOST_LIFE_04 => lost_life_04(h, r),
        at::MODES_978B => modes_978b(h, r),
        at::MODES_979D => modes_979d(h, r),
        at::MODES_97A8 => modes_97a8(h, r),
        at::MODES_97AA => modes_97aa(h, r),
        at::MODES_97B4 => modes_97b4(h, r),
        at::LOST_LIFE_05 => lost_life_05(h, r),
        at::MODES_97CA => modes_97ca(h, r),
        at::LOST_LIFE_06 => lost_life_06(h, r),
        at::MODES_97EA => modes_97ea(h, r),
        at::MODES_97F4 => modes_97f4(h, r),
        at::MODES_97F9 => modes_97f9(h, r),
        at::MODES_97FC => modes_97fc(h, r),
        at::MODES_9828 => modes_9828(h, r),
        at::MODES_9841 => modes_9841(h, r),
        at::MODES_9859 => {
            modes_9859(h, r);
            r.resume(h)
        }
        at::MODES_985B => {
            modes_985b(h, r);
            r.resume(h)
        }
        at::MODES_986C => {
            modes_986c(h, r);
            r.resume(h)
        }
        at::MODES_986E => {
            modes_986e(h, r);
            r.resume(h)
        }
        at::MODES_9879 => {
            modes_9879(h, r);
            r.resume(h)
        }
        at::MODES_987B => {
            modes_987b(h, r);
            r.resume(h)
        }
        at::LOST_LIFE_07 => lost_life_07(h, r),
        at::MODES_988B => modes_988b(h, r),
        at::MODES_9893 => modes_9893(h, r),
        at::MODES_98A6 => {
            modes_98a6(h, r);
            r.resume(h)
        }
        at::MODES_98B9 => {
            modes_98b9(h, r);
            r.resume(h)
        }
        at::MODES_98D0 => {
            modes_98d0(h, r);
            r.resume(h)
        }
        at::MODES_98D5 => {
            modes_98d5(h, r);
            r.resume(h)
        }
        at::MODES_98D6 => modes_98d6(h, r),
        at::LOST_LIFE_08 => lost_life_08(h, r),
        at::MODES_9901 => modes_9901(h, r),
        at::MODES_9912 => {
            modes_9912(h, r);
            r.resume(h)
        }
        at::MODES_9942 => {
            modes_9942(h, r);
            r.resume(h)
        }
        at::MODES_994D => {
            modes_994d(h, r);
            r.resume(h)
        }
        at::MODES_9977 => modes_9977(h, r),
        at::MODES_997F => modes_997f(h, r),
        at::MODES_999E => {
            modes_999e(h, r);
            r.resume(h)
        }
        at::MODES_99B8 => {
            modes_99b8(h, r);
            r.resume(h)
        }
        at::MODES_99C1 => {
            modes_99c1(h, r);
            r.resume(h)
        }
        at::MODES_99D0 => {
            modes_99d0(h, r);
            r.resume(h)
        }
        at::MODES_99D1 => {
            modes_99d1(h, r);
            r.resume(h)
        }
        at::MODES_99D5 => {
            modes_99d5(h, r);
            r.resume(h)
        }
        at::MODES_9A3C => {
            modes_9a3c(h, r);
            r.resume(h)
        }
        at::MODES_9A3E => {
            modes_9a3e(h, r);
            r.resume(h)
        }
        at::INIT_VIDEO_BUFFERS => init_video_buffers(h, r),
        at::MODES_9AF2 => modes_9af2(h, r),
        at::MODES_9B09 => modes_9b09(h, r),
        at::MODES_9B0B => modes_9b0b(h, r),
        at::MODES_9ED7 => modes_9ed7(h, r),
        at::MODES_9EEE => modes_9eee(h, r),
        at::MODES_9EF1 => modes_9ef1(h, r),
        at::MODES_9F0E => {
            modes_9f0e(h, r);
            r.resume(h)
        }
        at::MODES_9F16 => {
            modes_9f16(h, r);
            r.resume(h)
        }
        at::MODES_9F31 => {
            modes_9f31(h, r);
            r.resume(h)
        }
        at::MODES_9F36 => {
            modes_9f36(h, r);
            r.resume(h)
        }
        at::MODES_9F3E => {
            modes_9f3e(h, r);
            r.resume(h)
        }
        at::MODES_9F44 => modes_9f44(h, r),
        at::MODES_9F67 => {
            modes_9f67(h, r);
            r.resume(h)
        }
        at::MODES_9F69 => {
            modes_9f69(h, r);
            r.resume(h)
        }
        at::MODES_9F8B => {
            modes_9f8b(h, r);
            r.resume(h)
        }
        at::MODES_9F97 => {
            modes_9f97(h, r);
            r.resume(h)
        }
        at::MODES_9F9C => {
            modes_9f9c(h, r);
            r.resume(h)
        }
        at::MODES_9FB2 => {
            modes_9fb2(h, r);
            r.resume(h)
        }
        at::MODES_9FB8 => {
            modes_9fb8(h, r);
            r.resume(h)
        }
        at::MODES_9FDB => modes_9fdb(h, r),
        at::SCREEN_01 => screen_01(h, r),
        at::SCREEN_00 => screen_00(h, r),
        at::STAGE_CLEAR_0B => stage_clear_0b(h, r),
        at::MODES_A10F => modes_a10f(h, r),
        at::MODES_A111 => modes_a111(h, r),
        at::MODES_A11D => modes_a11d(h, r),
        at::MODES_A128 => modes_a128(h, r),
        at::MODES_A12D => modes_a12d(h, r),
        at::MODES_A13C => modes_a13c(h, r),
        at::MODES_A140 => modes_a140(h, r),
        at::MODES_A159 => {
            modes_a159(h, r);
            r.resume(h)
        }
        at::MODES_A15A => modes_a15a(h, r),
        at::MODES_A15F => modes_a15f(h, r),
        at::MODES_A175 => modes_a175(h, r),
        at::MODES_A17A => modes_a17a(h, r),
        at::MODES_A17F => modes_a17f(h, r),
        at::MODES_A195 => modes_a195(h, r),
        at::MODES_A19A => modes_a19a(h, r),
        at::MODES_A19F => modes_a19f(h, r),
        at::MODES_A1B2 => modes_a1b2(h, r),
        at::MODES_A1B7 => modes_a1b7(h, r),
        at::MODES_A1BC => modes_a1bc(h, r),
        at::MODES_A1CB => modes_a1cb(h, r),
        at::MODES_A1D0 => modes_a1d0(h, r),
        at::MODES_A1DB => modes_a1db(h, r),
        at::MODES_A1E0 => modes_a1e0(h, r),
        at::MODES_A1EB => modes_a1eb(h, r),
        at::MODES_A1ED => modes_a1ed(h, r),
        at::MODES_A1FF => modes_a1ff(h, r),
        at::MODES_A20A => modes_a20a(h, r),
        at::MODES_A20F => modes_a20f(h, r),
        at::MODES_A21A => {
            modes_a21a(h, r);
            r.resume(h)
        }
        at::MODES_A21C => {
            modes_a21c(h, r);
            r.resume(h)
        }
        at::MODES_A22A => {
            modes_a22a(h, r);
            r.resume(h)
        }
        at::MODES_A25F => {
            modes_a25f(h, r);
            r.resume(h)
        }
        at::MODES_A29B => {
            modes_a29b(h, r);
            r.resume(h)
        }
        at::MODES_A29F => {
            modes_a29f(h, r);
            r.resume(h)
        }
        at::MODES_A2A5 => {
            modes_a2a5(h, r);
            r.resume(h)
        }
        at::MODES_A2CC => {
            modes_a2cc(h, r);
            r.resume(h)
        }
        at::MODES_A2F3 => {
            modes_a2f3(h, r);
            r.resume(h)
        }
        at::MODES_A31A => {
            modes_a31a(h, r);
            r.resume(h)
        }
        at::MODES_A341 => {
            modes_a341(h, r);
            r.resume(h)
        }
        at::MODES_A372 => {
            modes_a372(h, r);
            r.resume(h)
        }
        at::MODES_A379 => {
            modes_a379(h, r);
            r.resume(h)
        }
        at::MODES_A38C => {
            modes_a38c(h, r);
            r.resume(h)
        }
        at::MODES_A39F => {
            modes_a39f(h, r);
            r.resume(h)
        }
        at::MODES_A3A1 => {
            modes_a3a1(h, r);
            r.resume(h)
        }
        at::MODES_A3AC => {
            modes_a3ac(h, r);
            r.resume(h)
        }
        at::MODES_A3AE => {
            modes_a3ae(h, r);
            r.resume(h)
        }
        at::MODES_A3BB => {
            modes_a3bb(h, r);
            r.resume(h)
        }
        at::MODES_A3BD => {
            modes_a3bd(h, r);
            r.resume(h)
        }
        at::MODES_A3CA => {
            modes_a3ca(h, r);
            r.resume(h)
        }
        at::MODES_A3CC => {
            modes_a3cc(h, r);
            r.resume(h)
        }
        at::MODES_A3D9 => {
            modes_a3d9(h, r);
            r.resume(h)
        }
        at::MODES_A3DB => {
            modes_a3db(h, r);
            r.resume(h)
        }
        at::MODES_A3E8 => {
            modes_a3e8(h, r);
            r.resume(h)
        }
        at::MODES_A3E9 => {
            modes_a3e9(h, r);
            r.resume(h)
        }
        at::MODES_A3ED => {
            modes_a3ed(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_09 => boss_defeat_09(h, r),
        at::STAGE_CLEAR_0A => stage_clear_0a(h, r),
        at::STAGE_CLEAR_08 => {
            stage_clear_08(h, r);
            r.resume(h)
        }
        at::MODES_A426 => {
            modes_a426(h, r);
            r.resume(h)
        }
        at::MODES_A439 => {
            modes_a439(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_09 => stage_clear_09(h, r),
        at::MODES_A44F => modes_a44f(h, r),
        at::STAGE_CLEAR_06 => stage_clear_06(h, r),
        at::MODES_A45F => {
            modes_a45f(h, r);
            r.resume(h)
        }
        at::MODES_A46B => {
            modes_a46b(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_08 => boss_defeat_08(h, r),
        at::BOSS_DEFEAT_00 => {
            boss_defeat_00(h, r);
            r.resume(h)
        }
        at::MODES_A484 => {
            modes_a484(h, r);
            r.resume(h)
        }
        at::MODES_A490 => {
            modes_a490(h, r);
            r.resume(h)
        }
        at::MODES_A494 => {
            modes_a494(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_01 => {
            boss_defeat_01(h, r);
            r.resume(h)
        }
        at::MODES_A4AC => {
            modes_a4ac(h, r);
            r.resume(h)
        }
        at::MODES_A4B8 => {
            modes_a4b8(h, r);
            r.resume(h)
        }
        at::MODES_A4BC => {
            modes_a4bc(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_03 => {
            boss_defeat_03(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_05 => {
            boss_defeat_05(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_04 => {
            boss_defeat_04(h, r);
            r.resume(h)
        }
        at::MODES_A4F4 => {
            modes_a4f4(h, r);
            r.resume(h)
        }
        at::MODES_A4FC => {
            modes_a4fc(h, r);
            r.resume(h)
        }
        at::MODES_A508 => {
            modes_a508(h, r);
            r.resume(h)
        }
        at::MODES_A50C => {
            modes_a50c(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_02 => {
            boss_defeat_02(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_07 => {
            boss_defeat_07(h, r);
            r.resume(h)
        }
        at::MODES_A53D => {
            modes_a53d(h, r);
            r.resume(h)
        }
        at::MODES_A547 => {
            modes_a547(h, r);
            r.resume(h)
        }
        at::MODES_A54B => {
            modes_a54b(h, r);
            r.resume(h)
        }
        at::BOSS_DEFEAT_06 => {
            boss_defeat_06(h, r);
            r.resume(h)
        }
        at::MODES_A570 => {
            modes_a570(h, r);
            r.resume(h)
        }
        at::MODES_A57A => {
            modes_a57a(h, r);
            r.resume(h)
        }
        at::MODES_A57E => {
            modes_a57e(h, r);
            r.resume(h)
        }
        at::MODES_A58F => {
            modes_a58f(h, r);
            r.resume(h)
        }
        at::MODES_A5BD => {
            modes_a5bd(h, r);
            r.resume(h)
        }
        at::MODES_A5DC => modes_a5dc(h, r),
        at::MODES_A5E7 => {
            modes_a5e7(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_00 => stage_clear_00(h, r),
        at::MODES_A601 => modes_a601(h, r),
        at::MODES_A614 => modes_a614(h, r),
        at::MODES_A622 => modes_a622(h, r),
        at::MODES_A625 => modes_a625(h, r),
        at::MODES_A62E => modes_a62e(h, r),
        at::MODES_A639 => {
            modes_a639(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_01 => stage_clear_01(h, r),
        at::MODES_A648 => modes_a648(h, r),
        at::MODES_A653 => {
            modes_a653(h, r);
            r.resume(h)
        }
        at::MODES_A668 => {
            modes_a668(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_10 => stage_clear_10(h, r),
        at::MODES_A66C => modes_a66c(h, r),
        at::MODES_A67A => modes_a67a(h, r),
        at::MODES_A691 => modes_a691(h, r),
        at::MODES_A69E => {
            modes_a69e(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_05 => stage_clear_05(h, r),
        at::MODES_A6A4 => modes_a6a4(h, r),
        at::MODES_A6B2 => modes_a6b2(h, r),
        at::MODES_A6C9 => {
            modes_a6c9(h, r);
            r.resume(h)
        }
        at::MODES_A6CB => {
            modes_a6cb(h, r);
            r.resume(h)
        }
        at::MODES_A6E8 => {
            modes_a6e8(h, r);
            r.resume(h)
        }
        at::MODES_A6F7 => {
            modes_a6f7(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_12 => stage_clear_12(h, r),
        at::STAGE_CLEAR_13 => stage_clear_13(h, r),
        at::MODES_A705 => {
            modes_a705(h, r);
            r.resume(h)
        }
        at::MODES_A70C => {
            modes_a70c(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_02 => stage_clear_02(h, r),
        at::MODES_A716 => modes_a716(h, r),
        at::MODES_A724 => modes_a724(h, r),
        at::MODES_A73B => modes_a73b(h, r),
        at::MODES_A76F => modes_a76f(h, r),
        at::MODES_A772 => modes_a772(h, r),
        at::STAGE_CLEAR_07 => stage_clear_07(h, r),
        at::MODES_A788 => modes_a788(h, r),
        at::MODES_A793 => modes_a793(h, r),
        at::MODES_A7A1 => {
            modes_a7a1(h, r);
            r.resume(h)
        }
        at::MODES_A7B8 => {
            modes_a7b8(h, r);
            r.resume(h)
        }
        at::MODES_A7BA => {
            modes_a7ba(h, r);
            r.resume(h)
        }
        at::MODES_A7C3 => {
            modes_a7c3(h, r);
            r.resume(h)
        }
        at::MODES_A7C5 => {
            modes_a7c5(h, r);
            r.resume(h)
        }
        at::MODES_A7CE => {
            modes_a7ce(h, r);
            r.resume(h)
        }
        at::MODES_A7D0 => {
            modes_a7d0(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_0D => stage_clear_0d(h, r),
        at::MODES_A7DC => {
            modes_a7dc(h, r);
            r.resume(h)
        }
        at::MODES_A7E8 => modes_a7e8(h, r),
        at::MODES_A7EC => modes_a7ec(h, r),
        at::MODES_A7F4 => modes_a7f4(h, r),
        at::MODES_A7F8 => modes_a7f8(h, r),
        at::MODES_A802 => modes_a802(h, r),
        at::MODES_A808 => {
            modes_a808(h, r);
            r.resume(h)
        }
        at::MODES_A811 => {
            modes_a811(h, r);
            r.resume(h)
        }
        at::MODES_A815 => {
            modes_a815(h, r);
            r.resume(h)
        }
        at::STAGE_CLEAR_11 => {
            stage_clear_11(h, r);
            r.resume(h)
        }
        at::MODES_A82F => {
            modes_a82f(h, r);
            r.resume(h)
        }
        at::MODES_A83D => modes_a83d(h, r),
        at::MODES_A860 => modes_a860(h, r),
        at::MODES_A867 => modes_a867(h, r),
        at::MODES_A88A => {
            modes_a88a(h, r);
            r.resume(h)
        }
        at::MODES_A890 => {
            modes_a890(h, r);
            r.resume(h)
        }
        at::CONTINUE_00 => continue_00(h, r),
        at::MODES_A8E3 => modes_a8e3(h, r),
        at::MODES_A8EE => {
            modes_a8ee(h, r);
            r.resume(h)
        }
        at::MODES_A927 => {
            modes_a927(h, r);
            r.resume(h)
        }
        at::MODES_A92A => {
            modes_a92a(h, r);
            r.resume(h)
        }
        at::MODES_A939 => {
            modes_a939(h, r);
            r.resume(h)
        }
        at::MODES_A95A => {
            modes_a95a(h, r);
            r.resume(h)
        }
        at::MODES_A99E => {
            modes_a99e(h, r);
            r.resume(h)
        }
        at::MODES_A9B5 => {
            modes_a9b5(h, r);
            r.resume(h)
        }
        at::MODES_A9B8 => {
            modes_a9b8(h, r);
            r.resume(h)
        }
        at::MODES_A9C4 => {
            modes_a9c4(h, r);
            r.resume(h)
        }
        at::MODES_A9D6 => {
            modes_a9d6(h, r);
            r.resume(h)
        }
        at::MODES_A9D7 => {
            modes_a9d7(h, r);
            r.resume(h)
        }
        at::MODES_A9E3 => {
            modes_a9e3(h, r);
            r.resume(h)
        }
        at::MODES_A9F3 => {
            modes_a9f3(h, r);
            r.resume(h)
        }
        at::MODES_A9FB => {
            modes_a9fb(h, r);
            r.resume(h)
        }
        at::MODES_AA89 => {
            modes_aa89(h, r);
            r.resume(h)
        }
        at::MODES_AB0E => {
            modes_ab0e(h, r);
            r.resume(h)
        }
        at::MODES_ACD3 => modes_acd3(h, r),
        at::MODES_ACE4 => modes_ace4(h, r),
        at::MODES_ACE9 => modes_ace9(h, r),
        at::MODES_AD6F => {
            modes_ad6f(h, r);
            r.resume(h)
        }
        at::MODES_AD71 => {
            modes_ad71(h, r);
            r.resume(h)
        }
        at::MODES_AD88 => {
            modes_ad88(h, r);
            r.resume(h)
        }
        at::MODES_BCAC => {
            modes_bcac(h, r);
            r.resume(h)
        }
        at::FLOW_SERVICE_09 => flow_service_09(h, r),
        at::PASSWORD_01 => password_01(h, r),
        at::PASSWORD_02 => password_02(h, r),
        at::PASSWORD_03 => password_03(h, r),
        at::PASSWORD_00 => password_00(h, r),
        at::MODES_BCD0 => modes_bcd0(h, r),
        at::FLOW_SERVICE_0A => flow_service_0a(h, r),
        at::FLOW_SERVICE_0B => flow_service_0b(h, r),
        at::TITLE_02 => title_02(h, r),
        at::MODES_BDC7 => modes_bdc7(h, r),
        at::MODES_BDCA => modes_bdca(h, r),
        at::MODES_BDCD => modes_bdcd(h, r),
        at::MODES_BDD0 => modes_bdd0(h, r),
        at::TITLE_01 => title_01(h, r),
        at::MODES_BE0F => {
            modes_be0f(h, r);
            r.resume(h)
        }
        at::MODES_BE13 => {
            modes_be13(h, r);
            r.resume(h)
        }
        at::MODES_BE26 => {
            modes_be26(h, r);
            r.resume(h)
        }
        _ => at::NOWHERE,
    }
}

// Listing: pair 0, 8310
pub(super) fn modes_8310(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x07;
    modes_8312(h, r);
}

// Listing: pair 0, 8312
pub(super) fn modes_8312(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::FLOW_VALUES, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP + 8, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[OBJ_TYPE] = 0x00;
        r.a = r.nz(h.ram[HEALTH]);
        if !r.negative {
            modes_832a(h, r);
            return;
        }
        r.a = r.nz(0x30);
        h.ram[OBJ_TYPE] = r.a;
        modes_832a(h, r);
        return;
    }
}

// Listing: pair 0, 832A
pub(super) fn modes_832a(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 832B
pub(super) fn modes_832b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_8333(h, r);
    }
    r.add(!0x21);
    modes_8333(h, r)
}

// Listing: pair 0, 8333
pub(super) fn modes_8333(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.y = 0x00;
    modes_8338(h, r)
}

// Listing: pair 0, 8338
pub(super) fn modes_8338(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::STAGE_PALETTE_4, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP + 28, r.y)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.y.wrapping_add(1);
        r.compare(r.y, 0x04);
        if !r.zero {
            continue;
        }
        r.a = h.ram[PALETTE_BACKUP + 31];
        h.ram[BACKDROP_COLOR] = r.a;
        return at::COMMON_D5A9;
    }
}

// Listing: pair 0, 834D
pub(super) fn modes_834d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_8355(h, r);
    }
    r.add(!0x21);
    modes_8355(h, r)
}

// Listing: pair 0, 8355
pub(super) fn modes_8355(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.y = 0x00;
    modes_835a(h, r)
}

// Listing: pair 0, 835A
pub(super) fn modes_835a(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::STAGE_PALETTE_3, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP + 24, r.y)] = r.a;
        r.a = h.table(tables::STAGE_PALETTE_2, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP + 20, r.y)] = r.a;
        r.a = h.table(tables::STAGE_PALETTE_1, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP + 16, r.y)] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.y.wrapping_add(1);
        r.compare(r.y, 0x04);
        if !r.zero {
            continue;
        }
        r.a = h.ram[PALETTE_BACKUP + 19];
        h.ram[BACKDROP_COLOR] = r.a;
        return at::COMMON_D5A9;
    }
}

// Listing: pair 0, 837B
pub(super) fn modes_837b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[STAGE_EXIT]);
    if r.zero {
        return r.resume(h);
    }
    r.a = h.ram[STAGE_INDEX];
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::STAGE_HOOKS, r.x as u16);
    h.ram[HANDLER_PTR] = r.a;
    r.a = r.nz(h.table(tables::STAGE_HOOKS, r.x as u16 + 1));
    h.ram[HANDLER_PTR + 1] = r.a;
    h.ptr(HANDLER_PTR)
}

// Listing: pair 0, 8393
pub(super) fn stage_hooks_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(0x17);
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::MODES_839A);
    at::COMMON_D45E
}

// Listing: pair 0, 839A
pub(super) fn modes_839a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x57;
    h.ram[CHR_BANKS + 4] = 0x17;
    h.ram[CHR_DIRTY] = 0x80;
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x40;
    h.ram[OBJ_XLO + r.x as usize] = 0xc0;
    h.ram[OBJ_XHI + r.x as usize] = 0xff;
    r.a = 0x00;
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_YHI + r.x as usize] = r.a;
    h.ram[TICK_OFF] = r.a;
    h.ram[HALF_SECONDS] = r.a;
    h.ram[HALF_SECOND] = r.a;
    modes_87e8(h, r)
}

// Listing: pair 0, 83E5
pub(super) fn modes_83e5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_83E8);
    at::COMMON_D45E
}

// Listing: pair 0, 83E8
pub(super) fn modes_83e8(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJ_TYPE + r.x as usize] = 0x35;
    h.ram[OBJ_POSE + r.x as usize] = 0x01;
    r.a = h.ram[OBJ_XLO];
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    h.ram[OBJ_XHI + r.x as usize] = 0x04;
    r.a = r.nz(h.ram[CAMERA_YLO]);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::MODES_8408);
    at::MODES_87E8
}

// Listing: pair 0, 8408
pub(super) fn modes_8408(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a | 0x80;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    h.ram[CHR_BANKS + 5] = 0xf3;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
    h.ram[OBJ_STATE + r.x as usize] = r.a;
}

// Listing: pair 0, 8432
pub(super) fn modes_8432(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x03;
    modes_8434(h, r);
}

// Listing: pair 0, 8434
pub(super) fn modes_8434(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[short(TIMER_DIGITS, r.x)];
        h.ram[TIME_BONUS + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, 843D
pub(super) fn modes_843d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[STAGE_INDEX];
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::STAGE_SETUP, r.x as u16);
    h.ram[HANDLER_PTR] = r.a;
    r.a = h.table(tables::STAGE_SETUP, r.x as u16 + 1);
    h.ram[HANDLER_PTR + 1] = r.a;
    r.a = r.nz(h.ram[STAGE_PREPARED]);
    if r.negative {
        return modes_8454(h, r);
    }
    modes_8432(h, r);
    modes_8454(h, r)
}

// Listing: pair 0, 8454
pub(super) fn modes_8454(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CAMERA_YLO] = 0x00;
    h.ram[STAGE_CLOCK_SECONDS] = 0x2c;
    h.ram[STAGE_CLOCK_SECONDS + 1] = 0x01;
    h.ram[STAGE_CLOCK] = 0x3c;
    r.a = r.nz(0x80);
    h.ram[STAGE_PREPARED] = r.a;
    h.ptr(HANDLER_PTR)
}

// Listing: pair 0, 8482
pub(super) fn stage_setup_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_865c(h, r);
    r.x = 0x17;
    h.ram[OBJECT_SLOT] = r.x;
    r.y = r.nz(0x1e);
    r.save_return(h, at::MODES_848E);
    at::MODES_87F9
}

// Listing: pair 0, 848E
pub(super) fn modes_848e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_8491);
    at::MODES_87E8
}

// Listing: pair 0, 8491
pub(super) fn modes_8491(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = h.ram[OBJECT_SLOT].wrapping_sub(1);
    r.x = h.ram[OBJECT_SLOT];
    r.y = r.nz(0x1d);
    r.save_return(h, at::MODES_849A);
    at::MODES_87F9
}

// Listing: pair 0, 849A
pub(super) fn modes_849a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_849D);
    at::MODES_87E8
}

// Listing: pair 0, 849D
pub(super) fn modes_849d(h: &mut Hardware, r: &mut Locals) {
    h.ram[BOSS_WORK + 5] = 0x28;
    h.ram[BOSS_WORK + 6] = 0x01;
    h.ram[CHR_BANKS] = 0x3a;
    h.ram[CHR_BANKS + 1] = 0x3c;
    h.ram[CHR_DIRTY] = 0x80;
    h.ram[BOSS_PART] = 0x01;
    h.ram[BOSS_TIME] = 0x23;
    h.ram[BOSS_MOVING] = 0x2e;
    h.ram[BOSS_WAITING] = 0x02;
    h.ram[HUD_HIDDEN] = 0x00;
    h.ram[TIMER_DIGITS] = 0x00;
    h.ram[TIMER_DIGITS + 2] = 0x00;
    h.ram[TIMER_DIGITS + 1] = 0x03;
    r.a = r.nz(0x3c);
    h.ram[TIMER_DIVIDER] = r.a;
}

// Listing: pair 0, 84DC
pub(super) fn stage_setup_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_865c(h, r);
    r.y = 0x1a;
    h.ram[WORK61] = r.y;
    r.x = 0x17;
    h.ram[OBJECT_SLOT] = r.x;
    modes_84e7(h, r)
}

// Listing: pair 0, 84E7
pub(super) fn modes_84e7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    r.save_return(h, at::MODES_84EC);
    at::MODES_87F9
}

// Listing: pair 0, 84EC
pub(super) fn modes_84ec(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_84EF);
    at::MODES_87E8
}

// Listing: pair 0, 84EF
pub(super) fn modes_84ef(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = h.ram[OBJECT_SLOT].wrapping_sub(1);
    h.ram[WORK61] = h.ram[WORK61].wrapping_add(1);
    r.y = h.ram[WORK61];
    r.compare(r.y, 0x1d);
    if !r.zero {
        return at::MODES_84E7;
    }
    h.ram[CHR_BANKS + 4] = 0x1e;
    h.ram[CHR_BANKS] = 0x30;
    h.ram[CHR_BANKS + 1] = 0x32;
    r.a = 0x80;
    h.ram[CHR_DIRTY] = r.a;
    r.x = 0x04;
    h.ram[OBJ_POSE + 21] = r.x;
    r.x = r.x.wrapping_add(1);
    h.ram[OBJ_POSE + 22] = r.x;
    r.x = r.x.wrapping_add(1);
    h.ram[OBJ_POSE + 23] = r.x;
    h.ram[BOSS_WORK + 3] = 0x00;
    h.ram[BOSS_WORK + 4] = 0x55;
    h.ram[OBJ_STATE + 23] = 0x0c;
    h.ram[OBJ_STATE + 22] = 0x06;
    h.ram[OBJ_STATE + 21] = 0x00;
    r.a = h.ram[HEALTH + 23];
    h.ram[BOSS_WORK] = r.a;
    r.a = r.nz(0x05);
    h.ram[COLLISION_FLAGS + 21] = r.a;
    h.ram[COLLISION_FLAGS + 22] = r.a;
    h.ram[COLLISION_FLAGS + 23] = r.a;
    r.resume(h)
}

// Listing: pair 0, 8545
pub(super) fn stage_setup_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_865c(h, r);
    r.y = 0x15;
    h.ram[WORK61] = r.y;
    r.x = 0x17;
    h.ram[OBJECT_SLOT] = r.x;
    modes_8550(h, r)
}

// Listing: pair 0, 8550
pub(super) fn modes_8550(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    r.save_return(h, at::MODES_8555);
    at::MODES_87F9
}

// Listing: pair 0, 8555
pub(super) fn modes_8555(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_8558);
    at::MODES_87E8
}

// Listing: pair 0, 8558
pub(super) fn modes_8558(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = h.ram[OBJECT_SLOT].wrapping_sub(1);
    h.ram[WORK61] = h.ram[WORK61].wrapping_add(1);
    r.y = h.ram[WORK61];
    r.compare(r.y, 0x1a);
    if !r.zero {
        return at::MODES_8550;
    }
    h.ram[VELOCITY_X + 23] = 0xff;
    h.ram[VELOCITY_Y + 22] = 0xff;
    h.ram[OBJ_ACTIVE + 22] = 0x40;
    h.ram[OBJ_ACTIVE + 23] = 0x40;
    h.ram[CHR_BANKS + 4] = 0x14;
    h.ram[CHR_BANKS + 5] = 0x15;
    h.ram[CHR_BANKS] = 0x2c;
    h.ram[CHR_BANKS + 1] = 0x2e;
    h.ram[CHR_DIRTY] = 0x80;
    h.ram[OBJ_STATE + 23] = 0x80;
    h.ram[OBJ_POSE + 22] = 0x02;
    h.ram[BOSS_WORK + 7] = 0x80;
    h.ram[BOSS_WORK + 2] = 0xb4;
    h.ram[OBJ_STATE + 19] = 0x50;
    r.a = r.nz(h.ram[BOSS_ACTIVE]);
    if !(r.negative) {
        return r.resume(h);
    }
    r.a = r.nz(0x04);
    h.ram[BOSS_WORK + 5] = r.a;
    r.resume(h)
}

// Listing: pair 0, 85AE
pub(super) fn stage_setup_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_865c(h, r);
    r.y = 0x12;
    h.ram[WORK61] = r.y;
    r.x = 0x17;
    h.ram[OBJECT_SLOT] = r.x;
    modes_85b9(h, r)
}

// Listing: pair 0, 85B9
pub(super) fn modes_85b9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    r.save_return(h, at::MODES_85BE);
    at::MODES_87F9
}

// Listing: pair 0, 85BE
pub(super) fn modes_85be(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::STAGE_SETUP_05_STATE, (r.y as u16).wrapping_sub(11));
    h.ram[OBJ_STATE + r.x as usize] = r.a;
    r.a = h.table(tables::STAGE_SETUP_05_STATE, (r.y as u16).wrapping_sub(8));
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    r.a = r.nz(0x3c);
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    r.save_return(h, at::MODES_85D2);
    at::MODES_87E8
}

// Listing: pair 0, 85D2
pub(super) fn modes_85d2(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[HEALTH + r.x as usize];
    h.ram[PREVIOUS_HEALTH + r.x as usize] = r.a;
    h.ram[OBJECT_SLOT] = h.ram[OBJECT_SLOT].wrapping_sub(1);
    h.ram[WORK61] = h.ram[WORK61].wrapping_add(1);
    r.y = h.ram[WORK61];
    r.compare(r.y, 0x15);
    if !r.zero {
        return at::MODES_85B9;
    }
    r.a = 0x00;
    h.ram[HALF_SECONDS] = r.a;
    h.ram[TICK_OFF] = r.a;
    h.ram[SCROLL_Y] = r.a;
    h.ram[CAMERA_YLO] = r.a;
    h.ram[CAMERA_YHI] = r.a;
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    r.save_return(h, at::MODES_85F9);
    at::MODES_83E5
}

// Listing: pair 0, 85F9
pub(super) fn modes_85f9(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + r.x as usize] = 0x40;
    h.ram[OBJ_XLO + r.x as usize] = 0x08;
    h.ram[OBJ_XHI + r.x as usize] = 0x00;
    h.ram[OBJ_POSE + r.x as usize] = 0x02;
    h.ram[OBJ_TYPE + r.x as usize] = 0x67;
    h.ram[COLLISION_FLAGS + r.x as usize] = 0x01;
    h.ram[CHR_BANKS + 4] = 0xef;
    h.ram[CHR_BANKS + 5] = 0xf1;
    h.ram[CHR_BANKS] = 0x34;
    h.ram[CHR_BANKS + 1] = 0x36;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = r.nz(h.ram[BOSS_ACTIVE]);
    if !(r.negative) {
        return;
    }
    r.a = h.ram[RANDOM_SEED];
    r.a = r.a & 0x03;
    r.y = r.a;
    r.a = h.table(tables::STAGE_SETUP_05_STATE, r.y as u16);
    h.ram[HEALTH + 21] = r.a;
    r.a = h.table(tables::STAGE_SETUP_05_STATE, r.y as u16 + 1);
    h.ram[HEALTH + 22] = r.a;
    r.a = r.nz(h.table(tables::STAGE_SETUP_05_STATE, r.y as u16 + 2));
    h.ram[HEALTH + 23] = r.a;
}

// Listing: pair 0, 865C
pub(super) fn modes_865c(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    r.x = 0x07;
    modes_8660(h, r);
}

// Listing: pair 0, 8660
pub(super) fn modes_8660(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[BOSS_WORK + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.x = 0x0f;
        modes_8668(h, r);
        return;
    }
}

// Listing: pair 0, 8668
pub(super) fn modes_8668(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[BOSS_PHASE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        h.ram[DEFEAT_CAUSE] = r.a;
        h.ram[ATTACKER] = r.a;
        return;
    }
}

// Listing: pair 0, 8675
pub(super) fn stage_setup_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_865c(h, r);
    r.y = 0x0d;
    h.ram[WORK61] = r.y;
    r.x = 0x17;
    h.ram[OBJECT_SLOT] = r.x;
    modes_8680(h, r)
}

// Listing: pair 0, 8680
pub(super) fn modes_8680(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(h.ram[OBJECT_SLOT]);
    r.save_return(h, at::MODES_8685);
    at::MODES_87F9
}

// Listing: pair 0, 8685
pub(super) fn modes_8685(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x04);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.save_return(h, at::MODES_868D);
    at::MODES_87E8
}

// Listing: pair 0, 868D
pub(super) fn modes_868d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BOSS_ACTIVE];
    if r.a < 128 {
        return modes_869d(h, r);
    }
    r.x = h.ram[OBJECT_SLOT];
    r.a = h.ram[HEALTH + r.x as usize];
    r.carry = false;
    r.add(0x08);
    h.ram[HEALTH + r.x as usize] = r.a;
    modes_869d(h, r)
}

// Listing: pair 0, 869D
pub(super) fn modes_869d(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = h.ram[OBJECT_SLOT].wrapping_sub(1);
    h.ram[WORK61] = h.ram[WORK61].wrapping_add(1);
    r.y = h.ram[WORK61];
    r.compare(r.y, 0x12);
    if !r.zero {
        return at::MODES_8680;
    }
    h.ram[HALF_SECONDS] = 0x00;
    h.ram[CHR_BANKS] = 0x38;
    r.a = 0x80;
    h.ram[CHR_DIRTY] = r.a;
    h.ram[TICK_OFF] = r.a;
    r.x = 0x18;
    h.ram[CAMERA_YLO] = r.x;
    r.x = r.x.wrapping_sub(1);
    h.ram[SCROLL_Y] = r.x;
    r.y = 0x03;
    modes_86c3(h, r);
    r.resume(h)
}

// Listing: pair 0, 86C3
pub(super) fn modes_86c3(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::STAGE_PALETTE_4, r.y as u16 + 20);
        h.ram[PALETTE_BUFFER + r.y as usize] = r.a;
        h.ram[indexed(PALETTE_BACKUP, r.y)] = r.a;
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, 86D0
pub(super) fn stage_setup_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x17;
    r.y = r.nz(0x04);
    modes_86d4(h, r)
}

// Listing: pair 0, 86D4
pub(super) fn modes_86d4(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[WORK61] = r.y;
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::MODES_86DB);
    at::MODES_87F9
}

// Listing: pair 0, 86DB
pub(super) fn modes_86db(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[WORK61];
    r.carry = true;
    r.add(!0x04);
    h.ram[OBJ_TIMER + r.x as usize] = r.a;
    r.a = r.nz(r.a & 0x01);
    h.ram[OBJ_POSE + r.x as usize] = r.a;
    r.save_return(h, at::MODES_86EB);
    at::MODES_87E8
}

// Listing: pair 0, 86EB
pub(super) fn modes_86eb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    if h.ram[BOSS_ACTIVE] < 128 {
        return modes_86fb(h, r);
    }
    r.a = h.ram[HEALTH + r.x as usize];
    r.carry = false;
    r.add(0x18);
    h.ram[HEALTH + r.x as usize] = r.a;
    modes_86fb(h, r)
}

// Listing: pair 0, 86FB
pub(super) fn modes_86fb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[WORK61];
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    r.a = r.a | h.table(tables::STAGE_SETUP_02_FLAGS, (r.y as u16).wrapping_sub(4));
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.x = r.x.wrapping_sub(1);
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, 0x08);
    if !r.zero {
        return at::MODES_86D4;
    }
    h.ram[CHR_BANKS + 4] = 0xd7;
    r.a = r.nz(0xd9);
    h.ram[CHR_BANKS + 5] = r.a;
    r.resume(h)
}

// Listing: pair 0, 871D
pub(super) fn stage_setup_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x08;
    r.x = r.nz(0x17);
    modes_8721(h, r)
}

// Listing: pair 0, 8721
pub(super) fn modes_8721(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[OBJECT_SLOT] = r.x;
    h.ram[WORK61] = r.y;
    r.save_return(h, at::MODES_8728);
    at::MODES_87F9
}

// Listing: pair 0, 8728
pub(super) fn modes_8728(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_872B);
    at::MODES_87E8
}

// Listing: pair 0, 872B
pub(super) fn modes_872b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[OBJECT_SLOT];
    r.x = r.x.wrapping_sub(1);
    r.y = h.ram[WORK61];
    r.y = r.y.wrapping_add(1);
    r.compare(r.y, 0x0b);
    if !r.zero {
        return at::MODES_8721;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + 22];
    r.a = r.a | 0x80;
    h.ram[OBJ_RENDER_FLAGS + 22] = r.a;
    h.ram[OBJ_STATE + 23] = 0x01;
    h.ram[OBJ_STATE + 22] = 0x05;
    h.ram[OBJ_PHASE + 22] = 0x02;
    h.ram[OBJ_TIMER + 22] = 0x0c;
    h.ram[OBJ_TIMER + 23] = 0x0c;
    h.ram[OBJ_DELAY + 23] = 0x78;
    h.ram[OBJ_DELAY + 22] = 0xf0;
    h.ram[CHR_BANKS] = 0x18;
    r.a = 0x80;
    h.ram[CHR_DIRTY] = r.a;
    if h.ram[BOSS_ACTIVE] >= 128 {
        r.a = r.nz(0xfe);
        h.ram[VELOCITY_X + 21] = r.a;
        h.ram[VELOCITY_Y + 21] = r.a;
        return r.resume(h);
    }
    r.a = r.nz(0xff);
    h.ram[VELOCITY_X + 21] = r.a;
    h.ram[VELOCITY_Y + 21] = r.a;
    r.resume(h)
}

// Listing: pair 0, 877F
pub(super) fn stage_setup_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x03;
    r.x = r.nz(0x17);
    modes_8783(h, r)
}

// Listing: pair 0, 8783
pub(super) fn modes_8783(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_8786);
    at::MODES_87F9
}

// Listing: pair 0, 8786
pub(super) fn modes_8786(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[HEALTH + r.x as usize] = 0x7f;
    r.a = 0x02;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    r.x = r.x.wrapping_sub(1);
    r.y = r.nz(r.y.wrapping_sub(1));
    if !r.negative {
        return at::MODES_8783;
    }
    r.a = 0x00;
    h.ram[HALF_SECONDS] = r.a;
    h.ram[HALF_SECOND] = r.a;
    h.ram[OBJ_TIMER + 23] = r.a;
    if h.ram[BOSS_ACTIVE] < 128 {
        return modes_87a8(h, r);
    }
    r.a = 0x4a;
    if r.a != 0 {
        return modes_87aa(h, r);
    }
    modes_87a8(h, r)
}

// Listing: pair 0, 87A8
pub(super) fn modes_87a8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x32;
    modes_87aa(h, r)
}

// Listing: pair 0, 87AA
pub(super) fn modes_87aa(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BOSS_WORK] = r.a;
    h.ram[BOSS_WORK + 1] = 0x3c;
    h.ram[BOSS_WORK + 2] = 0x02;
    h.ram[CHR_BANKS + 4] = 0xb5;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = 0x00;
    h.ram[TICK_OFF] = r.a;
    r.x = 0x03;
    modes_87c8(h, r)
}

// Listing: pair 0, 87C8
pub(super) fn modes_87c8(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::STAGE_SETUP_00_PALETTE, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.a = h.table(tables::STAGE_SETUP_00_PALETTE, r.x as u16 + 4);
        h.ram[indexed(PALETTE_BACKUP + 4, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.a = h.ram[PALETTE_BACKUP + 3];
        h.ram[BACKDROP_COLOR] = r.a;
        return at::COMMON_D5A9;
    }
}

// Listing: pair 0, 87E8
pub(super) fn modes_87e8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SKIP_ENEMIES];
    r.push(h, r.a);
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::MODES_87F4);
    at::COMMON_D2AF
}

// Listing: pair 0, 87F4
pub(super) fn modes_87f4(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SKIP_ENEMIES] = r.a;
    r.resume(h)
}

// Listing: pair 0, 87F9
pub(super) fn modes_87f9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_87FC);
    at::COMMON_D45E
}

// Listing: pair 0, 87FC
pub(super) fn modes_87fc(h: &mut Hardware, r: &mut Locals) {
    r.a = h.table(tables::FLOW_X, r.y as u16);
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.table(tables::FLOW_Y, r.y as u16);
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    r.a = h.table(tables::FLOW_TYPE, r.y as u16);
    h.ram[OBJ_TYPE + r.x as usize] = r.a;
    r.a = r.nz(0x00);
    h.ram[OBJ_VARIANT + r.x as usize] = r.a;
}

// Listing: pair 0, 88BB
pub(super) fn no_scroll_effect(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 88BC
pub(super) fn scroll_effects_02(h: &mut Hardware, r: &mut Locals) {
    h.ram[CHR_BANKS] = 0x04;
    r.a = 0x06;
    h.ram[CHR_BANKS + 1] = r.a;
    modes_89b1(h, r);
}

// Listing: pair 0, 88F2
pub(super) fn scroll_effects_03(h: &mut Hardware, r: &mut Locals) {
    r.a = r.a & 0x0e;
    r.a = r.right(r.a, false);
    h.ram[WORK5F] = r.a;
    r.a = h.ram[SCROLL_Y];
    r.a = r.a & 0x07;
    r.y = r.a;
    r.a = h.table(tables::POSE_FRAMES, r.y as u16);
    r.a = r.a | h.ram[WORK5F];
    r.x = r.a;
    r.a = h.table(tables::SCROLL_EFFECTS_09_TILE_BANKS_2, r.x as u16);
    h.ram[CHR_BANKS + 1] = r.a;
    modes_89b1(h, r);
}

// Listing: pair 0, 8905
pub(super) fn scroll_effects_10(h: &mut Hardware, r: &mut Locals) {
    if h.ram[BOSS_ACTIVE] < 128 {
        modes_891d(h, r);
        return;
    }
    r.a = h.ram[STAGE_EXIT];
    if r.a == 0x01 {
        if h.ram[GRAVITY] >= 128 {
            modes_8945(h, r);
            return;
        }
        r.a = h.ram[CAMERA_Y_FRACTION];
        r.a = r.nz(r.a ^ 0x80);
        h.ram[CAMERA_Y_FRACTION] = r.a;
        if r.negative {
            modes_896b(h, r);
            return;
        }
        modes_8933(h, r);
        return;
    }
    if h.ram[JUMP_TIME] != 0 {
        modes_896b(h, r);
        return;
    }
    r.a = r.nz(h.ram[GRAVITY]);
    if r.negative {
        modes_894f(h, r);
        return;
    }
    if !r.negative {
        modes_8933(h, r);
        return;
    }
    modes_891d(h, r);
}

// Listing: pair 0, 891D
pub(super) fn modes_891d(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[SCREEN_X] = r.a;
    modes_8945(h, r);
}

// Listing: pair 0, 8933
pub(super) fn modes_8933(h: &mut Hardware, r: &mut Locals) {
    h.ram[CAMERA_YLO] = h.ram[CAMERA_YLO].wrapping_sub(1);
    r.a = 0x02;
    h.ram[SCREEN_X] = r.a;
    r.y = h.ram[CAMERA_YLO];
    if r.y != 0xff {
        modes_895f(h, r);
        return;
    }
    r.y = 0xef;
    if r.y != 0 {
        modes_895f(h, r);
        return;
    }
    modes_8945(h, r);
}

// Listing: pair 0, 8945
pub(super) fn modes_8945(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CAMERA_Y_FRACTION];
    r.a = r.nz(r.a ^ 0x80);
    h.ram[CAMERA_Y_FRACTION] = r.a;
    if r.negative {
        modes_896b(h, r);
        return;
    }
    modes_894f(h, r);
}

// Listing: pair 0, 894F
pub(super) fn modes_894f(h: &mut Hardware, r: &mut Locals) {
    h.ram[CAMERA_YLO] = h.ram[CAMERA_YLO].wrapping_add(1);
    r.a = 0x01;
    h.ram[SCREEN_X] = r.a;
    r.y = h.ram[CAMERA_YLO];
    if r.y != 0xf0 {
        modes_895f(h, r);
        return;
    }
    r.y = 0x00;
    modes_895f(h, r);
}

// Listing: pair 0, 895F
pub(super) fn modes_895f(h: &mut Hardware, r: &mut Locals) {
    h.ram[CAMERA_YLO] = r.y;
    r.y = r.y.wrapping_sub(1);
    if r.y != 0xff {
        modes_8969(h, r);
        return;
    }
    r.y = 0xef;
    modes_8969(h, r);
}

// Listing: pair 0, 8969
pub(super) fn modes_8969(h: &mut Hardware, r: &mut Locals) {
    h.ram[SCROLL_Y] = r.y;
    modes_896b(h, r);
}

// Listing: pair 0, 896B
pub(super) fn modes_896b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SCROLL_X];
    scroll_effects_04(h, r);
}

// Listing: pair 0, 896D
pub(super) fn scroll_effects_04(h: &mut Hardware, r: &mut Locals) {
    r.a = r.a & 0x0e;
    r.a = r.right(r.a, false);
    h.ram[WORK5F] = r.a;
    r.a = h.ram[SCROLL_Y];
    r.a = r.a & 0x07;
    r.y = r.a;
    r.a = h.table(tables::POSE_FRAMES, r.y as u16);
    r.a = r.a | h.ram[WORK5F];
    r.x = r.a;
    r.a = h.table(tables::SCROLL_EFFECTS_09_TILE_BANKS, r.x as u16);
    h.ram[CHR_BANKS + 1] = r.a;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
}

// Listing: pair 0, 8980
pub(super) fn scroll_effects_09(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PATH_DIRECTION];
    r.a = r.a & 0x0f;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    h.ram[WORK5F] = r.a;
    r.a = h.ram[PATH_X];
    r.a = r.a & 0x0f;
    r.a = r.a | h.ram[WORK5F];
    r.x = r.a;
    r.a = h.table(tables::SCROLL_EFFECTS_09_TILE_BANKS_3, r.x as u16);
    h.ram[CHR_BANKS + 1] = r.a;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
}

// Listing: pair 0, 89B1
pub(super) fn modes_89b1(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
}

// Listing: pair 0, 8BF9
pub(super) fn modes_8bf9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_XLO];
    r.carry = false;
    r.add(0x04);
    h.ram[TARGET_LEFT] = r.a;
    r.a = h.ram[OBJ_XHI];
    r.add(0x00);
    h.ram[TARGET_LEFT + 1] = r.a;
    r.a = h.ram[OBJ_XLO];
    r.carry = false;
    r.add(0x1b);
    h.ram[TARGET_RIGHT] = r.a;
    r.a = h.ram[OBJ_XHI];
    r.add(0x00);
    h.ram[TARGET_RIGHT + 1] = r.a;
    h.ram[TARGET_WRAPS] = 0x00;
    r.a = h.ram[OBJ_YLO];
    h.ram[TARGET_TOP] = r.a;
    r.y = h.ram[VERTICAL_WRAP];
    if r.y == 0 {
        return modes_8c56(h, r);
    }
    r.a = h.ram[OBJ_YLO];
    r.carry = false;
    r.add(0x1f);
    if r.carry {
        return modes_8c3f(h, r);
    }
    r.compare(r.a, 0xf0);
    if !r.carry {
        return modes_8c38(h, r);
    }
    r.add(!0xf0);
    modes_8c38(h, r)
}

// Listing: pair 0, 8C38
pub(super) fn modes_8c38(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TARGET_BOTTOM] = r.a;
    if !r.carry {
        return modes_8c4c(h, r);
    }
    if r.carry {
        return modes_8c44(h, r);
    }
    modes_8c3f(h, r)
}

// Listing: pair 0, 8C3F
pub(super) fn modes_8c3f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.add(!0xf0);
    h.ram[TARGET_BOTTOM] = r.a;
    modes_8c44(h, r)
}

// Listing: pair 0, 8C44
pub(super) fn modes_8c44(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[TARGET_WRAPS];
    r.a = r.a ^ 0x80;
    h.ram[TARGET_WRAPS] = r.a;
    modes_8c4c(h, r)
}

// Listing: pair 0, 8C4C
pub(super) fn modes_8c4c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[TARGET_TOP + 1] = r.a;
    h.ram[TARGET_BOTTOM + 1] = r.a;
    if r.zero {
        return modes_8c6d(h, r);
    }
    modes_8c56(h, r)
}

// Listing: pair 0, 8C56
pub(super) fn modes_8c56(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_YHI];
    h.ram[TARGET_TOP + 1] = r.a;
    r.a = h.ram[OBJ_YLO];
    r.carry = false;
    r.add(0x1f);
    h.ram[TARGET_BOTTOM] = r.a;
    r.a = h.ram[OBJ_YHI];
    r.add(0x00);
    h.ram[TARGET_BOTTOM + 1] = r.a;
    modes_8c6d(h, r)
}

// Listing: pair 0, 8C6D
pub(super) fn modes_8c6d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[TARGET_TOP];
    h.ram[PROBE_X] = r.a;
    r.a = h.ram[TARGET_TOP + 1];
    h.ram[ROWS_LEFT] = r.a;
    r.a = h.ram[TARGET_BOTTOM];
    h.ram[PROBE_Y] = r.a;
    r.a = h.ram[TARGET_BOTTOM + 1];
    h.ram[PROBE_Y + 1] = r.a;
    r.a = h.ram[TARGET_WRAPS];
    h.ram[SCREEN_X] = r.a;
    if h.ram[JUMP_TIME] == 0 {
        return modes_8cd6(h, r);
    }
    if !(h.ram[VERTICAL_WRAP] != 0) {
        h.ram[TARGET_BOTTOM] = r.nz(h.ram[TARGET_BOTTOM].wrapping_add(1));
        if !r.zero {
            return modes_8c97(h, r);
        }
        h.ram[TARGET_BOTTOM + 1] = h.ram[TARGET_BOTTOM + 1].wrapping_add(1);
        return modes_8c97(h, r);
    }
    h.ram[TARGET_TOP] = h.ram[TARGET_TOP].wrapping_sub(1);
    r.a = h.ram[TARGET_TOP];
    if r.a != 0xff {
        return modes_8cbc(h, r);
    }
    r.a = h.ram[TARGET_WRAPS];
    r.a = r.a ^ 0x80;
    h.ram[TARGET_WRAPS] = r.a;
    r.a = 0xef;
    modes_8cbc(h, r)
}

// Listing: pair 0, 8C97
pub(super) fn modes_8c97(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[TARGET_TOP];
    r.carry = true;
    r.add(!0x01);
    h.ram[TARGET_TOP] = r.a;
    if r.carry {
        return modes_8cd6(h, r);
    }
    h.ram[TARGET_TOP + 1] = h.ram[TARGET_TOP + 1].wrapping_sub(1);
    modes_8cd6(h, r)
}

// Listing: pair 0, 8CBC
pub(super) fn modes_8cbc(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TARGET_TOP] = r.a;
    h.ram[TARGET_BOTTOM] = h.ram[TARGET_BOTTOM].wrapping_add(1);
    r.a = h.ram[TARGET_BOTTOM];
    r.compare(r.a, 0xf0);
    if !r.zero {
        return modes_8cd3(h, r);
    }
    r.a = h.ram[TARGET_WRAPS];
    r.a = r.a ^ 0x80;
    h.ram[TARGET_WRAPS] = r.a;
    r.a = 0x00;
    modes_8cd3(h, r)
}

// Listing: pair 0, 8CD3
pub(super) fn modes_8cd3(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TARGET_BOTTOM] = r.a;
    modes_8cd6(h, r)
}

// Listing: pair 0, 8CD6
pub(super) fn modes_8cd6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PLAYER_LEFT + 1];
    if r.a >= 128 {
        return modes_8cff(h, r);
    }
    r.compare(r.a, h.ram[TARGET_LEFT + 1]);
    if !r.carry {
        return modes_8cff(h, r);
    }
    if !r.zero {
        return modes_8cea(h, r);
    }
    r.a = h.ram[PLAYER_LEFT];
    r.compare(r.a, h.ram[TARGET_LEFT]);
    if !r.carry {
        return modes_8cff(h, r);
    }
    modes_8cea(h, r)
}

// Listing: pair 0, 8CEA
pub(super) fn modes_8cea(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PLAYER_LEFT + 1];
    r.compare(r.a, h.ram[TARGET_RIGHT + 1]);
    if !r.carry {
        return modes_8d14(h, r);
    }
    if !r.zero {
        modes_8d13(h, r);
        return r.resume(h);
    }
    r.a = h.ram[PLAYER_LEFT];
    r.compare(r.a, h.ram[TARGET_RIGHT]);
    if !r.carry {
        return modes_8d14(h, r);
    }
    if r.zero {
        return modes_8d14(h, r);
    }
    r.resume(h)
}

// Listing: pair 0, 8CFF
pub(super) fn modes_8cff(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[PLAYER_RIGHT + 1]);
    if r.negative {
        modes_8d13(h, r);
        return r.resume(h);
    }
    r.compare(r.a, h.ram[TARGET_LEFT + 1]);
    if !r.carry {
        modes_8d13(h, r);
        return r.resume(h);
    }
    if !r.zero {
        return modes_8d14(h, r);
    }
    r.a = h.ram[PLAYER_RIGHT];
    r.compare(r.a, h.ram[TARGET_LEFT]);
    if r.carry {
        return modes_8d14(h, r);
    }
    modes_8d13(h, r);
    r.resume(h)
}

// Listing: pair 0, 8D13
pub(super) fn modes_8d13(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 8D14
pub(super) fn modes_8d14(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[VERTICAL_WRAP] == 0 {
        r.a = h.ram[PLAYER_TOP + 1];
        if r.a >= 128 {
            return modes_8d91(h, r);
        }
        r.compare(r.a, h.ram[TARGET_TOP + 1]);
        if !r.carry {
            return modes_8d91(h, r);
        }
        if !r.zero {
            return modes_8d7c(h, r);
        }
        return modes_8d74(h, r);
    }
    if !(h.ram[TARGET_WRAPS] < 128) {
        r.a = h.ram[PLAYER_TOP];
        if !(r.a < h.ram[TARGET_TOP]) {
            return modes_8db0(h, r);
        }
        r.compare(r.a, h.ram[TARGET_BOTTOM]);
        if !r.carry {
            return modes_8db0(h, r);
        }
        if r.zero {
            return modes_8db0(h, r);
        }
        r.a = h.ram[PLAYER_BOTTOM];
        if r.a >= h.ram[TARGET_TOP] {
            return modes_8db0(h, r);
        }
        if r.a < h.ram[TARGET_BOTTOM] {
            return modes_8db0(h, r);
        }
        r.compare(r.a, h.ram[PLAYER_TOP]);
        if !r.carry {
            return modes_8db0(h, r);
        }
        modes_8d67(h, r);
        return r.resume(h);
    }
    r.a = h.ram[PLAYER_TOP];
    if r.a < h.ram[PLAYER_BOTTOM] {
        return modes_8d74(h, r);
    }
    if r.a < h.ram[TARGET_TOP] {
        r.a = h.ram[PLAYER_BOTTOM];
        r.compare(r.a, h.ram[TARGET_TOP]);
        if !r.carry {
            return modes_8db0(h, r);
        }
        return r.resume(h);
    }
    r.compare(r.a, h.ram[TARGET_BOTTOM]);
    if !r.carry {
        return modes_8db0(h, r);
    }
    if r.zero {
        return modes_8db0(h, r);
    }
    r.a = h.ram[PLAYER_BOTTOM];
    r.compare(r.a, h.ram[TARGET_TOP]);
    if r.carry {
        return modes_8db0(h, r);
    }
    r.resume(h)
}

// Listing: pair 0, 8D67
pub(super) fn modes_8d67(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 8D74
pub(super) fn modes_8d74(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PLAYER_TOP];
    r.compare(r.a, h.ram[TARGET_TOP]);
    if !r.carry {
        return modes_8d91(h, r);
    }
    modes_8d7c(h, r)
}

// Listing: pair 0, 8D7C
pub(super) fn modes_8d7c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PLAYER_TOP + 1];
    r.compare(r.a, h.ram[TARGET_BOTTOM + 1]);
    if !r.carry {
        return modes_8db0(h, r);
    }
    if !r.zero {
        modes_8d67(h, r);
        return r.resume(h);
    }
    r.a = h.ram[PLAYER_TOP];
    r.compare(r.a, h.ram[TARGET_BOTTOM]);
    if !r.carry {
        return modes_8db0(h, r);
    }
    if r.zero {
        return modes_8db0(h, r);
    }
    r.resume(h)
}

// Listing: pair 0, 8D91
pub(super) fn modes_8d91(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[PLAYER_BOTTOM + 1]);
    if r.negative {
        modes_8d67(h, r);
        return r.resume(h);
    }
    r.compare(r.a, h.ram[TARGET_TOP + 1]);
    if !(r.zero) {
        if r.carry {
            return modes_8db0(h, r);
        }
        return r.resume(h);
    }
    r.a = h.ram[PLAYER_BOTTOM];
    if r.a >= h.ram[TARGET_TOP] {
        return modes_8db0(h, r);
    }
    r.compare(r.a, h.ram[PLAYER_TOP]);
    if r.carry {
        modes_8d67(h, r);
        return r.resume(h);
    }
    r.a = r.nz(h.ram[PLAYER_TOP + 1]);
    if !(r.negative) {
        return modes_8db0(h, r);
    }
    modes_8d67(h, r);
    r.resume(h)
}

// Listing: pair 0, 8DB0
pub(super) fn modes_8db0(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[PUSH_X] = 0x00;
    h.ram[PUSH_X + 1] = 0x00;
    h.ram[PUSH_Y] = 0x00;
    h.ram[PUSH_Y + 1] = 0x00;
    r.a = h.ram[TARGET_DY];
    h.ram[PREVIOUS_TARGET_DY] = r.a;
    r.a = h.ram[VELOCITY_X + r.x as usize];
    h.ram[TARGET_DX] = r.a;
    r.a = h.ram[VELOCITY_Y + r.x as usize];
    h.ram[TARGET_DY] = r.a;
    r.a = r.nz(h.ram[VELOCITY_Y]);
    if !r.zero {
        if !r.negative {
            return modes_8e2e(h, r);
        }
        r.a = r.nz(h.ram[VELOCITY_Y + r.x as usize]);
        if r.negative {
            return modes_8e3a(h, r);
        }
        if !r.negative {
            return modes_8e33(h, r);
        }
        return modes_8e2e(h, r);
    }
    r.a = r.nz(h.ram[VELOCITY_Y + r.x as usize]);
    if r.negative {
        return modes_8e33(h, r);
    }
    if !r.zero {
        return modes_8e3a(h, r);
    }
    h.ram[PUSH_Y] = r.a;
    h.ram[PUSH_Y + 1] = r.a;
    r.a = h.ram[PREVIOUS_TARGET_DY];
    h.ram[TARGET_DY] = r.a;
    modes_8ddc(h, r);
    r.resume(h)
}

// Listing: pair 0, 8DDC
pub(super) fn modes_8ddc(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[JUMP_TIME];
    if r.a == 0 {
        if h.ram[GRAVITY] < 128 {
            r.a = h.ram[TARGET_BOTTOM];
            r.compare(r.a, h.ram[PLAYER_TOP]);
            if !(!r.zero) {
                return;
            }
            modes_8f6b(h, r);
            return;
        }
        r.a = h.ram[TARGET_TOP];
        r.compare(r.a, h.ram[PLAYER_BOTTOM]);
        if !(!r.zero) {
            return;
        }
        modes_8f6b(h, r);
        return;
    }
    r.compare(r.a, 0x1a);
    if r.zero {
        r.a = r.nz(0x00);
        h.ram[JUMP_TIME] = r.a;
        return;
    }
    if !(r.a == 0x1e) {
        modes_8f6b(h, r);
        return;
    }
    r.a = h.ram[VELOCITY_X];
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    if r.negative {
        h.ram[PUSH_X] = r.a;
        r.a = 0xff;
        h.ram[PUSH_X + 1] = r.a;
        modes_ab0e(h, r);
        return;
    }
    h.ram[PUSH_X] = r.a;
    r.a = 0x00;
    h.ram[PUSH_X + 1] = r.a;
    modes_ab0e(h, r);
}

// Listing: pair 0, 8E2E
pub(super) fn modes_8e2e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[VELOCITY_Y + r.x as usize];
    if r.a < 128 {
        return modes_8e3a(h, r);
    }
    modes_8e33(h, r)
}

// Listing: pair 0, 8E33
pub(super) fn modes_8e33(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, h.ram[VELOCITY_Y]);
    if !r.carry {
        return modes_8e56(h, r);
    }
    if r.carry {
        return modes_8e96(h, r);
    }
    modes_8e3a(h, r)
}

// Listing: pair 0, 8E3A
pub(super) fn modes_8e3a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, h.ram[VELOCITY_Y]);
    if r.zero {
        modes_8ddc(h, r);
        return r.resume(h);
    }
    if !r.carry {
        return modes_8e96(h, r);
    }
    if r.carry {
        return modes_8e56(h, r);
    }
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a & 0x30);
    if r.zero {
        modes_8e4d(h, r);
        return r.resume(h);
    }
    modes_907b(h, r);
    modes_8e4d(h, r);
    r.resume(h)
}

// Listing: pair 0, 8E4D
pub(super) fn modes_8e4d(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a | 0x30);
    h.ram[CONTACT] = r.a;
}

// Listing: pair 0, 8E56
pub(super) fn modes_8e56(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[VERTICAL_WRAP] == 0 {
        return modes_8e73(h, r);
    }
    if h.ram[TARGET_WRAPS] < 128 {
        return modes_8e73(h, r);
    }
    r.a = h.ram[PLAYER_TOP];
    if r.a < h.ram[PLAYER_BOTTOM] {
        return modes_8e73(h, r);
    }
    r.a = h.ram[TARGET_TOP];
    r.carry = false;
    r.add(0x10);
    h.ram[TARGET_TOP] = r.a;
    h.ram[TARGET_TOP + 1] = h.ram[TARGET_TOP + 1].wrapping_sub(1);
    modes_8e73(h, r)
}

// Listing: pair 0, 8E73
pub(super) fn modes_8e73(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PLAYER_BOTTOM];
    r.carry = true;
    r.add(!h.ram[TARGET_TOP]);
    h.ram[PUSH_Y] = r.a;
    r.a = h.ram[PLAYER_BOTTOM + 1];
    r.add(!h.ram[TARGET_TOP + 1]);
    h.ram[PUSH_Y + 1] = r.a;
    r.save_return(h, at::MODES_8E87);
    at::MODES_902C
}

// Listing: pair 0, 8E87
pub(super) fn modes_8e87(h: &mut Hardware, r: &mut Locals) {
    if !(r.carry) {
        h.ram[PUSH_Y] = 0x00;
        h.ram[PUSH_Y + 1] = 0x00;
        r.a = h.ram[PREVIOUS_TARGET_DY];
        h.ram[TARGET_DY] = r.a;
        modes_8f6b(h, r);
        return;
    }
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a & 0x20);
    if r.zero {
        modes_8ee2(h, r);
        return;
    }
    modes_907b(h, r);
    modes_8ee2(h, r);
}

// Listing: pair 0, 8E96
pub(super) fn modes_8e96(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[VERTICAL_WRAP] == 0 {
        return modes_8eb5(h, r);
    }
    if h.ram[TARGET_WRAPS] < 128 {
        return modes_8eb5(h, r);
    }
    r.a = h.ram[PLAYER_TOP];
    if r.a < h.ram[PLAYER_BOTTOM] {
        return modes_8eb5(h, r);
    }
    r.a = h.ram[TARGET_BOTTOM];
    r.carry = false;
    r.add(0xf0);
    h.ram[TARGET_BOTTOM] = r.a;
    if !r.carry {
        return modes_8eb5(h, r);
    }
    h.ram[TARGET_BOTTOM + 1] = h.ram[TARGET_BOTTOM + 1].wrapping_add(1);
    modes_8eb5(h, r)
}

// Listing: pair 0, 8EB5
pub(super) fn modes_8eb5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PLAYER_TOP];
    r.carry = true;
    r.add(!h.ram[TARGET_BOTTOM]);
    h.ram[PUSH_Y] = r.a;
    r.a = h.ram[PLAYER_TOP + 1];
    r.add(!h.ram[TARGET_BOTTOM + 1]);
    h.ram[PUSH_Y + 1] = r.a;
    r.save_return(h, at::MODES_8EC9);
    at::MODES_902C
}

// Listing: pair 0, 8EC9
pub(super) fn modes_8ec9(h: &mut Hardware, r: &mut Locals) {
    if r.carry {
        modes_8eec(h, r);
        return;
    }
    h.ram[PUSH_Y] = 0x00;
    h.ram[PUSH_Y + 1] = 0x00;
    r.a = h.ram[PREVIOUS_TARGET_DY];
    h.ram[TARGET_DY] = r.a;
    modes_8f6b(h, r);
}

// Listing: pair 0, 8EE2
pub(super) fn modes_8ee2(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a | 0x10);
    h.ram[CONTACT] = r.a;
    if !r.zero {
        modes_8efe(h, r);
        return;
    }
    modes_8eec(h, r);
}

// Listing: pair 0, 8EEC
pub(super) fn modes_8eec(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a & 0x10);
    if r.zero {
        modes_8ef6(h, r);
        return;
    }
    modes_907b(h, r);
    modes_8ef6(h, r);
}

// Listing: pair 0, 8EF6
pub(super) fn modes_8ef6(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CONTACT];
    r.a = r.a | 0x20;
    h.ram[CONTACT] = r.a;
    modes_8efe(h, r);
}

// Listing: pair 0, 8EFE
pub(super) fn modes_8efe(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_RENDER_FLAGS] >= 128 {
        modes_8f0b(h, r);
        return;
    }
    r.a = r.nz(h.ram[PUSH_Y]);
    if r.zero {
        modes_ab0e(h, r);
        return;
    }
    if !r.negative {
        modes_8f48(h, r);
        return;
    }
    if r.negative {
        modes_8f11(h, r);
        return;
    }
    modes_8f0b(h, r);
}

// Listing: pair 0, 8F0B
pub(super) fn modes_8f0b(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[PUSH_Y]);
    if r.zero {
        modes_ab0e(h, r);
        return;
    }
    if r.negative {
        modes_8f48(h, r);
        return;
    }
    modes_8f11(h, r);
}

// Listing: pair 0, 8F11
pub(super) fn modes_8f11(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[JUMP_TIME];
    if r.a == 0 {
        modes_8f23(h, r);
        return;
    }
    r.compare(r.a, 0x1e);
    if r.zero {
        modes_8f23(h, r);
        return;
    }
    r.compare(r.a, 0x1a);
    if r.zero {
        modes_8f23(h, r);
        return;
    }
    r.a = 0x07;
    h.ram[SOUND_EFFECT] = r.a;
    modes_8f23(h, r);
}

// Listing: pair 0, 8F23
pub(super) fn modes_8f23(h: &mut Hardware, r: &mut Locals) {
    h.ram[JUMP_TIME] = 0x00;
    h.ram[PUSHED] = 0x80;
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.a & 0xcf;
    h.ram[BUTTON_LATCH] = r.a;
    r.a = r.nz(h.ram[PUSH_X]);
    if !r.zero {
        return;
    }
    r.a = r.nz(h.ram[VELOCITY_X + r.x as usize]);
    h.ram[PUSH_X] = r.a;
    if !r.negative {
        modes_ab0e(h, r);
        return;
    }
    r.a = 0xff;
    h.ram[PUSH_X + 1] = r.a;
    modes_ab0e(h, r);
}

// Listing: pair 0, 8F48
pub(super) fn modes_8f48(h: &mut Hardware, r: &mut Locals) {
    h.ram[JUMP_TIME] = 0x1e;
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.a & 0xcf;
    h.ram[BUTTON_LATCH] = r.a;
    modes_ab0e(h, r);
}

// Listing: pair 0, 8F6B
pub(super) fn modes_8f6b(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[VELOCITY_X]);
    if !r.zero {
        if !r.negative {
            modes_8f95(h, r);
            return;
        }
        r.a = r.nz(h.ram[VELOCITY_X + r.x as usize]);
        if r.negative {
            modes_8fa1(h, r);
            return;
        }
        if !r.negative {
            modes_8f9a(h, r);
            return;
        }
        modes_8f95(h, r);
        return;
    }
    if h.ram[VELOCITY_X + r.x as usize] == 0 {
        modes_ab0e(h, r);
        return;
    }
    r.a = h.ram[PLAYER_LEFT + 1];
    r.compare(r.a, h.ram[TARGET_LEFT + 1]);
    if !r.carry {
        modes_8fb3(h, r);
        return;
    }
    if !r.zero {
        modes_8fed(h, r);
        return;
    }
    r.a = h.ram[PLAYER_LEFT];
    r.compare(r.a, h.ram[TARGET_LEFT]);
    if !r.carry {
        modes_8fb3(h, r);
        return;
    }
    if !r.zero {
        modes_8fed(h, r);
        return;
    }
    modes_ab0e(h, r);
}

// Listing: pair 0, 8F95
pub(super) fn modes_8f95(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[VELOCITY_X + r.x as usize];
    if r.a < 128 {
        modes_8faa(h, r);
        return;
    }
    modes_8f9a(h, r);
}

// Listing: pair 0, 8F9A
pub(super) fn modes_8f9a(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, h.ram[VELOCITY_X]);
    if !r.carry {
        modes_8fb3(h, r);
        return;
    }
    if r.carry {
        modes_8fed(h, r);
        return;
    }
    modes_8fa1(h, r);
}

// Listing: pair 0, 8FA1
pub(super) fn modes_8fa1(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, h.ram[VELOCITY_X]);
    if r.zero {
        modes_8fed(h, r);
        return;
    }
    if r.carry {
        modes_8fb3(h, r);
        return;
    }
    if !r.carry {
        modes_8fed(h, r);
        return;
    }
    modes_8faa(h, r);
}

// Listing: pair 0, 8FAA
pub(super) fn modes_8faa(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, h.ram[VELOCITY_X]);
    if r.zero {
        modes_8fb3(h, r);
        return;
    }
    if !r.carry {
        modes_8fed(h, r);
        return;
    }
    modes_8fb3(h, r);
}

// Listing: pair 0, 8FB3
pub(super) fn modes_8fb3(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PLAYER_RIGHT];
    r.carry = true;
    r.add(!h.ram[TARGET_LEFT]);
    h.ram[PUSH_X] = r.a;
    r.a = h.ram[PLAYER_RIGHT + 1];
    r.add(!h.ram[TARGET_LEFT + 1]);
    h.ram[PUSH_X + 1] = r.a;
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a & 0x80);
    if !(r.zero) {
        modes_907b(h, r);
        modes_8fd9(h, r);
        return;
    }
    r.a = h.ram[CONTACT];
    r.a = r.a | 0x40;
    h.ram[CONTACT] = r.a;
    modes_8fd9(h, r);
}

// Listing: pair 0, 8FD9
pub(super) fn modes_8fd9(h: &mut Hardware, r: &mut Locals) {
    h.ram[PUSH_X] = r.nz(h.ram[PUSH_X].wrapping_add(1));
    if !r.zero {
        modes_8fdf(h, r);
        return;
    }
    h.ram[PUSH_X + 1] = r.nz(h.ram[PUSH_X + 1].wrapping_add(1));
    modes_8fdf(h, r);
}

// Listing: pair 0, 8FDF
pub(super) fn modes_8fdf(h: &mut Hardware, r: &mut Locals) {
    modes_9068(h, r);
    if !r.carry {
        modes_ab0e(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[PUSH_X] = r.a;
    h.ram[PUSH_X + 1] = r.a;
    modes_ab0e(h, r);
}

// Listing: pair 0, 8FED
pub(super) fn modes_8fed(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PLAYER_LEFT];
    r.carry = true;
    r.add(!h.ram[TARGET_RIGHT]);
    h.ram[PUSH_X] = r.a;
    r.a = h.ram[PLAYER_LEFT + 1];
    r.add(!h.ram[TARGET_RIGHT + 1]);
    h.ram[PUSH_X + 1] = r.a;
    r.a = h.ram[CONTACT];
    r.a = r.nz(r.a & 0x40);
    if !(r.zero) {
        modes_907b(h, r);
        modes_9013(h, r);
        return;
    }
    r.a = h.ram[CONTACT];
    r.a = r.a | 0x80;
    h.ram[CONTACT] = r.a;
    modes_9013(h, r);
}

// Listing: pair 0, 9013
pub(super) fn modes_9013(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PUSH_X];
    r.carry = true;
    r.add(!0x01);
    h.ram[PUSH_X] = r.a;
    if r.carry {
        modes_901e(h, r);
        return;
    }
    h.ram[PUSH_X + 1] = r.nz(h.ram[PUSH_X + 1].wrapping_sub(1));
    modes_901e(h, r);
}

// Listing: pair 0, 901E
pub(super) fn modes_901e(h: &mut Hardware, r: &mut Locals) {
    modes_9068(h, r);
    if !r.carry {
        modes_ab0e(h, r);
        return;
    }
    r.a = 0x00;
    h.ram[PUSH_X] = r.a;
    h.ram[PUSH_X + 1] = r.a;
    modes_ab0e(h, r);
}

// Listing: pair 0, 902C
pub(super) fn modes_902c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[VELOCITY_Y];
    r.carry = true;
    r.add(!h.ram[VELOCITY_Y + r.x as usize]);
    h.ram[SPEED_DIFFERENCE] = r.a;
    if r.negative {
        return modes_9050(h, r);
    }
    r.a = h.ram[PUSH_Y];
    r.push(h, r.a);
    if h.ram[PUSH_Y + 1] < 128 {
        return modes_9046(h, r);
    }
    let v = r.pop(h);
    r.a = v;
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    r.push(h, r.a);
    modes_9046(h, r)
}

// Listing: pair 0, 9046
pub(super) fn modes_9046(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.compare(r.a, h.ram[SPEED_DIFFERENCE]);
    if !r.carry {
        modes_9066(h, r);
        return r.resume(h);
    }
    if r.zero {
        modes_9066(h, r);
        return r.resume(h);
    }
    if !(r.carry) {
        return modes_9050(h, r);
    }
    modes_9064(h, r);
    r.resume(h)
}

// Listing: pair 0, 9050
pub(super) fn modes_9050(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PUSH_Y];
    r.push(h, r.a);
    if h.ram[PUSH_Y + 1] >= 128 {
        return modes_905e(h, r);
    }
    let v = r.pop(h);
    r.a = v;
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    r.push(h, r.a);
    modes_905e(h, r)
}

// Listing: pair 0, 905E
pub(super) fn modes_905e(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    r.compare(r.a, h.ram[SPEED_DIFFERENCE]);
    if r.carry {
        modes_9066(h, r);
        return r.resume(h);
    }
    modes_9064(h, r);
    r.resume(h)
}

// Listing: pair 0, 9064
pub(super) fn modes_9064(h: &mut Hardware, r: &mut Locals) {
    r.carry = false;
}

// Listing: pair 0, 9066
pub(super) fn modes_9066(h: &mut Hardware, r: &mut Locals) {
    r.carry = true;
}

// Listing: pair 0, 9068
pub(super) fn modes_9068(h: &mut Hardware, r: &mut Locals) {
    if h.ram[PUSH_X + 1] < 128 {
        r.a = h.ram[PUSH_X];
        r.compare(r.a, 0x08);
        return;
    }
    r.a = h.ram[PUSH_X];
    r.a = r.a ^ 0xff;
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x08);
}

// Listing: pair 0, 907B
pub(super) fn modes_907b(h: &mut Hardware, r: &mut Locals) {
    h.ram[MODE] = 0x02;
    h.ram[SUBMODE] = 0x00;
    h.ram[NMI_COUNT] = 0x00;
    h.ram[HEALTH] = 0x00;
    h.ram[DEFEAT_CAUSE] = 0x00;
    r.a = r.nz(0x08);
    h.ram[PRIORITY_SOUND] = r.a;
}

// Listing: pair 0, 90A1
pub(super) fn play_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[MODE] = 0x05;
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
    h.ram[CAMERA_XLO] = r.a;
    if r.zero {
        return modes_90db(h, r);
    }
    play_02(h, r)
}

// Listing: pair 0, 90AE
pub(super) fn play_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TIMER_PAUSED] = 0x80;
    r.a = h.ram[OBJ_XLO + 1];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_XLO + 1] = r.a;
    r.a = h.ram[OBJ_XLO];
    r.carry = true;
    r.add(!0x08);
    h.ram[OBJ_XLO] = r.a;
    r.compare(r.a, 0x05);
    if !r.carry {
        return modes_90ca(h, r);
    }
    r.resume(h)
}

// Listing: pair 0, 90CA
pub(super) fn modes_90ca(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[MODE] = 0x05;
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
    h.ram[CAMERA_XLO] = r.a;
    h.ram[OBJ_XLO] = r.a;
    h.ram[TIMER_PAUSED] = r.a;
    modes_90db(h, r)
}

// Listing: pair 0, 90DB
pub(super) fn modes_90db(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_90DE);
    at::MODES_832B
}

// Listing: pair 0, 90DE
pub(super) fn modes_90de(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x0f;
    modes_90e0(h, r)
}

// Listing: pair 0, 90E0
pub(super) fn modes_90e0(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[short(PALETTE_BUFFER, r.x)];
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return modes_90e8(h, r);
    }
}

// Listing: pair 0, 90E8
pub(super) fn modes_90e8(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_911b(h, r);
    h.ram[OBJ_ACTIVE] = r.a;
    h.ram[SLOT_ZERO_MASK] = r.a;
    r.x = 0x00;
    r.a = 0xf0;
    modes_90f4(h, r)
}

// Listing: pair 0, 90F4
pub(super) fn modes_90f4(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_add(1));
        if !r.zero {
            continue;
        }
        r.save_return(h, at::MODES_90FD);
        return at::MODES_94AC;
    }
}

// Listing: pair 0, 90FD
pub(super) fn modes_90fd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x3c);
    h.ram[TIMER_DIVIDER] = r.a;
    modes_9536(h, r);
    r.a = r.nz(0x00);
    h.ram[CAMERA_XLO] = r.a;
    h.ram[STAGE_EVENT] = r.a;
    r.save_return(h, at::MODES_910F);
    at::PREPARE_SCROLL
}

// Listing: pair 0, 910F
pub(super) fn modes_910f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 911B
pub(super) fn modes_911b(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x17;
    modes_911d(h, r);
}

// Listing: pair 0, 911D
pub(super) fn modes_911d(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = 0x80;
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        h.ram[CONTACT + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        r.compare(r.x, 0x01);
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 0, 9130
pub(super) fn play_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9133);
    at::COMMON_CA38
}

// Listing: pair 0, 9133
pub(super) fn modes_9133(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x80);
    h.ram[TIMER_PAUSED] = r.a;
    r.save_return(h, at::MODES_913B);
    at::MODES_919E
}

// Listing: pair 0, 913B
pub(super) fn modes_913b(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SUBMODE];
    r.compare(r.a, 0x05);
    if r.zero {
        modes_9170(h, r);
        return;
    }
    h.ram[TURNING] = 0x00;
    h.ram[FACING] = 0x80;
    h.ram[SHIELD_DIRECTION] = 0x80;
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a & 0x3f;
    h.ram[OBJ_RENDER_FLAGS] = r.a;
    h.ram[GRAVITY] = 0x00;
    h.ram[JUMP_TIME] = 0x00;
    h.ram[ANIMATING] = 0x00;
    h.ram[OBJ_YLO] = 0x90;
    h.ram[OBJ_POSE] = 0x07;
    r.a = r.nz(0x02);
    h.ram[OBJ_FRAME] = r.a;
    modes_9170(h, r);
}

// Listing: pair 0, 9170
pub(super) fn modes_9170(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9171
pub(super) fn play_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9174);
    at::PLAY_01
}

// Listing: pair 0, 9174
pub(super) fn modes_9174(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[STAGE_CONTINUES] = r.a;
}

// Listing: pair 0, 917A
pub(super) fn play_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_917D);
    at::COMMON_CA38
}

// Listing: pair 0, 917D
pub(super) fn modes_917d(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TIMER_PAUSED] = 0x80;
    r.a = h.ram[LEVEL];
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_918d(h, r);
    }
    r.add(!0x21);
    modes_918d(h, r)
}

// Listing: pair 0, 918D
pub(super) fn modes_918d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    r.x = r.a;
    if h.table(tables::STAGE_NUMBERS, r.x as u16 + 1) == 0 {
        return modes_919e(h, r);
    }
    r.x = 0x07;
    modes_9196(h, r)
}

// Listing: pair 0, 9196
pub(super) fn modes_9196(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[indexed(PALETTE_BACKUP + 8, r.x)];
        h.ram[short(PALETTE_BUFFER + 8, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        return modes_919e(h, r);
    }
}

// Listing: pair 0, 919E
pub(super) fn modes_919e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[FADE_CHANGED];
    r.compare(r.a, 0x06);
    if r.carry {
        modes_91e3(h, r);
        return r.resume(h);
    }
    r.x = 0x1f;
    modes_91a7(h, r)
}

// Listing: pair 0, 91A7
pub(super) fn modes_91a7(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[short(PALETTE_BUFFER, r.x)];
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[LEVEL] = h.ram[LEVEL].wrapping_add(1);
        h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
        h.ram[STAGE_CONTINUES] = 0x80;
        h.ram[OBJ_XHI] = 0x00;
        h.ram[OBJ_XHI + 1] = 0x00;
        h.ram[CAMERA_XHI] = 0x00;
        h.ram[CAMERA_XLO] = 0x00;
        h.ram[SCROLL_X] = 0x00;
        h.ram[TIMER_PAUSED] = 0x00;
        r.a = h.ram[PPU_CTRL_SHADOW];
        r.a = r.nz(r.a & 0xfc);
        h.ram[PPU_CTRL_SHADOW] = r.a;
        modes_911b(h, r);
        r.a = h.ram[LEVEL];
        r.compare(r.a, 0x21);
        if !r.carry {
            return modes_91dc(h, r);
        }
        r.add(!0x21);
        return modes_91dc(h, r);
    }
}

// Listing: pair 0, 91DC
pub(super) fn modes_91dc(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = r.nz(h.table(tables::STAGE_NUMBERS, r.x as u16 + 1));
    if !(r.zero) {
        modes_91e3(h, r);
        return r.resume(h);
    }
    h.ram[TIMER_PAUSED] = 0x80;
    h.ram[HUD_HIDDEN] = 0x80;
    h.ram[FACING] = 0x80;
    h.ram[TURNING] = 0x80;
    h.ram[SHIELD_DIRECTION] = 0x80;
    h.ram[MUSIC_REQUEST] = 0x01;
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_9202(h, r);
    }
    r.add(!0x21);
    modes_9202(h, r)
}

// Listing: pair 0, 91E3
pub(super) fn modes_91e3(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9202
pub(super) fn modes_9202(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0x13);
    if r.carry {
        modes_920f(h, r);
        return r.resume(h);
    }
    r.compare(r.a, 0x0a);
    if r.zero {
        modes_920f(h, r);
        return r.resume(h);
    }
    r.a = 0x02;
    modes_9fdb(h, r)
}

// Listing: pair 0, 920F
pub(super) fn modes_920f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9210
pub(super) fn modes_9210(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x1f;
    r.a = 0x0f;
    modes_9214(h, r);
}

// Listing: pair 0, 9214
pub(super) fn modes_9214(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, 921D
pub(super) fn intro_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[SCENE_STEP]);
    if !(!r.zero) {
        r.save_return(h, at::MODES_9225);
        return at::COMMON_CA94;
    }
    h.ram[SCENE_DELAY] = r.nz(h.ram[SCENE_DELAY].wrapping_sub(1));
    if !r.zero {
        modes_924c(h, r);
        return r.resume(h);
    }
    modes_8310(h, r);
    r.save_return(h, at::MODES_9241);
    at::MODES_834D
}

// Listing: pair 0, 9225
pub(super) fn modes_9225(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[FADE_CHANGED]);
    if !r.zero {
        modes_9251(h, r);
        return;
    }
    r.a = r.nz(0x01);
    h.ram[SCENE_DELAY] = r.a;
    h.ram[SCENE_STEP] = r.a;
    h.ram[FADE_CHANGED] = r.a;
}

// Listing: pair 0, 9241
pub(super) fn modes_9241(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9244);
    at::COMMON_CA94
}

// Listing: pair 0, 9244
pub(super) fn modes_9244(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[FADE_CHANGED] != 0) {
        return modes_92c9(h, r);
    }
    modes_924c(h, r);
    r.resume(h)
}

// Listing: pair 0, 924C
pub(super) fn modes_924c(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x01);
    h.ram[SCENE_DELAY] = r.a;
    modes_9251(h, r);
}

// Listing: pair 0, 9251
pub(super) fn modes_9251(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9252
pub(super) fn intro_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9255);
    at::MODES_90E8
}

// Listing: pair 0, 9255
pub(super) fn modes_9255(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_9210(h, r);
    r.save_return(h, at::MODES_925B);
    at::MODES_832B
}

// Listing: pair 0, 925B
pub(super) fn modes_925b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x80;
    h.ram[SKIP_ENEMIES] = r.a;
    h.ram[FADE_CHANGED] = r.a;
    if !(h.ram[STAGE_EXIT] == 0) {
        r.a = 0x00;
        h.ram[SCENE_STEP] = r.a;
        return modes_9fdb(h, r);
    }
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_9278(h, r);
    }
    r.add(!0x21);
    modes_9278(h, r)
}

// Listing: pair 0, 9278
pub(super) fn modes_9278(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.compare(r.a, 0x0a);
    if r.zero {
        modes_9251(h, r);
        return r.resume(h);
    }
    r.a = 0x02;
    modes_9fdb(h, r)
}

// Listing: pair 0, 9281
pub(super) fn intro_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PPU_CTRL_SHADOW];
    r.a = r.a & 0xfc;
    h.ram[PPU_CTRL_SHADOW] = r.a;
    r.a = r.nz(h.ram[SCENE_STEP]);
    if !r.zero {
        return modes_92a1(h, r);
    }
    r.save_return(h, at::MODES_928F);
    at::COMMON_CA94
}

// Listing: pair 0, 928F
pub(super) fn modes_928f(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[FADE_CHANGED] != 0 {
        return modes_92b4(h, r);
    }
    r.a = r.nz(0x01);
    h.ram[SCENE_DELAY] = r.a;
    h.ram[SCENE_STEP] = r.a;
    h.ram[FADE_CHANGED] = r.a;
    if !r.zero {
        return modes_92b4(h, r);
    }
    modes_92a1(h, r)
}

// Listing: pair 0, 92A1
pub(super) fn modes_92a1(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SCENE_DELAY] = r.nz(h.ram[SCENE_DELAY].wrapping_sub(1));
    if !r.zero {
        return modes_92b4(h, r);
    }
    modes_8310(h, r);
    r.save_return(h, at::MODES_92AC);
    at::MODES_834D
}

// Listing: pair 0, 92AC
pub(super) fn modes_92ac(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_92AF);
    at::COMMON_CA94
}

// Listing: pair 0, 92AF
pub(super) fn modes_92af(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x01;
    h.ram[SCENE_DELAY] = r.a;
    modes_92b4(h, r)
}

// Listing: pair 0, 92B4
pub(super) fn modes_92b4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[SCROLL_X];
    r.carry = true;
    r.add(!0x04);
    h.ram[SCROLL_X] = r.a;
    r.save_return(h, at::MODES_92BE);
    at::DISPATCH_SCROLL_EFFECT
}

// Listing: pair 0, 92BE
pub(super) fn modes_92be(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[CAMERA_XLO];
    r.carry = true;
    r.add(!0x04);
    h.ram[CAMERA_XLO] = r.a;
    if !(!r.zero) {
        return modes_92c9(h, r);
    }
    modes_92f2(h, r);
    r.resume(h)
}

// Listing: pair 0, 92C9
pub(super) fn modes_92c9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[MODE] = r.a;
    h.ram[SUBMODE] = r.a;
    h.ram[HUD_HIDDEN] = r.a;
    h.ram[TIMER_PAUSED] = r.a;
    if h.ram[STAGE_EXIT] != 0 {
        return modes_92e6(h, r);
    }
    h.ram[HUD_HIDDEN] = 0x80;
    r.a = 0x0b;
    r.x = r.nz(0x02);
    r.save_return(h, at::MODES_92E6);
    at::CALL_BANKED
}

// Listing: pair 0, 92E6
pub(super) fn modes_92e6(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[STAGE_CONTINUES] >= 128 {
        modes_92f2(h, r);
        return r.resume(h);
    }
    r.a = 0x0b;
    r.x = r.nz(0x02);
    at::CALL_BANKED
}

// Listing: pair 0, 92F2
pub(super) fn modes_92f2(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[STAGE_CONTINUES] = r.a;
}

// Listing: pair 0, 92F8
pub(super) fn modes_92f8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x07;
    r.a = 0x0f;
    modes_92fc(h, r)
}

// Listing: pair 0, 92FC
pub(super) fn modes_92fc(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        super::common::common_d595(h, r);
        return at::COMMON_D5A9;
    }
}

// Listing: pair 0, 9307
pub(super) fn intro_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[STAGE_CONTINUES]);
    if !r.negative {
        return modes_9329(h, r);
    }
    h.ram[WORK7B] = 0x12;
    r.a = 0x00;
    h.ram[CAMERA_COLUMN] = r.a;
    modes_9315(h, r)
}

// Listing: pair 0, 9315
pub(super) fn modes_9315(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[WORK7B]);
    r.save_return(h, at::MODES_931A);
    at::MODES_BA71
}

// Listing: pair 0, 931A
pub(super) fn modes_931a(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[QUEUE_WRITE] != 0 {
        return at::MODES_931A;
    }
    h.ram[WORK7B] = r.nz(h.ram[WORK7B].wrapping_sub(1));
    if !r.negative {
        return at::MODES_9315;
    }
    r.a = h.ram[STAGE_INDEX];
    r.compare(r.a, 0x08);
    if !r.zero {
        return modes_9371(h, r);
    }
    modes_9329(h, r)
}

// Listing: pair 0, 9329
pub(super) fn modes_9329(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::suppress_video(h, r);
    h.ram[WORK7B] = 0x1f;
    h.ram[CAMERA_COLUMN] = 0x00;
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a & 0xbf;
    h.ram[OBJ_RENDER_FLAGS] = r.a;
    h.ram[FACING] = 0x80;
    h.ram[TURNING] = 0x00;
    r.a = h.ram[BACKDROP_COLOR];
    r.push(h, r.a);
    r.a = r.nz(0x0f);
    h.ram[BACKDROP_COLOR] = r.a;
    r.save_return(h, at::MODES_9353);
    at::MODES_92F8
}

// Listing: pair 0, 9353
pub(super) fn modes_9353(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = v;
    h.ram[BACKDROP_COLOR] = r.a;
    at::MODES_9357
}

// Listing: pair 0, 9357
pub(super) fn modes_9357(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[WORK7B]);
    r.save_return(h, at::MODES_935C);
    at::MODES_BA71
}

// Listing: pair 0, 935C
pub(super) fn modes_935c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_935F);
    at::PROCESS_VRAM_QUEUE
}

// Listing: pair 0, 935F
pub(super) fn modes_935f(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[QUEUE_READ] = 0x01;
    r.a = 0x00;
    h.ram[QUEUE_WRITE] = r.a;
    h.ram[WORK7B] = r.nz(h.ram[WORK7B].wrapping_sub(1));
    if !r.negative {
        return at::MODES_9357;
    }
    r.save_return(h, at::MODES_936E);
    at::MODES_92F8
}

// Listing: pair 0, 936E
pub(super) fn modes_936e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9371);
    at::QUEUE_PALETTE
}

// Listing: pair 0, 9371
pub(super) fn modes_9371(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SKIP_VIDEO] = 0x00;
    h.ram[VELOCITY_X] = 0x00;
    h.ram[VELOCITY_Y] = 0x00;
    h.ram[SKIP_SPRITE_BUILD] = 0x00;
    h.ram[PATH_X] = 0x00;
    h.ram[PATH_X + 1] = 0x00;
    h.ram[OBJ_DELAY] = 0x00;
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_938f(h, r);
    }
    r.add(!0x21);
    modes_938f(h, r)
}

// Listing: pair 0, 938F
pub(super) fn modes_938f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.a;
    r.a = h.table(tables::LOST_LIFE_06_TILE_BANKS, r.x as u16);
    h.ram[CHR_BANKS] = r.a;
    r.a = 0x81;
    h.ram[CHR_BANKS + 2] = r.a;
    h.ram[CHR_DIRTY] = r.a;
    h.ram[SLOT_ZERO_MASK] = r.a;
    if h.ram[STAGE_EXIT] == 0 {
        return modes_93aa(h, r);
    }
    if h.ram[STAGE_CONTINUES] >= 128 {
        return modes_93dc(h, r);
    }
    modes_93aa(h, r)
}

// Listing: pair 0, 93AA
pub(super) fn modes_93aa(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_93b2(h, r);
    }
    r.add(!0x21);
    modes_93b2(h, r)
}

// Listing: pair 0, 93B2
pub(super) fn modes_93b2(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::INTRO_NUMBER_PLACES, r.x as u16 + 1);
    h.ram[OBJ_YLO] = r.a;
    h.ram[CAMERA_DY] = 0x00;
    h.ram[PUSH_Y] = 0x00;
    h.ram[PUSH_Y + 1] = 0x00;
    h.ram[CAMERA_YLO] = 0x00;
    h.ram[OBJ_POSE] = 0x07;
    h.ram[OBJ_FRAME] = 0x02;
    r.a = r.nz(h.ram[OBJ_YLO]);
    if !r.zero {
        return modes_93d7(h, r);
    }
    modes_944a(h, r);
    modes_93d7(h, r)
}

// Listing: pair 0, 93D7
pub(super) fn modes_93d7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x80;
    h.ram[HUD_HIDDEN] = r.a;
    modes_93dc(h, r)
}

// Listing: pair 0, 93DC
pub(super) fn modes_93dc(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[SCENE_STEP] = r.a;
    h.ram[CAMERA_XLO] = r.a;
    h.ram[CAMERA_XHI] = r.a;
    h.ram[JUMP_TIME] = r.a;
    r.save_return(h, at::MODES_93ED);
    at::PREPARE_SCROLL
}

// Listing: pair 0, 93ED
pub(super) fn modes_93ed(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_93F0);
    at::DISPATCH_SCROLL_EFFECT
}

// Listing: pair 0, 93F0
pub(super) fn modes_93f0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PPU_MASK_SHADOW];
    r.a = r.a & 0xf9;
    h.ram[PPU_MASK_SHADOW] = r.a;
    r.x = h.ram[STAGE_EXIT];
    if !(r.x != 0) {
        r.a = r.nz(r.a | 0x06);
        h.ram[PPU_MASK_SHADOW] = r.a;
        modes_943c(h, r);
        r.save_return(h, at::MODES_9405);
        return at::MODES_843D;
    }
    r.a = r.nz(h.ram[STAGE_CONTINUES]);
    if r.negative {
        return modes_9410(h, r);
    }
    modes_943c(h, r);
    modes_9410(h, r)
}

// Listing: pair 0, 9405
pub(super) fn modes_9405(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_9410(h, r)
}

// Listing: pair 0, 9410
pub(super) fn modes_9410(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a & 0x7f;
    r.a = r.a | h.ram[GRAVITY];
    h.ram[OBJ_RENDER_FLAGS] = r.a;
    r.a = r.nz(h.ram[SHIELD]);
    if !r.negative {
        modes_9430(h, r);
        return r.resume(h);
    }
    h.ram[SHIELD_DIRECTION] = r.a;
    h.ram[OBJ_ACTIVE + 1] = r.a;
    r.a = r.nz(0x82);
    h.ram[OBJ_TYPE + 1] = r.a;
    r.save_return(h, at::MODES_9430);
    at::MODES_B283
}

// Listing: pair 0, 9430
pub(super) fn modes_9430(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9431
pub(super) fn modes_9431(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    r.x = 0x05;
    modes_9435(h, r);
}

// Listing: pair 0, 9435
pub(super) fn modes_9435(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[PATH_ACTIVE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 0, 943C
pub(super) fn modes_943c(h: &mut Hardware, r: &mut Locals) {
    h.ram[GRAVITY] = 0x00;
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.nz(r.a & 0x3f);
    h.ram[OBJ_RENDER_FLAGS] = r.a;
}

// Listing: pair 0, 944A
pub(super) fn modes_944a(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO] = 0xd0;
    h.ram[OBJ_YHI] = 0x00;
    r.a = h.ram[OBJ_XLO];
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.carry = false;
    r.add(0x18);
    h.ram[COLLISION_CELL_PTR] = r.a;
    r.a = 0x03;
    r.add(0x01);
    h.ram[COLLISION_CELL_PTR + 1] = r.a;
    r.y = 0x00;
    h.ram[ANIMATING] = r.y;
    modes_946b(h, r);
}

// Listing: pair 0, 946B
pub(super) fn modes_946b(h: &mut Hardware, r: &mut Locals) {
    if h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) >= 128 {
        modes_948a(h, r);
        return;
    }
    r.a = h.ram[COLLISION_CELL_PTR];
    r.carry = true;
    r.add(!0x14);
    h.ram[COLLISION_CELL_PTR] = r.a;
    if r.carry {
        modes_947a(h, r);
        return;
    }
    h.ram[COLLISION_CELL_PTR + 1] = h.ram[COLLISION_CELL_PTR + 1].wrapping_sub(1);
    modes_947a(h, r);
}

// Listing: pair 0, 947A
pub(super) fn modes_947a(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO];
    r.carry = true;
    r.add(!0x10);
    h.ram[OBJ_YLO] = r.a;
    modes_946b(h, r);
}

// Listing: pair 0, 9486
pub(super) fn modes_9486(h: &mut Hardware, r: &mut Locals) {
    if !(h.read(h.ptr(COLLISION_CELL_PTR).wrapping_add(r.y as u16)) < 128) {
        modes_948a(h, r);
        return;
    }
    h.ram[OBJ_POSE] = 0x07;
    r.a = r.nz(0x02);
    h.ram[OBJ_FRAME] = r.a;
}

// Listing: pair 0, 948A
pub(super) fn modes_948a(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[COLLISION_CELL_PTR];
    r.carry = true;
    r.add(!0x14);
    h.ram[COLLISION_CELL_PTR] = r.a;
    if r.carry {
        modes_9495(h, r);
        return;
    }
    h.ram[COLLISION_CELL_PTR + 1] = h.ram[COLLISION_CELL_PTR + 1].wrapping_sub(1);
    modes_9495(h, r);
}

// Listing: pair 0, 9495
pub(super) fn modes_9495(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO];
    r.carry = true;
    r.add(!0x10);
    h.ram[OBJ_YLO] = r.a;
    modes_9486(h, r);
}

// Listing: pair 0, 94AC
pub(super) fn modes_94ac(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x07;
    r.a = 0x00;
    modes_94b0(h, r)
}

// Listing: pair 0, 94B0
pub(super) fn modes_94b0(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[BOSS_WORK + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.x = 0x05;
        return modes_94b8(h, r);
    }
}

// Listing: pair 0, 94B8
pub(super) fn modes_94b8(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[STAGE_EVENT + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[SPRITE_PASS] = r.a;
        h.ram[BOSS_ACTIVE] = 0x00;
        r.a = h.ram[LEVEL];
        r.compare(r.a, 0x21);
        if !r.carry {
            return modes_94d5(h, r);
        }
        r.add(!0x21);
        r.push(h, r.a);
        r.a = 0x80;
        h.ram[BOSS_ACTIVE] = r.a;
        let v = r.pop(h);
        r.a = v;
        return modes_94d5(h, r);
    }
}

// Listing: pair 0, 94D5
pub(super) fn modes_94d5(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.a;
    r.push(h, r.a);
    r.a = h.table(tables::STAGE_WRAP, r.x as u16);
    h.ram[VERTICAL_WRAP] = r.a;
    r.a = h.table(tables::FLOW_SUBMODE, r.x as u16);
    h.ram[SUBMODE] = r.a;
    r.a = h.table(tables::STAGE_WIDTHS, r.x as u16);
    h.ram[STAGE_WIDTH] = r.a;
    r.carry = true;
    r.add(!0x01);
    h.ram[CAMERA_END + 1] = r.a;
    let v = r.pop(h);
    r.a = v;
    r.a = r.left(r.a, false);
    r.x = r.a;
    h.ram[STAGE_CLOCK_RUNNING] = 0x80;
    r.a = h.table(tables::SCROLL_EFFECTS, r.x as u16);
    h.ram[SCROLL_HANDLER_PTR] = r.a;
    r.a = h.table(tables::SCROLL_EFFECTS, r.x as u16 + 1);
    h.ram[SCROLL_HANDLER_PTR + 1] = r.a;
    r.a = h.table(tables::STAGE_NUMBERS, r.x as u16);
    h.ram[STAGE_INDEX] = r.a;
    r.a = r.nz(h.table(tables::STAGE_NUMBERS, r.x as u16 + 1));
    h.ram[STAGE_EXIT] = r.a;
    if r.zero {
        return modes_9513(h, r);
    }
    r.a = 0x00;
    h.ram[STAGE_PREPARED] = r.a;
    h.ram[STAGE_CLOCK_RUNNING] = r.a;
    modes_9513(h, r)
}

// Listing: pair 0, 9513
pub(super) fn modes_9513(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.table(tables::INTRO_NUMBER_PLACES, r.x as u16);
    h.ram[OBJ_XLO] = r.a;
    h.ram[OBJ_XHI] = 0x00;
    h.ram[OBJ_YHI] = 0x00;
    r.a = r.nz(h.ram[STAGE_CONTINUES]);
    if r.negative {
        return modes_952d(h, r);
    }
    r.a = 0x0f;
    r.x = r.nz(0x04);
    r.save_return(h, at::MODES_952D);
    at::CALL_BANKED
}

// Listing: pair 0, 952D
pub(super) fn modes_952d(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_9431(h, r);
    modes_9fb8(h, r);
    at::MODES_837B
}

// Listing: pair 0, 9536
pub(super) fn modes_9536(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[CAMERA_END];
    r.carry = false;
    r.add(0xe4);
    h.ram[STAGE_END] = r.a;
    r.a = h.ram[CAMERA_END + 1];
    r.add(0x00);
    h.ram[STAGE_END + 1] = r.a;
}

// Listing: pair 0, 9548
pub(super) fn modes_9548(h: &mut Hardware, r: &mut Locals) {
    if r.a & 0x02 != 0 {
        modes_955f(h, r);
        return;
    }
    r.a = h.ram[NMI_COUNT];
    r.compare(r.a, 0x10);
    if !r.carry {
        modes_955f(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a & 0xf0;
    r.a = r.a | 0x01;
    h.ram[OBJ_RENDER_FLAGS] = r.a;
    modes_9567(h, r);
}

// Listing: pair 0, 955F
pub(super) fn modes_955f(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a & 0xf0;
    h.ram[OBJ_RENDER_FLAGS] = r.a;
    modes_9567(h, r);
}

// Listing: pair 0, 9567
pub(super) fn modes_9567(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(h.ram[ATTACKER]);
    if r.zero {
        modes_957d(h, r);
        return;
    }
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    r.a = r.nz(r.a & 0x01);
    if !r.zero {
        modes_957d(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0xf0;
    r.a = r.nz(r.a | 0x01);
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    modes_957d(h, r);
}

// Listing: pair 0, 957D
pub(super) fn modes_957d(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 957E
pub(super) fn lost_life_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[NMI_COUNT];
    r.compare(r.a, 0x20);
    if !r.carry {
        modes_9548(h, r);
        return r.resume(h);
    }
    if !(h.ram[HEALTH] >= 128) {
        h.ram[FACING] = 0x80;
        r.a = 0x00;
        h.ram[TURNING] = r.a;
        r.x = 0x03;
        return modes_9595(h, r);
    }
    h.ram[HEALTH] = 0x00;
    h.ram[OBJ_TYPE] = 0x00;
    h.ram[BLINK_TIME] = 0xb4;
    r.a = h.ram[SAVED_MODE];
    h.ram[MODE] = r.a;
    r.a = h.ram[SAVED_SUBMODE];
    h.ram[SUBMODE] = r.a;
    r.a = 0x80;
    h.ram[SLOT_ZERO_MASK] = r.a;
    r.x = h.ram[ATTACKER];
    if r.x != 0 {
        return modes_95e0(h, r);
    }
    r.x = h.ram[DEFEAT_CAUSE];
    if r.x == 0 {
        return modes_9602(h, r);
    }
    modes_95e0(h, r)
}

// Listing: pair 0, 9595
pub(super) fn modes_9595(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::FLOW_VALUES, r.x as u16 + 8);
        h.ram[short(PALETTE_BUFFER + 8, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        r.save_return(h, at::MODES_95A0);
        return at::QUEUE_PALETTE;
    }
}

// Listing: pair 0, 95A0
pub(super) fn modes_95a0(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_955f(h, r);
    r.a = 0x00;
    r.x = r.nz(0x02);
    r.save_return(h, at::MODES_95AA);
    at::CALL_BANKED
}

// Listing: pair 0, 95AA
pub(super) fn modes_95aa(h: &mut Hardware, r: &mut Locals) {
    h.ram[PRIORITY_SOUND] = 0x09;
    r.a = 0x01;
    h.ram[MUSIC_REQUEST] = r.a;
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.a = h.ram[NMI_COUNT];
    modes_9548(h, r);
}

// Listing: pair 0, 95E0
pub(super) fn modes_95e0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    if r.a & 0x01 != 0 {
        return modes_9602(h, r);
    }
    h.ram[OBJ_POSE + r.x as usize] = 0x80;
    h.ram[OBJ_STATE + r.x as usize] = 0x01;
    r.a = 0x00;
    h.ram[OBJ_PHASE + r.x as usize] = r.a;
    h.ram[OBJ_DELAY + r.x as usize] = r.a;
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    h.ram[COLLISION_FLAGS + r.x as usize] = r.a;
    modes_9602(h, r)
}

// Listing: pair 0, 9602
pub(super) fn modes_9602(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x03;
    modes_9604(h, r)
}

// Listing: pair 0, 9604
pub(super) fn modes_9604(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::FLOW_VALUES, r.x as u16 + 4);
        h.ram[short(PALETTE_BUFFER + 12, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP + 12, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.a = r.nz(h.ram[BACKDROP_COLOR]);
        h.ram[PALETTE_BUFFER + 15] = r.a;
        h.ram[PALETTE_BACKUP + 15] = r.a;
        r.save_return(h, at::MODES_961A);
        return at::QUEUE_PALETTE;
    }
}

// Listing: pair 0, 961A
pub(super) fn modes_961a(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_955f(h, r);
    r.a = 0x00;
    r.x = r.nz(0x02);
    at::CALL_BANKED
}

// Listing: pair 0, 9634
pub(super) fn lost_life_01(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[ATTACKER];
    if r.x == 0 {
        modes_966a(h, r);
        return;
    }
    r.a = h.ram[OBJ_TYPE + r.x as usize];
    if r.a < 0x35 {
        modes_966a(h, r);
        return;
    }
    if r.a >= 0x37 {
        modes_966a(h, r);
        return;
    }
    r.a = h.ram[OBJ_YLO];
    r.carry = true;
    r.add(!h.ram[CAMERA_YLO]);
    h.ram[OBJ_YLO] = r.a;
    if r.carry {
        modes_965d(h, r);
        return;
    }
    r.compare(r.a, 0xf0);
    if !r.carry {
        modes_965b(h, r);
        return;
    }
    r.a = r.nz(0xff);
    h.ram[OBJ_YHI] = r.a;
    if !r.zero {
        modes_9666(h, r);
        return;
    }
    modes_965b(h, r);
}

// Listing: pair 0, 965B
pub(super) fn modes_965b(h: &mut Hardware, r: &mut Locals) {
    r.add(0xf0);
    modes_965d(h, r);
}

// Listing: pair 0, 965D
pub(super) fn modes_965d(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        modes_9663(h, r);
        return;
    }
    r.add(!0xf0);
    modes_9663(h, r);
}

// Listing: pair 0, 9663
pub(super) fn modes_9663(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO] = r.a;
    modes_9666(h, r);
}

// Listing: pair 0, 9666
pub(super) fn modes_9666(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[VERTICAL_WRAP] = r.a;
    modes_966a(h, r);
}

// Listing: pair 0, 966A
pub(super) fn modes_966a(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x17;
    modes_966c(h, r);
}

// Listing: pair 0, 966C
pub(super) fn modes_966c(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = 0x80;
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        h.ram[OBJ_DELAY] = 0x00;
        h.ram[BLINK_TIME] = 0x00;
        h.ram[SLOT_ZERO_MASK] = 0x80;
        h.ram[OBJ_TYPE] = 0x02;
        r.a = h.ram[OBJ_XLO];
        r.carry = true;
        r.add(!0x10);
        h.ram[OBJ_XLO] = r.a;
        if r.carry {
            modes_9698(h, r);
            return;
        }
        h.ram[OBJ_XHI] = h.ram[OBJ_XHI].wrapping_sub(1);
        modes_9698(h, r);
        return;
    }
}

// Listing: pair 0, 9698
pub(super) fn modes_9698(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_YLO];
    r.carry = true;
    r.add(!0x10);
    h.ram[OBJ_YLO] = r.a;
    r.y = h.ram[VERTICAL_WRAP];
    if r.y != 0 {
        if r.carry {
            modes_96b1(h, r);
            return;
        }
        r.add(0xf0);
        modes_96b1(h, r);
        return;
    }
    if r.carry {
        modes_96bf(h, r);
        return;
    }
    h.ram[OBJ_YHI] = h.ram[OBJ_YHI].wrapping_sub(1);
    modes_96bf(h, r);
}

// Listing: pair 0, 96B1
pub(super) fn modes_96b1(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0xf0);
    if !r.carry {
        modes_96b7(h, r);
        return;
    }
    r.add(!0xf0);
    modes_96b7(h, r);
}

// Listing: pair 0, 96B7
pub(super) fn modes_96b7(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_YLO] = r.a;
    r.a = 0x00;
    h.ram[OBJ_YHI] = r.a;
    modes_96bf(h, r);
}

// Listing: pair 0, 96BF
pub(super) fn modes_96bf(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_POSE] = 0x00;
    h.ram[OBJ_FRAME] = 0x00;
    h.ram[GAME_TICK] = 0x03;
    h.ram[CHR_BANKS + 3] = 0xa3;
    r.a = h.table(tables::LOST_LIFE_01_VALUES, 5);
    h.ram[CHR_BANKS + 4] = r.a;
    r.a = h.table(tables::LOST_LIFE_01_VALUES_2, 0);
    h.ram[CHR_BANKS + 5] = r.a;
    h.ram[OBJ_RENDER_FLAGS] = 0x01;
    r.a = 0x80;
    h.ram[CHR_DIRTY] = r.a;
    h.ram[HUD_HIDDEN] = r.a;
    h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
}

// Listing: pair 0, 96EC
pub(super) fn lost_life_02(h: &mut Hardware, r: &mut Locals) {
    h.ram[GAME_TICK] = r.nz(h.ram[GAME_TICK].wrapping_sub(1));
    if !(r.zero) {
        return;
    }
    r.a = 0x03;
    h.ram[GAME_TICK] = r.a;
    h.ram[OBJ_FRAME] = h.ram[OBJ_FRAME].wrapping_add(1);
    r.x = h.ram[OBJ_POSE];
    r.a = h.ram[OBJ_FRAME];
    r.compare(r.a, h.table(tables::LOST_LIFE_01_VALUES, r.x as u16));
    if !(r.zero) {
        return;
    }
    r.a = 0x00;
    h.ram[OBJ_FRAME] = r.a;
    h.ram[OBJ_POSE] = h.ram[OBJ_POSE].wrapping_add(1);
    r.x = h.ram[OBJ_POSE];
    r.compare(r.x, 0x05);
    if r.zero {
        h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
        h.ram[OBJ_POSE] = 0x04;
        h.ram[OBJ_FRAME] = 0x00;
        r.a = r.nz(0x3c);
        h.ram[GAME_TICK] = r.a;
        return;
    }
    r.a = h.table(tables::LOST_LIFE_01_VALUES, r.x as u16 + 5);
    h.ram[CHR_BANKS + 4] = r.a;
    r.a = h.table(tables::LOST_LIFE_01_VALUES_2, r.x as u16);
    h.ram[CHR_BANKS + 5] = r.a;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
    modes_9724(h, r);
}

// Listing: pair 0, 9724
pub(super) fn modes_9724(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9745
pub(super) fn lost_life_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[GAME_TICK] = r.nz(h.ram[GAME_TICK].wrapping_sub(1));
    if !r.zero {
        modes_9724(h, r);
        return r.resume(h);
    }
    h.ram[SKIP_SPRITE_BUILD] = 0x80;
    r.a = 0x00;
    h.ram[TIMER_DIGITS] = r.a;
    h.ram[TIMER_DIGITS + 1] = r.a;
    h.ram[TIMER_DIGITS + 2] = r.a;
    h.ram[TIMER_DIVIDER] = r.a;
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.a = h.ram[LIVES];
    r.carry = true;
    r.add(!0x01);
    if !r.carry {
        return modes_977d(h, r);
    }
    h.ram[LIVES] = r.a;
    h.ram[FACING] = 0x80;
    h.ram[TURNING] = 0x00;
    h.ram[OBJ_TYPE] = 0x00;
    h.ram[MODE] = 0x05;
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    h.ram[GRAVITY] = r.a;
    modes_977d(h, r)
}

// Listing: pair 0, 977D
pub(super) fn modes_977d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x00);
    h.ram[CAMERA_YLO] = r.a;
    at::COMMON_CA1C
}

// Listing: pair 0, 9785
pub(super) fn lost_life_04(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.x = 0x00;
    r.a = 0xf0;
    modes_978b(h, r)
}

// Listing: pair 0, 978B
pub(super) fn modes_978b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_add(1);
        if r.x != 0 {
            continue;
        }
        h.ram[SCENE_STEP] = r.x;
        h.ram[CAMERA_X_FRACTION] = r.x;
        r.a = h.ram[SCORE_DIGITS + 6];
        if r.a != 0 {
            return modes_97aa(h, r);
        }
        r.x = 0x05;
        return modes_979d(h, r);
    }
}

// Listing: pair 0, 979D
pub(super) fn modes_979d(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        if h.ram[short(SCORE_DIGITS, r.x)] != 0 {
            return modes_97a8(h, r);
        }
        r.a = 0xf2;
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        return modes_97a8(h, r);
    }
}

// Listing: pair 0, 97A8
pub(super) fn modes_97a8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0xf2;
    modes_97aa(h, r)
}

// Listing: pair 0, 97AA
pub(super) fn modes_97aa(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[BONUS_SUM] = r.a;
    if h.ram[STAGE_EXIT] != 0 {
        return modes_97b4(h, r);
    }
    h.ram[LEVEL] = h.ram[LEVEL].wrapping_sub(1);
    modes_97b4(h, r)
}

// Listing: pair 0, 97B4
pub(super) fn modes_97b4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x01;
    modes_9fdb(h, r)
}

// Listing: pair 0, 97B9
pub(super) fn lost_life_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PAD1];
    r.a = r.a & 0x08;
    if r.a != 0 {
        h.ram[BUTTON_LATCH] = r.a;
        r.a = 0x01;
        h.ram[MUSIC_REQUEST] = r.a;
        h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
        return at::COMMON_CA1C;
    }
    h.ram[SCENE_STEP] = h.ram[SCENE_STEP].wrapping_add(1);
    r.a = h.ram[SCENE_STEP];
    r.a = r.a & 0x1c;
    r.x = r.a;
    r.y = 0x03;
    modes_97ca(h, r)
}

// Listing: pair 0, 97CA
pub(super) fn modes_97ca(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::LOST_LIFE_05_VALUES, r.x as u16);
        h.ram[PALETTE_BUFFER + 20 + r.y as usize] = r.a;
        r.x = r.x.wrapping_add(1);
        r.y = r.nz(r.y.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return at::QUEUE_PALETTE;
    }
}

// Listing: pair 0, 97E4
pub(super) fn lost_life_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[SUBMODE]);
    r.push(h, r.a);
    r.save_return(h, at::MODES_97EA);
    at::MODES_94AC
}

// Listing: pair 0, 97EA
pub(super) fn modes_97ea(h: &mut Hardware, r: &mut Locals) -> u16 {
    let v = r.pop(h);
    r.a = r.nz(v);
    h.ram[SUBMODE] = r.a;
    super::common::suppress_video(h, r);
    r.a = 0x1f;
    h.ram[WORK7B] = r.a;
    at::MODES_97F4
}

// Listing: pair 0, 97F4
pub(super) fn modes_97f4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[WORK7B]);
    r.save_return(h, at::MODES_97F9);
    at::MODES_BA71
}

// Listing: pair 0, 97F9
pub(super) fn modes_97f9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_97FC);
    at::PROCESS_VRAM_QUEUE
}

// Listing: pair 0, 97FC
pub(super) fn modes_97fc(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[QUEUE_READ] = 0x01;
    r.a = 0x00;
    h.ram[QUEUE_WRITE] = r.a;
    h.ram[WORK7B] = r.nz(h.ram[WORK7B].wrapping_sub(1));
    if !r.negative {
        return at::MODES_97F4;
    }
    modes_9942(h, r);
    r.a = r.nz(0x00);
    h.ram[SKIP_VIDEO] = r.a;
    h.ram[SCROLL_X] = r.a;
    h.ram[SCROLL_Y] = r.a;
    h.ram[GRAVITY] = r.a;
    h.ram[WEAPON] = r.a;
    h.ram[SHIELD] = r.a;
    h.ram[GRAVITY_ATTACK] = r.a;
    h.ram[SCENE_DELAY] = r.a;
    h.ram[SCENE_STEP] = r.a;
    r.save_return(h, at::MODES_9828);
    at::DISPATCH_SCROLL_EFFECT
}

// Listing: pair 0, 9828
pub(super) fn modes_9828(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x78;
    h.ram[CHR_BANKS + 2] = r.x;
    r.x = r.x.wrapping_add(1);
    h.ram[CHR_BANKS + 3] = r.x;
    r.x = r.x.wrapping_add(1);
    h.ram[CHR_BANKS + 4] = r.x;
    r.x = r.x.wrapping_add(1);
    h.ram[CHR_BANKS + 5] = r.x;
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        return modes_9841(h, r);
    }
    r.add(!0x21);
    modes_9841(h, r)
}

// Listing: pair 0, 9841
pub(super) fn modes_9841(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.a;
    r.a = h.table(tables::LOST_LIFE_06_TILE_BANKS, r.x as u16);
    h.ram[CHR_BANKS] = r.a;
    h.ram[CHR_DIRTY] = 0x80;
    r.a = h.ram[PPU_CTRL_SHADOW];
    r.a = r.nz(r.a & 0xfe);
    h.ram[PPU_CTRL_SHADOW] = r.a;
    modes_9210(h, r);
    r.save_return(h, at::MODES_9859);
    at::MODES_832B
}

// Listing: pair 0, 9859
pub(super) fn modes_9859(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x07;
    modes_985b(h, r);
}

// Listing: pair 0, 985B
pub(super) fn modes_985b(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::LOST_LIFE_06_VALUES, r.x as u16);
        h.ram[indexed(PALETTE_BACKUP + 8, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.x = r.nz(0x1c);
        modes_986c(h, r);
        h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
        return;
    }
}

// Listing: pair 0, 986C
pub(super) fn modes_986c(h: &mut Hardware, r: &mut Locals) {
    r.y = 0x04;
    modes_986e(h, r);
}

// Listing: pair 0, 986E
pub(super) fn modes_986e(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[indexed(PALETTE_BACKUP, r.x)];
    r.compare(r.a, 0x10);
    if r.carry {
        modes_9879(h, r);
        return;
    }
    r.a = 0x0f;
    if r.a != 0 {
        modes_987b(h, r);
        return;
    }
    modes_9879(h, r);
}

// Listing: pair 0, 9879
pub(super) fn modes_9879(h: &mut Hardware, r: &mut Locals) {
    r.add(!0x10);
    modes_987b(h, r);
}

// Listing: pair 0, 987B
pub(super) fn modes_987b(h: &mut Hardware, r: &mut Locals) {
    h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.y = r.y.wrapping_sub(1);
    if r.y != 0 {
        modes_986e(h, r);
        return;
    }
    r.a = r.nz(0x80);
    h.ram[FADE_CHANGED] = r.a;
}

// Listing: pair 0, 9888
pub(super) fn lost_life_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_988B);
    at::MODES_98D6
}

// Listing: pair 0, 988B
pub(super) fn modes_988b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[SCENE_STEP]);
    if !(!r.zero) {
        r.save_return(h, at::MODES_9893);
        return at::COMMON_CA94;
    }
    h.ram[SCENE_DELAY] = r.nz(h.ram[SCENE_DELAY].wrapping_sub(1));
    if !r.zero {
        modes_98d0(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::MODES_98B9);
    at::COMMON_CA94
}

// Listing: pair 0, 9893
pub(super) fn modes_9893(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[FADE_CHANGED]);
    if !r.zero {
        modes_98d5(h, r);
        return r.resume(h);
    }
    r.a = r.nz(0x01);
    h.ram[SCENE_DELAY] = r.a;
    h.ram[SCENE_STEP] = r.a;
    h.ram[FADE_CHANGED] = r.a;
    r.save_return(h, at::MODES_98A6);
    at::MODES_834D
}

// Listing: pair 0, 98A6
pub(super) fn modes_98a6(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(0x10);
    modes_986c(h, r);
    modes_986c(h, r);
    modes_986c(h, r);
}

// Listing: pair 0, 98B9
pub(super) fn modes_98b9(h: &mut Hardware, r: &mut Locals) {
    if h.ram[FADE_CHANGED] != 0 {
        modes_98d0(h, r);
        return;
    }
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.a = r.nz(0x00);
    h.ram[SCENE_DELAY] = r.a;
    h.ram[SCENE_STEP] = r.a;
    modes_9a3c(h, r);
    r.a = 0x39;
    h.ram[MUSIC_REQUEST] = r.a;
    modes_98d0(h, r);
}

// Listing: pair 0, 98D0
pub(super) fn modes_98d0(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x01);
    h.ram[SCENE_DELAY] = r.a;
    modes_98d5(h, r);
}

// Listing: pair 0, 98D5
pub(super) fn modes_98d5(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 98D6
pub(super) fn modes_98d6(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[PATH_ACTIVE]);
    if !(!r.negative) {
        modes_9f36(h, r);
        return at::DISPATCH_SCROLL_EFFECT;
    }
    r.a = h.ram[CAMERA_X_FRACTION];
    r.carry = false;
    r.add(0x80);
    h.ram[CAMERA_X_FRACTION] = r.a;
    r.a = h.ram[SCROLL_X];
    r.add(0x01);
    h.ram[SCROLL_X] = r.a;
    h.ram[CAMERA_XLO] = r.a;
    if !r.carry {
        return at::DISPATCH_SCROLL_EFFECT;
    }
    r.a = h.ram[PPU_CTRL_SHADOW];
    r.a = r.nz(r.a ^ 0x01);
    h.ram[PPU_CTRL_SHADOW] = r.a;
    at::DISPATCH_SCROLL_EFFECT
}

// Listing: pair 0, 98FE
pub(super) fn lost_life_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9901);
    at::MODES_98D6
}

// Listing: pair 0, 9901
pub(super) fn modes_9901(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_999e(h, r);
    r.a = h.ram[PAD1];
    if !(r.a & 0x08 != 0) {
        r.a = h.ram[BUTTON_LATCH];
        r.a = r.a & 0xf7;
        h.ram[BUTTON_LATCH] = r.a;
        modes_9912(h, r);
        return r.resume(h);
    }
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.nz(r.a & 0x08);
    if !r.zero {
        modes_9912(h, r);
        return r.resume(h);
    }
    modes_99d1(h, r);
    r.a = 0x01;
    h.ram[PRIORITY_SOUND] = r.a;
    h.ram[MUSIC_REQUEST] = r.a;
    if h.ram[SCENE_DELAY] >= 128 {
        h.ram[SUBMODE] = 0x00;
        r.a = r.nz(0x0a);
        h.ram[MODE] = r.a;
        return at::MODES_BD97;
    }
    h.ram[LIVES] = 0x02;
    h.ram[MODE] = 0x05;
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    h.ram[OBJ_TYPE] = r.a;
    r.x = 0x05;
    modes_9977(h, r)
}

// Listing: pair 0, 9912
pub(super) fn modes_9912(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[PAD1];
    if r.a & 0x04 != 0 {
        r.a = h.ram[BUTTON_LATCH];
        r.a = r.nz(r.a & 0x04);
        if !r.zero {
            modes_994d(h, r);
            return;
        }
        r.a = h.ram[BUTTON_LATCH];
        r.a = r.a | 0x04;
        h.ram[BUTTON_LATCH] = r.a;
        r.a = h.ram[SCENE_DELAY];
        r.a = r.nz(r.a ^ 0x80);
        h.ram[SCENE_DELAY] = r.a;
        return;
    }
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.a & 0xfb;
    h.ram[BUTTON_LATCH] = r.a;
    r.a = h.ram[PAD1];
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    if r.negative {
        r.a = r.nz(0x80);
        h.ram[SCENE_DELAY] = r.a;
        modes_994d(h, r);
        return;
    }
    r.a = r.left(r.a, false);
    if !(r.negative) {
        return;
    }
    modes_9942(h, r);
}

// Listing: pair 0, 9942
pub(super) fn modes_9942(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[SCENE_DELAY] = r.a;
}

// Listing: pair 0, 994D
pub(super) fn modes_994d(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9977
pub(super) fn modes_9977(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[SECOND_SCORE + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.x = 0x03;
        return modes_997f(h, r);
    }
}

// Listing: pair 0, 997F
pub(super) fn modes_997f(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[short(SCORE_DIGITS + 2, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[SCORE_DIGITS + 6] = r.a;
        r.a = h.ram[SCORE_DIGITS + 1];
        r.compare(r.a, 0x0a);
        if !r.negative {
            return at::COMMON_CA1C;
        }
        r.a = r.nz(0x00);
        h.ram[SCORE_DIGITS + 1] = r.a;
        return at::COMMON_CA1C;
    }
}

// Listing: pair 0, 999E
pub(super) fn modes_999e(h: &mut Hardware, r: &mut Locals) {
    if !(h.ram[SCENE_DELAY] >= 128) {
        r.a = r.nz(h.ram[SCENE_STEP]);
        if r.zero {
            modes_99d0(h, r);
            return;
        }
        h.ram[SCENE_STEP] = h.ram[SCENE_STEP].wrapping_sub(1);
        modes_99b8(h, r);
        return;
    }
    r.a = h.ram[SCENE_STEP];
    r.compare(r.a, 0x05);
    if r.zero {
        modes_99d0(h, r);
        return;
    }
    h.ram[SCENE_STEP] = h.ram[SCENE_STEP].wrapping_add(1);
    modes_99b8(h, r);
}

// Listing: pair 0, 99B8
pub(super) fn modes_99b8(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[SCENE_STEP];
    r.a = h.table(tables::HIGH_NIBBLES, r.x as u16);
    r.y = r.a;
    r.x = 0x00;
    modes_99c1(h, r);
}

// Listing: pair 0, 99C1
pub(super) fn modes_99c1(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::FLOW_SPRITE_TILE, r.y as u16);
        h.ram[OAM_TILE + r.x as usize] = r.a;
        r.y = r.y.wrapping_add(1);
        r.a = h.table(tables::ADVANCE_OAM_SLOT_WORK61, r.x as u16);
        r.x = r.a;
        r.compare(r.x, 0x40);
        if !r.zero {
            continue;
        }
        modes_99d0(h, r);
        return;
    }
}

// Listing: pair 0, 99D0
pub(super) fn modes_99d0(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 99D1
pub(super) fn modes_99d1(h: &mut Hardware, r: &mut Locals) {
    r.a = 0xf0;
    r.x = 0x00;
    modes_99d5(h, r);
}

// Listing: pair 0, 99D5
pub(super) fn modes_99d5(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_add(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 0, 9A3C
pub(super) fn modes_9a3c(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x3f;
    modes_9a3e(h, r);
}

// Listing: pair 0, 9A3E
pub(super) fn modes_9a3e(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.table(tables::FLOW_SPRITE_Y, r.x as u16);
        h.ram[OAM_Y + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        modes_99b8(h, r);
        return;
    }
}

// Listing: pair 0, 9AF0
pub(super) fn init_video_buffers(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x1f;
    modes_9af2(h, r)
}

// Listing: pair 0, 9AF2
pub(super) fn modes_9af2(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = 0x0f;
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[FADE_THROUGH_WHITE] = 0x00;
        h.ram[CAMERA_END] = 0x00;
        r.a = r.nz(0x00);
        r.save_return(h, at::MODES_9B09);
        return at::SET_MIRRORING;
    }
}

// Listing: pair 0, 9B09
pub(super) fn modes_9b09(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x05;
    modes_9b0b(h, r)
}

// Listing: pair 0, 9B0B
pub(super) fn modes_9b0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::INIT_VIDEO_BUFFERS_TILE_BANKS, r.x as u16);
        h.ram[indexed(CHR_BANKS, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.a = 0x80;
        h.ram[CHR_DIRTY] = r.a;
        h.ram[QUEUE_READ] = r.nz(h.ram[QUEUE_READ].wrapping_add(1));
        return at::QUEUE_PALETTE;
    }
}

// Listing: pair 0, 9ED7
pub(super) fn modes_9ed7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[PATH_DIRECTION];
    r.a = h.table(tables::FLOW_VALUES_2, r.x as u16);
    h.ram[PATH_DX] = r.a;
    r.a = h.table(tables::FLOW_VALUES_3, r.x as u16);
    h.ram[PATH_DY] = r.a;
    h.ram[PATH_X] = r.nz(h.ram[PATH_X].wrapping_add(1));
    if !r.zero {
        return modes_9eee(h, r);
    }
    h.ram[PATH_X + 1] = r.nz(h.ram[PATH_X + 1].wrapping_add(1));
    modes_9eee(h, r)
}

// Listing: pair 0, 9EEE
pub(super) fn modes_9eee(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_9EF1);
    at::MODES_9F44
}

// Listing: pair 0, 9EF1
pub(super) fn modes_9ef1(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_9f67(h, r);
    h.ram[PATH_TIME] = r.nz(h.ram[PATH_TIME].wrapping_sub(1));
    if !r.zero {
        modes_9f0e(h, r);
        return r.resume(h);
    }
    h.ram[PATH_STEP] = h.ram[PATH_STEP].wrapping_add(1);
    r.a = h.ram[PATH_STEP];
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.a = h.read(h.ptr(STAGE_PATH_PTR).wrapping_add(r.y as u16));
    if r.a >= 128 {
        r.a = 0x03;
        r.x = r.nz(0x02);
        r.save_return(h, at::MODES_9F16);
        return at::CALL_BANKED;
    }
    h.ram[PATH_DIRECTION] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = r.nz(h.read(h.ptr(STAGE_PATH_PTR).wrapping_add(r.y as u16)));
    h.ram[PATH_TIME] = r.a;
    modes_9f0e(h, r);
    r.resume(h)
}

// Listing: pair 0, 9F0E
pub(super) fn modes_9f0e(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, 9F16
pub(super) fn modes_9f16(h: &mut Hardware, r: &mut Locals) {
    if h.ram[STAGE_EXIT] != 0 {
        modes_9f31(h, r);
        return;
    }
    r.a = h.ram[STAGE_INDEX];
    r.compare(r.a, 0x04);
    if !r.zero {
        modes_9f31(h, r);
        return;
    }
    h.ram[SUBMODE] = r.a;
    h.ram[MODE] = 0x06;
    r.a = r.nz(0x00);
    h.ram[STAGE_CLOCK_SECONDS] = r.a;
    h.ram[STAGE_CLOCK_SECONDS + 1] = r.a;
}

// Listing: pair 0, 9F31
pub(super) fn modes_9f31(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x05);
    h.ram[SUBMODE] = r.a;
}

// Listing: pair 0, 9F36
pub(super) fn modes_9f36(h: &mut Hardware, r: &mut Locals) {
    h.ram[PATH_X] = r.nz(h.ram[PATH_X].wrapping_add(1));
    if !r.zero {
        modes_9f3e(h, r);
        return;
    }
    h.ram[PATH_X] = h.ram[PATH_X].wrapping_add(1);
    modes_9f3e(h, r);
}

// Listing: pair 0, 9F3E
pub(super) fn modes_9f3e(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[PATH_DIRECTION] = r.a;
}

// Listing: pair 0, 9F44
pub(super) fn modes_9f44(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[PATH_X];
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    r.a = r.right(r.a, false);
    h.ram[WORK5F] = r.a;
    r.a = h.ram[PATH_X + 1];
    r.a = r.a & 0x0f;
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.left(r.a, false);
    r.a = r.a | h.ram[WORK5F];
    h.ram[PATH_COLUMN] = r.a;
    r.compare(r.a, h.ram[PATH_LAST_COLUMN]);
    if r.zero {
        return r.resume(h);
    }
    h.ram[PATH_LAST_COLUMN] = r.a;
    at::COMMON_CCA6
}

// Listing: pair 0, 9F67
pub(super) fn modes_9f67(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x17;
    modes_9f69(h, r);
}

// Listing: pair 0, 9F69
pub(super) fn modes_9f69(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_ACTIVE + r.x as usize];
    if r.a == 0 {
        modes_9fb2(h, r);
        return;
    }
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    if r.a & 0x10 != 0 {
        modes_9f97(h, r);
        return;
    }
    r.a = h.ram[VISIBLE + r.x as usize];
    if r.a >= 128 {
        modes_9fb2(h, r);
        return;
    }
    r.a = h.ram[VELOCITY_X + r.x as usize];
    if r.a != 0 {
        modes_9fb2(h, r);
        return;
    }
    r.a = h.ram[VELOCITY_Y + r.x as usize];
    if r.a != 0 {
        modes_9fb2(h, r);
        return;
    }
    r.a = r.nz(h.ram[OBJ_ACTIVE + r.x as usize]);
    if r.zero {
        modes_9f8b(h, r);
        return;
    }
    if !r.negative {
        modes_9fb2(h, r);
        return;
    }
    modes_9f8b(h, r);
}

// Listing: pair 0, 9F8B
pub(super) fn modes_9f8b(h: &mut Hardware, r: &mut Locals) {
    if h.ram[OBJ_ACTIVE + r.x as usize] < 128 {
        modes_9f9c(h, r);
        return;
    }
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + r.x as usize] = r.a;
    if !r.zero {
        modes_9fb2(h, r);
        return;
    }
    modes_9f97(h, r);
}

// Listing: pair 0, 9F97
pub(super) fn modes_9f97(h: &mut Hardware, r: &mut Locals) {
    if h.ram[VISIBLE + r.x as usize] < 128 {
        modes_9f8b(h, r);
        return;
    }
    modes_9f9c(h, r);
}

// Listing: pair 0, 9F9C
pub(super) fn modes_9f9c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[VELOCITY_X + r.x as usize];
    if r.a != 0 {
        modes_9fb2(h, r);
        return;
    }
    r.a = h.ram[VELOCITY_Y + r.x as usize];
    if r.a != 0 {
        modes_9fb2(h, r);
        return;
    }
    r.a = h.ram[PATH_DX];
    h.ram[VELOCITY_X + r.x as usize] = r.a;
    r.a = h.ram[PATH_DY];
    h.ram[VELOCITY_Y + r.x as usize] = r.a;
    modes_9fb2(h, r);
}

// Listing: pair 0, 9FB2
pub(super) fn modes_9fb2(h: &mut Hardware, r: &mut Locals) {
    r.x = r.x.wrapping_sub(1);
    r.compare(r.x, 0x03);
    if !(!r.zero) {
        return;
    }
    modes_9f69(h, r);
}

// Listing: pair 0, 9FB8
pub(super) fn modes_9fb8(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LEVEL];
    r.y = r.a;
    r.a = r.left(r.a, false);
    r.x = r.a;
    r.a = h.table(tables::FLOW_VALUES_4, r.y as u16);
    h.ram[PATH_ACTIVE] = r.a;
    r.a = h.table(tables::STAGE_PATHS, r.x as u16);
    h.ram[STAGE_PATH_PTR] = r.a;
    r.a = h.table(tables::STAGE_PATHS, r.x as u16 + 1);
    h.ram[STAGE_PATH_PTR + 1] = r.a;
    r.y = 0x00;
    r.a = h.read(h.ptr(STAGE_PATH_PTR).wrapping_add(r.y as u16));
    h.ram[PATH_DIRECTION] = r.a;
    r.y = r.y.wrapping_add(1);
    r.a = r.nz(h.read(h.ptr(STAGE_PATH_PTR).wrapping_add(r.y as u16)));
    h.ram[PATH_TIME] = r.a;
}

// Listing: pair 0, 9FDB
pub(super) fn modes_9fdb(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SCREEN_NUMBER] = r.a;
    r.a = 0x00;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, 9FE5
pub(super) fn screen_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x02;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, 9FEC
pub(super) fn screen_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x01;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, A0EF
pub(super) fn stage_clear_0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = h.ram[QUEUE_WRITE];
    r.a = 0x04;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x22;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x12;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = 0x06;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.a = h.ram[SPRITE_PASS];
    if r.a & 0x0f != 0 {
        return modes_a10f(h, r);
    }
    h.ram[CLEAR_COUNTER] = h.ram[CLEAR_COUNTER].wrapping_sub(1);
    modes_a10f(h, r)
}

// Listing: pair 0, A10F
pub(super) fn modes_a10f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = 0x05;
    modes_a111(h, r)
}

// Listing: pair 0, A111
pub(super) fn modes_a111(h: &mut Hardware, r: &mut Locals) -> u16 {
    if r.y == h.ram[CLEAR_COUNTER] {
        return modes_a128(h, r);
    }
    r.a = h.ram[SCORE_DIGITS + r.y as usize];
    if r.a < 128 {
        return modes_a11d(h, r);
    }
    r.a = 0x92;
    modes_a11d(h, r)
}

// Listing: pair 0, A11D
pub(super) fn modes_a11d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.carry = false;
    r.add(0xe0);
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.x = r.x.wrapping_add(1);
    r.y = r.nz(r.y.wrapping_sub(1));
    if !r.negative {
        return at::MODES_A111;
    }
    if r.negative {
        return modes_a140(h, r);
    }
    modes_a128(h, r)
}

// Listing: pair 0, A128
pub(super) fn modes_a128(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[RANDOM_SEED];
    r.a = r.a & 0x07;
    modes_a12d(h, r)
}

// Listing: pair 0, A12D
pub(super) fn modes_a12d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.a | 0xe0;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    r.a = r.a & 0x0f;
    r.carry = false;
    r.add(0x07);
    r.compare(r.a, 0x0a);
    if !r.carry {
        return modes_a13c(h, r);
    }
    r.add(!0x0a);
    modes_a13c(h, r)
}

// Listing: pair 0, A13C
pub(super) fn modes_a13c(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.x.wrapping_add(1);
    r.y = r.y.wrapping_sub(1);
    if r.y < 128 {
        return at::MODES_A12D;
    }
    modes_a140(h, r)
}

// Listing: pair 0, A140
pub(super) fn modes_a140(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[short(VRAM_QUEUE, r.x)] = r.a;
    h.ram[QUEUE_WRITE] = r.x;
    h.ram[QUEUE_READ] = r.a;
    r.a = r.nz(h.ram[CLEAR_COUNTER]);
    if !r.negative {
        modes_a159(h, r);
        return r.resume(h);
    }
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    h.ram[PRIORITY_SOUND] = 0x01;
    r.a = r.nz(0x05);
    r.save_return(h, at::MODES_A159);
    at::MODES_9FDB
}

// Listing: pair 0, A159
pub(super) fn modes_a159(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A15A
pub(super) fn modes_a15a(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[TIME_BONUS + 2] == 0 {
        return modes_a17a(h, r);
    }
    modes_a15f(h, r)
}

// Listing: pair 0, A15F
pub(super) fn modes_a15f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BONUS_SUM];
    r.carry = false;
    r.add(0x88);
    h.ram[BONUS_SUM] = r.a;
    r.a = h.ram[BONUS_SUM + 1];
    r.add(0x13);
    h.ram[BONUS_SUM + 1] = r.a;
    if !r.carry {
        return modes_a175(h, r);
    }
    h.ram[BONUS_SUM + 2] = h.ram[BONUS_SUM + 2].wrapping_add(1);
    modes_a175(h, r)
}

// Listing: pair 0, A175
pub(super) fn modes_a175(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TIME_BONUS + 2] = r.nz(h.ram[TIME_BONUS + 2].wrapping_sub(1));
    if !r.zero {
        return at::MODES_A15F;
    }
    modes_a17a(h, r)
}

// Listing: pair 0, A17A
pub(super) fn modes_a17a(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[TIME_BONUS + 1] == 0 {
        return modes_a19a(h, r);
    }
    modes_a17f(h, r)
}

// Listing: pair 0, A17F
pub(super) fn modes_a17f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BONUS_SUM];
    r.carry = false;
    r.add(0xf4);
    h.ram[BONUS_SUM] = r.a;
    r.a = h.ram[BONUS_SUM + 1];
    r.add(0x01);
    h.ram[BONUS_SUM + 1] = r.a;
    if !r.carry {
        return modes_a195(h, r);
    }
    h.ram[BONUS_SUM + 2] = h.ram[BONUS_SUM + 2].wrapping_add(1);
    modes_a195(h, r)
}

// Listing: pair 0, A195
pub(super) fn modes_a195(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TIME_BONUS + 1] = r.nz(h.ram[TIME_BONUS + 1].wrapping_sub(1));
    if !r.zero {
        return at::MODES_A17F;
    }
    modes_a19a(h, r)
}

// Listing: pair 0, A19A
pub(super) fn modes_a19a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[TIME_BONUS]);
    if r.zero {
        return modes_a1b7(h, r);
    }
    modes_a19f(h, r)
}

// Listing: pair 0, A19F
pub(super) fn modes_a19f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BONUS_SUM];
    r.carry = false;
    r.add(0x32);
    h.ram[BONUS_SUM] = r.a;
    if !r.carry {
        return modes_a1b2(h, r);
    }
    h.ram[BONUS_SUM + 1] = r.nz(h.ram[BONUS_SUM + 1].wrapping_add(1));
    if !r.zero {
        return modes_a1b2(h, r);
    }
    h.ram[BONUS_SUM + 2] = h.ram[BONUS_SUM + 2].wrapping_add(1);
    modes_a1b2(h, r)
}

// Listing: pair 0, A1B2
pub(super) fn modes_a1b2(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[TIME_BONUS] = r.nz(h.ram[TIME_BONUS].wrapping_sub(1));
    if !r.zero {
        return at::MODES_A19F;
    }
    modes_a1b7(h, r)
}

// Listing: pair 0, A1B7
pub(super) fn modes_a1b7(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a29b(h, r);
    r.x = 0x04;
    modes_a1bc(h, r)
}

// Listing: pair 0, A1BC
pub(super) fn modes_a1bc(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[SHOWN_SCORE + r.x as usize];
        h.ram[SCORE_LINE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        modes_a22a(h, r);
        r.save_return(h, at::MODES_A1CB);
        return at::MODES_A1EB;
    }
}

// Listing: pair 0, A1CB
pub(super) fn modes_a1cb(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::common_d621(h, r);
    r.x = 0x04;
    modes_a1d0(h, r)
}

// Listing: pair 0, A1D0
pub(super) fn modes_a1d0(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[BONUS_LINE + r.x as usize];
        h.ram[short(DIGIT_SCRATCH, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        r.save_return(h, at::MODES_A1DB);
        return at::ADD_SCORE_DIGITS;
    }
}

// Listing: pair 0, A1DB
pub(super) fn modes_a1db(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::common_d621(h, r);
    r.x = 0x04;
    modes_a1e0(h, r)
}

// Listing: pair 0, A1E0
pub(super) fn modes_a1e0(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[SCORE_LINE + r.x as usize];
        h.ram[short(DIGIT_SCRATCH, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return at::ADD_SCORE_DIGITS;
    }
}

// Listing: pair 0, A1EB
pub(super) fn modes_a1eb(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x05;
    modes_a1ed(h, r)
}

// Listing: pair 0, A1ED
pub(super) fn modes_a1ed(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[short(SCORE_DIGITS, r.x)];
        h.ram[SHOWN_SCORE + r.x as usize] = r.a;
        r.a = h.ram[SECOND_SCORE + r.x as usize];
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        super::common::common_d621(h, r);
        r.x = 0x04;
        return modes_a1ff(h, r);
    }
}

// Listing: pair 0, A1FF
pub(super) fn modes_a1ff(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[BONUS_LINE + r.x as usize];
        h.ram[short(DIGIT_SCRATCH, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        r.save_return(h, at::MODES_A20A);
        return at::ADD_SCORE_DIGITS;
    }
}

// Listing: pair 0, A20A
pub(super) fn modes_a20a(h: &mut Hardware, r: &mut Locals) -> u16 {
    super::common::common_d621(h, r);
    r.x = 0x04;
    modes_a20f(h, r)
}

// Listing: pair 0, A20F
pub(super) fn modes_a20f(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[SCORE_LINE + r.x as usize];
        h.ram[short(DIGIT_SCRATCH, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        r.save_return(h, at::MODES_A21A);
        return at::ADD_SCORE_DIGITS;
    }
}

// Listing: pair 0, A21A
pub(super) fn modes_a21a(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x05;
    modes_a21c(h, r);
}

// Listing: pair 0, A21C
pub(super) fn modes_a21c(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[short(SCORE_DIGITS, r.x)];
        h.ram[BONUS_SUM + r.x as usize] = r.a;
        r.a = h.ram[SHOWN_SCORE + r.x as usize];
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A22A
pub(super) fn modes_a22a(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[STAGE_CLOCK_SECONDS + 1]);
    if !(r.zero) {
        if r.negative {
            modes_a25f(h, r);
            return;
        }
        r.a = h.ram[STAGE_CLOCK_SECONDS];
        if r.a == 0 {
            r.a = r.nz(0x08);
            h.ram[SPEED_BONUS + 1] = r.a;
            return;
        }
        r.compare(r.a, 0x23);
        if r.carry {
            r.a = r.nz(0x03);
            h.ram[SPEED_BONUS + 2] = r.a;
            return;
        }
        r.compare(r.a, 0x1e);
        if r.carry {
            r.a = r.nz(0x02);
            h.ram[SPEED_BONUS + 2] = r.a;
            return;
        }
        r.compare(r.a, 0x19);
        if !(r.carry) {
            r.a = r.nz(0x01);
            h.ram[SPEED_BONUS + 2] = r.a;
            return;
        }
        h.ram[SPEED_BONUS + 2] = 0x01;
        r.a = r.nz(0x05);
        h.ram[SPEED_BONUS + 1] = r.a;
        return;
    }
    r.a = h.ram[STAGE_CLOCK_SECONDS];
    r.compare(r.a, 0xf1);
    if r.carry {
        r.a = r.nz(0x05);
        h.ram[SPEED_BONUS + 1] = r.a;
        return;
    }
    r.compare(r.a, 0xdd);
    if r.carry {
        r.a = r.nz(0x03);
        h.ram[SPEED_BONUS + 1] = r.a;
        return;
    }
    r.compare(r.a, 0xc9);
    if r.carry {
        r.a = r.nz(0x02);
        h.ram[SPEED_BONUS + 1] = r.a;
        return;
    }
    r.compare(r.a, h.ram[VRAM_QUEUE + 43]);
    if r.carry {
        r.a = r.nz(0x01);
        h.ram[SPEED_BONUS + 1] = r.a;
        return;
    }
    r.compare(r.a, 0x65);
    if !(r.carry) {
        modes_a25f(h, r);
        return;
    }
    r.a = r.nz(0x05);
    h.ram[SPEED_BONUS] = r.a;
}

// Listing: pair 0, A25F
pub(super) fn modes_a25f(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A29B
pub(super) fn modes_a29b(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    r.x = 0x05;
    modes_a29f(h, r);
}

// Listing: pair 0, A29F
pub(super) fn modes_a29f(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[SHOWN_SCORE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        modes_a2a5(h, r);
        return;
    }
}

// Listing: pair 0, A2A5
pub(super) fn modes_a2a5(h: &mut Hardware, r: &mut Locals) {
    loop {
        modes_a379(h, r);
        h.ram[SHOWN_SCORE + 5] = h.ram[SHOWN_SCORE + 5].wrapping_add(1);
        r.a = h.ram[BONUS_SUM];
        r.carry = true;
        r.add(!0xa0);
        h.ram[BONUS_SUM] = r.a;
        r.a = h.ram[BONUS_SUM + 1];
        r.add(!0x86);
        h.ram[BONUS_SUM + 1] = r.a;
        r.a = h.ram[BONUS_SUM + 2];
        r.add(!0x01);
        h.ram[BONUS_SUM + 2] = r.a;
        if r.carry {
            continue;
        }
        modes_a38c(h, r);
        h.ram[SHOWN_SCORE + 5] = r.nz(h.ram[SHOWN_SCORE + 5].wrapping_sub(1));
        modes_a2cc(h, r);
        return;
    }
}

// Listing: pair 0, A2CC
pub(super) fn modes_a2cc(h: &mut Hardware, r: &mut Locals) {
    loop {
        modes_a379(h, r);
        h.ram[SHOWN_SCORE + 4] = h.ram[SHOWN_SCORE + 4].wrapping_add(1);
        r.a = h.ram[BONUS_SUM];
        r.carry = true;
        r.add(!0x10);
        h.ram[BONUS_SUM] = r.a;
        r.a = h.ram[BONUS_SUM + 1];
        r.add(!0x27);
        h.ram[BONUS_SUM + 1] = r.a;
        r.a = h.ram[BONUS_SUM + 2];
        r.add(!0x00);
        h.ram[BONUS_SUM + 2] = r.a;
        if r.carry {
            continue;
        }
        modes_a38c(h, r);
        h.ram[SHOWN_SCORE + 4] = r.nz(h.ram[SHOWN_SCORE + 4].wrapping_sub(1));
        modes_a2f3(h, r);
        return;
    }
}

// Listing: pair 0, A2F3
pub(super) fn modes_a2f3(h: &mut Hardware, r: &mut Locals) {
    loop {
        modes_a379(h, r);
        h.ram[SHOWN_SCORE + 3] = h.ram[SHOWN_SCORE + 3].wrapping_add(1);
        r.a = h.ram[BONUS_SUM];
        r.carry = true;
        r.add(!0xe8);
        h.ram[BONUS_SUM] = r.a;
        r.a = h.ram[BONUS_SUM + 1];
        r.add(!0x03);
        h.ram[BONUS_SUM + 1] = r.a;
        r.a = h.ram[BONUS_SUM + 2];
        r.add(!0x00);
        h.ram[BONUS_SUM + 2] = r.a;
        if r.carry {
            continue;
        }
        modes_a38c(h, r);
        h.ram[SHOWN_SCORE + 3] = r.nz(h.ram[SHOWN_SCORE + 3].wrapping_sub(1));
        modes_a31a(h, r);
        return;
    }
}

// Listing: pair 0, A31A
pub(super) fn modes_a31a(h: &mut Hardware, r: &mut Locals) {
    loop {
        modes_a379(h, r);
        h.ram[SHOWN_SCORE + 2] = h.ram[SHOWN_SCORE + 2].wrapping_add(1);
        r.a = h.ram[BONUS_SUM];
        r.carry = true;
        r.add(!0x64);
        h.ram[BONUS_SUM] = r.a;
        r.a = h.ram[BONUS_SUM + 1];
        r.add(!0x00);
        h.ram[BONUS_SUM + 1] = r.a;
        r.a = h.ram[BONUS_SUM + 2];
        r.add(!0x00);
        h.ram[BONUS_SUM + 2] = r.a;
        if r.carry {
            continue;
        }
        modes_a38c(h, r);
        h.ram[SHOWN_SCORE + 2] = r.nz(h.ram[SHOWN_SCORE + 2].wrapping_sub(1));
        modes_a341(h, r);
        return;
    }
}

// Listing: pair 0, A341
pub(super) fn modes_a341(h: &mut Hardware, r: &mut Locals) {
    loop {
        modes_a379(h, r);
        h.ram[SHOWN_SCORE + 1] = h.ram[SHOWN_SCORE + 1].wrapping_add(1);
        r.a = h.ram[BONUS_SUM];
        r.carry = true;
        r.add(!0x0a);
        h.ram[BONUS_SUM] = r.a;
        r.a = h.ram[BONUS_SUM + 1];
        r.add(!0x00);
        h.ram[BONUS_SUM + 1] = r.a;
        r.a = h.ram[BONUS_SUM + 2];
        r.add(!0x00);
        h.ram[BONUS_SUM + 2] = r.a;
        if r.carry {
            continue;
        }
        modes_a38c(h, r);
        h.ram[SHOWN_SCORE + 1] = h.ram[SHOWN_SCORE + 1].wrapping_sub(1);
        r.a = h.ram[BONUS_SUM];
        h.ram[SHOWN_SCORE] = r.a;
        r.x = 0x05;
        r.a = 0x00;
        modes_a372(h, r);
        return;
    }
}

// Listing: pair 0, A372
pub(super) fn modes_a372(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[BONUS_SUM + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A379
pub(super) fn modes_a379(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BONUS_SUM];
    h.ram[SAVED_BONUS_SUM] = r.a;
    r.a = h.ram[BONUS_SUM + 1];
    h.ram[SAVED_BONUS_SUM + 1] = r.a;
    r.a = r.nz(h.ram[BONUS_SUM + 2]);
    h.ram[SAVED_BONUS_SUM + 2] = r.a;
}

// Listing: pair 0, A38C
pub(super) fn modes_a38c(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[SAVED_BONUS_SUM];
    h.ram[BONUS_SUM] = r.a;
    r.a = h.ram[SAVED_BONUS_SUM + 1];
    h.ram[BONUS_SUM + 1] = r.a;
    r.a = r.nz(h.ram[SAVED_BONUS_SUM + 2]);
    h.ram[BONUS_SUM + 2] = r.a;
}

// Listing: pair 0, A39F
pub(super) fn modes_a39f(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x05;
    modes_a3a1(h, r);
}

// Listing: pair 0, A3A1
pub(super) fn modes_a3a1(h: &mut Hardware, r: &mut Locals) {
    loop {
        if h.ram[short(SCORE_DIGITS, r.x)] != 0 {
            modes_a3ac(h, r);
            return;
        }
        r.a = 0xf2;
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        modes_a3ac(h, r);
        return;
    }
}

// Listing: pair 0, A3AC
pub(super) fn modes_a3ac(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x05;
    modes_a3ae(h, r);
}

// Listing: pair 0, A3AE
pub(super) fn modes_a3ae(h: &mut Hardware, r: &mut Locals) {
    loop {
        if h.ram[SECOND_SCORE + r.x as usize] != 0 {
            modes_a3bb(h, r);
            return;
        }
        r.a = 0xf2;
        h.ram[SECOND_SCORE + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        modes_a3bb(h, r);
        return;
    }
}

// Listing: pair 0, A3BB
pub(super) fn modes_a3bb(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x05;
    modes_a3bd(h, r);
}

// Listing: pair 0, A3BD
pub(super) fn modes_a3bd(h: &mut Hardware, r: &mut Locals) {
    loop {
        if h.ram[BONUS_SUM + r.x as usize] != 0 {
            modes_a3ca(h, r);
            return;
        }
        r.a = 0xf2;
        h.ram[BONUS_SUM + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        modes_a3ca(h, r);
        return;
    }
}

// Listing: pair 0, A3CA
pub(super) fn modes_a3ca(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x04;
    modes_a3cc(h, r);
}

// Listing: pair 0, A3CC
pub(super) fn modes_a3cc(h: &mut Hardware, r: &mut Locals) {
    loop {
        if h.ram[SCORE_LINE + r.x as usize] != 0 {
            modes_a3d9(h, r);
            return;
        }
        r.a = 0xf2;
        h.ram[SCORE_LINE + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x != 0 {
            continue;
        }
        modes_a3d9(h, r);
        return;
    }
}

// Listing: pair 0, A3D9
pub(super) fn modes_a3d9(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x04;
    modes_a3db(h, r);
}

// Listing: pair 0, A3DB
pub(super) fn modes_a3db(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = r.nz(h.ram[BONUS_LINE + r.x as usize]);
        if !r.zero {
            modes_a3e8(h, r);
            return;
        }
        r.a = 0xf2;
        h.ram[BONUS_LINE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.zero {
            continue;
        }
        modes_a3e8(h, r);
        return;
    }
}

// Listing: pair 0, A3E8
pub(super) fn modes_a3e8(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A3E9
pub(super) fn modes_a3e9(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    r.x = 0x04;
    modes_a3ed(h, r);
}

// Listing: pair 0, A3ED
pub(super) fn modes_a3ed(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[BONUS_SUM + r.x as usize] = r.a;
        h.ram[SCORE_LINE + r.x as usize] = r.a;
        h.ram[BONUS_LINE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        h.ram[SAVED_BONUS_SUM + 2] = r.a;
        return;
    }
}

// Listing: pair 0, A3FD
pub(super) fn boss_defeat_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[MODE] = 0x02;
    h.ram[SUBMODE] = 0x04;
    h.ram[FADE_THROUGH_WHITE] = 0x00;
    r.a = r.nz(0x80);
    h.ram[SKIP_SPRITE_BUILD] = r.a;
    at::COMMON_CA1C
}

// Listing: pair 0, A412
pub(super) fn stage_clear_0a(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = r.nz(h.ram[CLEAR_COUNTER].wrapping_sub(1));
    if !r.zero {
        return r.resume(h);
    }
    at::BOSS_DEFEAT_09
}

// Listing: pair 0, A41B
pub(super) fn stage_clear_08(h: &mut Hardware, r: &mut Locals) {
    h.ram[BOSS_WORK + 7] = h.ram[BOSS_WORK + 7].wrapping_sub(1);
    h.ram[OBJ_XLO + 23] = r.nz(h.ram[OBJ_XLO + 23].wrapping_add(1));
    if !r.zero {
        modes_a426(h, r);
        return;
    }
    h.ram[OBJ_XHI + 23] = h.ram[OBJ_XHI + 23].wrapping_add(1);
    modes_a426(h, r);
}

// Listing: pair 0, A426
pub(super) fn modes_a426(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BOSS_WORK + 7];
    r.compare(r.a, 0x27);
    if !r.zero {
        modes_a439(h, r);
        return;
    }
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    h.ram[FADE_THROUGH_WHITE] = 0x80;
    r.a = 0x3c;
    h.ram[CLEAR_COUNTER] = r.a;
    modes_a439(h, r);
}

// Listing: pair 0, A439
pub(super) fn modes_a439(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[BOSS_WORK + 7]);
    h.ram[SCROLL_X] = r.a;
}

// Listing: pair 0, A43F
pub(super) fn stage_clear_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(h.ram[BOSS_WORK + 7]);
    if r.zero {
        return modes_a44f(h, r);
    }
    h.ram[BOSS_WORK + 7] = h.ram[BOSS_WORK + 7].wrapping_sub(1);
    h.ram[OBJ_XLO + 23] = r.nz(h.ram[OBJ_XLO + 23].wrapping_add(1));
    if !r.zero {
        return modes_a44f(h, r);
    }
    h.ram[OBJ_XHI + 23] = r.nz(h.ram[OBJ_XHI + 23].wrapping_add(1));
    modes_a44f(h, r)
}

// Listing: pair 0, A44F
pub(super) fn modes_a44f(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a439(h, r);
    stage_clear_06(h, r)
}

// Listing: pair 0, A452
pub(super) fn stage_clear_06(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = h.ram[CLEAR_COUNTER].wrapping_add(1);
    r.a = h.ram[CLEAR_COUNTER];
    r.a = r.nz(r.a & 0x01);
    if !r.zero {
        modes_a46b(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::MODES_A45F);
    at::COMMON_CA38
}

// Listing: pair 0, A45F
pub(super) fn modes_a45f(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(h.ram[FADE_CHANGED]);
    if !r.zero {
        modes_a46b(h, r);
        return;
    }
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    r.a = r.nz(0x00);
    h.ram[FADE_THROUGH_WHITE] = r.a;
    modes_a46b(h, r);
}

// Listing: pair 0, A46B
pub(super) fn modes_a46b(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A46C
pub(super) fn boss_defeat_08(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SUBMODE] = 0x06;
    h.ram[MODE] = 0x08;
    r.a = 0x80;
    h.ram[FADE_THROUGH_WHITE] = r.a;
    modes_bcd0(h, r)
}

// Listing: pair 0, A47C
pub(super) fn boss_defeat_00(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        modes_a484(h, r);
        return;
    }
    r.add(!0x21);
    modes_a484(h, r);
}

// Listing: pair 0, A484
pub(super) fn modes_a484(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x13);
    if !r.carry {
        modes_a490(h, r);
        return;
    }
    h.ram[SUBMODE] = 0x03;
    r.a = 0x00;
    if r.a == 0 {
        modes_a494(h, r);
        return;
    }
    modes_a490(h, r);
}

// Listing: pair 0, A490
pub(super) fn modes_a490(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    modes_a494(h, r);
}

// Listing: pair 0, A494
pub(super) fn modes_a494(h: &mut Hardware, r: &mut Locals) {
    h.ram[EXPLOSION_PATTERN] = r.a;
    h.ram[EXPLOSION_X] = r.a;
    h.ram[EXPLOSION_Y] = r.a;
    r.a = 0x01;
    h.ram[DEFEATED_BOSS] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A4A4
pub(super) fn boss_defeat_01(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        modes_a4ac(h, r);
        return;
    }
    r.add(!0x21);
    modes_a4ac(h, r);
}

// Listing: pair 0, A4AC
pub(super) fn modes_a4ac(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x13);
    if !r.carry {
        modes_a4b8(h, r);
        return;
    }
    h.ram[SUBMODE] = 0x03;
    r.a = 0x00;
    if r.a == 0 {
        modes_a4bc(h, r);
        return;
    }
    modes_a4b8(h, r);
}

// Listing: pair 0, A4B8
pub(super) fn modes_a4b8(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    modes_a4bc(h, r);
}

// Listing: pair 0, A4BC
pub(super) fn modes_a4bc(h: &mut Hardware, r: &mut Locals) {
    h.ram[EXPLOSION_Y] = r.a;
    h.ram[EXPLOSION_PATTERN] = 0x01;
    h.ram[EXPLOSION_X] = 0xc0;
    r.a = 0x02;
    h.ram[DEFEATED_BOSS] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A4D0
pub(super) fn boss_defeat_03(h: &mut Hardware, r: &mut Locals) {
    h.ram[SUBMODE] = 0x0e;
    h.ram[EXPLOSION_Y] = 0x00;
    h.ram[PATH_ACTIVE] = 0x00;
    r.a = h.ram[OBJ_XLO + 23];
    h.ram[EXPLOSION_X] = r.a;
    r.a = 0x01;
    h.ram[EXPLOSION_PATTERN] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A4EA
pub(super) fn boss_defeat_05(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x06);
    h.ram[DEFEATED_BOSS] = r.a;
    if !r.zero {
        modes_a4f4(h, r);
        return;
    }
    boss_defeat_04(h, r);
}

// Listing: pair 0, A4F0
pub(super) fn boss_defeat_04(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x04;
    h.ram[DEFEATED_BOSS] = r.a;
    modes_a4f4(h, r);
}

// Listing: pair 0, A4F4
pub(super) fn modes_a4f4(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        modes_a4fc(h, r);
        return;
    }
    r.add(!0x21);
    modes_a4fc(h, r);
}

// Listing: pair 0, A4FC
pub(super) fn modes_a4fc(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x13);
    if !r.carry {
        modes_a508(h, r);
        return;
    }
    h.ram[SUBMODE] = 0x03;
    r.a = 0x00;
    if r.a == 0 {
        modes_a50c(h, r);
        return;
    }
    modes_a508(h, r);
}

// Listing: pair 0, A508
pub(super) fn modes_a508(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    modes_a50c(h, r);
}

// Listing: pair 0, A50C
pub(super) fn modes_a50c(h: &mut Hardware, r: &mut Locals) {
    h.ram[EXPLOSION_X] = r.a;
    h.ram[EXPLOSION_Y] = r.a;
    r.a = 0x03;
    h.ram[EXPLOSION_PATTERN] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A51A
pub(super) fn boss_defeat_02(h: &mut Hardware, r: &mut Locals) {
    h.ram[SUBMODE] = 0x0e;
    h.ram[EXPLOSION_X] = 0x00;
    h.ram[EXPLOSION_Y] = 0x00;
    h.ram[PATH_ACTIVE] = 0x00;
    r.a = 0x03;
    h.ram[EXPLOSION_PATTERN] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A531
pub(super) fn boss_defeat_07(h: &mut Hardware, r: &mut Locals) {
    h.ram[DEFEATED_BOSS] = 0x05;
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        modes_a53d(h, r);
        return;
    }
    r.add(!0x21);
    modes_a53d(h, r);
}

// Listing: pair 0, A53D
pub(super) fn modes_a53d(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x13);
    if !r.carry {
        modes_a547(h, r);
        return;
    }
    r.a = r.nz(0x03);
    h.ram[SUBMODE] = r.a;
    if !r.zero {
        modes_a54b(h, r);
        return;
    }
    modes_a547(h, r);
}

// Listing: pair 0, A547
pub(super) fn modes_a547(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    modes_a54b(h, r);
}

// Listing: pair 0, A54B
pub(super) fn modes_a54b(h: &mut Hardware, r: &mut Locals) {
    h.ram[EXPLOSION_PATTERN] = 0x02;
    r.a = h.ram[BOSS_WORK + 3];
    h.ram[EXPLOSION_X] = r.a;
    r.a = h.ram[BOSS_WORK + 4];
    h.ram[EXPLOSION_Y] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A55F
pub(super) fn boss_defeat_06(h: &mut Hardware, r: &mut Locals) {
    h.ram[DEFEATED_BOSS] = 0x03;
    h.ram[STAGE_CONTINUES] = 0x80;
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        modes_a570(h, r);
        return;
    }
    r.add(!0x21);
    modes_a570(h, r);
}

// Listing: pair 0, A570
pub(super) fn modes_a570(h: &mut Hardware, r: &mut Locals) {
    r.compare(r.a, 0x13);
    if !r.carry {
        modes_a57a(h, r);
        return;
    }
    r.a = r.nz(0x03);
    h.ram[SUBMODE] = r.a;
    if !r.zero {
        modes_a57e(h, r);
        return;
    }
    modes_a57a(h, r);
}

// Listing: pair 0, A57A
pub(super) fn modes_a57a(h: &mut Hardware, r: &mut Locals) {
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    modes_a57e(h, r);
}

// Listing: pair 0, A57E
pub(super) fn modes_a57e(h: &mut Hardware, r: &mut Locals) {
    h.ram[EXPLOSION_PATTERN] = 0x02;
    r.a = h.ram[OBJ_XLO + 21];
    h.ram[EXPLOSION_X] = r.a;
    r.a = h.ram[OBJ_YLO + 21];
    h.ram[EXPLOSION_Y] = r.a;
    modes_a58f(h, r);
}

// Listing: pair 0, A58F
pub(super) fn modes_a58f(h: &mut Hardware, r: &mut Locals) {
    h.ram[CLEAR_COUNTER] = 0x00;
    h.ram[STAGE_CLOCK_RUNNING] = 0x00;
    r.a = 0x08;
    h.ram[MODE] = r.a;
    r.y = 0x1a;
    h.ram[CHR_BANKS + 2] = r.y;
    r.y = r.y.wrapping_add(1);
    h.ram[CHR_BANKS + 4] = r.y;
    r.y = r.y.wrapping_add(1);
    h.ram[CHR_BANKS + 5] = r.y;
    r.a = r.nz(0x80);
    h.ram[CHR_DIRTY] = r.a;
    h.ram[GRAVITY_ATTACK_ACTIVE] = r.a;
    modes_a5bd(h, r);
    r.a = r.nz(0x12);
    h.ram[MUSIC_REQUEST] = r.a;
    modes_a3e9(h, r);
    r.x = 0x17;
    modes_a890(h, r);
}

// Listing: pair 0, A5BD
pub(super) fn modes_a5bd(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_XLO + 2] = 0xff;
    h.ram[OBJ_XLO + 3] = 0xff;
    h.ram[OBJ_XHI + 2] = 0x00;
    h.ram[OBJ_XHI + 3] = 0x00;
    h.ram[VELOCITY_X + 2] = 0x00;
    h.ram[VELOCITY_X + 3] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_ACTIVE + 2] = r.a;
    h.ram[OBJ_ACTIVE + 3] = r.a;
}

// Listing: pair 0, A5DC
pub(super) fn modes_a5dc(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = r.nz(0x40);
    h.ram[OBJ_ACTIVE + 2] = r.a;
    h.ram[OBJ_ACTIVE + 3] = r.a;
    r.save_return(h, at::MODES_A5E7);
    at::GAMEPLAY_FRAME
}

// Listing: pair 0, A5E7
pub(super) fn modes_a5e7(h: &mut Hardware, r: &mut Locals) {
    r.a = r.nz(0x00);
    h.ram[OBJ_ACTIVE + 2] = r.a;
    h.ram[OBJ_ACTIVE + 3] = r.a;
}

// Listing: pair 0, A5F0
pub(super) fn stage_clear_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = h.ram[CLEAR_COUNTER].wrapping_add(1);
    r.a = h.ram[CLEAR_COUNTER];
    r.compare(r.a, 0x78);
    if !r.carry {
        return modes_a622(h, r);
    }
    r.a = r.nz(r.a & 0x03);
    if !r.zero {
        return modes_a614(h, r);
    }
    r.save_return(h, at::MODES_A601);
    at::COMMON_CA38
}

// Listing: pair 0, A601
pub(super) fn modes_a601(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[CLEAR_COUNTER];
    r.compare(r.a, 0xf8);
    if !r.carry {
        return modes_a614(h, r);
    }
    h.ram[SUBMODE] = h.ram[SUBMODE].wrapping_add(1);
    h.ram[CLEAR_DELAY] = 0x78;
    r.a = r.nz(0x00);
    h.ram[CLEAR_COUNTER] = r.a;
    modes_a614(h, r)
}

// Listing: pair 0, A614
pub(super) fn modes_a614(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a7b8(h, r);
    r.a = r.nz(0x0f);
    h.ram[BACKDROP_COLOR] = r.a;
    super::common::common_d595(h, r);
    super::common::common_d5a9(h, r);
    modes_a622(h, r)
}

// Listing: pair 0, A622
pub(super) fn modes_a622(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A625);
    at::MODES_A83D
}

// Listing: pair 0, A625
pub(super) fn modes_a625(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[PALETTE_PENDING] >= 128 {
        return modes_a62e(h, r);
    }
    r.a = 0x80;
    h.ram[PALETTE_UPLOAD] = r.a;
    modes_a62e(h, r)
}

// Listing: pair 0, A62E
pub(super) fn modes_a62e(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.nz(r.a | 0x08);
    h.ram[BUTTON_LATCH] = r.a;
    r.save_return(h, at::MODES_A639);
    at::MODES_A5DC
}

// Listing: pair 0, A639
pub(super) fn modes_a639(h: &mut Hardware, r: &mut Locals) {
    modes_a7a1(h, r);
    r.a = r.nz(0x80);
    h.ram[BLINK_TIME] = r.a;
    h.ram[OBJ_DELAY] = r.a;
}

// Listing: pair 0, A645
pub(super) fn stage_clear_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A648);
    at::MODES_A83D
}

// Listing: pair 0, A648
pub(super) fn modes_a648(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.nz(r.a | 0x08);
    h.ram[BUTTON_LATCH] = r.a;
    r.save_return(h, at::MODES_A653);
    at::MODES_A5DC
}

// Listing: pair 0, A653
pub(super) fn modes_a653(h: &mut Hardware, r: &mut Locals) {
    modes_a7a1(h, r);
    r.a = 0x80;
    h.ram[BLINK_TIME] = r.a;
    h.ram[OBJ_DELAY] = r.a;
    h.ram[CLEAR_DELAY] = r.nz(h.ram[CLEAR_DELAY].wrapping_sub(1));
    if !r.zero {
        modes_a668(h, r);
        return;
    }
    h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
    modes_a7c3(h, r);
    modes_a668(h, r);
}

// Listing: pair 0, A668
pub(super) fn modes_a668(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A669
pub(super) fn stage_clear_10(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A66C);
    at::MODES_A83D
}

// Listing: pair 0, A66C
pub(super) fn modes_a66c(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = h.ram[CLEAR_COUNTER].wrapping_add(1);
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.nz(r.a | 0x08);
    h.ram[BUTTON_LATCH] = r.a;
    r.save_return(h, at::MODES_A67A);
    at::MODES_A5DC
}

// Listing: pair 0, A67A
pub(super) fn modes_a67a(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a7a1(h, r);
    modes_a7ce(h, r);
    h.ram[OBJ_ACTIVE] = 0x80;
    h.ram[SLOT_ZERO_MASK] = 0x80;
    r.a = h.ram[CLEAR_COUNTER];
    r.a = r.nz(r.a & 0x03);
    if !r.zero {
        modes_a6f7(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::MODES_A691);
    at::COMMON_CA38
}

// Listing: pair 0, A691
pub(super) fn modes_a691(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a7c3(h, r);
    r.a = h.ram[CLEAR_COUNTER];
    r.compare(r.a, 0x80);
    if !r.carry {
        modes_a6f7(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::MODES_A69E);
    at::MODES_A7E8
}

// Listing: pair 0, A69E
pub(super) fn modes_a69e(h: &mut Hardware, r: &mut Locals) {
    h.ram[LEVEL] = r.nz(h.ram[LEVEL].wrapping_sub(1));
}

// Listing: pair 0, A6A1
pub(super) fn stage_clear_05(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A6A4);
    at::MODES_A83D
}

// Listing: pair 0, A6A4
pub(super) fn modes_a6a4(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = h.ram[CLEAR_COUNTER].wrapping_add(1);
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.nz(r.a | 0x08);
    h.ram[BUTTON_LATCH] = r.a;
    r.save_return(h, at::MODES_A6B2);
    at::MODES_A5DC
}

// Listing: pair 0, A6B2
pub(super) fn modes_a6b2(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a7a1(h, r);
    modes_a7ce(h, r);
    h.ram[OBJ_ACTIVE] = 0x80;
    h.ram[SLOT_ZERO_MASK] = 0x80;
    r.a = h.ram[CLEAR_COUNTER];
    r.a = r.nz(r.a & 0x03);
    if !r.zero {
        modes_a6f7(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::MODES_A6C9);
    at::COMMON_CA38
}

// Listing: pair 0, A6C9
pub(super) fn modes_a6c9(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x03;
    modes_a6cb(h, r);
}

// Listing: pair 0, A6CB
pub(super) fn modes_a6cb(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[indexed(PALETTE_BACKUP + 12, r.x)];
        h.ram[short(PALETTE_BUFFER + 12, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        modes_a7c3(h, r);
        r.a = h.ram[CLEAR_COUNTER];
        r.compare(r.a, 0x80);
        if !r.carry {
            modes_a6f7(h, r);
            return;
        }
        h.ram[CLEAR_COUNTER] = 0x3c;
        r.a = 0x12;
        h.ram[SUBMODE] = r.a;
        r.x = 0x17;
        modes_a6e8(h, r);
        return;
    }
}

// Listing: pair 0, A6E8
pub(super) fn modes_a6e8(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OBJ_ACTIVE + r.x as usize] = 0x00;
        r.a = 0x80;
        h.ram[OBJ_XHI + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        r.compare(r.x, 0x03);
        if !r.zero {
            continue;
        }
        modes_a6f7(h, r);
        return;
    }
}

// Listing: pair 0, A6F7
pub(super) fn modes_a6f7(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A6F8
pub(super) fn stage_clear_12(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = r.nz(h.ram[CLEAR_COUNTER].wrapping_sub(1));
    if !r.zero {
        modes_a6f7(h, r);
        return r.resume(h);
    }
    h.ram[SUBMODE] = r.nz(h.ram[SUBMODE].wrapping_add(1));
    at::COMMON_CA1C
}

// Listing: pair 0, A702
pub(super) fn stage_clear_13(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A705);
    at::MODES_A7F4
}

// Listing: pair 0, A705
pub(super) fn modes_a705(h: &mut Hardware, r: &mut Locals) {
    modes_a811(h, r);
    r.a = 0x0f;
    r.x = 0x1f;
    modes_a70c(h, r);
}

// Listing: pair 0, A70C
pub(super) fn modes_a70c(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A713
pub(super) fn stage_clear_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A716);
    at::MODES_A83D
}

// Listing: pair 0, A716
pub(super) fn modes_a716(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[CLEAR_COUNTER] = h.ram[CLEAR_COUNTER].wrapping_add(1);
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.nz(r.a | 0x08);
    h.ram[BUTTON_LATCH] = r.a;
    r.save_return(h, at::MODES_A724);
    at::MODES_A5DC
}

// Listing: pair 0, A724
pub(super) fn modes_a724(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a7a1(h, r);
    modes_a7ce(h, r);
    h.ram[OBJ_ACTIVE] = 0x80;
    h.ram[SLOT_ZERO_MASK] = 0x80;
    r.a = h.ram[CLEAR_COUNTER];
    r.a = r.nz(r.a & 0x03);
    if !r.zero {
        modes_a6f7(h, r);
        return r.resume(h);
    }
    r.save_return(h, at::MODES_A73B);
    at::COMMON_CA38
}

// Listing: pair 0, A73B
pub(super) fn modes_a73b(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a7c3(h, r);
    r.a = h.ram[CLEAR_COUNTER];
    r.compare(r.a, 0x80);
    if !r.carry {
        modes_a6f7(h, r);
        return r.resume(h);
    }
    h.ram[OBJ_YLO] = 0x00;
    h.ram[GRAVITY] = 0x00;
    h.ram[STAGE_CONTINUES] = 0x00;
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a & 0x3f;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    h.ram[FACING] = 0x80;
    h.ram[GRAVITY_ATTACK_ACTIVE] = 0x00;
    h.ram[BLINK_TIME] = 0x00;
    h.ram[OBJ_DELAY] = 0x00;
    r.a = r.nz(0x0b);
    h.ram[SUBMODE] = r.a;
    r.save_return(h, at::MODES_A76F);
    at::MODES_A15A
}

// Listing: pair 0, A76F
pub(super) fn modes_a76f(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A772);
    at::MODES_BCD0
}

// Listing: pair 0, A772
pub(super) fn modes_a772(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_a39f(h, r);
    h.ram[CLEAR_COUNTER] = 0x05;
    r.a = 0x03;
    at::MODES_9FDB
}

// Listing: pair 0, A77F
pub(super) fn stage_clear_07(h: &mut Hardware, r: &mut Locals) -> u16 {
    if h.ram[BOSS_ACTIVE] < 128 {
        return modes_a788(h, r);
    }
    r.a = 0xff;
    h.ram[LEVEL] = r.a;
    modes_a788(h, r)
}

// Listing: pair 0, A788
pub(super) fn modes_a788(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[SUBMODE] = 0x11;
    r.a = 0x01;
    h.ram[SCREEN_NUMBER] = r.a;
    r.x = 0x06;
    modes_a793(h, r)
}

// Listing: pair 0, A793
pub(super) fn modes_a793(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.ram[short(SCORE_DIGITS, r.x)];
        h.ram[BONUS_SUM + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.a = 0x01;
        r.x = r.nz(r.a);
        return at::CALL_BANKED_KEEP_MAPPING;
    }
}

// Listing: pair 0, A7A1
pub(super) fn modes_a7a1(h: &mut Hardware, r: &mut Locals) {
    h.ram[OBJ_ACTIVE + 1] = 0x00;
    h.ram[OBJ_ACTIVE + 2] = 0x00;
    h.ram[OBJ_ACTIVE + 3] = 0x00;
    r.a = r.nz(0x80);
    h.ram[OBJ_XHI + 1] = r.a;
    h.ram[OBJ_XHI + 2] = r.a;
    h.ram[OBJ_XHI + 3] = r.a;
}

// Listing: pair 0, A7B8
pub(super) fn modes_a7b8(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x0f;
    modes_a7ba(h, r);
}

// Listing: pair 0, A7BA
pub(super) fn modes_a7ba(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[indexed(PALETTE_BACKUP, r.x)];
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A7C3
pub(super) fn modes_a7c3(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x07;
    modes_a7c5(h, r);
}

// Listing: pair 0, A7C5
pub(super) fn modes_a7c5(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[short(PALETTE_BUFFER, r.x)];
        h.ram[SAVED_COLORS + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A7CE
pub(super) fn modes_a7ce(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x07;
    modes_a7d0(h, r);
}

// Listing: pair 0, A7D0
pub(super) fn modes_a7d0(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[SAVED_COLORS + r.x as usize];
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A7D9
pub(super) fn stage_clear_0d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_A7DC);
    at::MODES_A7E8
}

// Listing: pair 0, A7DC
pub(super) fn modes_a7dc(h: &mut Hardware, r: &mut Locals) {
    modes_a811(h, r);
    h.ram[MODE] = 0x05;
    r.a = r.nz(0x00);
    h.ram[SUBMODE] = r.a;
}

// Listing: pair 0, A7E8
pub(super) fn modes_a7e8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x0f;
    r.x = 0x1f;
    modes_a7ec(h, r)
}

// Listing: pair 0, A7EC
pub(super) fn modes_a7ec(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        h.ram[indexed(PALETTE_BACKUP, r.x)] = r.a;
        h.ram[short(PALETTE_BUFFER, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        return modes_a7f4(h, r);
    }
}

// Listing: pair 0, A7F4
pub(super) fn modes_a7f4(h: &mut Hardware, r: &mut Locals) -> u16 {
    h.ram[LEVEL] = h.ram[LEVEL].wrapping_add(1);
    r.x = 0x05;
    modes_a7f8(h, r)
}

// Listing: pair 0, A7F8
pub(super) fn modes_a7f8(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[short(SCORE_DIGITS, r.x)];
    r.compare(r.a, 0xf2);
    if !r.zero {
        return modes_a802(h, r);
    }
    r.a = 0x00;
    h.ram[short(SCORE_DIGITS, r.x)] = r.a;
    modes_a802(h, r)
}

// Listing: pair 0, A802
pub(super) fn modes_a802(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = r.nz(r.x.wrapping_sub(1));
    if !r.negative {
        return at::MODES_A7F8;
    }
    r.save_return(h, at::MODES_A808);
    at::MODES_90CA
}

// Listing: pair 0, A808
pub(super) fn modes_a808(h: &mut Hardware, r: &mut Locals) {
    h.ram[MODE] = 0x00;
    r.a = r.nz(0x03);
    h.ram[SUBMODE] = r.a;
}

// Listing: pair 0, A811
pub(super) fn modes_a811(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x05;
    r.a = 0x00;
    modes_a815(h, r);
}

// Listing: pair 0, A815
pub(super) fn modes_a815(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[SECOND_SCORE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A81C
pub(super) fn stage_clear_11(h: &mut Hardware, r: &mut Locals) {
    h.ram[MODE] = 0x05;
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    h.ram[GRAVITY_ATTACK_ACTIVE] = r.a;
    h.ram[BLINK_TIME] = r.a;
    h.ram[OBJ_DELAY] = r.a;
    r.x = 0x07;
    modes_a82f(h, r);
}

// Listing: pair 0, A82F
pub(super) fn modes_a82f(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = h.ram[BONUS_SUM + r.x as usize];
        h.ram[short(SCORE_DIGITS, r.x)] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        h.ram[LEVEL] = r.nz(h.ram[LEVEL].wrapping_add(1));
        modes_a811(h, r);
        return;
    }
}

// Listing: pair 0, A83D
pub(super) fn modes_a83d(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[EXPLOSION_DELAY];
    if r.a != 0 {
        modes_a88a(h, r);
        return r.resume(h);
    }
    r.y = h.ram[EXPLOSION_PATTERN];
    h.ram[EXPLOSION_NUMBER] = h.ram[EXPLOSION_NUMBER].wrapping_add(1);
    r.a = h.ram[EXPLOSION_NUMBER];
    r.a = r.a & 0x0f;
    h.ram[EXPLOSION_NUMBER] = r.a;
    r.carry = false;
    r.add(h.table(tables::HIGH_NIBBLES, r.y as u16));
    r.y = r.a;
    h.ram[WORK61] = r.y;
    r.a = r.nz(h.table(tables::FLOW_VALUES_5, r.y as u16));
    h.ram[EXPLOSION_DELAY] = r.a;
    r.save_return(h, at::MODES_A860);
    at::FIND_FREE_OBJECT_SLOT
}

// Listing: pair 0, A860
pub(super) fn modes_a860(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !r.carry {
        modes_a88a(h, r);
        return r.resume(h);
    }
    h.ram[OBJECT_SLOT] = r.x;
    r.save_return(h, at::MODES_A867);
    at::COMMON_D45E
}

// Listing: pair 0, A867
pub(super) fn modes_a867(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.y = h.ram[WORK61];
    r.a = h.ram[EXPLOSION_X];
    r.carry = false;
    r.add(h.table(tables::FLOW_X_2, r.y as u16));
    h.ram[OBJ_XLO + r.x as usize] = r.a;
    r.a = h.ram[EXPLOSION_Y];
    r.carry = false;
    r.add(h.table(tables::FLOW_Y_2, r.y as u16));
    h.ram[OBJ_YLO + r.x as usize] = r.a;
    h.ram[OBJ_TYPE + r.x as usize] = 0x5d;
    r.a = r.nz(0x80);
    h.ram[SKIP_ENEMIES] = r.a;
    r.save_return(h, at::MODES_A88A);
    at::COMMON_D2AF
}

// Listing: pair 0, A88A
pub(super) fn modes_a88a(h: &mut Hardware, r: &mut Locals) {
    h.ram[EXPLOSION_DELAY] = r.nz(h.ram[EXPLOSION_DELAY].wrapping_sub(1));
}

// Listing: pair 0, A890
pub(super) fn modes_a890(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OBJ_XHI + r.x as usize] = 0x80;
        h.ram[CONTACT + r.x as usize] = 0x80;
        r.a = 0x00;
        h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 0, A8E1
pub(super) fn continue_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x03;
    modes_a8e3(h, r)
}

// Listing: pair 0, A8E3
pub(super) fn modes_a8e3(h: &mut Hardware, r: &mut Locals) -> u16 {
    loop {
        r.a = h.table(tables::CONTINUE_00_VALUES, r.x as u16);
        h.ram[short(PALETTE_BUFFER + 12, r.x)] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.negative {
            continue;
        }
        r.save_return(h, at::MODES_A8EE);
        return at::QUEUE_PALETTE;
    }
}

// Listing: pair 0, A8EE
pub(super) fn modes_a8ee(h: &mut Hardware, r: &mut Locals) {
    h.ram[HUD_HIDDEN] = 0x80;
    h.ram[SKIP_SPRITE_BUILD] = 0x00;
    h.ram[CAMERA_XLO] = 0x00;
    h.ram[CAMERA_XHI] = 0x00;
    h.ram[CAMERA_YLO] = 0x00;
    h.ram[CAMERA_YHI] = 0x00;
    h.ram[SCROLL_X] = 0x00;
    h.ram[SCROLL_Y] = 0x00;
    r.a = h.ram[PPU_CTRL_SHADOW];
    r.a = r.a & 0xfc;
    h.ram[PPU_CTRL_SHADOW] = r.a;
    r.a = h.ram[PAD1];
    r.a = r.left(r.a, false);
    if r.carry {
        r.a = h.ram[BUTTON_LATCH];
        r.a = r.a & 0x80;
        if r.a != 0 {
            modes_a99e(h, r);
            return;
        }
        r.a = 0x80;
        h.ram[BUTTON_LATCH] = r.a;
        modes_a939(h, r);
        return;
    }
    r.a = r.left(r.a, false);
    if r.carry {
        r.a = h.ram[BUTTON_LATCH];
        r.a = r.a & 0x40;
        if r.a != 0 {
            modes_a99e(h, r);
            return;
        }
        r.a = 0x40;
        h.ram[BUTTON_LATCH] = r.a;
        modes_a95a(h, r);
        return;
    }
    r.a = r.left(r.a, false);
    if r.carry {
        modes_a9d7(h, r);
        return;
    }
    r.a = r.left(r.a, false);
    if r.carry {
        modes_a9b8(h, r);
        return;
    }
    r.a = r.left(r.a, false);
    if !(r.carry) {
        r.a = 0x00;
        h.ram[BUTTON_LATCH] = r.a;
        modes_a9f3(h, r);
        return;
    }
    h.ram[MODE] = 0x05;
    r.a = 0x00;
    h.ram[SUBMODE] = r.a;
    h.ram[SCORE_DIGITS + 6] = r.a;
    r.x = h.ram[DEFEAT_CAUSE];
    r.a = h.table(tables::CONTINUE_00_WEAPON, r.x as u16);
    h.ram[WEAPON] = r.a;
    r.a = h.table(tables::CONTINUE_00_WEAPON, r.x as u16 + 5);
    h.ram[SHIELD] = r.a;
    r.a = h.table(tables::CONTINUE_00_HEALTH, r.x as u16);
    h.ram[HEALTH] = r.a;
    r.a = h.table(tables::CONTINUE_00_HEALTH, r.x as u16 + 5);
    h.ram[GRAVITY_ATTACK] = r.a;
    r.a = h.ram[PAD1];
    r.a = r.right(r.a, false);
    if !(r.carry) {
        return;
    }
    r.a = r.nz(0x80);
    h.ram[HEALTH] = r.a;
}

// Listing: pair 0, A927
pub(super) fn modes_a927(h: &mut Hardware, r: &mut Locals) {
    modes_a9d7(h, r);
}

// Listing: pair 0, A92A
pub(super) fn modes_a92a(h: &mut Hardware, r: &mut Locals) {
    modes_a9b8(h, r);
}

// Listing: pair 0, A939
pub(super) fn modes_a939(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS] = 0x00;
    r.a = h.ram[DEFEAT_CAUSE];
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x05);
    if r.carry {
        return;
    }
    h.ram[DEFEAT_CAUSE] = r.a;
    modes_a9f3(h, r);
}

// Listing: pair 0, A95A
pub(super) fn modes_a95a(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS] = 0x00;
    r.a = h.ram[DEFEAT_CAUSE];
    r.carry = true;
    r.add(!0x01);
    if r.negative {
        return;
    }
    h.ram[DEFEAT_CAUSE] = r.a;
    modes_a9f3(h, r);
}

// Listing: pair 0, A99E
pub(super) fn modes_a99e(h: &mut Hardware, r: &mut Locals) {
    r.x = h.ram[TIMER_DIGITS];
    r.x = r.x.wrapping_add(1);
    r.compare(r.x, 0x08);
    if !r.carry {
        modes_a9b5(h, r);
        return;
    }
    if r.a == 0x80 {
        modes_a939(h, r);
        return;
    }
    if r.a == 0x40 {
        modes_a95a(h, r);
        return;
    }
    if r.a == 0x20 {
        modes_a9e3(h, r);
        return;
    }
    r.compare(r.a, 0x10);
    if r.zero {
        modes_a9c4(h, r);
        return;
    }
    modes_a9b5(h, r);
}

// Listing: pair 0, A9B5
pub(super) fn modes_a9b5(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS] = r.x;
}

// Listing: pair 0, A9B8
pub(super) fn modes_a9b8(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.a & 0x10;
    if r.a != 0 {
        modes_a99e(h, r);
        return;
    }
    r.a = 0x10;
    h.ram[BUTTON_LATCH] = r.a;
    modes_a9c4(h, r);
}

// Listing: pair 0, A9C4
pub(super) fn modes_a9c4(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS] = 0x00;
    r.a = h.ram[LEVEL];
    r.carry = false;
    r.add(0x01);
    r.compare(r.a, 0x42);
    if r.carry {
        modes_a9d6(h, r);
        return;
    }
    h.ram[LEVEL] = r.a;
    modes_a9f3(h, r);
}

// Listing: pair 0, A9D6
pub(super) fn modes_a9d6(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, A9D7
pub(super) fn modes_a9d7(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[BUTTON_LATCH];
    r.a = r.a & 0x20;
    if r.a != 0 {
        modes_a99e(h, r);
        return;
    }
    r.a = 0x20;
    h.ram[BUTTON_LATCH] = r.a;
    modes_a9e3(h, r);
}

// Listing: pair 0, A9E3
pub(super) fn modes_a9e3(h: &mut Hardware, r: &mut Locals) {
    h.ram[TIMER_DIGITS] = 0x00;
    r.a = h.ram[LEVEL];
    r.carry = true;
    r.add(!0x01);
    if r.negative {
        modes_a9d6(h, r);
        return;
    }
    h.ram[LEVEL] = r.a;
    modes_a9f3(h, r);
}

// Listing: pair 0, A9F3
pub(super) fn modes_a9f3(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[LEVEL];
    r.compare(r.a, 0x21);
    if !r.carry {
        modes_a9fb(h, r);
        return;
    }
    r.add(!0x21);
    modes_a9fb(h, r);
}

// Listing: pair 0, A9FB
pub(super) fn modes_a9fb(h: &mut Hardware, r: &mut Locals) {
    r.a = r.left(r.a, false);
    r.y = r.a;
    r.x = h.table(tables::STAGE_NUMBERS, r.y as u16);
    r.a = h.table(tables::CONTINUE_00_VALUES_5, r.x as u16);
    h.ram[OBJ_POSE + 22] = r.a;
    r.a = h.table(tables::CONTINUE_00_VALUES_6, r.x as u16);
    h.ram[OBJ_FRAME + 22] = r.a;
    r.x = h.table(tables::STAGE_NUMBERS, r.y as u16 + 1);
    r.a = h.table(tables::CONTINUE_00_VALUES_5, r.x as u16);
    h.ram[OBJ_POSE + 23] = r.a;
    r.a = h.table(tables::CONTINUE_00_VALUES_6, r.x as u16);
    h.ram[OBJ_FRAME + 23] = r.a;
    h.ram[OBJ_TYPE + 23] = 0x01;
    h.ram[OBJ_TYPE + 22] = 0x01;
    h.ram[OBJ_TYPE + 21] = 0x01;
    h.ram[OBJ_TYPE + 20] = 0x01;
    h.ram[OBJ_TYPE + 19] = 0x01;
    h.ram[OBJ_TYPE + 18] = 0x01;
    h.ram[OBJ_TYPE + 17] = 0x01;
    h.ram[OBJ_ACTIVE + 23] = 0x80;
    h.ram[OBJ_ACTIVE + 22] = 0x80;
    h.ram[OBJ_ACTIVE + 21] = 0x80;
    h.ram[OBJ_ACTIVE + 20] = 0x80;
    h.ram[OBJ_ACTIVE + 19] = 0x80;
    h.ram[OBJ_ACTIVE + 18] = 0x80;
    h.ram[OBJ_ACTIVE + 17] = 0x80;
    h.ram[OBJ_XLO + 23] = 0x88;
    h.ram[OBJ_XLO + 22] = 0x70;
    h.ram[OBJ_YLO + 22] = 0x78;
    h.ram[OBJ_YLO + 23] = 0x78;
    r.a = 0x00;
    h.ram[OBJ_XHI + 22] = r.a;
    h.ram[OBJ_XHI + 23] = r.a;
    h.ram[OBJ_XHI + 21] = r.a;
    h.ram[OBJ_XHI + 20] = r.a;
    h.ram[OBJ_XHI + 19] = r.a;
    h.ram[OBJ_XHI + 18] = r.a;
    h.ram[OBJ_XHI + 17] = r.a;
    h.ram[OBJ_YHI + 22] = r.a;
    h.ram[OBJ_YHI + 23] = r.a;
    h.ram[OBJ_YHI + 21] = r.a;
    h.ram[OBJ_YHI + 20] = r.a;
    h.ram[OBJ_YHI + 19] = r.a;
    h.ram[OBJ_YHI + 18] = r.a;
    h.ram[OBJ_YHI + 17] = r.a;
    r.x = 0x04;
    modes_aa89(h, r);
}

// Listing: pair 0, AA89
pub(super) fn modes_aa89(h: &mut Hardware, r: &mut Locals) {
    loop {
        r.a = r.x;
        h.ram[OBJ_FRAME + 17 + r.x as usize] = r.a;
        r.a = h.table(tables::CONTINUE_00_VALUES_4, r.x as u16 + 5);
        h.ram[OBJ_XLO + 17 + r.x as usize] = r.a;
        r.a = 0xa0;
        h.ram[OBJ_YLO + 17 + r.x as usize] = r.a;
        r.x = r.x.wrapping_sub(1);
        if r.x < 128 {
            continue;
        }
        r.x = h.ram[DEFEAT_CAUSE];
        r.a = h.table(tables::CONTINUE_00_VALUES_2, r.x as u16);
        h.ram[OBJ_POSE + 17] = r.a;
        r.a = h.table(tables::CONTINUE_00_VALUES_2, r.x as u16 + 5);
        h.ram[OBJ_POSE + 18] = r.a;
        r.a = h.table(tables::CONTINUE_00_VALUES_3, r.x as u16);
        h.ram[OBJ_POSE + 19] = r.a;
        r.a = h.table(tables::CONTINUE_00_VALUES_3, r.x as u16 + 5);
        h.ram[OBJ_POSE + 20] = r.a;
        r.a = h.table(tables::CONTINUE_00_VALUES_4, r.x as u16);
        h.ram[OBJ_POSE + 21] = r.a;
        r.a = h.ram[PAD1];
        r.a = r.right(r.a, false);
        if !(r.carry) {
            return;
        }
        r.a = r.nz(0x03);
        h.ram[OBJ_POSE + 20] = r.a;
        return;
    }
}

// Listing: pair 0, AB0E
pub(super) fn modes_ab0e(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_XLO];
    r.carry = false;
    r.add(h.ram[PUSH_X]);
    h.ram[OBJ_XLO] = r.a;
    r.a = h.ram[OBJ_XHI];
    r.add(h.ram[PUSH_X + 1]);
    h.ram[OBJ_XHI] = r.a;
    r.a = h.ram[OBJ_YLO];
    r.carry = false;
    r.add(h.ram[PUSH_Y]);
    h.ram[OBJ_YLO] = r.a;
    r.a = h.ram[OBJ_YHI];
    r.add(h.ram[PUSH_Y + 1]);
    h.ram[OBJ_YHI] = r.a;
    r.a = h.ram[CARRIED_X];
    r.carry = false;
    r.add(h.ram[PUSH_X]);
    h.ram[CARRIED_X] = r.a;
    r.a = h.ram[CARRIED_X + 1];
    r.add(h.ram[PUSH_X + 1]);
    h.ram[CARRIED_X + 1] = r.a;
    r.a = h.ram[CARRIED_Y];
    r.carry = false;
    r.add(h.ram[PUSH_Y]);
    h.ram[CARRIED_Y] = r.a;
    r.a = h.ram[CARRIED_Y + 1];
    r.add(h.ram[PUSH_Y + 1]);
    h.ram[CARRIED_Y + 1] = r.a;
}

// Listing: pair 0, ACD3
pub(super) fn modes_acd3(h: &mut Hardware, r: &mut Locals) -> u16 {
    if !(h.ram[JUMP_TIME] != 0) {
        r.a = h.ram[FLIPPING_GRAVITY];
        if r.a == 0 {
            return modes_ace9(h, r);
        }
        r.compare(r.a, 0xff);
        if r.zero {
            return modes_ace4(h, r);
        }
        modes_ad6f(h, r);
        return modes_ace4(h, r);
    }
    r.a = h.ram[OBJ_POSE];
    if !(r.a != 0x04) {
        r.a = h.ram[OBJ_FRAME];
        r.compare(r.a, 0x03);
        if r.zero {
            return modes_ace9(h, r);
        }
        r.compare(r.a, 0x05);
        if !r.carry {
            return at::MODES_AF7D;
        }
        h.ram[OBJ_POSE] = 0x07;
        r.a = r.nz(0x04);
        h.ram[OBJ_FRAME] = r.a;
        return at::MODES_AF7D;
    }
    if r.a != 0x05 {
        r.a = h.ram[OBJ_FRAME];
        r.compare(r.a, 0x05);
        if !r.carry {
            return at::MODES_AF7D;
        }
        h.ram[OBJ_FRAME] = 0x03;
        r.a = r.nz(0x00);
        h.ram[FLIPPING_GRAVITY] = r.a;
        h.ram[ANIMATING] = r.a;
        modes_ad6f(h, r);
        return at::MODES_AF7D;
    }
    r.a = h.ram[OBJ_FRAME];
    r.compare(r.a, 0x02);
    if r.zero {
        return modes_ace9(h, r);
    }
    r.compare(r.a, 0x05);
    if !r.zero {
        return at::MODES_AF7D;
    }
    h.ram[OBJ_FRAME] = 0x03;
    r.a = h.ram[FLIPPING_GRAVITY];
    r.compare(r.a, 0xff);
    if r.zero {
        return at::MODES_AF7D;
    }
    modes_ad6f(h, r);
    r.a = r.nz(0xff);
    h.ram[FLIPPING_GRAVITY] = r.a;
    at::MODES_AF7D
}

// Listing: pair 0, ACE4
pub(super) fn modes_ace4(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x00;
    h.ram[FLIPPING_GRAVITY] = r.a;
    modes_ace9(h, r)
}

// Listing: pair 0, ACE9
pub(super) fn modes_ace9(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = h.ram[OBJ_RENDER_FLAGS];
    r.a = r.a & 0x7f;
    r.a = r.nz(r.a | h.ram[GRAVITY]);
    h.ram[OBJ_RENDER_FLAGS] = r.a;
    at::MODES_AF7D
}

// Listing: pair 0, AD6F
pub(super) fn modes_ad6f(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x17;
    modes_ad71(h, r);
}

// Listing: pair 0, AD71
pub(super) fn modes_ad71(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[OBJ_ACTIVE + r.x as usize];
    if r.a < 128 {
        modes_ad88(h, r);
        return;
    }
    r.a = h.ram[COLLISION_FLAGS + r.x as usize];
    if r.a < 128 {
        modes_ad88(h, r);
        return;
    }
    r.a = h.ram[OBJ_RENDER_FLAGS + r.x as usize];
    r.a = r.a ^ 0x80;
    h.ram[OBJ_RENDER_FLAGS + r.x as usize] = r.a;
    r.a = 0x00;
    h.ram[JUMP_TIME + r.x as usize] = r.a;
    modes_ad88(h, r);
}

// Listing: pair 0, AD88
pub(super) fn modes_ad88(h: &mut Hardware, r: &mut Locals) {
    r.x = r.nz(r.x.wrapping_sub(1));
    if !(!r.zero) {
        return;
    }
    modes_ad71(h, r);
}

// Listing: pair 0, BCAC
pub(super) fn modes_bcac(h: &mut Hardware, r: &mut Locals) {}

// Listing: pair 0, BCAD
pub(super) fn flow_service_09(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x10;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, BCB4
pub(super) fn password_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x02;
    r.x = r.nz(0x05);
    at::CALL_BANKED
}

// Listing: pair 0, BCBB
pub(super) fn password_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x03;
    r.x = r.nz(0x05);
    at::CALL_BANKED
}

// Listing: pair 0, BCC2
pub(super) fn password_03(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x04;
    r.x = r.nz(0x05);
    at::CALL_BANKED
}

// Listing: pair 0, BCC9
pub(super) fn password_00(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x04;
    r.a = r.nz(0x05);
    at::CALL_BANKED
}

// Listing: pair 0, BCD0
pub(super) fn modes_bcd0(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x12;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, BCD7
pub(super) fn flow_service_0a(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x13;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, BCDE
pub(super) fn flow_service_0b(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.a = 0x11;
    r.x = r.nz(0x04);
    at::CALL_BANKED
}

// Listing: pair 0, BDA2
pub(super) fn title_02(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_be26(h, r);
    r.a = h.table(tables::TITLE_02_LEVEL, r.y as u16);
    h.ram[LEVEL] = r.a;
    r.a = r.nz(0x00);
    h.ram[STAGE_CONTINUES] = r.a;
    h.ram[DEMO_TIME] = r.a;
    h.ram[DEMO_TIME + 1] = r.a;
    h.ram[HEALTH] = r.a;
    h.ram[WEAPON] = r.a;
    h.ram[SHIELD] = r.a;
    h.ram[GRAVITY_ATTACK] = r.a;
    modes_be0f(h, r);
    r.save_return(h, at::MODES_BDC7);
    at::MODES_94AC
}

// Listing: pair 0, BDC7
pub(super) fn modes_bdc7(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_BDCA);
    at::INTRO_01
}

// Listing: pair 0, BDCA
pub(super) fn modes_bdca(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_BDCD);
    at::MODES_832B
}

// Listing: pair 0, BDCD
pub(super) fn modes_bdcd(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.save_return(h, at::MODES_BDD0);
    at::MODES_834D
}

// Listing: pair 0, BDD0
pub(super) fn modes_bdd0(h: &mut Hardware, r: &mut Locals) -> u16 {
    modes_8310(h, r);
    r.a = r.nz(0x80);
    h.ram[TIMER_PAUSED] = r.a;
    h.ram[HUD_HIDDEN] = r.a;
    h.ram[FACING] = r.a;
    h.ram[TURNING] = r.a;
    h.ram[OBJ_ACTIVE] = r.a;
    modes_9536(h, r);
    r.a = h.ram[GRAVITY_CONTROL];
    h.ram[SAVED_GRAVITY_CONTROL] = r.a;
    h.ram[GRAVITY_CONTROL] = 0x80;
    h.ram[GRAVITY_CONTROL_INVERSE] = 0x00;
    h.ram[OBJ_POSE] = 0x07;
    h.ram[OBJ_FRAME] = 0x02;
    r.a = r.nz(0x03);
    h.ram[SUBMODE] = r.a;
    at::ENTER_FADE_MODE
}

// Listing: pair 0, BE08
pub(super) fn title_01(h: &mut Hardware, r: &mut Locals) -> u16 {
    r.x = 0x02;
    r.a = r.nz(0x0d);
    at::CALL_BANKED
}

// Listing: pair 0, BE0F
pub(super) fn modes_be0f(h: &mut Hardware, r: &mut Locals) {
    r.x = 0x17;
    r.a = 0x00;
    modes_be13(h, r);
}

// Listing: pair 0, BE13
pub(super) fn modes_be13(h: &mut Hardware, r: &mut Locals) {
    loop {
        h.ram[OBJ_ACTIVE + r.x as usize] = r.a;
        r.x = r.nz(r.x.wrapping_sub(1));
        if !r.zero {
            continue;
        }
        return;
    }
}

// Listing: pair 0, BE26
pub(super) fn modes_be26(h: &mut Hardware, r: &mut Locals) {
    r.a = h.ram[DEMO_NUMBER];
    r.a = r.right(r.a, false);
    r.a = r.a & 0x07;
    r.y = r.nz(r.a);
}
