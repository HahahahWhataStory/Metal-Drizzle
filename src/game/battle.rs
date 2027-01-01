//! Local versus arena. Collision and aim stay in world pixels regardless of zoom.
use super::{pickups::EQUIPPED, robot::Robot};
use crate::{
    machine::Hardware,
    ram::{button::*, *},
    scene::Scene,
};

const WIDTH: i32 = 512;
const HEIGHT: i32 = 480;
const HUD: u32 = 20;
// Five parts of the original death animation, three ticks per picture.
const EXPLOSION_TIME: u8 = 16 * 3;
/// Two seconds of fading in and out before a player is back.
const ARRIVAL_TIME: u8 = 120;
const SPAWNS: [[i32; 2]; 8] = [
    [96, 336],
    [416, 336],
    [96, 96],
    [416, 96],
    [48, 208],
    [464, 208],
    [152, 432],
    [360, 432],
];
const RESPAWNS: u8 = 3;
const BEAM_RADIUS: i32 = 5;
/// The pause after a hit, as in single player. The flash is in its second half.
const HIT_PAUSE: u8 = 32;
const COLORS: [u8; 2] = [0x26, 0x3c];

#[derive(Clone, Copy)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn touches(self, [x, y]: [i32; 2], rx: i32, ry: i32) -> bool {
        x + rx > self.0 && x - rx < self.0 + self.2 && y + ry > self.1 && y - ry < self.1 + self.3
    }
}

// Symmetric routes across the floor, ceiling, and either side of the spine.
const WALLS: [Rect; 15] = [
    Rect(0, 0, WIDTH, 32),
    Rect(0, 448, WIDTH, 32),
    Rect(0, 32, 16, 416),
    Rect(496, 32, 16, 416),
    Rect(48, 112, 112, 16),
    Rect(352, 112, 112, 16),
    Rect(48, 352, 112, 16),
    Rect(352, 352, 112, 16),
    Rect(176, 176, 160, 16),
    Rect(176, 288, 160, 16),
    Rect(240, 192, 32, 96),
    Rect(16, 224, 80, 32),
    Rect(416, 224, 80, 32),
    Rect(240, 32, 32, 64),
    Rect(240, 384, 32, 64),
];
const DROPS: [[i32; 2]; 8] = [
    [96, 96],
    [416, 96],
    [256, 160],
    [256, 320],
    [152, 432],
    [360, 432],
    [152, 48],
    [360, 48],
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Power {
    Shield = 1,
    Gravity = 2,
    Beam = 0,
}
impl Power {
    fn name(self) -> &'static str {
        match self {
            Self::Shield => "SHIELD",
            Self::Gravity => "GRAVITY",
            Self::Beam => "BEAM",
        }
    }
}

struct Fighter {
    pos: [i32; 2],
    robot: Robot,
    lives: u8,
    protected: u8,
    exploding: u8,
    /// What is left of the fading before the player is back.
    arriving: u8,
    last_spawn: [i32; 2],
    /// Chosen as the explosion starts, so the camera can include it in time.
    next_spawn: usize,
    /// Hit, but the game still stands still before the consequences.
    struck: bool,
    power: Option<Power>,
    duration: u16,
}
impl Fighter {
    fn spawn(i: usize, lives: u8) -> Self {
        Self {
            pos: SPAWNS[i],
            last_spawn: SPAWNS[i],
            next_spawn: i,
            struck: false,
            exploding: 0,
            arriving: 0,
            robot: Robot::new(SPAWNS[i][0] > WIDTH / 2),
            lives,
            protected: 90,
            power: None,
            duration: 0,
        }
    }
    /// Keep the next spawn away from the opponent, the explosion and the last spawn.
    fn choose_spawn(&mut self, opponent: &Self) {
        let mut avoid = vec![opponent.pos, self.pos, self.last_spawn];
        if opponent.exploding > 0 {
            avoid.push(SPAWNS[opponent.next_spawn]);
        }
        self.next_spawn = (0..SPAWNS.len())
            .max_by_key(|&i| {
                let [x, y] = SPAWNS[i];
                avoid
                    .iter()
                    .map(|[a, b]| (x - a).pow(2) + (y - b).pow(2))
                    .min()
            })
            .unwrap();
    }
    fn respawn(&mut self, opponent: [i32; 2]) {
        *self = Self::spawn(self.next_spawn, self.lives);
        self.robot = Robot::new(self.pos[0] > opponent[0]);
        self.arriving = ARRIVAL_TIME;
    }
    /// Whether the player takes part, and is not exploding or on the way back.
    fn present(&self) -> bool {
        self.exploding == 0 && self.arriving == 0
    }
    /// Two and a half waves, from nothing to fully visible.
    fn opacity(&self) -> f32 {
        let time = f32::from(ARRIVAL_TIME - self.arriving) / f32::from(ARRIVAL_TIME);
        0.5 - 0.5 * (time * 5. * std::f32::consts::PI).cos()
    }
    /// Where a fall or a gravity flip ends. A jump only counts a little ahead,
    /// since it turns around.
    fn landing(&self, speed: i32) -> [i32; 2] {
        let r = &self.robot.ram;
        let jumping = r[JUMP_TIME] != 0 && r[FLIPPING_GRAVITY] < 128;
        let most = if jumping { 8 * speed.abs() } else { HEIGHT };
        let [x, mut y] = self.pos;
        for _ in 0..most {
            let next = y + speed.signum();
            if next == y || WALLS.iter().any(|wall| wall.touches([x, next], 8, 16)) {
                break;
            }
            y = next;
        }
        [x, y]
    }
    /// Where the player will come back. The camera starts to make room for it
    /// while the explosion is still on.
    fn coming(&self) -> Option<[i32; 2]> {
        (self.exploding > 0 && self.lives > 0).then(|| SPAWNS[self.next_spawn])
    }

