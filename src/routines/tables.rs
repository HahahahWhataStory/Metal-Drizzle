//! Named lookup tables and the routine lists that drive objects and scenes.
use super::at;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Table(pub usize);
pub const STAGE_PALETTE_1: Table = Table(0);
pub const STAGE_PALETTE_2: Table = Table(1);
pub const STAGE_PALETTE_3: Table = Table(2);
pub const STAGE_PALETTE_4: Table = Table(3);
pub const LOST_LIFE_05_VALUES: Table = Table(4);
pub const LOST_LIFE_06_VALUES: Table = Table(5);
pub const STAGE_SETUP_05_STATE: Table = Table(6);
pub const STAGE_SETUP_02_FLAGS: Table = Table(7);
pub const STAGE_SETUP_00_PALETTE: Table = Table(8);
pub const FLOW_X: Table = Table(9);
pub const FLOW_Y: Table = Table(10);
pub const FLOW_TYPE: Table = Table(11);
pub const SCROLL_EFFECTS_09_TILE_BANKS: Table = Table(12);
pub const SCROLL_EFFECTS_09_TILE_BANKS_2: Table = Table(13);
pub const SCROLL_EFFECTS_09_TILE_BANKS_3: Table = Table(14);
pub const FLOW_SUBMODE: Table = Table(15);
pub const LOST_LIFE_06_TILE_BANKS: Table = Table(16);
pub const STAGE_WRAP: Table = Table(17);
pub const STAGE_WIDTHS: Table = Table(18);
pub const INTRO_NUMBER_PLACES: Table = Table(19);
pub const STAGE_NUMBERS: Table = Table(20);
pub const FLOW_VALUES: Table = Table(21);
pub const LOST_LIFE_01_VALUES: Table = Table(22);
pub const LOST_LIFE_01_VALUES_2: Table = Table(23);
pub const FLOW_SPRITE_TILE: Table = Table(24);
pub const FLOW_SPRITE_Y: Table = Table(25);
pub const INIT_VIDEO_BUFFERS_TILE_BANKS: Table = Table(26);
pub const FLOW_VALUES_2: Table = Table(27);
pub const FLOW_VALUES_3: Table = Table(28);
pub const FLOW_VALUES_4: Table = Table(29);
pub const FLOW_VALUES_5: Table = Table(30);
pub const FLOW_X_2: Table = Table(31);
pub const FLOW_Y_2: Table = Table(32);
pub const CONTINUE_00_VALUES: Table = Table(33);
pub const CONTINUE_00_VALUES_2: Table = Table(34);
pub const CONTINUE_00_VALUES_3: Table = Table(35);
pub const CONTINUE_00_VALUES_4: Table = Table(36);
pub const CONTINUE_00_WEAPON: Table = Table(37);
pub const CONTINUE_00_HEALTH: Table = Table(38);
pub const CONTINUE_00_VALUES_5: Table = Table(39);
pub const CONTINUE_00_VALUES_6: Table = Table(40);
pub const MUZZLE_HEIGHTS: Table = Table(41);
pub const TITLE_02_LEVEL: Table = Table(42);
pub const SCENES_POINTER: Table = Table(43);
pub const SCENES_VALUES: Table = Table(44);
pub const SCENES_SCREEN_X: Table = Table(45);
pub const SCENE_HANDLERS_1D_UPLOAD: Table = Table(46);
pub const SCENE_HANDLERS_16_VALUES: Table = Table(47);
pub const SCENE_HANDLERS_16_VALUES_2: Table = Table(48);
pub const SCENE_HANDLERS_13_SPRITE_TILE: Table = Table(49);
pub const SCENE_HANDLERS_12_VALUES: Table = Table(50);
pub const SCENE_HANDLERS_12_SPRITE_TILE: Table = Table(51);
pub const SCENE_HANDLERS_12_SPRITE_Y: Table = Table(52);
pub const SCENE_HANDLERS_12_SPRITE_Y_2: Table = Table(53);
pub const SCENE_HANDLERS_15_SPRITE_Y: Table = Table(54);
pub const SCENE_HANDLERS_1B_SPRITE_Y: Table = Table(55);
pub const SCENE_HANDLERS_0D_TILE_BANKS: Table = Table(56);
pub const SCENE_HANDLERS_0C_UPLOAD: Table = Table(57);
pub const SCENE_HANDLERS_07_SPRITE_TILE: Table = Table(58);
pub const SCENE_HANDLERS_07_SPRITE_TILE_2: Table = Table(59);
pub const SCENE_HANDLERS_08_SPRITE_Y: Table = Table(60);
pub const SCENES_VALUES_2: Table = Table(61);
pub const SCENES_VALUES_3: Table = Table(62);
pub const SCENES_VALUES_4: Table = Table(63);
pub const SCENE_HANDLERS_09_SPRITE_Y: Table = Table(64);
pub const VIBRATO: Table = Table(65);
pub const OBJECT_UPDATES_03_X: Table = Table(66);
pub const OBJECT_UPDATES_03_Y: Table = Table(67);
pub const ACTORS_POSE: Table = Table(68);
pub const ACTORS_FLAGS: Table = Table(69);
pub const OBJECT_UPDATES_0E_X: Table = Table(70);
pub const OBJECT_UPDATES_0E_Y: Table = Table(71);
pub const ACTORS_SCRATCH: Table = Table(72);
pub const ACTORS_SCRATCH_2: Table = Table(73);
pub const ACTORS_SCRATCH_3: Table = Table(74);
pub const ACTORS_SCRATCH_4: Table = Table(75);
pub const ACTORS_SCRATCH_5: Table = Table(76);
pub const ACTORS_SCRATCH_6: Table = Table(77);
pub const ACTORS_SCRATCH_7: Table = Table(78);
pub const ACTORS_SCRATCH_8: Table = Table(79);
pub const ACTORS_SCRATCH_9: Table = Table(80);
pub const ACTORS_SCRATCH_10: Table = Table(81);
pub const ACTORS_SCRATCH_11: Table = Table(82);
pub const ACTORS_SCRATCH_12: Table = Table(83);
pub const ACTORS_VELOCITY_X: Table = Table(84);
pub const ACTORS_VELOCITY_Y: Table = Table(85);
pub const ACTORS_VALUES: Table = Table(86);
pub const ACTORS_VALUES_2: Table = Table(87);
pub const ACTORS_STATE: Table = Table(88);
pub const ACTORS_STATE_2: Table = Table(89);
pub const ACTORS_VELOCITY_X_2: Table = Table(90);
pub const ACTORS_VELOCITY_Y_2: Table = Table(91);
pub const ACTORS_VELOCITY_X_3: Table = Table(92);
pub const ACTORS_VELOCITY_Y_3: Table = Table(93);
pub const ACTORS_SERVICE_08_VELOCITY_X: Table = Table(94);
pub const ACTORS_SERVICE_08_VELOCITY_Y: Table = Table(95);
pub const OBJECT_UPDATES_1C_TIMER: Table = Table(96);
pub const OBJECT_UPDATES_40_STATE: Table = Table(97);
pub const OBJECT_UPDATES_1E_VELOCITY_X: Table = Table(98);
pub const OBJECT_UPDATES_1E_VELOCITY_Y: Table = Table(99);
pub const ACTORS_VELOCITY_X_4: Table = Table(100);
pub const ACTORS_VELOCITY_Y_4: Table = Table(101);
pub const OBJECT_UPDATES_1E_VALUES: Table = Table(102);
pub const ACTORS_VALUES_3: Table = Table(103);
pub const OBJECT_UPDATES_1E_VALUES_2: Table = Table(104);
pub const ACTORS_STEP: Table = Table(105);
pub const OBJECT_UPDATES_1E_TIMER: Table = Table(106);
pub const OBJECT_UPDATES_1E_FLAGS: Table = Table(107);
pub const OBJECT_UPDATES_18_POSE: Table = Table(108);
pub const OBJECT_UPDATES_18_FLAGS: Table = Table(109);
pub const OBJECT_UPDATES_17_X: Table = Table(110);
pub const OBJECT_UPDATES_17_Y: Table = Table(111);
pub const OBJECT_UPDATES_16_VALUES: Table = Table(112);
pub const OBJECT_UPDATES_26_VALUES: Table = Table(113);
pub const OBJECT_UPDATES_16_FLAGS: Table = Table(114);
pub const OBJECT_UPDATES_16_POSE: Table = Table(115);
pub const OBJECT_UPDATES_2A_VELOCITY_X: Table = Table(116);
pub const OBJECT_UPDATES_6A_VELOCITY_X: Table = Table(117);
pub const OBJECT_UPDATES_37_VELOCITY_X: Table = Table(118);
pub const ACTORS_FLAGS_2: Table = Table(119);
pub const OBJECT_UPDATES_48_TIMER: Table = Table(120);
pub const OBJECT_UPDATES_48_TIMER_2: Table = Table(121);
pub const OBJECT_UPDATES_48_TIMER_3: Table = Table(122);
pub const OBJECT_UPDATES_57_STATE: Table = Table(123);
pub const OBJECT_UPDATES_67_VALUES: Table = Table(124);
pub const ACTORS_VALUES_4: Table = Table(125);
pub const ACTORS_Y: Table = Table(126);
pub const ACTORS_SERVICE_04_X: Table = Table(127);
pub const ACTORS_SERVICE_04_Y: Table = Table(128);
pub const ACTORS_DIGIT_SCRATCH: Table = Table(129);
pub const EVENT_START_07_STATE: Table = Table(130);
pub const EVENT_START_08_VALUES: Table = Table(131);
pub const EVENT_START_05_X: Table = Table(132);
pub const EVENT_START_05_TIMER: Table = Table(133);
pub const STAGE_EVENT_09_STATE: Table = Table(134);
pub const STAGE_EVENT_22_Y: Table = Table(135);
pub const STAGE_EVENT_22_Y_2: Table = Table(136);
pub const STAGE_EVENT_01_TYPE: Table = Table(137);
pub const EVENT_START_03_X: Table = Table(138);
pub const EVENT_START_03_VALUES: Table = Table(139);
pub const STAGE_EVENT_01_VALUES: Table = Table(140);
pub const ACTORS_SERVICE_0B_MUSIC: Table = Table(141);
pub const TITLE_PALETTE: Table = Table(142);
pub const TITLE_ANIMATION: Table = Table(143);
pub const HOOKS_HEALTH: Table = Table(144);
pub const OBJECT_HOOKS_48_POSE: Table = Table(145);
pub const OBJECT_HOOKS_48_FLAGS: Table = Table(146);
pub const OBJECT_HOOKS_1B_X: Table = Table(147);
pub const OBJECT_HOOKS_1B_Y: Table = Table(148);
pub const OBJECT_HOOKS_1B_FLAGS: Table = Table(149);
pub const OBJECT_HOOKS_1B_STEP: Table = Table(150);
pub const HOOKS_SERVICE_12_POSE: Table = Table(151);
pub const HOOKS_SERVICE_12_VALUES: Table = Table(152);
pub const HOOKS_SERVICE_12_X: Table = Table(153);
pub const HOOKS_SERVICE_12_VALUES_2: Table = Table(154);
pub const HOOKS_SERVICE_12_VALUES_3: Table = Table(155);
pub const HOOKS_SERVICE_12_VALUES_4: Table = Table(156);
pub const HOOKS_SERVICE_12_VALUES_5: Table = Table(157);
pub const HOOKS_SERVICE_12_VALUES_6: Table = Table(158);
pub const HOOKS_SERVICE_12_MAPPER_VALUE: Table = Table(159);
pub const HOOKS_SERVICE_12_VALUES_7: Table = Table(160);
pub const HOOKS_SERVICE_13_X: Table = Table(161);
pub const HOOKS_SERVICE_10_POSE: Table = Table(162);
pub const HOOKS_SERVICE_10_FRAME: Table = Table(163);
pub const HOOKS_SERVICE_0F_VALUES: Table = Table(164);
pub const HOOKS_SERVICE_0E_VALUES: Table = Table(165);
pub const HOOKS_SERVICE_0E_UPLOAD: Table = Table(166);
pub const HOOKS_SERVICE_0E_VALUES_2: Table = Table(167);
pub const HOOKS_SERVICE_0E_VALUES_3: Table = Table(168);
pub const HOOKS_SERVICE_0B_Y: Table = Table(169);
pub const HOOKS_SERVICE_08_TIMER: Table = Table(170);
pub const HOOKS_SERVICE_08_TIMER_2: Table = Table(171);
pub const HOOKS_VALUES: Table = Table(172);
pub const HOOKS_VALUES_2: Table = Table(173);
pub const HOOKS_SERVICE_02_SCREEN_X: Table = Table(174);
pub const HOOKS_VALUES_3: Table = Table(175);
pub const HOOKS_PALETTE: Table = Table(176);
pub const HOOKS_VALUES_4: Table = Table(177);
pub const HOOKS_VALUES_5: Table = Table(178);
pub const HOOKS_BUTTON_LATCH: Table = Table(179);
pub const HOOKS_VALUES_6: Table = Table(180);
pub const HOOKS_SERVICE_03_VALUES: Table = Table(181);
pub const EVENTS_SERVICE_0B_POSE: Table = Table(182);
pub const EVENTS_SERVICE_0B_SCRATCH: Table = Table(183);
pub const EVENTS_SERVICE_0B_SCRATCH_2: Table = Table(184);
pub const EVENTS_SERVICE_0B_SCRATCH_3: Table = Table(185);
pub const EVENTS_SERVICE_0B_STATE: Table = Table(186);
pub const EVENTS_SERVICE_0B_VELOCITY_X: Table = Table(187);
pub const EVENTS_SERVICE_0A_VALUES: Table = Table(188);
pub const EVENTS_SERVICE_0A_SCREEN_X: Table = Table(189);
pub const EVENTS_SERVICE_0A_POSE: Table = Table(190);
pub const EVENTS_SERVICE_0A_FLAGS: Table = Table(191);
pub const EVENTS_SERVICE_0A_TIMER: Table = Table(192);
pub const EVENTS_SERVICE_07_VALUES: Table = Table(193);
pub const EVENTS_SERVICE_07_VELOCITY_X: Table = Table(194);
pub const EVENTS_SERVICE_07_FLAGS: Table = Table(195);
pub const EVENTS_SERVICE_07_Y: Table = Table(196);
pub const EVENTS_SERVICE_04_VALUES: Table = Table(197);
pub const EVENTS_SERVICE_0F_TIME: Table = Table(198);
pub const EVENTS_SERVICE_0F_TIME_2: Table = Table(199);
pub const EVENTS_SERVICE_11_VALUES: Table = Table(200);
pub const EVENTS_SERVICE_11_VALUES_2: Table = Table(201);
pub const EVENTS_VALUES: Table = Table(202);
pub const EVENTS_LEVEL: Table = Table(203);
pub const PASSWORD_SCROLL: Table = Table(204);
pub const PASSWORD_LETTERS: Table = Table(205);
pub const PASSWORD_DIGIT_PLACES: Table = Table(206);
pub const PASSWORD_CURSOR: Table = Table(207);
pub const PASSWORD_KEY_X: Table = Table(208);
pub const PASSWORD_KEY_Y: Table = Table(209);
pub const PASSWORD_MARKS: Table = Table(210);
pub const BOSS_02_Y: Table = Table(211);
pub const BOSS_02_Y_2: Table = Table(212);
pub const BOSS_02_FLAGS: Table = Table(213);
pub const BOSS_02_STATE: Table = Table(214);
pub const BOSS_04_VALUES: Table = Table(215);
pub const BOSS_04_VALUES_2: Table = Table(216);
pub const BOSS_04_VALUES_3: Table = Table(217);
pub const BOSSES_VALUES: Table = Table(218);
pub const BOSSES_VALUES_2: Table = Table(219);
pub const BOSSES_VALUES_3: Table = Table(220);
pub const BOSS_05_STATE: Table = Table(221);
pub const BOSS_05_STATE_2: Table = Table(222);
pub const BOSS_05_X: Table = Table(223);
pub const BOSS_05_Y: Table = Table(224);
pub const BOSSES_VALUES_4: Table = Table(225);
pub const BOSSES_VALUES_5: Table = Table(226);
pub const BOSS_05_VALUES: Table = Table(227);
pub const BOSS_05_PALETTE: Table = Table(228);
pub const BOSS_05_VALUES_2: Table = Table(229);
pub const BOSSES_VALUES_6: Table = Table(230);
pub const COMMON_X: Table = Table(231);
pub const COMMON_SCREEN: Table = Table(232);
pub const COMMON_Y: Table = Table(233);
pub const COMMON_ROW: Table = Table(234);
pub const GRID_STARTS: Table = Table(235);
pub const GRID_ROWS: Table = Table(236);
pub const GRID_COLUMNS: Table = Table(237);
pub const JUMP_HEIGHTS: Table = Table(238);
pub const JUMP_HEIGHTS_FLIPPED: Table = Table(239);
pub const OBJECT_IGNORES_TERRAIN: Table = Table(240);
pub const WALL_PROBES: Table = Table(241);
pub const FLOOR_PROBES: Table = Table(242);
pub const OBJECT_PROPERTIES: Table = Table(243);
pub const CONTACT_EDGES: Table = Table(244);
pub const SPECIAL_DRAW_HANDLERS_08_SPRITE_TILE: Table = Table(245);
pub const SPECIAL_DRAW_HANDLERS_08_SPRITE_Y: Table = Table(246);
pub const ADVANCE_OAM_SLOT_WORK61: Table = Table(247);
pub const PLAYER_EDGES: Table = Table(248);
pub const POSE_FRAMES: Table = Table(249);
pub const HIGH_NIBBLES: Table = Table(250);
pub const SPRITES_ROOT: Table = Table(251);
pub const STAGE_OBJECTS_ROOT: Table = Table(252);
pub const OBJECT_PALETTES_ROOT: Table = Table(253);
pub const AIM_ROOT: Table = Table(254);
pub const STAGE_PATHS: Table = Table(255);
pub const EVENT_COLUMNS: Table = Table(256);
pub const MOVEMENTS: Table = Table(257);
pub const SCENE_SCRIPTS: Table = Table(258);
pub const ENDING_SCRIPT: Table = Table(259);
pub const SCENE_SKIP: Table = Table(260);
pub const SCREEN_SCRIPTS: Table = Table(261);
pub const EFFECTS: Table = Table(262);
pub const STAGE_HOOKS: Table = Table(263);
pub const STAGE_SETUP: Table = Table(264);
pub const SCROLL_EFFECTS: Table = Table(265);
pub const SCRIPT_COMMANDS: Table = Table(266);
pub const SCENE_HANDLERS: Table = Table(267);
pub const ENDING_HANDLER: Table = Table(268);
pub const SPECIAL_UPDATES: Table = Table(269);
pub const OBJECT_UPDATES: Table = Table(270);
pub const SECONDARY_UPDATES: Table = Table(271);
pub const STAGE_EVENTS: Table = Table(272);
pub const EVENT_STARTS: Table = Table(273);
pub const OBJECT_HOOKS: Table = Table(274);
pub const SCREEN_COMMANDS: Table = Table(275);
pub const PICKUP_EFFECTS: Table = Table(276);
pub const SPECIAL_DRAWS: Table = Table(277);
/// File, name and size of the plain tables. References and routine lists follow them.
pub const NAMES: [(&str, &str, usize); 251] = [
    ("flow", "stage_palette_1", 132),
    ("flow", "stage_palette_2", 132),
    ("flow", "stage_palette_3", 132),
    ("flow", "stage_palette_4", 132),
    ("flow", "lost_life_05_values", 48),
    ("flow", "lost_life_06_values", 8),
    ("flow", "stage_setup_05_state", 13),
    ("flow", "stage_setup_02_flags", 4),
    ("flow", "stage_setup_00_palette", 8),
    ("flow", "flow_x", 32),
    ("flow", "flow_y", 32),
    ("flow", "flow_type", 32),
    ("flow", "scroll_effects_09_tile_banks", 64),
    ("flow", "scroll_effects_09_tile_banks_2", 64),
    ("flow", "scroll_effects_09_tile_banks_3", 144),
    ("flow", "flow_submode", 33),
    ("flow", "lost_life_06_tile_banks", 33),
    ("flow", "stage_wrap", 33),
    ("flow", "stage_widths", 33),
    ("flow", "intro_number_places", 66),
    ("flow", "stage_numbers", 66),
    ("flow", "flow_values", 16),
    ("flow", "lost_life_01_values", 10),
    ("flow", "lost_life_01_values_2", 5),
    ("flow", "flow_sprite_tile", 96),
    ("flow", "flow_sprite_y", 64),
    ("flow", "init_video_buffers_tile_banks", 6),
    ("flow", "flow_values_2", 9),
    ("flow", "flow_values_3", 9),
    ("flow", "flow_values_4", 66),
    ("flow", "flow_values_5", 96),
    ("flow", "flow_x_2", 64),
    ("flow", "flow_y_2", 64),
    ("flow", "continue_00_values", 4),
    ("flow", "continue_00_values_2", 10),
    ("flow", "continue_00_values_3", 10),
    ("flow", "continue_00_values_4", 10),
    ("flow", "continue_00_weapon", 10),
    ("flow", "continue_00_health", 10),
    ("flow", "continue_00_values_5", 10),
    ("flow", "continue_00_values_6", 10),
    ("flow", "muzzle_heights", 2),
    ("flow", "title_02_level", 8),
    ("scenes", "scenes_pointer", 7),
    ("scenes", "scenes_values", 52),
    ("scenes", "scenes_screen_x", 5),
    ("scenes", "scene_handlers_1d_upload", 32),
    ("scenes", "scene_handlers_16_values", 8),
    ("scenes", "scene_handlers_16_values_2", 8),
    ("scenes", "scene_handlers_13_sprite_tile", 12),
    ("scenes", "scene_handlers_12_values", 9),
    ("scenes", "scene_handlers_12_sprite_tile", 24),
    ("scenes", "scene_handlers_12_sprite_y", 8),
    ("scenes", "scene_handlers_12_sprite_y_2", 8),
    ("scenes", "scene_handlers_15_sprite_y", 24),
    ("scenes", "scene_handlers_1b_sprite_y", 24),
    ("scenes", "scene_handlers_0d_tile_banks", 8),
    ("scenes", "scene_handlers_0c_upload", 13),
    ("scenes", "scene_handlers_07_sprite_tile", 9),
    ("scenes", "scene_handlers_07_sprite_tile_2", 24),
    ("scenes", "scene_handlers_08_sprite_y", 24),
    ("scenes", "scenes_values_2", 4),
    ("scenes", "scenes_values_3", 64),
    ("scenes", "scenes_values_4", 64),
    ("scenes", "scene_handlers_09_sprite_y", 224),
    ("scenes", "vibrato", 22),
    ("actors", "object_updates_03_x", 12),
    ("actors", "object_updates_03_y", 12),
    ("actors", "actors_pose", 16),
    ("actors", "actors_flags", 16),
    ("actors", "object_updates_0e_x", 16),
    ("actors", "object_updates_0e_y", 16),
    ("actors", "actors_scratch", 8),
    ("actors", "actors_scratch_2", 8),
    ("actors", "actors_scratch_3", 8),
    ("actors", "actors_scratch_4", 8),
    ("actors", "actors_scratch_5", 8),
    ("actors", "actors_scratch_6", 8),
    ("actors", "actors_scratch_7", 8),
    ("actors", "actors_scratch_8", 8),
    ("actors", "actors_scratch_9", 8),
    ("actors", "actors_scratch_10", 8),
    ("actors", "actors_scratch_11", 8),
    ("actors", "actors_scratch_12", 8),
    ("actors", "actors_velocity_x", 8),
    ("actors", "actors_velocity_y", 8),
    ("actors", "actors_values", 8),
    ("actors", "actors_values_2", 8),
    ("actors", "actors_state", 8),
    ("actors", "actors_state_2", 8),
    ("actors", "actors_velocity_x_2", 16),
    ("actors", "actors_velocity_y_2", 48),
    ("actors", "actors_velocity_x_3", 16),
    ("actors", "actors_velocity_y_3", 48),
    ("actors", "actors_service_08_velocity_x", 16),
    ("actors", "actors_service_08_velocity_y", 48),
    ("actors", "object_updates_1c_timer", 256),
    ("actors", "object_updates_40_state", 6),
    ("actors", "object_updates_1e_velocity_x", 8),
    ("actors", "object_updates_1e_velocity_y", 8),
    ("actors", "actors_velocity_x_4", 8),
    ("actors", "actors_velocity_y_4", 8),
    ("actors", "object_updates_1e_values", 11),
    ("actors", "actors_values_3", 11),
    ("actors", "object_updates_1e_values_2", 21),
    ("actors", "actors_step", 21),
    ("actors", "object_updates_1e_timer", 8),
    ("actors", "object_updates_1e_flags", 8),
    ("actors", "object_updates_18_pose", 16),
    ("actors", "object_updates_18_flags", 16),
    ("actors", "object_updates_17_x", 16),
    ("actors", "object_updates_17_y", 16),
    ("actors", "object_updates_16_values", 120),
    ("actors", "object_updates_26_values", 60),
    ("actors", "object_updates_16_flags", 24),
    ("actors", "object_updates_16_pose", 25),
    ("actors", "object_updates_2a_velocity_x", 39),
    ("actors", "object_updates_6a_velocity_x", 39),
    ("actors", "object_updates_37_velocity_x", 15),
    ("actors", "actors_flags_2", 8),
    ("actors", "object_updates_48_timer", 24),
    ("actors", "object_updates_48_timer_2", 24),
    ("actors", "object_updates_48_timer_3", 12),
    ("actors", "object_updates_57_state", 2),
    ("actors", "object_updates_67_values", 2),
    ("actors", "actors_values_4", 12),
    ("actors", "actors_y", 8),
    ("actors", "actors_service_04_x", 128),
    ("actors", "actors_service_04_y", 128),
    ("actors", "actors_digit_scratch", 176),
    ("actors", "event_start_07_state", 8),
    ("actors", "event_start_08_values", 32),
    ("actors", "event_start_05_x", 8),
    ("actors", "event_start_05_timer", 8),
    ("actors", "stage_event_09_state", 10),
    ("actors", "stage_event_22_y", 12),
    ("actors", "stage_event_22_y_2", 6),
    ("actors", "stage_event_01_type", 96),
    ("actors", "event_start_03_x", 96),
    ("actors", "event_start_03_values", 112),
    ("actors", "stage_event_01_values", 96),
    ("actors", "actors_service_0b_music", 33),
    ("actors", "title_palette", 4),
    ("actors", "title_animation", 96),
    ("hooks", "hooks_health", 6),
    ("hooks", "object_hooks_48_pose", 12),
    ("hooks", "object_hooks_48_flags", 12),
    ("hooks", "object_hooks_1b_x", 20),
    ("hooks", "object_hooks_1b_y", 20),
    ("hooks", "object_hooks_1b_flags", 10),
    ("hooks", "object_hooks_1b_step", 10),
    ("hooks", "hooks_service_12_pose", 18),
    ("hooks", "hooks_service_12_values", 16),
    ("hooks", "hooks_service_12_x", 8),
    ("hooks", "hooks_service_12_values_2", 10),
    ("hooks", "hooks_service_12_values_3", 12),
    ("hooks", "hooks_service_12_values_4", 12),
    ("hooks", "hooks_service_12_values_5", 48),
    ("hooks", "hooks_service_12_values_6", 48),
    ("hooks", "hooks_service_12_mapper_value", 26),
    ("hooks", "hooks_service_12_values_7", 48),
    ("hooks", "hooks_service_13_x", 200),
    ("hooks", "hooks_service_10_pose", 8),
    ("hooks", "hooks_service_10_frame", 8),
    ("hooks", "hooks_service_0f_values", 5),
    ("hooks", "hooks_service_0e_values", 10),
    ("hooks", "hooks_service_0e_upload", 8),
    ("hooks", "hooks_service_0e_values_2", 64),
    ("hooks", "hooks_service_0e_values_3", 64),
    ("hooks", "hooks_service_0b_y", 32),
    ("hooks", "hooks_service_08_timer", 10),
    ("hooks", "hooks_service_08_timer_2", 4),
    ("hooks", "hooks_values", 10),
    ("hooks", "hooks_values_2", 10),
    ("hooks", "hooks_service_02_screen_x", 16),
    ("hooks", "hooks_values_3", 8),
    ("hooks", "hooks_palette", 8),
    ("hooks", "hooks_values_4", 8),
    ("hooks", "hooks_values_5", 8),
    ("hooks", "hooks_button_latch", 9),
    ("hooks", "hooks_values_6", 3),
    ("hooks", "hooks_service_03_values", 57),
    ("events", "events_service_0b_pose", 8),
    ("events", "events_service_0b_scratch", 8),
    ("events", "events_service_0b_scratch_2", 8),
    ("events", "events_service_0b_scratch_3", 8),
    ("events", "events_service_0b_state", 8),
    ("events", "events_service_0b_velocity_x", 8),
    ("events", "events_service_0a_values", 12),
    ("events", "events_service_0a_screen_x", 12),
    ("events", "events_service_0a_pose", 12),
    ("events", "events_service_0a_flags", 12),
    ("events", "events_service_0a_timer", 3),
    ("events", "events_service_07_values", 16),
    ("events", "events_service_07_velocity_x", 8),
    ("events", "events_service_07_flags", 12),
    ("events", "events_service_07_y", 8),
    ("events", "events_service_04_values", 14),
    ("events", "events_service_0f_time", 198),
    ("events", "events_service_0f_time_2", 86),
    ("events", "events_service_11_values", 32),
    ("events", "events_service_11_values_2", 80),
    ("events", "events_values", 70),
    ("events", "events_level", 17),
    ("bosses", "password_scroll", 66),
    ("bosses", "password_letters", 32),
    ("bosses", "password_digit_places", 20),
    ("bosses", "password_cursor", 24),
    ("bosses", "password_key_x", 32),
    ("bosses", "password_key_y", 32),
    ("bosses", "password_marks", 10),
    ("bosses", "boss_02_y", 8),
    ("bosses", "boss_02_y_2", 8),
    ("bosses", "boss_02_flags", 8),
    ("bosses", "boss_02_state", 4),
    ("bosses", "boss_04_values", 14),
    ("bosses", "boss_04_values_2", 36),
    ("bosses", "boss_04_values_3", 32),
    ("bosses", "bosses_values", 48),
    ("bosses", "bosses_values_2", 9),
    ("bosses", "bosses_values_3", 6),
    ("bosses", "boss_05_state", 60),
    ("bosses", "boss_05_state_2", 60),
    ("bosses", "boss_05_x", 18),
    ("bosses", "boss_05_y", 18),
    ("bosses", "bosses_values_4", 8),
    ("bosses", "bosses_values_5", 18),
    ("bosses", "boss_05_values", 72),
    ("bosses", "boss_05_palette", 8),
    ("bosses", "boss_05_values_2", 8),
    ("bosses", "bosses_values_6", 74),
    ("common", "common_x", 66),
    ("common", "common_screen", 66),
    ("common", "common_y", 66),
    ("common", "common_row", 66),
    ("common", "grid_starts", 32),
    ("common", "grid_rows", 16),
    ("common", "grid_columns", 256),
    ("common", "jump_heights", 52),
    ("common", "jump_heights_flipped", 52),
    ("common", "object_ignores_terrain", 128),
    ("common", "wall_probes", 16),
    ("common", "floor_probes", 16),
    ("common", "object_properties", 144),
    ("common", "contact_edges", 384),
    ("common", "special_draw_handlers_08_sprite_tile", 12),
    ("common", "special_draw_handlers_08_sprite_y", 10),
    ("common", "advance_oam_slot_work61", 256),
    ("common", "player_edges", 8),
    ("common", "pose_frames", 32),
    ("common", "high_nibbles", 16),
];
pub const COUNT: usize = 278;
pub const ROUTINES: [(Table, &[u16]); 15] = [
    (
        STAGE_HOOKS,
        &[
            at::NO_SCROLL_EFFECT,
            at::NO_SCROLL_EFFECT,
            at::NO_SCROLL_EFFECT,
            at::NO_SCROLL_EFFECT,
            at::NO_SCROLL_EFFECT,
            at::STAGE_HOOKS_05,
            at::NO_SCROLL_EFFECT,
            at::NO_SCROLL_EFFECT,
            at::NO_SCROLL_EFFECT,
        ],
    ),
    (
        STAGE_SETUP,
        &[
            at::STAGE_SETUP_00,
            at::STAGE_SETUP_01,
            at::STAGE_SETUP_02,
            at::STAGE_SETUP_03,
            at::STAGE_SETUP_03,
            at::STAGE_SETUP_05,
            at::STAGE_SETUP_06,
            at::STAGE_SETUP_07,
            at::STAGE_SETUP_08,
        ],
    ),
    (
        SCROLL_EFFECTS,
        &[
            at::SCROLL_EFFECTS_00,
            at::SCROLL_EFFECTS_00,
            at::SCROLL_EFFECTS_02,
            at::SCROLL_EFFECTS_03,
            at::SCROLL_EFFECTS_04,
            at::SCROLL_EFFECTS_05,
            at::SCROLL_EFFECTS_00,
            at::SCROLL_EFFECTS_00,
            at::NO_SCROLL_EFFECT,
            at::SCROLL_EFFECTS_09,
            at::SCROLL_EFFECTS_09,
            at::SCROLL_EFFECTS_09,
            at::SCROLL_EFFECTS_09,
            at::SCROLL_EFFECTS_0D,
            at::SCROLL_EFFECTS_0D,
            at::NO_SCROLL_EFFECT,
            at::SCROLL_EFFECTS_10,
            at::SCROLL_EFFECTS_10,
            at::NO_SCROLL_EFFECT,
            at::SCROLL_EFFECTS_00,
            at::SCROLL_EFFECTS_02,
            at::SCROLL_EFFECTS_00,
            at::SCROLL_EFFECTS_05,
            at::SCROLL_EFFECTS_00,
            at::NO_SCROLL_EFFECT,
            at::SCROLL_EFFECTS_00,
            at::SCROLL_EFFECTS_09,
            at::SCROLL_EFFECTS_00,
            at::NO_SCROLL_EFFECT,
            at::SCROLL_EFFECTS_00,
            at::NO_SCROLL_EFFECT,
            at::SCROLL_EFFECTS_00,
            at::NO_SCROLL_EFFECT,
        ],
    ),
    (
        SCRIPT_COMMANDS,
        &[
            at::SCRIPT_COMMANDS_00,
            at::SCRIPT_COMMANDS_01,
            at::SCRIPT_COMMANDS_02,
            at::SCRIPT_COMMANDS_03,
            at::SCRIPT_COMMANDS_04,
            at::SCRIPT_COMMANDS_05,
            at::SCRIPT_COMMANDS_06,
            at::SCRIPT_COMMANDS_07,
            at::SCRIPT_COMMANDS_08,
            at::QUEUE_SCRIPT_TEXT,
            at::SCRIPT_COMMANDS_0A,
            at::SCRIPT_COMMANDS_0B,
            at::SCRIPT_COMMANDS_0C,
            at::SCRIPT_COMMANDS_0D,
            at::SCRIPT_COMMANDS_0E,
            at::SCRIPT_COMMANDS_0F,
        ],
    ),
    (
        SCENE_HANDLERS,
        &[
            at::SCENE_HANDLERS_00,
            at::SCENE_HANDLERS_01,
            at::SCENE_HANDLERS_02,
            at::SCENE_HANDLERS_03,
            at::SCENE_HANDLERS_04,
            at::SCENE_HANDLERS_05,
            at::SCENE_HANDLERS_06,
            at::SCENE_HANDLERS_07,
            at::SCENE_HANDLERS_08,
            at::SCENE_HANDLERS_09,
            at::SCENE_HANDLERS_0A,
            at::SCENE_HANDLERS_0B,
            at::SCENE_HANDLERS_0C,
            at::SCENE_HANDLERS_0D,
            at::SCENE_HANDLERS_0E,
            at::SCENE_HANDLERS_0F,
            at::SCENE_HANDLERS_10,
            at::SCENE_HANDLERS_11,
            at::SCENE_HANDLERS_12,
            at::SCENE_HANDLERS_13,
            at::SCENE_HANDLERS_14,
            at::SCENE_HANDLERS_15,
            at::SCENE_HANDLERS_16,
            at::SCENE_HANDLERS_17,
            at::SCENE_HANDLERS_18,
            at::SCENE_HANDLERS_19,
            at::SCENE_HANDLERS_1A,
            at::SCENE_HANDLERS_1B,
            at::SCENE_HANDLERS_1C,
            at::SCENE_HANDLERS_1D,
            at::RESET,
        ],
    ),
    (ENDING_HANDLER, &[at::SCENE_HANDLERS_1C]),
    (
        SPECIAL_UPDATES,
        &[
            at::SPECIAL_UPDATES_00,
            at::SPECIAL_UPDATES_00,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_03,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_05,
            at::SPECIAL_UPDATES_06,
            at::SPECIAL_UPDATES_07,
            at::SPECIAL_UPDATES_08,
            at::SPECIAL_UPDATES_03,
            at::SPECIAL_UPDATES_03,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
        ],
    ),
    (
        OBJECT_UPDATES,
        &[
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_03,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_06,
            at::OBJECT_UPDATES_07,
            at::OBJECT_UPDATES_08,
            at::OBJECT_UPDATES_09,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_0D,
            at::OBJECT_UPDATES_0E,
            at::OBJECT_UPDATES_0F,
            at::OBJECT_UPDATES_10,
            at::OBJECT_UPDATES_09,
            at::OBJECT_UPDATES_08,
            at::OBJECT_UPDATES_0D,
            at::OBJECT_UPDATES_14,
            at::OBJECT_UPDATES_15,
            at::OBJECT_UPDATES_16,
            at::OBJECT_UPDATES_17,
            at::OBJECT_UPDATES_18,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_1B,
            at::OBJECT_UPDATES_1C,
            at::OBJECT_UPDATES_1D,
            at::OBJECT_UPDATES_1E,
            at::OBJECT_UPDATES_1E,
            at::OBJECT_UPDATES_20,
            at::OBJECT_UPDATES_21,
            at::OBJECT_UPDATES_22,
            at::OBJECT_UPDATES_23,
            at::OBJECT_UPDATES_24,
            at::OBJECT_UPDATES_25,
            at::OBJECT_UPDATES_26,
            at::OBJECT_UPDATES_27,
            at::OBJECT_UPDATES_1D,
            at::OBJECT_UPDATES_29,
            at::OBJECT_UPDATES_2A,
            at::OBJECT_UPDATES_2B,
            at::OBJECT_UPDATES_2C,
            at::OBJECT_UPDATES_2D,
            at::OBJECT_UPDATES_2E,
            at::OBJECT_UPDATES_2F,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_31,
            at::OBJECT_UPDATES_32,
            at::OBJECT_UPDATES_33,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_35,
            at::OBJECT_UPDATES_35,
            at::OBJECT_UPDATES_37,
            at::OBJECT_UPDATES_38,
            at::OBJECT_UPDATES_39,
            at::OBJECT_UPDATES_3A,
            at::OBJECT_UPDATES_3B,
            at::OBJECT_UPDATES_3C,
            at::OBJECT_UPDATES_3D,
            at::OBJECT_UPDATES_3E,
            at::OBJECT_UPDATES_3E,
            at::OBJECT_UPDATES_40,
            at::OBJECT_UPDATES_41,
            at::OBJECT_UPDATES_41,
            at::SPECIAL_UPDATES_02,
            at::OBJECT_UPDATES_44,
            at::OBJECT_UPDATES_45,
            at::OBJECT_UPDATES_46,
            at::OBJECT_UPDATES_0F,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_4C,
            at::OBJECT_UPDATES_4C,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_48,
            at::OBJECT_UPDATES_4C,
            at::OBJECT_UPDATES_4C,
            at::OBJECT_UPDATES_54,
            at::OBJECT_UPDATES_55,
            at::OBJECT_UPDATES_56,
            at::OBJECT_UPDATES_57,
            at::OBJECT_UPDATES_58,
            at::OBJECT_UPDATES_59,
            at::OBJECT_UPDATES_58,
            at::OBJECT_UPDATES_5B,
            at::OBJECT_UPDATES_5C,
            at::OBJECT_UPDATES_5D,
            at::OBJECT_UPDATES_5E,
            at::OBJECT_UPDATES_5F,
            at::OBJECT_UPDATES_60,
            at::OBJECT_UPDATES_61,
            at::OBJECT_UPDATES_62,
            at::OBJECT_UPDATES_63,
            at::OBJECT_UPDATES_64,
            at::OBJECT_UPDATES_65,
            at::OBJECT_UPDATES_66,
            at::OBJECT_UPDATES_67,
            at::OBJECT_UPDATES_24,
            at::OBJECT_UPDATES_29,
            at::OBJECT_UPDATES_6A,
            at::OBJECT_UPDATES_6B,
            at::OBJECT_UPDATES_6C,
            at::OBJECT_UPDATES_6D,
            at::OBJECT_UPDATES_6E,
            at::OBJECT_UPDATES_6F,
            at::OBJECT_UPDATES_70,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
        ],
    ),
    (
        SECONDARY_UPDATES,
        &[
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SECONDARY_UPDATES_08,
            at::SECONDARY_UPDATES_09,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SECONDARY_UPDATES_14,
            at::SPECIAL_UPDATES_02,
            at::COPY_OBJECT_POSITION,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::COPY_OBJECT_POSITION,
            at::COPY_OBJECT_POSITION,
            at::COPY_OBJECT_POSITION,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
            at::SPECIAL_UPDATES_02,
        ],
    ),
    (
        STAGE_EVENTS,
        &[
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_01,
            at::STAGE_EVENT_01,
            at::STAGE_EVENT_01,
            at::STAGE_EVENT_01,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_09,
            at::STAGE_EVENT_0A,
            at::STAGE_EVENT_0A,
            at::STAGE_EVENT_0A,
            at::STAGE_EVENT_0A,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_22,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
        ],
    ),
    (
        EVENT_STARTS,
        &[
            at::STAGE_EVENT_00,
            at::EVENT_START_01,
            at::EVENT_START_01,
            at::EVENT_START_03,
            at::EVENT_START_03,
            at::EVENT_START_05,
            at::EVENT_START_06,
            at::EVENT_START_07,
            at::EVENT_START_08,
            at::EVENT_START_01,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_0E,
            at::EVENT_START_1E,
            at::EVENT_START_1E,
            at::EVENT_START_1E,
            at::EVENT_START_1E,
            at::EVENT_START_01,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
            at::STAGE_EVENT_00,
        ],
    ),
    (
        OBJECT_HOOKS,
        &[
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_06,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_08,
            at::OBJECT_HOOKS_09,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_0D,
            at::OBJECT_HOOKS_0E,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_11,
            at::OBJECT_HOOKS_12,
            at::OBJECT_HOOKS_13,
            at::OBJECT_HOOKS_14,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_16,
            at::OBJECT_HOOKS_17,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_1B,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_1D,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_20,
            at::OBJECT_HOOKS_21,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_24,
            at::OBJECT_HOOKS_16,
            at::OBJECT_HOOKS_16,
            at::OBJECT_HOOKS_16,
            at::OBJECT_HOOKS_1D,
            at::OBJECT_HOOKS_29,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_2C,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_2C,
            at::OBJECT_HOOKS_2F,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_31,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_37,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_39,
            at::HOOKS_AC4F,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_41,
            at::OBJECT_HOOKS_41,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_44,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_48,
            at::OBJECT_HOOKS_48,
            at::OBJECT_HOOKS_48,
            at::OBJECT_HOOKS_48,
            at::OBJECT_HOOKS_48,
            at::OBJECT_HOOKS_48,
            at::OBJECT_HOOKS_4E,
            at::OBJECT_HOOKS_4E,
            at::OBJECT_HOOKS_4E,
            at::OBJECT_HOOKS_4E,
            at::OBJECT_HOOKS_4E,
            at::OBJECT_HOOKS_4E,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_21,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_58,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_5A,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_64,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_24,
            at::OBJECT_HOOKS_69,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_2C,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_2C,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
            at::OBJECT_HOOKS_00,
        ],
    ),
    (
        SCREEN_COMMANDS,
        &[
            at::SCREEN_COMMAND_00,
            at::SCREEN_COMMAND_01,
            at::SCREEN_COMMAND_02,
            at::SCREEN_COMMAND_03,
            at::SCREEN_COMMAND_04,
            at::SCREEN_COMMAND_05,
            at::SCREEN_COMMAND_06,
            at::SCREEN_COMMAND_07,
            at::SCREEN_COMMAND_08,
            at::SCREEN_COMMAND_09,
            at::SCREEN_COMMAND_0A,
            at::SCREEN_COMMAND_0B,
            at::SCREEN_COMMAND_0C,
            at::SCREEN_COMMAND_0D,
            at::SCREEN_COMMAND_0E,
            at::SCREEN_COMMAND_0F,
        ],
    ),
    (
        PICKUP_EFFECTS,
        &[
            at::PICKUP_00,
            at::PICKUP_01,
            at::PICKUP_02,
            at::PICKUP_03,
            at::PICKUP_04,
            at::PICKUP_05,
            at::PICKUP_06,
            at::PICKUP_07,
            at::PICKUP_08,
            at::PICKUP_09,
        ],
    ),
    (
        SPECIAL_DRAWS,
        &[
            at::SPECIAL_DRAW_HANDLERS_00,
            at::SPECIAL_DRAW_HANDLERS_01,
            at::SPECIAL_DRAW_HANDLERS_02,
            at::SPECIAL_DRAW_HANDLERS_03,
            at::SPECIAL_DRAW_HANDLERS_04,
            at::SPECIAL_DRAW_HANDLERS_05,
            at::SPECIAL_DRAW_HANDLERS_06,
            at::SPECIAL_DRAW_HANDLERS_07,
            at::SPECIAL_DRAW_HANDLERS_08,
            at::SPECIAL_DRAW_HANDLERS_09,
            at::SPECIAL_DRAW_HANDLERS_03,
        ],
    ),
];
/// Services that other parts of the program call by group and number.
pub const SERVICES: [&[u16]; 6] = [
    &[
        at::READ_CONTROLLERS,
        at::CLEAR_GAME_RAM,
        at::FILL_NAMETABLE,
        at::DIVIDE16_BY8,
        at::MULTIPLY8_BY8,
        at::CONVERT_TO_DECIMAL,
        at::INIT_VIDEO_BUFFERS,
        at::ADVANCE_RNG,
        at::DISPATCH_SCROLL_EFFECT,
        at::FLOW_SERVICE_09,
        at::FLOW_SERVICE_0A,
        at::FLOW_SERVICE_0B,
        at::FLOW_SERVICE_0C,
    ],
    &[
        at::UPDATE_AUDIO,
        at::ENTER_SCRIPT_MODE,
        at::SCENES_SERVICE_02,
    ],
    &[
        at::UPDATE_OBJECTS,
        at::DISPATCH_SECONDARY_OBJECT,
        at::ACTORS_SERVICE_02,
        at::ACTORS_SERVICE_03,
        at::ACTORS_SERVICE_04,
        at::ACTORS_SERVICE_05,
        at::ACTORS_SERVICE_06,
        at::ACTORS_SERVICE_07,
        at::ACTORS_SERVICE_08,
        at::ACTORS_SERVICE_09,
        at::ACTORS_SERVICE_0A,
        at::ACTORS_SERVICE_0B,
        at::ACTORS_SERVICE_0C,
        at::ACTORS_SERVICE_0D,
        at::ACTORS_SERVICE_0E,
    ],
    &[
        at::DISPATCH_BY_OBJECT_TYPE,
        at::HOOKS_SERVICE_01,
        at::HOOKS_SERVICE_02,
        at::HOOKS_SERVICE_03,
        at::HOOKS_SERVICE_04,
        at::HOOKS_SERVICE_05,
        at::HOOKS_SERVICE_06,
        at::HOOKS_SERVICE_07,
        at::HOOKS_SERVICE_08,
        at::HOOKS_SERVICE_09,
        at::HOOKS_SERVICE_0A,
        at::HOOKS_SERVICE_0B,
        at::HOOKS_SERVICE_0C,
        at::RESET,
        at::HOOKS_SERVICE_0E,
        at::HOOKS_SERVICE_0F,
        at::HOOKS_SERVICE_10,
        at::RESET,
        at::HOOKS_SERVICE_12,
        at::HOOKS_SERVICE_13,
    ],
    &[
        at::EVENTS_SERVICE_00,
        at::EVENTS_SERVICE_01,
        at::EVENTS_SERVICE_02,
        at::EVENTS_SERVICE_03,
        at::EVENTS_SERVICE_04,
        at::EVENTS_SERVICE_05,
        at::EVENTS_SERVICE_06,
        at::EVENTS_SERVICE_07,
        at::EVENTS_SERVICE_08,
        at::EVENTS_SERVICE_09,
        at::EVENTS_SERVICE_0A,
        at::EVENTS_SERVICE_0B,
        at::EVENTS_SERVICE_0A,
        at::EVENTS_SERVICE_0D,
        at::EVENTS_SERVICE_0E,
        at::EVENTS_SERVICE_0F,
        at::EVENTS_SERVICE_10,
        at::EVENTS_SERVICE_11,
        at::EVENTS_SERVICE_12,
        at::EVENTS_SERVICE_13,
        at::EVENTS_SERVICE_14,
    ],
    &[
        at::BOSSES_SERVICE_00,
        at::COMMON_CCCC,
        at::BOSS_00,
        at::BOSS_01,
        at::BOSS_02,
        at::BOSS_03,
        at::BOSS_04,
        at::BOSS_05,
    ],
];
/// Frame handlers by mode and step. Group 1 runs the scenes.
pub const MODES: [&[&[u16]]; 2] = [
    &[
        &[
            at::GAMEPLAY_FRAME,
            at::PLAY_01,
            at::PLAY_02,
            at::PLAY_03,
            at::PLAY_04,
            at::PLAY_05,
            at::PLAY_04,
        ],
        &[at::ENTER_PAUSE, at::WAIT_FOR_UNPAUSE],
        &[
            at::LOST_LIFE_00,
            at::LOST_LIFE_01,
            at::LOST_LIFE_02,
            at::LOST_LIFE_03,
            at::LOST_LIFE_04,
            at::LOST_LIFE_05,
            at::LOST_LIFE_06,
            at::LOST_LIFE_07,
            at::LOST_LIFE_08,
        ],
        &[at::FADE_THEN_RESTORE, at::FADE_OTHER_THEN_RESTORE],
        &[at::SCREEN_00, at::SCREEN_01],
        &[
            at::INTRO_00,
            at::INTRO_01,
            at::INTRO_02,
            at::INTRO_01,
            at::INTRO_04,
        ],
        &[
            at::BOSS_DEFEAT_00,
            at::BOSS_DEFEAT_01,
            at::BOSS_DEFEAT_02,
            at::BOSS_DEFEAT_03,
            at::BOSS_DEFEAT_04,
            at::BOSS_DEFEAT_05,
            at::BOSS_DEFEAT_06,
            at::BOSS_DEFEAT_07,
            at::BOSS_DEFEAT_08,
            at::BOSS_DEFEAT_09,
        ],
        &[at::CONTINUE_00],
        &[
            at::STAGE_CLEAR_00,
            at::STAGE_CLEAR_01,
            at::STAGE_CLEAR_02,
            at::STAGE_CLEAR_00,
            at::STAGE_CLEAR_01,
            at::STAGE_CLEAR_05,
            at::STAGE_CLEAR_06,
            at::STAGE_CLEAR_07,
            at::STAGE_CLEAR_08,
            at::STAGE_CLEAR_09,
            at::STAGE_CLEAR_0A,
            at::STAGE_CLEAR_0B,
            at::LOST_LIFE_05,
            at::STAGE_CLEAR_0D,
            at::STAGE_CLEAR_00,
            at::STAGE_CLEAR_01,
            at::STAGE_CLEAR_10,
            at::STAGE_CLEAR_11,
            at::STAGE_CLEAR_12,
            at::STAGE_CLEAR_13,
        ],
        &[
            at::PASSWORD_00,
            at::PASSWORD_01,
            at::PASSWORD_02,
            at::PASSWORD_03,
        ],
        &[at::TITLE_00, at::TITLE_01, at::TITLE_02, at::TITLE_03],
    ],
    &[
        &[at::RUN_SCRIPT, at::SCRIPT_STEP_01, at::SCRIPT_STEP_02],
        &[at::RUN_SCRIPT, at::SCRIPT_STEP_01, at::SCRIPT_STEP_02],
        &[at::RUN_SCRIPT, at::SCRIPT_STEP_01, at::SCRIPT_STEP_02],
        &[at::FADE_THEN_RESTORE, at::FADE_OTHER_THEN_RESTORE],
    ],
];
