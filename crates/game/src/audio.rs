//! 놀이의 상태를 소리 합성기에 넘긴다.
use crate::{player::*, save::*, sky::*, stream::*, town::*, ui::*};
use bevy::{audio::{AddAudioSource, Decodable, Source}, math::DVec3, prelude::*};
use seoul_sim::crowd::walk_ok;
use seoul_sound::{Hit, PASS, Params, Pass, Shared, Synth};
use seoul_world::collide::Surface;
use std::{num::{NonZeroU16, NonZeroU32}, time::Duration};

const RATE: u32 = 44_100;
#[derive(Asset, TypePath, Clone)]
struct Voice(Shared);
struct Stream2(Synth);
impl Iterator for Stream2 {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        Iterator::next(&mut self.0)
    }
}
impl Source for Stream2 {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> NonZeroU16 {
        NonZeroU16::new(2).unwrap()
    }
    fn sample_rate(&self) -> NonZeroU32 {
        NonZeroU32::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
impl Decodable for Voice {
    type Decoder = Stream2;
    fn decoder(&self) -> Stream2 {
        Stream2(Synth::new(RATE as f32, self.0.clone()))
    }
}

/// 둘레를 살펴 얻은 값 (자주 바뀌지 않아 0.25초마다 잰다)
#[derive(Default, Clone, Copy)]
struct Near {
    river: f32,
    trees: f32,
    station: f32,
    walls: f32,
    road: f32,
    /// 스피커를 켠 가게: 크기와 자리
    shop: (f32, Vec3),
    fan: f32,
}
#[derive(Resource, Default)]
struct Sound {
    link: Shared,
    p: Params,
    near: Near,
    wait: f32,
    blink: bool,
    gear: usize,
    skid: f32,
    /// 녹음: 시험용으로 놀이 소리를 파일에 남길 때 쓴다
    ids: [u32; PASS],
    /// 달리던 버스 (서면 공기 빼는 소리가 난다)
    bus: Vec<(u32, bool)>,
    bell: f32,
}
pub struct SoundPlugin;
impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sound>().add_audio_source::<Voice>().add_systems(Startup, start).add_systems(PostUpdate, (survey, send).chain());
    }
}
fn start(mut commands: Commands, mut list: ResMut<Assets<Voice>>, s: Res<Sound>) {
    commands.spawn((AudioPlayer(list.add(Voice(s.link.clone()))), PlaybackSettings::ONCE));
}

fn survey(time: Res<Time>, cam: Res<CamState>, col: Res<Col>, tiles: Res<Tiles>, mut s: ResMut<Sound>) {
    s.wait -= time.delta_secs();
    if s.wait > 0.0 {
        return;
    }
    s.wait = 0.25;
    let e = cam.pos.as_vec3();
    let mut n = Near::default();
    let mut far = 0.0f32;
    for (r, w) in [(14.0, 1.0), (45.0, 0.7), (110.0, 0.4), (220.0, 0.2)] {
        let (mut water, mut tree) = (0, 0);
        for k in 0..10 {
            let (sn, cs) = (k as f32 / 10.0 * std::f32::consts::TAU + r).sin_cos();
            let c = col.0.cover(e.x + cs * r, e.z + sn * r);
            water += (c & 31 == 4) as i32;
            tree += (c & 31 == 2) as i32;
        }
        n.river += water as f32 * 0.1 * w;
        n.trees += tree as f32 * 0.1 * w;
        far += w;
    }
    n.river = (n.river / far * 2.2).min(1.0);
    n.trees = (n.trees / far * 2.5).min(1.0);
    // 가로수와 지하철역
    let key = ((e.x / 512.0).floor() as i32, (e.z / 512.0).floor() as i32);
    let mut green = 0.0;
    for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        let k = (key.0 + x, key.1 + z);
        let Some(t) = tiles.0.get(&k) else { continue };
        let o = Vec2::new(k.0 as f32 * 512.0, k.1 as f32 * 512.0);
        for p in &t.points {
            let d = (o + Vec2::new(p.x, p.z)).distance(Vec2::new(e.x, e.z));
            match p.t {
                5 if d < 45.0 => green += 0.14 * (1.0 - d / 45.0),
                8 if d < 70.0 => n.station = n.station.max(1.0 - d / 70.0),
                _ => {}
            }
        }
    }
    n.trees = (n.trees + green).min(1.0);
    // 열 가게 가운데 하나쯤은 문 앞에 노래를 틀어 둔다
    for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        let k = (key.0 + x, key.1 + z);
        let Some(t) = tiles.0.get(&k) else { continue };
        let o = Vec2::new(k.0 as f32 * 512.0, k.1 as f32 * 512.0);
        for b in &t.buildings {
            let Some(q) = b.pts.first() else { continue };
            let at = o + Vec2::new(q[0], q[1]);
            let d = at.distance(Vec2::new(e.x, e.z));
            if d > 60.0 {
                continue;
            }
            n.fan = n.fan.max((1.0 - d / 26.0).max(0.0) * (b.floors < 9 && b.kind <= 1 || b.kind == 5) as i32 as f32);
            if b.shops.len() >= 2 && b.seed % 7 == 3 {
                let g = (1.0 - d / 60.0).powi(2);
                if g > n.shop.0 {
                    n.shop = (g, Vec3::new(at.x, b.base + 2.2, at.y));
                }
            }
        }
    }
    // 벽에 둘러싸인 골목일수록 소리가 울린다
    let mut hit = 0;
    for k in 0..8 {
        let (sn, cs) = (k as f32 / 8.0 * std::f32::consts::TAU).sin_cos();
        hit += [3.0, 6.0, 10.0].iter().any(|r| col.0.solid(e.x + cs * r, e.y, e.z + sn * r)) as i32;
    }
    n.walls = hit as f32 / 8.0;
    let g = col.0.ground(e.x, e.z, e.y);
    n.road = (g.surface == Surface::Road && g.deck && col.0.world.height(e.x, e.z) > e.y + 1.0 && col.0.trench(e.x, e.z).is_none()) as i32 as f32;
    s.near = n;
}