    fn update(&mut self, hw: &mut Hardware, pad: u8, owner: usize) -> Option<Shot> {
        self.duration = self.duration.saturating_sub(1);
        if self.duration == 0 {
            self.power = None;
        }
        let r = &mut self.robot.ram;
        for (addr, power) in [
            (SHIELD, Power::Shield),
            (GRAVITY_ATTACK, Power::Gravity),
            (WEAPON, Power::Beam),
        ] {
            r[addr] = if self.power == Some(power) { 128 } else { 0 };
        }
        self.robot.step(hw, &mut self.pos, pad, |x, y| {
            WALLS.iter().any(|wall| wall.touches([x + 8, y + 8], 1, 1))
        });
        let r = &self.robot.ram;
        if r[OBJ_ACTIVE + 2] == 0 {
            return None;
        }
        let velocity = [VELOCITY_X, VELOCITY_Y].map(|i| i32::from(r[i + 2] as i8));
        let beam = self.power == Some(Power::Beam);
        let x = self.pos[0] - 16 + i32::from(r[OBJ_XLO + 2]) - i32::from(r[OBJ_XLO])
            + if beam && velocity[0] == 0 { 8 } else { 4 };
        let y = self.pos[1] - 8 + i32::from(r[OBJ_YLO + 2]) - i32::from(r[OBJ_YLO]);
        Some(Shot {
            pos: [x, y],
            velocity,
            owner,
            radius: if beam { BEAM_RADIUS } else { 2 },
        })
    }
}

struct Shot {
    pos: [i32; 2],
    velocity: [i32; 2],
    owner: usize,
    radius: i32,
}
/// Mark where a player will be back: a frame in the player's color that stays
/// while the robot fades, a name, and shade that sets it off from the walls.
fn beacon(s: &mut Scene, [x, y]: [i32; 2], player: usize) {
    const HALF: [i32; 2] = [22, 23];
    let [w, h] = HALF;
    let color = COLORS[player];
    let name = ["P1", "P2"][player];
    s.text((x - 8, y - h - 11), name, color, 1);
    s.fill([x - 11, y - h - 13], [22, 12], 0x0f);
    // Corners with a dark edge.
    for (color, grow) in [(color, 0), (0x0f, 1)] {
        for right in [false, true] {
            for low in [false, true] {
                let left = if right { x + w - 2 } else { x - w };
                let top = if low { y + h - 2 } else { y - h };
                let wide = if right { x + w - 10 } else { x - w };
                let tall = if low { y + h - 10 } else { y - h };
                let size = |n: i32| (n + 2 * grow) as u32;
                s.fill([wide - grow, top - grow], [size(10), size(2)], color);
                s.fill([left - grow, tall - grow], [size(2), size(10)], color);
            }
        }
    }
    let first = s.quads.len();
    s.fill([x - w, y - h], [2 * w as u32, 2 * h as u32], 0x0f);
    s.fade(first, 0.75);
}

impl Shot {
    fn powered(&self) -> bool {
        self.radius == BEAM_RADIUS
    }
    /// One-pixel steps give walls priority even if a shot crosses a target and a
    /// platform in the same frame. Only the Power Beam passes through walls.
    fn advance(&mut self, target: &Fighter, hit: &mut bool) -> bool {
        let [vx, vy] = self.velocity;
        for _ in 0..vx.abs() + vy.abs() {
            self.pos[0] += vx.signum();
            self.pos[1] += vy.signum();
            let blocked = if self.powered() {
                !Rect(0, 0, WIDTH, HEIGHT).touches(self.pos, self.radius, self.radius)
            } else {
                WALLS
                    .iter()
                    .any(|wall| wall.touches(self.pos, self.radius, self.radius))
            };
            if blocked {
                return false;
            }
            let [x, y] = target.pos;
            if target.present()
                && Rect(x - 10, y - 16, 20, 32).touches(self.pos, self.radius, self.radius)
            {
                *hit = true;
                return false;
            }
        }
        true
    }
}

/// World pixels to keep around the players, and the least that is acceptable.
const MARGIN: f32 = 76.;
const EDGE: f32 = 18.;
const CLOSEST: f32 = 1.2;
/// How quickly the springs pull, for each frame. Lower is calmer.
const PULL: f32 = 0.085;
/// How quickly room that the players have left is given up.
const RELEASE: f32 = 0.012;

