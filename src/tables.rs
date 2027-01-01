//! The names of the lookup tables.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Table(pub usize);
pub const STAGE_PALETTE_1: Table = Table(0);
pub const STAGE_PALETTE_2: Table = Table(1);
pub const STAGE_PALETTE_3: Table = Table(2);
pub const STAGE_PALETTE_4: Table = Table(3);
pub const SCORE_COLORS: Table = Table(4);
pub const GAME_OVER_COLORS: Table = Table(5);
pub const CORE_STATES: Table = Table(6);
pub const QUARTER_FLIPS: Table = Table(7);
pub const FOUR_ARMS_PALETTE: Table = Table(8);
pub const ARENA_PART_X: Table = Table(9);
pub const ARENA_PART_Y: Table = Table(10);
pub const ARENA_PART_KINDS: Table = Table(11);
pub const SHIFT_TILES_FIRST: Table = Table(12);
pub const SHIFT_TILES_SECOND: Table = Table(13);
pub const PATH_TILES: Table = Table(14);
pub const STAGE_STEPS: Table = Table(15);
pub const STAGE_TILES: Table = Table(16);
pub const STAGE_WRAP: Table = Table(17);
pub const STAGE_WIDTHS: Table = Table(18);
pub const INTRO_NUMBER_PLACES: Table = Table(19);
pub const STAGE_NUMBERS: Table = Table(20);
pub const PLAYER_COLORS: Table = Table(21);
pub const EXPLOSION_PARTS: Table = Table(22);
pub const EXPLOSION_TILES: Table = Table(23);
pub const EMBLEM_TILES: Table = Table(24);
pub const GAME_OVER_SPRITES: Table = Table(25);
pub const INIT_VIDEO_BUFFERS_TILE_BANKS: Table = Table(26);
pub const PATH_SPEED_X: Table = Table(27);
pub const PATH_SPEED_Y: Table = Table(28);
pub const STAGE_MOVES_ALONG_PATH: Table = Table(29);
pub const BOSS_EXPLOSION_DELAYS: Table = Table(30);
pub const BOSS_EXPLOSION_X: Table = Table(31);
pub const BOSS_EXPLOSION_Y: Table = Table(32);
pub const MUZZLE_HEIGHTS: Table = Table(33);
pub const DEMO_LEVELS: Table = Table(34);
pub const SCENE_PAGES: Table = Table(35);
pub const SCENE_PICTURE_STARTS: Table = Table(36);
pub const SCENE_PICTURES: Table = Table(37);
pub const NAME_PLACES: Table = Table(38);
pub const TITLE_GLOW_COLORS: Table = Table(39);
pub const TITLE_GLOW_COLORS_2: Table = Table(40);
pub const FLYING_OFF_TILES: Table = Table(41);
pub const TRANSFORM_PICTURES: Table = Table(42);
pub const TRANSFORM_TILES: Table = Table(43);
pub const TRANSFORM_REST: Table = Table(44);
pub const TRANSFORM_BACK_REST: Table = Table(45);
pub const SCENE_21_SPRITES: Table = Table(46);
pub const SCENE_27_SPRITES: Table = Table(47);
pub const SCENE_13_TILES: Table = Table(48);
pub const SCENE_12_UPLOAD: Table = Table(49);
pub const PICTURE_TILE_STARTS: Table = Table(50);
pub const LAUNCH_TILES: Table = Table(51);
pub const SCENE_08_SPRITES: Table = Table(52);
pub const FLASH_COLORS: Table = Table(53);
pub const STAR_SPEED_X: Table = Table(54);
pub const STAR_SPEED_Y: Table = Table(55);
pub const SCENE_09_SPRITES: Table = Table(56);
pub const VIBRATO: Table = Table(57);
pub const DEBRIS_PIECE_X: Table = Table(58);
pub const DEBRIS_PIECE_Y: Table = Table(59);
pub const GUN_POSES: Table = Table(60);
pub const GUN_FLIPS: Table = Table(61);
pub const GUNNER_MUZZLE_X: Table = Table(62);
pub const GUNNER_MUZZLE_Y: Table = Table(63);
pub const CRAWLER_FLOOR_X: Table = Table(64);
pub const CRAWLER_FLOOR_Y: Table = Table(65);
pub const CRAWLER_FLOOR_X_2: Table = Table(66);
pub const CRAWLER_FLOOR_Y_2: Table = Table(67);
pub const CRAWLER_WALL_X: Table = Table(68);
pub const CRAWLER_WALL_Y: Table = Table(69);
pub const CRAWLER_WALL_X_2: Table = Table(70);
pub const CRAWLER_WALL_Y_2: Table = Table(71);
pub const CRAWLER_FLOOR_X_3: Table = Table(72);
pub const CRAWLER_FLOOR_Y_3: Table = Table(73);
pub const CRAWLER_CORNER_X: Table = Table(74);
pub const CRAWLER_CORNER_Y: Table = Table(75);
pub const CRAWLER_SPEED_X: Table = Table(76);
pub const CRAWLER_SPEED_Y: Table = Table(77);
pub const CRAWLER_CORNER_SPEED_X: Table = Table(78);
pub const CRAWLER_CORNER_SPEED_Y: Table = Table(79);
pub const CRAWLER_INNER_TURNS: Table = Table(80);
pub const CRAWLER_OUTER_TURNS: Table = Table(81);
pub const AIM_ROUND_X: Table = Table(82);
pub const AIM_ROUND_Y: Table = Table(83);
pub const AIM_MEDIUM_X: Table = Table(84);
pub const AIM_MEDIUM_Y: Table = Table(85);
pub const AIM_FAST_X: Table = Table(86);
pub const AIM_FAST_Y: Table = Table(87);
pub const TURN_DELAYS: Table = Table(88);
pub const COVER_STEPS: Table = Table(89);
pub const PIECE_SPEED_X: Table = Table(90);
pub const PIECE_SPEED_Y: Table = Table(91);
pub const PIECE_SHOT_X: Table = Table(92);
pub const PIECE_SHOT_Y: Table = Table(93);
pub const PIECE_ACTIONS: Table = Table(94);
pub const PIECE_TIMES: Table = Table(95);
pub const PIECE_ACTIONS_ARMED: Table = Table(96);
pub const PIECE_TIMES_ARMED: Table = Table(97);
pub const PIECE_BOUNCES: Table = Table(98);
pub const PIECE_FLIPS: Table = Table(99);
pub const SPINNER_POSES: Table = Table(100);
pub const SPINNER_FLIPS: Table = Table(101);
pub const REPAIRING_GUN_MUZZLE_X: Table = Table(102);
pub const REPAIRING_GUN_MUZZLE_Y: Table = Table(103);
pub const WIDE_ORBIT: Table = Table(104);
pub const NARROW_ORBIT: Table = Table(105);
pub const SATELLITE_FLIPS: Table = Table(106);
pub const SATELLITE_POSES: Table = Table(107);
pub const BOMB_SPEEDS: Table = Table(108);
pub const FAST_BOMB_SPEEDS: Table = Table(109);
pub const SWOOPER_SPEEDS: Table = Table(110);
pub const BARRIER_ROWS: Table = Table(111);
pub const GATE_GOALS: Table = Table(112);
pub const GATE_STEPS: Table = Table(113);
pub const WIDE_GATE: Table = Table(114);
pub const PURSUER_PACES: Table = Table(115);
pub const DOUBLE_BARRIER_ROWS: Table = Table(116);
pub const WAGON_RESTARTS: Table = Table(117);
pub const DRONE_PLACES: Table = Table(118);
pub const EXPLOSION_X: Table = Table(119);
pub const EXPLOSION_Y: Table = Table(120);
pub const POINTS: Table = Table(121);
pub const LONE_FLYER_PLACES: Table = Table(122);
pub const FOUR_FLYER_PLACES: Table = Table(123);
pub const SURROUNDING_PLACES: Table = Table(124);
pub const SURROUNDING_DELAYS: Table = Table(125);
pub const FORMATION_ORDER: Table = Table(126);
pub const MINE_PATTERN: Table = Table(127);
pub const MINE_HEIGHTS: Table = Table(128);
pub const EVENT_KINDS: Table = Table(129);
pub const EVENT_X: Table = Table(130);
pub const EVENT_Y: Table = Table(131);
pub const EVENT_DELAYS: Table = Table(132);
pub const STAGE_MUSIC: Table = Table(133);
pub const TITLE_PALETTE: Table = Table(134);
pub const TITLE_ANIMATION: Table = Table(135);
pub const EXTRA_HEALTH: Table = Table(136);
pub const GATE_POSES: Table = Table(137);
pub const GATE_FLIPS: Table = Table(138);
pub const FORMATION_X: Table = Table(139);
pub const FORMATION_Y: Table = Table(140);
pub const FORMATION_FLIPS: Table = Table(141);
pub const FORMATION_STEPS: Table = Table(142);
pub const JUMPER_POSES: Table = Table(143);
pub const JUMPER_CORNERS: Table = Table(144);
pub const JUMPER_CORNER_PLACES: Table = Table(145);
pub const JUMPER_RESTS: Table = Table(146);
pub const JUMPER_SPEED_X: Table = Table(147);
pub const JUMPER_SPEED_Y: Table = Table(148);
pub const JUMPER_DISTANCE_X: Table = Table(149);
pub const JUMPER_DISTANCE_Y: Table = Table(150);
pub const JUMPER_STEPS: Table = Table(151);
pub const JUMPER_NEXT_PLACES: Table = Table(152);
pub const ORB_CIRCLE: Table = Table(153);
pub const RIDER_POSES: Table = Table(154);
pub const RIDER_FRAMES: Table = Table(155);
pub const CANNON_TIMES: Table = Table(156);
pub const BEAM_PLACES: Table = Table(157);
pub const BEAM_TILES: Table = Table(158);
pub const CANNON_PATTERNS: Table = Table(159);
pub const CANNON_PATTERNS_ARMED: Table = Table(160);
pub const BOUNCE_HEIGHTS: Table = Table(161);
pub const WALKER_STEP_TIMES: Table = Table(162);
pub const WALKER_ATTACK_TIMES: Table = Table(163);
pub const DEBRIS_X: Table = Table(164);
pub const DEBRIS_Y: Table = Table(165);
pub const LAST_CORE_SPREAD: Table = Table(166);
pub const LAST_BOSS_COLORS: Table = Table(167);
pub const LAST_BOSS_COLORS_2: Table = Table(168);
pub const LAST_BOSS_COLORS_3: Table = Table(169);
pub const LAST_BOSS_COLORS_4: Table = Table(170);
pub const PART_EDGES: Table = Table(171);
pub const PART_BOTTOMS: Table = Table(172);
pub const PART_TURNS: Table = Table(173);
pub const RAIL_RIDER_POSES: Table = Table(174);
pub const RAIL_AHEAD: Table = Table(175);
pub const RAIL_FIRST_SIDE: Table = Table(176);
pub const RAIL_SECOND_SIDE: Table = Table(177);
pub const RAIL_TURNS: Table = Table(178);
pub const RAIL_RIDER_SPEEDS: Table = Table(179);
pub const LIFTED_GUN_AIM_LEFT: Table = Table(180);
pub const LIFTED_GUN_AIM_RIGHT: Table = Table(181);
pub const LIFTED_GUN_SHOT_POSES: Table = Table(182);
pub const LIFTED_GUN_SHOT_FLIPS: Table = Table(183);
pub const LIFTED_GUN_DELAYS: Table = Table(184);
pub const MINE_SIDES: Table = Table(185);
pub const MINE_SHOT_SPEEDS: Table = Table(186);
pub const MINE_SHOT_FLIPS: Table = Table(187);
pub const MINE_SHOT_Y: Table = Table(188);
pub const TURRET_BOMB_PLACES: Table = Table(189);
pub const STAGE_TIMES: Table = Table(190);
pub const STAGE_TIME_STARTS: Table = Table(191);
pub const PASSWORD_KEY_STARTS: Table = Table(192);
pub const PASSWORD_KEY_VALUES: Table = Table(193);
pub const PASSWORD_STAGE_CODES: Table = Table(194);
pub const PASSWORD_LEVELS: Table = Table(195);
pub const PASSWORD_SCROLL: Table = Table(196);
pub const PASSWORD_LETTERS: Table = Table(197);
pub const PASSWORD_DIGIT_PLACES: Table = Table(198);
pub const PASSWORD_CURSOR: Table = Table(199);
pub const PASSWORD_KEY_X: Table = Table(200);
pub const PASSWORD_KEY_Y: Table = Table(201);
pub const PASSWORD_MARKS: Table = Table(202);
pub const TURRET_MUZZLES: Table = Table(203);
pub const TURRET_MUZZLES_2: Table = Table(204);
pub const TURRET_MUZZLES_3: Table = Table(205);
pub const TURRET_SHOT_STATES: Table = Table(206);
pub const HOVER_GOALS: Table = Table(207);
pub const HOVER_STOPS: Table = Table(208);
pub const HOVER_STOPS_FIERCE: Table = Table(209);
pub const WEAPON_TILES: Table = Table(210);
pub const WEAPON_TURNS: Table = Table(211);
pub const WEAPON_SEQUENCE: Table = Table(212);
pub const TURRET_CIRCLE: Table = Table(213);
pub const TURRET_CIRCLE_BACKWARDS: Table = Table(214);
pub const TURRET_CIRCLE_X: Table = Table(215);
pub const TURRET_CIRCLE_Y: Table = Table(216);
pub const WEAPON_TURN_STARTS: Table = Table(217);
pub const TURRET_NEXT_PLACES: Table = Table(218);
pub const TURRET_UNFOLDING: Table = Table(219);
pub const TURRET_PALETTE: Table = Table(220);
pub const WEAPON_COLORS: Table = Table(221);
pub const WEAPON_COLORS_2: Table = Table(222);
pub const SPAWN_PLACE_X: Table = Table(223);
pub const SPAWN_PLACE_SCREEN: Table = Table(224);
pub const SPAWN_PLACE_Y: Table = Table(225);
pub const SPAWN_PLACE_ROW: Table = Table(226);
pub const GRID_STARTS: Table = Table(227);
pub const GRID_ROWS: Table = Table(228);
pub const GRID_COLUMNS: Table = Table(229);
pub const JUMP_HEIGHTS: Table = Table(230);
pub const JUMP_HEIGHTS_FLIPPED: Table = Table(231);
pub const OBJECT_IGNORES_TERRAIN: Table = Table(232);
pub const WALL_PROBES: Table = Table(233);
pub const FLOOR_PROBES: Table = Table(234);
pub const OBJECT_PROPERTIES: Table = Table(235);
pub const CONTACT_EDGES: Table = Table(236);
pub const SPINNER_SHOT_TILES: Table = Table(237);
pub const SPINNER_SHOT_FRAMES: Table = Table(238);
pub const PLAYER_EDGES: Table = Table(239);
pub const POSE_FRAMES: Table = Table(240);
pub const HIGH_NIBBLES: Table = Table(241);
pub const SPRITES_ROOT: Table = Table(242);
pub const STAGE_OBJECTS_ROOT: Table = Table(243);
pub const OBJECT_PALETTES_ROOT: Table = Table(244);
pub const AIM_ROOT: Table = Table(245);
pub const STAGE_PATHS: Table = Table(246);
pub const EVENT_COLUMNS: Table = Table(247);
pub const MOVEMENTS: Table = Table(248);
pub const SCENE_SCRIPTS: Table = Table(249);
pub const ENDING_SCRIPT: Table = Table(250);
pub const SCENE_SKIP: Table = Table(251);
pub const SCREEN_SCRIPTS: Table = Table(252);
pub const EFFECTS: Table = Table(253);
/// File, name and size of the plain tables. Lists that the game builds from
/// other content follow them. The names are those in the asset files, which stay
/// the same so that converted files keep working.
pub const NAMES: [(&str, &str, usize); 242] = [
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
    ("common", "player_edges", 8),
    ("common", "pose_frames", 32),
    ("common", "high_nibbles", 16),
];
pub const COUNT: usize = 254;