#[allow(clippy::too_many_arguments)]
fn send(time: Res<Time>, mut p: ResMut<Player>, cam: Res<CamState>, ui: Res<Ui>, save: Res<Save>, clim: Res<Climate>, town: Res<Town>, roads: Res<Roads>, map: Res<Map>, rail: Res<crate::metro::Rail>, win: Query<&Window>, mut s: ResMut<Sound>) {
    let s = &mut *s;
    let play = ui.screen == Screen::Play || ui.screen == Screen::Photo;
    let title = ui.screen == Screen::Title || !ui.started;
    let eye = cam.pos;
    let right = cam.rot * Vec3::X;
    let hush = 1.0 - p.veil.clamp(0.0, 1.0);
    let focus = win.iter().next().is_none_or(|w| w.focused);
    let n = s.near;
    let agl = (eye.y as f32 - map.0.height(eye.x as f32, eye.z as f32)).max(0.0);
    let low = (1.0 - agl / 260.0).clamp(0.0, 1.0);
    let speed = p.vel().length();
    let [_, _, rain, snow] = clim.now;
    let day = smooth(clim.hour, 5.2, 7.0) * (1.0 - smooth(clim.hour, 18.6, 20.2));
    let hustle = rush(&map.0, eye.as_vec3(), clim.hour, &clim);
    let mut a = Params { volume: save.opts.volume.powf(1.6) * if focus { 1.0 } else { 0.0 }, ..default() };
    a.game = if title { 0.30 } else if play { 1.0 } else { 0.35 } * hush;
    a.music = if title { 1.0 } else if play { 0.0 } else { 0.45 };
    a.inside = p.inside * if p.mode == Mode::Plane { 0.8 } else { 1.0 };
    a.rain = rain * low;
    a.wet = clim.wet;
    a.tunnel = if n.road > 0.0 { 1.0 } else { ((n.walls - 0.35) * 0.55).clamp(0.0, 0.30) * low };
    a.river = n.river * low * low;
    a.wind = 0.10 + 0.22 * n.river + rain * 0.35 + (agl / 300.0).min(1.0) * 0.35;
    a.city = (0.20 + 0.42 * hustle.min(1.4)) * (0.35 + 0.65 * low) * (1.0 - 0.45 * snow) * (1.0 - 0.55 * n.trees);
    // 사람
    let mut crowd = 0.0;
    for q in &town.crowd.list {
        let d = q.pos.distance(eye.as_vec3());
        crowd += 1.0 / (1.0 + (d / 7.0).powi(2));
    }
    a.crowd = (crowd * 0.13).min(1.0) * low;
    let clear = (1.0 - rain * 3.0).max(0.0) * (1.0 - snow * 3.0).max(0.0) * low * low;
    if clim.season == 1 {
        a.cicada = n.trees * clear * (0.25 + 0.75 * day);
    }
    if clim.season != 3 || day > 0.5 {
        a.birds = n.trees * clear * day * [1.0, 0.45, 0.7, 0.35][clim.season.min(3)];
    }
    let open = smooth(clim.hour, 9.6, 10.6) * (1.0 - smooth(clim.hour, 22.0, 23.0));
    a.shop = n.shop.0 * open * low * low * 0.9;
    a.shop_pan = (n.shop.1 - eye.as_vec3()).normalize_or_zero().dot(right) * 0.8;
    a.fan = n.fan * low * low * [0.35, 1.0, 0.35, 0.6][clim.season.min(3)];
    // 지하철: 타고 있는 열차나 가장 가까이 지나가는 열차
    if let Some(h) = rail.hear(eye, clim.clock) {
        let to = (h.pos - eye).as_vec3();
        a.train = h.gain;
        a.train_pan = to.normalize_or_zero().dot(right) * smooth(to.length(), 0.0, 6.0);
        (a.train_v, a.train_a) = (h.v, h.a);
        a.aboard = h.aboard as u8 as f32;
    }
    if rail.deep {
        // 땅속에서는 거리의 소리가 닿지 않는다
        for v in [&mut a.rain, &mut a.river, &mut a.wind, &mut a.city, &mut a.cicada, &mut a.birds, &mut a.shop, &mut a.fan] {
            *v = 0.0;
        }
        a.hall = if rail.mall.is_some() { 0.55 } else { 1.0 - 0.7 * a.aboard };
        a.tunnel = if rail.mall.is_some() { 0.10 } else { 0.75 * (1.0 - a.aboard) };
        a.crowd = if rail.mall.is_some() { 0.55 } else { 0.30 } * hustle.min(1.2) * (1.0 - 0.6 * a.aboard);
    } else if a.aboard > 0.5 {
        for v in [&mut a.rain, &mut a.river, &mut a.wind, &mut a.city, &mut a.cicada, &mut a.birds, &mut a.shop, &mut a.fan] {
            *v *= 0.25;
        }
    }
    a.subway = (!rail.deep) as i32 as f32 * n.station * low * low * (clim.hour > 5.4 || clim.hour < 0.6) as i32 as f32;
    // 초록불이 켜진 가장 가까운 횡단보도
    let mut best = 38.0f32;
    if p.mode == Mode::Walk && low > 0.5 {
        for e in roads.0.edges.values() {
            for q in 0..2 {
                if !e.sig[q] || e.k > 6 {
                    continue;
                }
                let c = e.at(if q == 0 { e.trim[0] } else { e.len - e.trim[1] }).0;
                let c = DVec3::new(c[0] as f64, c[1] as f64, c[2] as f64);
                let d = c.distance(eye) as f32;
                if d < best && walk_ok(e.node[q], e.axis[q], clim.clock, 0.0) {
                    best = d;
                    a.walk = (1.0 - d / 38.0).powi(2);
                    a.walk_kind = if e.k <= 3 { 0.0 } else { 1.0 };
                    a.walk_pan = (c - eye).as_vec3().normalize_or_zero().dot(right);
                }
            }
        }
    }
    match p.mode {
        Mode::Walk => {
            // 세워 둔 차는 시동을 끈다
            a.motor = s.p.motor;
            a.air = speed * 0.4;
        }
        Mode::Car => {
            let c = &p.car;
            a.motor = p.kind;
            a.run = 1.0;
            a.rpm = c.rpm;
            a.load = (c.throttle_out * if c.shift_wait > 0.0 { 0.15 } else { 1.0 }).clamp(0.0, 1.0);
            let touch = c.wheels.iter().filter(|w| w.contact).count() as f32 / 4.0;
            a.roll = speed * touch;
            a.rough = c.wheels.iter().filter(|w| matches!(w.surface, Some(Surface::Grass | Surface::Dirt))).count() as f32 / 4.0;
            let slip = c.wheels.iter().filter(|w| w.contact).map(|w| w.slip).fold(0.0f32, f32::max);
            a.skid = ((slip - 0.9) * 1.1).clamp(0.0, 1.0) * (speed / 5.0).min(1.0) * touch;
            a.air = speed;
            a.horn = p.horn as i32 as f32;
            if c.gear != s.gear && speed > 2.0 {
                s.link.hit(Hit::Shift);
            }
            s.gear = c.gear;
            // 깜빡이 딸깍
            let on = p.blink != 0 && (clim.clock * 1.45).fract() < 0.5;
            if on != s.blink && (p.blink != 0 || s.blink) && play {
                s.link.hit(Hit::Blink(on));
            }
            s.blink = on;
        }
        Mode::Plane => {
            let c = &p.plane;
            a.motor = 3;
            a.run = 1.0;
            a.rpm = c.rpm;
            a.load = c.throttle;
            a.air = c.airspeed;
            a.roll = if c.on_ground { speed } else { 0.0 };
            a.stall = c.stall as i32 as f32;
        }
    }
    s.skid += (a.skid - s.skid) * (time.delta_secs() * 12.0).min(1.0);
    a.skid = s.skid;
    // 가까운 차 여섯 대: 한 번 잡은 자리는 되도록 그대로 둔다
    let ear = eye.as_vec3();
    let mine = p.vel();
    let mut list: Vec<(f32, Pass)> = town
        .traffic
        .list
        .iter()
        .map(|v| {
            let to = v.pos + Vec3::Y * 0.6 - ear;
            let d = to.length().max(0.5);
            let u = to / d;
            let vel = Vec3::new(v.yaw.sin(), 0.0, -v.yaw.cos()) * v.v;
            let big = matches!(v.kind, seoul_sim::traffic::Kind::Bus | seoul_sim::traffic::Kind::Truck) as i32 as f32;
            let g = (6.0 / (d + 2.0)).min(1.0) * (1.0 - d / 130.0).max(0.0) * (0.75 + 0.35 * big);
            (g, Pass { id: v.id + 1, gain: g, pan: u.dot(right), shift: (1.0 - (vel - mine).dot(u) / 340.0).clamp(0.7, 1.4), speed: v.v, big, horn: v.horn as i32 as f32, bike: (v.kind == seoul_sim::traffic::Kind::Bike) as i32 as f32 })
        })
        .filter(|v| v.0 > 0.01)
        .collect();
    // 막 선 버스의 공기 빼는 소리
    let mut now = vec![];
    for v in town.traffic.list.iter().filter(|v| v.kind == seoul_sim::traffic::Kind::Bus) {
        let d = v.pos.distance(ear);
        if d > 60.0 {
            continue;
        }
        let was = s.bus.iter().find(|b| b.0 == v.id).is_some_and(|b| b.1);
        let moving = if was { v.v > 0.25 } else { v.v > 2.5 };
        if was && !moving && play {
            s.link.hit(Hit::Air((8.0 / (d + 4.0)).min(1.0), ((v.pos - ear) / d.max(1.0)).dot(right)));
        }
        now.push((v.id, moving));
    }
    s.bus = now;
    // 멀지 않은 곳의 따릉이 종
    s.bell -= time.delta_secs();
    if s.bell < 0.0 {
        let r = (clim.clock * 7.31).fract() as f32;
        s.bell = 25.0 + 60.0 * r;
        if play && a.crowd > 0.12 && day > 0.5 && rain < 0.2 && snow < 0.2 && p.mode == Mode::Walk {
            s.link.hit(Hit::Bell(0.20 + 0.35 * r, r * 1.6 - 0.8));
        }
    }
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    list.truncate(PASS);
    let mut free: Vec<Pass> = vec![];
    for (_, v) in list {
        match s.ids.iter().position(|i| *i == v.id) {
            Some(i) => a.pass[i] = v,
            None => free.push(v),
        }
    }
    for v in free {
        if let Some(i) = a.pass.iter().position(|q| q.id == 0) {
            a.pass[i] = v;
        }
    }
    s.ids = a.pass.map(|q| q.id);
    // 여객기
    for j in town.jets.iter().filter(|j| j.live) {
        let to = (j.pos - eye).as_vec3();
        let d = to.length().max(1.0);
        let g = (150.0 / d).min(1.0).powf(1.2) * (1.0 - d / 6000.0).max(0.0);
        if g > a.jet.gain {
            let u = to / d;
            a.jet = Pass { id: 1, gain: g, pan: u.dot(right), shift: (1.0 - (j.vel - mine).dot(u) / 340.0).clamp(0.6, 1.6), ..default() };
        }
    }
    for c in p.cues.drain(..) {
        s.link.hit(match c {
            Cue::Bump(v) => Hit::Bump(v),
            Cue::Crash => Hit::Crash,
            Cue::Touch(v) => Hit::Touch(v),
            Cue::Door => Hit::Door,
            Cue::Click => Hit::Click,
            Cue::Ok => Hit::Ok,
            Cue::Shutter => Hit::Shutter,
            Cue::Chime(v) => Hit::Chime(v),
            Cue::Arrive(v) => Hit::Arrive(v),
            Cue::Beep => Hit::Beep,
            Cue::Step(v, f) => Hit::Step(v, if snow_on(&clim) && f < 4 { 6 } else { f }),
        });
    }
    s.p = a;
    s.link.set(a);
}
fn snow_on(c: &Climate) -> bool {
    c.snow > 0.4
}
fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