struct Camera {
    center: [f32; 2],
    zoom: f32,
    /// The area of recent play. It grows at once and shrinks slowly, so a jump
    /// or a short chase does not move the camera back and forth.
    area: Option<[[f32; 2]; 2]>,
    /// Speeds of the center, and of the logarithm of the zoom.
    speed: [f32; 3],
}
/// A critically damped spring: it starts and stops gently and never overshoots
/// a target at rest.
fn spring(value: &mut f32, speed: &mut f32, target: f32) {
    *speed += PULL * PULL * (target - *value) - 2. * PULL * *speed;
    *value += *speed;
}
/// The first and last place on each axis.
fn around(points: impl Iterator<Item = [i32; 2]>) -> [[f32; 2]; 2] {
    let mut area = [[f32::MAX, f32::MIN]; 2];
    for point in points {
        for (range, at) in area.iter_mut().zip(point) {
            *range = [range[0].min(at as f32), range[1].max(at as f32)];
        }
    }
    area
}
impl Camera {
    fn new() -> Self {
        Self {
            center: [256., 240.],
            zoom: 0.5,
            area: None,
            speed: [0.; 3],
        }
    }
    fn follow(
        &mut self,
        players: [[i32; 2]; 2],
        present: [bool; 2],
        ahead: &[[i32; 2]],
        width: u32,
    ) {
        // The springs have time to reach those who are not back yet.
        let now = around(
            players
                .into_iter()
                .zip(present)
                .filter(|p| p.1)
                .map(|p| p.0),
        );
        let wanted = around(players.into_iter().chain(ahead.iter().copied()));
        let area = self.area.get_or_insert(wanted);
        for (kept, [low, high]) in area.iter_mut().zip(wanted) {
            kept[0] = low.min(kept[0] + (low - kept[0]) * RELEASE);
            kept[1] = high.max(kept[1] + (high - kept[1]) * RELEASE);
        }
        let area = *area;
        let size = [width as f32, (240 - HUD) as f32];
        let bounds = [WIDTH as f32, HEIGHT as f32];
        let fit = |area: [[f32; 2]; 2], margin: f32| {
            let axis = |i: usize| size[i] / (area[i][1] - area[i][0] + 2. * margin);
            axis(0).min(axis(1))
        };
        let widest = (size[0] / bounds[0]).min(size[1] / bounds[1]);
        let target = fit(area, MARGIN).clamp(widest, CLOSEST);
        let mut zoom = self.zoom.ln();
        spring(&mut zoom, &mut self.speed[2], target.ln());
        self.zoom = zoom.exp();
        // The springs are slow. Never let them lose a player.
        let anyone = present != [false; 2];
        let safe = fit(now, EDGE);
        if anyone && self.zoom > safe {
            self.zoom = safe;
            self.speed[2] = self.speed[2].min(0.);
        }
        for axis in 0..2 {
            let inside = |center: f32, zoom: f32| {
                let limit = (size[axis] / (2. * zoom)).min(bounds[axis] / 2.);
                center.clamp(limit, bounds[axis] - limit)
            };
            let goal = inside((area[axis][0] + area[axis][1]) / 2., target);
            let center = &mut self.center[axis];
            let before = *center;
            spring(center, &mut self.speed[axis], goal);
            let reach = size[axis] / (2. * self.zoom) - EDGE;
            let [low, high] = now[axis];
            let seen = center.max(high - reach).min(low + reach);
            if anyone && seen != *center {
                *center = seen;
                self.speed[axis] = seen - before;
            }
        }
    }
}

pub(super) enum Outcome {
    Continue,
    Rematch,
    Quit,
}

/// The fanfare after a boss.
const VICTORY: u8 = 0x12;
/// Buttons from the fight do not choose anything on the last screen.
const MENU_DELAY: u8 = 45;
/// How long both players are shown in color before the battle starts.
const READY_TIME: u8 = 45;

pub(super) struct Battle {
    /// Who pressed a button on the first screen.
    ready: [bool; 2],
    /// What is left of the first screen once both are ready.
    starting: u8,
    players: [Fighter; 2],
    shots: Vec<Shot>,
    drop: Option<([i32; 2], Power)>,
    clock: u32,
    spawn_in: u16,
    random: u32,
    held: [u8; 2],
    camera: Camera,
    /// Where the camera saw the players last.
    seen: [[i32; 2]; 2],
    paused: bool,
    /// What is left of the pause after a hit.
    frozen: u8,
    over: bool,
    quitting: bool,
    menu_delay: u8,
}

impl Battle {
    pub fn new() -> Self {
        Self {
            ready: [false; 2],
            starting: READY_TIME,
            players: [
                Fighter::spawn(0, RESPAWNS + 1),
                Fighter::spawn(1, RESPAWNS + 1),
            ],
            shots: Vec::new(),
            drop: None,
            clock: 0,
            spawn_in: 180,
            random: 0,
            held: [255; 2],
            camera: Camera::new(),
            seen: [SPAWNS[0], SPAWNS[1]],
            frozen: 0,
            paused: false,
            over: false,
            quitting: false,
            menu_delay: MENU_DELAY,
        }
    }
    pub fn play(&mut self, hw: &mut Hardware, pads: [u8; 2]) -> Outcome {
        let mut sound = 0;
        let (finished, over) = (self.finished(), self.over);
        let exit = self.tick(
            pads,
            hw.ram[RANDOM_SEED],
            &mut sound,
            hw.video.width,
            |p, pad, i| p.update(hw, pad, i),
        );
        if sound != 0 {
            hw.ram[PRIORITY_SOUND] = sound;
        }
        if self.over && !over {
            hw.ram[MUSIC_REQUEST] = VICTORY;
        } else if self.finished() && !finished {
            hw.ram[MUSIC_REQUEST] = 1;
        }
        exit
    }

    /// Whether the players still have to get ready.
    pub fn waiting(&self) -> bool {
        self.starting > 0
    }
    /// The first screen. The battle starts when both players pressed a button.
    fn get_ready(&mut self, pressed: [u8; 2], sound: &mut u8) -> Outcome {
        if self.ready == [true; 2] {
            self.starting -= 1;
            return Outcome::Continue;
        }
        if (pressed[0] | pressed[1]) & SELECT != 0 {
            return Outcome::Quit;
        }
        for (ready, pressed) in self.ready.iter_mut().zip(pressed) {
            if !*ready && pressed & (A | B | START) != 0 {
                *ready = true;
                *sound = EQUIPPED;
            }
        }
        Outcome::Continue
    }

    /// The cartridge's seed repeats every 256 frames, so delays drawn from it
    /// settle on one pickup. Mix it with the inputs into a longer sequence.
    fn stir(&mut self, seed: u8, pads: [u8; 2]) {
        let input = u32::from_le_bytes([seed, pads[0], pads[1], 0]);
        self.random = (self.random ^ input)
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
    }
    fn pick(&mut self, count: usize) -> usize {
        self.stir(0, [0; 2]);
        // The low bits of this generator have short cycles.
        (self.random >> 16) as usize % count
    }

    fn tick(
        &mut self,
        pads: [u8; 2],
        seed: u8,
        sound: &mut u8,
        width: u32,
        mut movement: impl FnMut(&mut Fighter, u8, usize) -> Option<Shot>,
    ) -> Outcome {
        let pressed: [u8; 2] = std::array::from_fn(|i| pads[i] & !self.held[i]);
        self.held = pads;
        self.stir(seed, pads);
        if self.waiting() {
            return self.get_ready(pressed, sound);
        }
        let command = pressed[0] | pressed[1];
        if self.over {
            return self.choose(pressed, width, movement);
        }
        if self.paused {
            if command & B != 0 {
                return Outcome::Quit;
            }
            self.paused = command & START == 0;
            return Outcome::Continue;
        }
        if command & START != 0 && !self.finished() {
            self.paused = true;
            return Outcome::Continue;
        }
        self.clock = self.clock.wrapping_add(1);
        if self.clock <= 60 {
            return Outcome::Continue;
        }
        if self.frozen > 0 {
            self.frozen -= 1;
            if self.frozen == 0 {
                self.resolve_hits(sound);
            }
            return Outcome::Continue;
        }
        let finished = self.finished();
        for (i, pad) in pads.into_iter().enumerate() {
            let opponent = self.players[1 - i].pos;
            let p = &mut self.players[i];
            if p.exploding > 0 {
                p.exploding -= 1;
                if p.exploding == 0 && p.lives > 0 {
                    p.respawn(opponent);
                }
                continue;
            }
            if p.arriving > 0 {
                p.arriving -= 1;
                continue;
            }
            if finished {
                // The winner lands and waits.
                movement(p, 0, i);
                continue;
            }
            let pad = if self.shots.iter().filter(|s| s.owner == i).count() >= 2 {
                pad & !B
            } else {
                pad
            };
            if let Some(shot) = movement(p, pad, i) {
                self.shots.push(shot);
            }
        }
        if finished {
            self.shots.clear();
            self.over = self.players.iter().all(Fighter::present);
            self.watch(width);
            return Outcome::Continue;
        }
        let mut hits = [false; 2];
        self.shots.retain_mut(|shot| {
            let other = 1 - shot.owner;
            shot.advance(&self.players[other], &mut hits[other])
        });
        for (i, p) in self.players.iter().enumerate() {
            if p.present() && p.robot.ram[GRAVITY_ATTACK_ACTIVE] != 0 {
                let [x, y] = p.pos;
                if Rect(x - 12, y - 16, 24, 32).touches(self.players[1 - i].pos, 12, 16) {
                    hits[1 - i] = true;
                }
            }
        }
        // Resolve both players together, including simultaneous final hits.
        for (i, p) in self.players.iter_mut().enumerate() {
            if !p.present() {
                continue;
            }
            if p.protected > 0 {
                p.protected -= 1;
                continue;
            }
            if hits[i] {
                p.struck = true;
                self.frozen = HIT_PAUSE;
                *sound = 8;
            }
        }
        self.watch(width);
        if self.frozen > 0 {
            return Outcome::Continue;
        }
        if let Some(([x, y], power)) = self.drop {
            for p in &mut self.players {
                if p.present() && (p.pos[0] - x).abs() < 18 && (p.pos[1] - y).abs() < 24 {
                    p.power = Some(power);
                    p.duration = 600;
                    self.drop = None;
                    *sound = EQUIPPED;
                    break;
                }
            }
        }
        self.spawn_in -= 1;
        if self.spawn_in == 0 {
            let at = DROPS[self.pick(DROPS.len())];
            let power = [Power::Shield, Power::Gravity, Power::Beam][self.pick(3)];
            self.drop = Some((at, power));
            self.spawn_in = 300 + self.pick(256) as u16;
        }
        Outcome::Continue
    }

    fn finished(&self) -> bool {
        self.players.iter().any(|p| p.lives == 0)
    }
    /// The only player with lives left, once the other has none.
    fn winner(&self) -> Option<usize> {
        let [one, two] = self.players.each_ref().map(|p| p.lives > 0);
        (one != two).then_some(usize::from(two))
    }
    /// Move the camera: along with both players, and to the winner at the end.
    fn watch(&mut self, width: u32) {
        let mut places = self.players.each_ref().map(|p| p.pos);
        if let Some(i) = self.winner().filter(|_| self.over) {
            places = [places[i]; 2];
        }
        // The way to a landing is long and quick, but known from its start.
        let mut ahead = Vec::new();
        for (i, p) in self.players.iter().enumerate() {
            let speed = places[i][1] - std::mem::replace(&mut self.seen[i], places[i])[1];
            ahead.extend(p.coming());
            if p.present() {
                ahead.push(p.landing(speed));
            }
        }
        let [one, two] = self.players.each_ref().map(|p| p.arriving == 0);
        self.camera.follow(places, [one, two], &ahead, width);
    }
    /// The last screen. The winner decides, or either player after a draw.
    fn choose(
        &mut self,
        pressed: [u8; 2],
        width: u32,
        mut movement: impl FnMut(&mut Fighter, u8, usize) -> Option<Shot>,
    ) -> Outcome {
        self.clock = self.clock.wrapping_add(1);
        for (i, p) in self.players.iter_mut().enumerate() {
            if p.lives > 0 {
                movement(p, 0, i);
            }
        }
        self.watch(width);
        if self.menu_delay > 0 {
            self.menu_delay -= 1;
            return Outcome::Continue;
        }
        let pressed = self
            .winner()
            .map_or(pressed[0] | pressed[1], |i| pressed[i]);
        if pressed & (START | A) != 0 {
            return if self.quitting {
                Outcome::Quit
            } else {
                Outcome::Rematch
            };
        }
        if pressed & (UP | DOWN | SELECT) != 0 {
            self.quitting ^= true;
        }
        Outcome::Continue
    }

    /// The pause is over. Lose the shield or the life.
    fn resolve_hits(&mut self, sound: &mut u8) {
        for i in 0..2 {
            let [a, b] = &mut self.players;
            let (p, opponent) = if i == 0 { (a, b) } else { (b, a) };
            if !std::mem::take(&mut p.struck) {
                continue;
            }
            if p.power == Some(Power::Shield) {
                p.robot.ram[SHIELD] = 0;
                p.protected = super::lost_life::ARMOR_BLINK;
            } else {
                p.lives -= 1;
                p.choose_spawn(opponent);
                p.exploding = EXPLOSION_TIME;
                *sound = 9;
            }
            p.power = None;
        }
    }

    /// Name the winner, away from where the winner stands.
    fn draw_result(&self, s: &mut Scene, width: u32) {
        let winner = self.winner();
        let (label, color) = match winner {
            Some(0) => ("P1 WINS!", COLORS[0]),
            Some(_) => ("P2 WINS!", COLORS[1]),
            None => ("DRAW", 0x30),
        };
        let high = winner.is_some_and(|i| {
            let y = self.players[i].pos[1] as f32 - self.camera.center[1];
            y * self.camera.zoom < -10.
        });
        let top = if high { 150 } else { 30 };
        let middle = width as i32 / 2;
        s.centered(top + 9, label, color, 2);
        for (i, text) in ["REMATCH", "QUIT"].into_iter().enumerate() {
            let y = top + 36 + 14 * i as i32;
            let selected = self.quitting == (i == 1);
            s.centered(y, text, if selected { 0x30 } else { 0x17 }, 1);
            if selected {
                s.fill([middle - 40, y - 2], [80, 12], 0x11);
            }
        }
        s.fill([middle - 76, top], [152, 66], 0x0f);
    }

    /// Two large robots, gray until their players are ready.
    fn draw_ready(&self, hw: &Hardware, s: &mut Scene, width: u32) {
        const SIZE: i32 = 4;
        if self.ready != [true; 2] {
            let text = "PRESS BUTTON TO READY";
            let scale = if width as usize >= 16 * (text.len() + 1) {
                2
            } else {
                1
            };
            s.centered(24, text, 0x30, scale);
            s.centered(220, "SELECT EXIT", 0x17, 1);
        }
        for (i, p) in self.players.iter().enumerate() {
            let middle = width as i32 * (2 * i as i32 + 1) / 4;
            let color = if self.ready[i] { COLORS[i] } else { 0x10 };
            s.text((middle - 16, 52), ["P1", "P2"][i], color, 2);
            if self.ready[i] {
                s.text((middle - 24, 200), "READY!", color, 1);
            }
            let first = s.quads.len();
            p.robot.draw(s, hw, [0, 0], i, false);
            s.enlarge(first, [middle, 130], SIZE);
            if !self.ready[i] {
                s.gray(first);
            }
            // The outlines of the robots are black.
            s.fill([middle - 56, 70], [112, 124], 0x0c);
        }
    }

    pub fn draw(&self, hw: &Hardware, width: u32) -> Scene {
        let mut s = Scene::plain(width, 0x0f);
        if self.waiting() {
            self.draw_ready(hw, &mut s, width);
            return s;
        }
        if self.over {
            self.draw_result(&mut s, width);
        } else if self.paused || self.clock <= 60 {
            let [title, text] = if self.paused {
                ["PAUSED", "START RESUME   B EXIT"]
            } else {
                ["READY", "2P BATTLE"]
            };
            s.centered(101, title, 0x30, 2);
            s.centered(128, text, 0x26, 1);
            s.fill([width as i32 / 2 - 104, 94], [208, 50], 0x0f);
        }
        for (i, p) in self.players.iter().enumerate() {
            let x = if i == 0 { 8 } else { width as i32 - 112 };
            s.text(
                (x, 4),
                &format!("P{}  {}", i + 1, p.power.map_or("", Power::name)),
                COLORS[i],
                1,
            );
            for life in 0..p.lives {
                s.fill([x + i32::from(life) * 10, 15], [8, 3], COLORS[i]);
            }
        }
        s.fill([0, 0], [width, HUD], 0x0f);
        let hud = s.quads.len();
        for (i, p) in self.players.iter().enumerate() {
            if p.exploding > 0 {
                s.explosion(hw, p.pos, (EXPLOSION_TIME - p.exploding) / 3);
                continue;
            }
            if p.lives == 0 {
                continue;
            }
            if p.arriving > 0 {
                let first = s.quads.len();
                p.robot.draw(&mut s, hw, p.pos, i, false);
                s.fade(first, p.opacity());
                beacon(&mut s, p.pos, i);
                continue;
            }
            if p.protected > 0 && self.clock.is_multiple_of(2) && self.clock > 60 && !self.over {
                continue;
            }
            let time = HIT_PAUSE - self.frozen;
            let lit = p.struck && time >= HIT_PAUSE / 2 && time & 2 == 0;
            p.robot.draw(&mut s, hw, p.pos, i, lit);
        }
        for b in &self.shots {
            let [x, y] = b.pos;
            let [vx, vy] = b.velocity;
            let flags = if vx < 0 {
                64
            } else if vy > 0 {
                128
            } else {
                0
            };
            if !b.powered() {
                s.weapon(hw, [x - 4, y - 8], 0x15, flags);
            } else if vx != 0 {
                s.weapon(hw, [x - 4, y - 8], 0x5f, flags);
            } else {
                s.weapon(hw, [x - 8, y - 8], 0x7f, flags);
                s.weapon(hw, [x, y - 8], 0x7f, flags | 64);
            }
        }
        if let Some((at, power)) = self.drop {
            s.pickup(hw, at, power as u8);
        }
        s.stage_one(
            hw,
            [WIDTH as usize, HEIGHT as usize],
            0,
            self.camera.center[0] as i32 as u8,
            |x, y| {
                let Some(&Rect(_, top, w, h)) =
                    WALLS.iter().find(|wall| wall.touches([x + 8, y + 8], 1, 1))
                else {
                    return 9;
                };
                if w == 32 {
                    15
                } else if y == top && y > 0 && y % 32 == 16 {
                    11
                } else if y + 16 == top + h && y % 32 == 0 {
                    6
                } else {
                    1
                }
            },
        );
        s.camera(hud, HUD as f32, self.camera.center, self.camera.zoom);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Battle {
        let mut b = Battle::new();
        b.starting = 0;
        b.clock = 160;
        b.held = [0; 2];
        for p in &mut b.players {
            p.protected = 0;
        }
        b
    }

    fn tick(b: &mut Battle) {
        assert!(matches!(
            b.tick([0; 2], 0, &mut 0, 256, |_, _, _| None),
            Outcome::Continue
        ));
    }

    fn press(b: &mut Battle, pads: [u8; 2]) -> Outcome {
        let outcome = b.tick(pads, 0, &mut 0, 256, |_, _, _| None);
        b.held = [0; 2];
        outcome
    }

    #[test]
    fn starts_when_both_are_ready() {
        for first in 0..2 {
            let mut b = Battle::new();
            let mut by = |player: usize, button| {
                let (mut pads, mut sound) = ([0; 2], 0);
                pads[player] = button;
                let outcome = b.tick(pads, 0, &mut sound, 256, |_, _, _| panic!("too early"));
                assert!(matches!(outcome, Outcome::Continue));
                (b.ready, sound, b.waiting())
            };
            let mut ready = [false; 2];
            // Buttons held since the menu do not count, and neither do directions.
            assert_eq!(by(first, A), (ready, 0, true));
            by(first, 0);
            assert_eq!(by(first, RIGHT), (ready, 0, true));
            ready[first] = true;
            assert_eq!(by(first, B), (ready, EQUIPPED, true));
            by(first, 0);
            assert_eq!(by(first, A), (ready, 0, true), "only once");
            assert_eq!(by(1 - first, START), ([true; 2], EQUIPPED, true));
            for _ in 1..READY_TIME {
                assert!(by(0, 0).2);
            }
            assert!(!by(0, 0).2);
            assert_eq!((b.clock, b.paused), (0, false));
        }
        let mut b = Battle::new();
        tick(&mut b);
        assert!(matches!(press(&mut b, [0, SELECT]), Outcome::Quit));
    }

    #[test]
    fn only_the_winner_chooses() {
        for winner in 0..2 {
            let mut b = playing();
            b.players[1 - winner].lives = 1;
            shoot(&mut b, 1 - winner);
            tick(&mut b);
            wait_out_hit(&mut b);
            while !b.over {
                tick(&mut b);
            }
            assert_eq!(b.winner(), Some(winner));
            let mut by = |player: usize, button| {
                let mut pads = [0; 2];
                pads[player] = button;
                press(&mut b, pads)
            };
            // Too early, and then the wrong player.
            assert!(matches!(by(winner, START), Outcome::Continue));
            for _ in 0..MENU_DELAY {
                by(winner, 0);
            }
            assert!(matches!(by(1 - winner, START), Outcome::Continue));
            by(1 - winner, DOWN);
            assert!(matches!(by(winner, START), Outcome::Rematch));
            by(winner, DOWN);
            assert!(matches!(by(winner, A), Outcome::Quit));
        }
    }

    fn wait_out_hit(b: &mut Battle) {
        assert_eq!(b.frozen, HIT_PAUSE);
        for _ in 0..HIT_PAUSE {
            tick(b);
        }
        assert_eq!(b.frozen, 0);
    }

    fn shoot(b: &mut Battle, target: usize) {
        b.shots.push(Shot {
            pos: b.players[target].pos,
            velocity: [7, 0],
            owner: 1 - target,
            radius: 2,
        });
    }

    #[test]
    fn solid_cover_stops_shots_but_not_the_power_beam() {
        for radius in [2, BEAM_RADIUS] {
            for (pos, velocity, destination, exposed) in [
                ([220, 240], [90, 0], [300, 240], false),
                ([96, 390], [0, -90], [96, 320], false),
                ([220, 336], [90, 0], [300, 336], true),
            ] {
                let mut target = Fighter::spawn(1, 1);
                target.pos = destination;
                let mut shot = Shot {
                    pos,
                    velocity,
                    owner: 0,
                    radius,
                };
                let mut hit = false;
                assert!(!shot.advance(&target, &mut hit));
                assert_eq!(hit, exposed || radius == BEAM_RADIUS);
            }
        }
    }

    #[test]
    fn shield_absorbs_a_hit_then_blinks_for_180_ticks() {
        let mut b = playing();
        b.drop = Some((DROPS[0], Power::Shield));
        b.players[0].pos = DROPS[0];
        tick(&mut b);
        assert_eq!(b.players[0].power, Some(Power::Shield));
        shoot(&mut b, 0);
        tick(&mut b);
        wait_out_hit(&mut b);
        assert_eq!(b.players[0].power, None);
        assert_eq!(b.players[0].protected, 180);
        for _ in 0..180 {
            shoot(&mut b, 0);
            tick(&mut b);
            assert_eq!(b.players[0].lives, 4);
        }
        shoot(&mut b, 0);
        tick(&mut b);
        wait_out_hit(&mut b);
        assert_eq!(b.players[0].lives, 3);
    }

    #[test]
    fn pickups_keep_varying() {
        for start in (0..=255u8).step_by(17) {
            let mut b = playing();
            let mut seed = start;
            let mut seen = Vec::new();
            for _ in 0..240 {
                while b.drop.is_none() {
                    seed = seed.wrapping_mul(5).wrapping_add(1);
                    b.tick([0; 2], seed, &mut 0, 256, |_, _, _| None);
                }
                seen.push(b.drop.take().unwrap());
            }
            // Look only at the later ones, after any cycle would have begun.
            let late = &seen[40..];
            for at in DROPS {
                assert!(late.iter().any(|d| d.0 == at), "seed {start} at {at:?}");
            }
            for power in [Power::Shield, Power::Gravity, Power::Beam] {
                assert!(late.iter().any(|d| d.1 == power), "seed {start} {power:?}");
            }
        }
    }

    #[test]
    fn three_respawns_follow_explosions_and_final_hit_ends_match() {
        let mut b = playing();
        for lives in (0..=3).rev() {
            let at = b.players[0].pos;
            b.players[0].protected = 0;
            shoot(&mut b, 0);
            tick(&mut b);
            assert_eq!(b.players[0].lives, lives + 1);
            wait_out_hit(&mut b);
            assert_eq!(b.players[0].lives, lives);
            for _ in 0..EXPLOSION_TIME {
                assert!(!b.over);
                assert_eq!(b.players[0].pos, at);
                assert!(b.players[0].exploding > 0);
                tick(&mut b);
            }
            assert_eq!(b.over, lives == 0);
            if lives > 0 {
                let p = &b.players[0];
                assert_ne!(p.pos, at);
                // Two seconds on the way back, out of reach.
                for _ in 0..ARRIVAL_TIME {
                    assert!(!b.players[0].present());
                    shoot(&mut b, 0);
                    tick(&mut b);
                    assert!(!b.players[0].struck);
                }
                b.shots.clear();
                let p = &b.players[0];
                assert!(p.present());
                assert!(p.opacity() > 0.99);
                assert!(p.protected > 0);
                assert!(!WALLS.iter().any(|w| w.touches(p.pos, 10, 16)));
            }
        }
    }

    #[test]
    fn simultaneous_knockouts_keep_spawns_separate_and_allow_draws() {
        let mut b = playing();
        for lives in [2, 1] {
            for i in 0..2 {
                b.players[i].lives = lives;
                b.players[i].protected = 0;
                shoot(&mut b, i);
            }
            tick(&mut b);
            wait_out_hit(&mut b);
            assert_ne!(b.players[0].next_spawn, b.players[1].next_spawn);
            for _ in 0..EXPLOSION_TIME + if lives > 1 { ARRIVAL_TIME } else { 0 } {
                tick(&mut b);
            }
            assert_ne!(b.players[0].pos, b.players[1].pos);
            assert_eq!(b.players.each_ref().map(|p| p.lives), [lives - 1; 2]);
            assert_eq!(b.over, lives == 1);
        }
        // Anyone can leave a draw.
        assert_eq!(b.winner(), None);
        for _ in 0..MENU_DELAY {
            tick(&mut b);
        }
        assert!(matches!(press(&mut b, [0, START]), Outcome::Rematch));
    }

    #[test]
    fn hits_stop_the_action_for_a_moment() {
        let mut b = playing();
        shoot(&mut b, 0);
        let mut sound = 0;
        b.tick([0; 2], 0, &mut sound, 256, |_, _, _| None);
        assert_eq!(sound, 8);
        let camera = b.camera.center;
        for _ in 0..HIT_PAUSE {
            assert!(b.players[0].struck);
            let moved = |_: &mut Fighter, _, _| panic!("moved during the pause");
            b.tick([RIGHT, LEFT], 0, &mut sound, 256, moved);
            assert_eq!(b.camera.center, camera);
        }
        assert_eq!(sound, 9);
        assert!(!b.players[0].struck && b.players[0].exploding > 0);
    }

    /// Random play with the real movement, watched by the camera.
    #[test]
    #[ignore = "requires local US cartridge"]
    fn camera_is_calm_and_keeps_both_players() {
        let rom = std::fs::read(crate::ROM).unwrap();
        for width in [256, 426] {
            let mut game = crate::machine::Machine::load(&rom).unwrap();
            let hw = &mut game.hw;
            hw.video.width = width;
            let mut b = Battle::new();
            b.starting = 0;
            let mut random = 1u32;
            let mut pads = [0; 2];
            let (mut frames, mut deaths, mut rough) = (0, 0, 0);
            let (mut fastest, mut jolt, mut zooming) = (0f32, 0f32, 0f32);
            let mut last = ([256f32, 240.], [0f32; 2], 0.5f32);
            for f in 0..400_000 {
                if f % 20 == 0 {
                    random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    pads = [random >> 16, random >> 24].map(|n| n as u8 & !START);
                }
                hw.advance_random();
                let lives = b.players.each_ref().map(|p| p.lives);
                b.play(hw, pads);
                deaths += u32::from(lives != b.players.each_ref().map(|p| p.lives));
                if b.over {
                    b = Battle::new();
                    b.starting = 0;
                    last = ([256., 240.], [0.; 2], 0.5);
                    continue;
                }
                if b.clock <= 61 || b.frozen > 0 {
                    continue;
                }
                let c = &b.camera;
                let size = [width as f32, (240 - HUD) as f32];
                for p in &b.players {
                    for (axis, half) in [12., 16.].into_iter().enumerate() {
                        let off = (p.pos[axis] as f32 - c.center[axis]).abs() + half;
                        // Players who lost their last life do not matter.
                        let seen = off * c.zoom <= size[axis] / 2. + 0.01;
                        assert!(
                            seen || p.lives == 0 || p.arriving > 0,
                            "width {width} frame {f}"
                        );
                    }
                }
                let moved = [0, 1].map(|i| c.center[i] - last.0[i]);
                for (speed, before) in moved.iter().zip(last.1) {
                    fastest = fastest.max(speed.abs() * c.zoom);
                    jolt = jolt.max((speed - before).abs() * c.zoom);
                }
                zooming = zooming.max((c.zoom / last.2).ln().abs());
                let change = [0, 1].map(|i| (moved[i] - last.1[i]).abs() * c.zoom);
                rough += u32::from(change[0].max(change[1]) > 1.);
                last = (c.center, moved, c.zoom);
                frames += 1;
            }
            println!("width {width}: {frames} frames, {deaths} lives lost");
            println!("fastest {fastest:.2}, jolt {jolt:.2}, zoom {zooming:.4}, rough {rough}");
            assert!(frames > 200_000 && deaths > 20);
            assert!(rough * 1000 < frames && jolt < 4.);
        }
    }

    #[test]
    fn camera_zoom_keeps_both_respawns_below_hud() {
        let mut camera = Battle::new().camera;
        for _ in 0..240 {
            camera.follow([[200, 200], [230, 200]], [true; 2], &[], 256);
        }
        assert!(camera.zoom > 1.);
        let points = [[26, 48], [486, 432]];
        camera.follow(points, [true; 2], &[], 256);
        for [x, y] in points {
            assert!(((x as f32 - camera.center[0]).abs() + 12.) * camera.zoom <= 128.);
            assert!(
                ((y as f32 - camera.center[1]).abs() + 16.) * camera.zoom
                    <= (240 - HUD) as f32 / 2.
            );
        }
    }
}
