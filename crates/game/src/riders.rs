//! 지하철 승객: 계단을 내려와 문 앞에 서서 기다리다가 타고, 앉거나 서서 가다가 내려 개찰구로 나간다.
//! 모두 시각표에서 바로 셈하므로 어디서 보든 같은 사람이 같은 자리에 있다.
use crate::{gfx::*, metro::{Kit, Rail}, models::rgb, people::{self, *}, player::CamState, sky::Climate, stream::{Map, Origin, Placing}};
use bevy::{math::DVec3, mesh::MeshTag, prelude::*};
use seoul_world::{depot, metro::*, train, util::*};
use std::collections::HashMap;

/// 노선, 선로, 열차, 탄 역, 칸, 몇 번째 사람
type Key = (u16, u8, u32, u16, u8, u8);
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Walk,
    Stand,
    Strap,
    Sit,
}
struct Seen {
    pos: DVec3,
    rot: Quat,
    act: Act,
    deep: bool,
}
struct Rider {
    e: Entity,
    who: usize,
    tag: u32,
    gait: Gait,
    was: DVec3,
    turn: Quat,
    phone: Option<Entity>,
}
#[derive(Resource, Default)]
struct Riders(HashMap<Key, Rider>);
#[derive(Resource)]
struct Phone(Handle<Mesh>);
const PACE: f32 = 1.28;
/// 한 사람이 타고 가는 역의 수 (많아야)
const FAR: usize = 4;

pub struct RidersPlugin;
impl Plugin for RidersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Riders>().add_systems(Startup, |mut c: Commands, mut m: ResMut<Assets<Mesh>>| {
            c.insert_resource(Phone(m.add(to_mesh(depot::phone()).unwrap())));
        });
        app.add_systems(PostUpdate, travel.after(Placing).before(Dressing));
    }
}
fn mix(k: &Key, salt: u32) -> u32 {
    let mut h = 0x811c_9dc5u32 ^ salt.wrapping_mul(0x9e37_79b9);
    for v in [k.0 as u32, k.1 as u32, k.2, k.3 as u32, k.4 as u32, k.5 as u32] {
        h = (h ^ v).wrapping_mul(0x0100_0193);
        h ^= h >> 15;
    }
    h = h.wrapping_mul(0x2545_f491);
    h ^ (h >> 13)
}
fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / (1u32 << 24) as f32
}
/// 꺾은선을 따라 d만큼 간 자리와 방향. 끝을 넘으면 없다
fn along(p: &[DVec3], d: f32) -> Option<(DVec3, Vec3)> {
    let mut left = d.max(0.0) as f64;
    for w in p.windows(2) {
        let v = w[1] - w[0];
        let l = v.length();
        if left < l {
            // 모퉁이는 조금 앞을 보며 돈다
            return Some((w[0] + v * (left / l), v.as_vec3()));
        }
        left -= l;
    }
    None
}
fn length(p: &[DVec3]) -> f32 {
    p.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f64>() as f32
}
fn facing(d: Vec3) -> Quat {
    Quat::from_rotation_y(-d.x.atan2(-d.z))
}

/// 그 역의 한 문과 승강장
struct Door<'a> {
    st: &'a Station,
    q: &'a Site,
    u: f32,
    /// 승강장이 있는 쪽 (선로에서 승강장으로 가면 v가 커지는가)
    vs: f32,
    out: f32,
    edge: f32,
}
impl Door<'_> {
    fn at(&self, u: f32, back: f32) -> DVec3 {
        let v = self.vs * (self.edge + self.out * back);
        let p = self.q.p(u, v);
        DVec3::new(p[0] as f64, (self.q.rail(u) + PLAT) as f64, p[1] as f64)
    }
    /// 승강장에서 계단을 지나 개찰구 밖까지
    fn way(&self, pick: u32) -> Vec<DVec3> {
        let q = self.q;
        let mut bays: Vec<&[f32; 5]> = q.bays.iter().filter(|b| q.island || b[2] * self.vs > 0.0).collect();
        bays.sort_by(|a, b| (a[0] - self.u).abs().total_cmp(&(b[0] - self.u).abs()));
        let Some(b) = bays.get((pick % 4 == 0 && bays.len() > 1) as usize).or(bays.first()) else { return vec![] };
        let (f0, f1) = q.foot(b);
        let uf = (f0 + f1) * 0.5;
        let y = |u: f32| (q.rail(u) + PLAT) as f64;
        let p = |u: f32, v: f32, y: f64| { let k = q.p(u, v); DVec3::new(k[0] as f64, y, k[1] as f64) };
        let mid = 2.6;
        let mut w = vec![self.at(uf, mid), p(uf, b[2], y(uf)), p(b[0], b[2], y(b[0]))];
        if b[4] < 0.5 {
            let top = p(b[1], b[2], self.st.y as f64);
            w.push(top);
            let near = self.st.gates.iter().min_by(|a, c| len(sub(a.0, [top.x as f32, top.z as f32])).total_cmp(&len(sub(c.0, [top.x as f32, top.z as f32]))));
            if let Some((g, d, n)) = near {
                let lane = add(*g, mul(right(*d), ((pick >> 4) % n) as f32 * 0.9 - (*n as f32 - 1.0) * 0.45));
                for k in [-1.6f32, 1.2, 9.0] {
                    let r = add(lane, mul(*d, k));
                    w.push(DVec3::new(r[0] as f64, self.st.y as f64, r[1] as f64));
                }
            }
        }
        w
    }
}

#[allow(clippy::too_many_arguments)]
fn travel(mut commands: Commands, map: Res<Map>, time: Res<Time>, o: Res<Origin>, cam: Res<CamState>, clim: Res<Climate>, all: Option<Res<People>>, rail: Res<Rail>, kit: Option<Res<Kit>>, phone: Res<Phone>, mut town: ResMut<Riders>, mut body: Query<&mut Body>, mut tf: Query<&mut Transform, Without<Body>>) {
    let (Some(all), Some(kit)) = (all, kit) else { return };
    let net = rail.sub.net.clone();
    let (now, dt, eye) = (clim.clock, time.delta_secs(), cam.pos);
    let hour = clim.hour;
    let bump = |c: f32, w: f32| (-((hour - c) / w).powi(2)).exp();
    let busy = 0.18 + 0.5 * bump(14.0, 6.0) + 0.55 * bump(8.3, 1.3) + 0.6 * bump(18.6, 1.6) + 0.25 * bump(21.5, 2.0);
    let mut seen: Vec<(f32, Key, Seen)> = vec![];
    // 가까운 승강장이나 열차에 걸린 (노선, 선로, 열차)
    let mut near: Vec<(usize, usize, u32)> = rail.cars.iter().filter(|c| (c.pos - eye).length_squared() < 70.0 * 70.0).map(|c| (c.run.line, c.run.track, c.run.id)).collect();
    let mut stops: Vec<(usize, usize, usize)> = vec![];
    for i in rail.sub.near(eye.x as f32, eye.z as f32) {
        let s = &net.stations[*i];
        if (s.kind == 2) != rail.deep && rail.ride.is_none() || !s.near(eye.x as f32, eye.z as f32, 40.0) {
            continue;
        }
        for (j, q) in s.sites.iter().enumerate() {
            for k in 0..net.lines[q.line].tracks.len() {
                if let Some((n, _)) = rail.sub.stops.get(&(*i, j, k)) {
                    stops.push((q.line, k, *n));
                    let t = &net.lines[q.line].tracks[k];
                    for id in 0..t.count {
                        if (-(t.gap + 60.0)..70.0).contains(&t.since(id, *n, now)) {
                            near.push((q.line, k, id));
                        }
                    }
                }
            }
        }
    }
    near.sort_unstable();
    near.dedup();
    for (li, ti, id) in near {
        let l = &net.lines[li];
        let t = &l.tracks[ti];
        let n = t.stops.len();
        // 이 열차가 지금 서 있거나 막 떠난 역
        let run = net.run(li, ti, id, now);
        let cur = run.map_or(0, |r| if r.still { r.stop } else { (r.stop + n - 1) % n });
        let mut from: Vec<usize> = if run.is_some() { (0..=FAR).filter(|k| t.round || cur >= *k).map(|k| (cur + n - k) % n).collect() } else { vec![] };
        from.extend(stops.iter().filter(|s| s.0 == li && s.1 == ti).map(|s| s.2));
        from.sort_unstable();
        from.dedup();
        for b in from {
            if b + 1 == n && !t.round {
                continue;
            }
            let tb = t.since(id, b, now) as f32;
            if tb < -(t.gap as f32 + 60.0) {
                continue;
            }
            for car in 0..l.cars {
                // 칸이 멀면 셈하지 않는다
                let docked = rail.berth(li, ti, t.stops[b].s, car);
                let live = rail.pose(li, ti, id, car);
                let close = |p: DVec3| (p - eye).length_squared() < 48.0 * 48.0;
                if !close(docked.0) && !live.is_some_and(|p| close(p.pos)) {
                    continue;
                }
                let cab = car == 0 || car + 1 == l.cars;
                let seats = train::places(l.car, cab);
                let ds = depot::doors(l.car);
                let many = (busy * (seats.len() as f32 * 0.17 + 2.5)).round() as u8;
                for j in 0..many {
                    let k: Key = (li as u16, ti as u8, id, b as u16, car as u8, j);
                    let h = mix(&k, 1);
                    let hops = 1 + (mix(&k, 2) >> 5) as usize % (FAR - 1);
                    let x = if t.round { (b + hops) % n } else { (b + hops).min(n - 1) };
                    let tx = t.since(id, x, now) as f32;
                    let sit = (j as usize) < seats.len() / 5;
                    let g = b % (FAR + 1);
                    // 자리: 탄 역마다 의자를 나눠 써서 겹쳐 앉지 않는다
                    let (spot, look, act) = if sit {
                        let i = (g + (j as usize) * 5 + (id as usize + car as usize) % 2 * 5) % seats.len();
                        let i = i - i % 5 + g;
                        if i >= seats.len() {
                            continue;
                        }
                        let (p, s) = seats[i];
                        (Vec3::new(p[0], train::FLOOR, p[2]), -s * std::f32::consts::FRAC_PI_2, Act::Sit)
                    } else {
                        let i = (j as usize - seats.len() / 5) * (FAR + 1) + g;
                        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let z = ((i as f32 * 0.618_034 + unit(mix(&(k.0, k.1, k.2, 0, k.4, 0), 9))).fract() - 0.5) * (l.car - 4.0);
                        (Vec3::new(s * (0.36 + 0.10 * unit(h)), train::FLOOR, z), s * std::f32::consts::FRAC_PI_2, if train::door_near(l.car, z) < 0.9 { Act::Stand } else { Act::Strap })
                    };
                    let nearest = |z: f32| *ds.iter().min_by(|a, b| (*a - z).abs().total_cmp(&(*b - z).abs())).unwrap();
                    let d = nearest(spot.z);
                    let door = |stop: usize| -> Option<Door> {
                        let (st, site, vs) = *rail.sub.back.get(&(li, ti, stop))?;
                        let q = &net.stations[st].sites[site];
                        let a = t.dir(t.stops[stop].s);
                        let ax = q.d(0.0);
                        let sg = if a[0] as f32 * ax[0] + a[1] as f32 * ax[1] < 0.0 { -1.0 } else { 1.0 };
                        let u = sg * (((l.cars - 1) as f32 * 0.5 - car as f32) * l.car - d);
                        Some(Door { st: &net.stations[st], q, u, vs, out: if q.island { -1.0 } else { 1.0 }, edge: if q.island { q.h - EDGE } else { q.h + EDGE } })
                    };
                    let world = |p: (DVec3, Quat), v: Vec3| p.0 + (p.1 * v).as_dvec3();
                    let side = |s: usize| t.stops[s].side;
                    let (depth, col) = ((j / 2 % 4) as f32, if j % 2 == 0 { -1.0f32 } else { 1.0 });
                    let go = 5.5 + 0.9 * depth + unit(h) * 0.8;
                    let out = 2.4 + 0.8 * (j % 5) as f32;
                    let kind = |s: usize| t.kind_at(t.stops[s].s) == 2;
                    let mut put = |pos: DVec3, rot: Quat, act: Act, deep: bool| {
                        let r = (pos - eye).length() as f32;
                        if r < 46.0 {
                            seen.push((r, k, Seen { pos, rot, act, deep }));
                        }
                    };
                    if tb < go {
                        // 승강장으로 내려와 줄을 선다
                        let Some(e) = door(b) else { continue };
                        if (e.u.abs() + 2.0) > e.q.lp * 0.5 {
                            continue;
                        }
                        let slot = e.at(e.u + col * (0.78 + 0.10 * unit(mix(&k, 3))), 1.0 + depth * 0.72);
                        let come = -(t.gap as f32 - 42.0) * unit(mix(&k, 4)).powf(0.8) - 3.0;
                        if tb < come {
                            let mut w = e.way(mix(&k, 5));
                            w.reverse();
                            w.extend([e.at(e.u + col * 0.8, 2.6 + depth * 0.4), slot]);
                            let d = length(&w) - (come - tb) * PACE;
                            if d > 0.0 && let Some((p, v)) = along(&w, d) {
                                put(p, facing(v), Act::Walk, kind(b));
                            }
                        } else {
                            let v = e.at(e.u, 0.0) - e.at(e.u, 1.0);
                            put(slot, facing(v.as_vec3()), Act::Stand, kind(b));
                        }
                        continue;
                    }
                    if tx > out {
                        // 내려서 개찰구로 나간다
                        let Some(e) = door(x) else { continue };
                        let p = rail.berth(li, ti, t.stops[x].s, car);
                        let mut w = vec![world(p, spot), world(p, Vec3::new(0.0, train::FLOOR, spot.z)), world(p, Vec3::new(0.0, train::FLOOR, d)), world(p, Vec3::new(side(x) * 1.3, train::FLOOR, d + (unit(h) - 0.5) * 0.5))];
                        if e.u.abs() + 2.0 < e.q.lp * 0.5 {
                            w.push(e.at(e.u + (unit(h) - 0.5) * 0.5, 0.6));
                            w.push(e.at(e.u, 2.6 + unit(mix(&k, 6)) * 1.0));
                            w.extend(e.way(mix(&k, 7)));
                        }
                        if let Some((p, v)) = along(&w, (tx - out) * PACE) {
                            put(p, facing(v), Act::Walk, kind(x));
                        }
                        continue;
                    }
                    let Some(p) = live else { continue };
                    let inside = |v: Vec3, yaw: f32| (p.pos + (p.rot * v).as_dvec3(), p.rot * Quat::from_rotation_y(-yaw));
                    let e = door(b).map(|e| e.at(e.u + col * 0.78, 1.0 + depth * 0.72));
                    let start = e.map_or(Vec3::new(side(b) * 2.6, train::FLOOR, d), |e| { let q = docked.1.inverse() * (e - docked.0).as_vec3(); Vec3::new(q.x, train::FLOOR, q.z) });
                    let w = [start, Vec3::new(side(b) * 1.95, train::FLOOR, d + col * 0.25), Vec3::new(side(b) * 1.0, train::FLOOR, d), Vec3::new(0.0, train::FLOOR, d * 0.8 + spot.z * 0.2), Vec3::new(0.0, train::FLOOR, spot.z), spot].map(|v| v.as_dvec3());
                    match along(&w, (tb - go) * PACE) {
                        Some((q, v)) => {
                            let (a, r) = inside(q.as_vec3(), v.x.atan2(-v.z));
                            put(a, r, Act::Walk, !p.airy);
                        }
                        None => {
                            let (a, r) = inside(spot, look);
                            put(a, r, act, !p.airy);
                        }
                    }
                }
            }
        }
    }
    // 큰 건물 안을 거니는 사람들: 길을 따라 돌며 가끔 가게 앞에 선다
    let shut = if (10.2..21.8).contains(&hour) { 1.0 } else { 0.22 };
    let floor_y = eye.y as f32;
    for (mi, m) in map.0.malls.iter().enumerate().filter(|(_, m)| m.near(eye.x as f32, eye.z as f32, 30.0)) {
        for (pi, (y, p)) in m.paths.iter().enumerate().filter(|(_, p)| (p.0 - floor_y).abs() < 14.0) {
            let l: Vec<f32> = (0..p.len()).scan(0.0, |a, i| { *a += len(sub(p[(i + 1) % p.len()], p[i])); Some(*a) }).collect();
            let total = l[l.len() - 1];
            let n = (total / 4.2 * (0.45 + busy) * shut) as u32;
            for j in 0..n.min(250) {
                let k: Key = (60_000 + mi as u16, pi as u8, j, 0, 0, 0);
                let (h, h2) = (mix(&k, 21), mix(&k, 22));
                let back = h % 2 == 0;
                // 걷다가 쉬는 되풀이: 한 바퀴를 몇 토막으로 나눠 토막 끝에서 선다
                let (go, rest) = (14.0 + 26.0 * unit(h), if h2 % 3 == 0 { 9.0 + 22.0 * unit(h2) } else { 0.0 });
                let pace = 0.85 + 0.35 * unit(mix(&k, 23));
                let t = now as f32 + unit(mix(&k, 24)) * 900.0;
                let turns = (t / (go + rest)).floor();
                let part = t - turns * (go + rest);
                let s = (turns * go + part.min(go)) * pace + unit(mix(&k, 25)) * total;
                let s = if back { total - s.rem_euclid(total) } else { s.rem_euclid(total) };
                let i = l.partition_point(|v| *v <= s).min(p.len() - 1);
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let f = norm(sub(b, a));
                let f = if back { mul(f, -1.0) } else { f };
                let from = if i == 0 { 0.0 } else { l[i - 1] };
                // 난간 쪽으로 조금 붙거나 떨어져 걷는다
                let lane = if back { 0.55 } else { -0.45 } + 0.35 * (unit(mix(&k, 26)) - 0.5);
                let r = right(norm(sub(b, a)));
                let q = add(add(a, mul(norm(sub(b, a)), s - from)), mul(r, lane));
                let pos = DVec3::new(q[0] as f64, *y as f64, q[1] as f64);
                let d = (pos - eye).length() as f32;
                if d > 52.0 {
                    continue;
                }
                let stand = part > go;
                let face = if stand { mul(r, if h2 % 5 < 3 { 1.0 } else { -1.0 }) } else { f };
                seen.push((d, k, Seen { pos, rot: facing(Vec3::new(face[0], 0.0, face[1])), act: if stand { Act::Stand } else { Act::Walk }, deep: true }));
            }
        }
    }
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    seen.truncate(if rail.mall.is_some() { 96 } else { 72 });
    let keep: std::collections::HashSet<Key> = seen.iter().map(|s| s.1).collect();
    town.0.retain(|k, r| {
        let ok = keep.contains(k);
        if !ok {
            if let Ok(b) = body.get(r.e) {
                people::despawn(&mut commands, r.e, b);
            }
            if let Some(e) = r.phone {
                commands.entity(e).despawn();
            }
        }
        ok
    });
    let cold = clim.season == 3 || clim.now[3] > 0.4;
    for (rank, (d, k, s)) in seen.into_iter().enumerate() {
        let h = mix(&k, 11);
        let r = town.0.entry(k).or_insert_with(|| {
            let who = (h >> 3) as usize % all.who.len();
            let coat = if h % 10 < 6 { 0 } else { 2 + (h >> 18) % 6 };
            Rider { e: people::spawn(&mut commands, who, Wear { lod: 2, ..default() }), who, tag: (h >> 9 & 7) | (h >> 12 & 3) << 3 | coat << 5 | (h >> 21 & 1) << 8, gait: Gait { phase: unit(h), v: 0.0, walk: ["walk", "walk2", "brisk", "stroll"][(h >> 5) as usize % 4] }, was: s.pos, turn: s.rot, phone: None }
        });
        let Ok(mut b) = body.get_mut(r.e) else { continue };
        let female = all.who[r.who].female;
        let lod = if d < 13.0 && rank < 22 { 0 } else if d < 30.0 { 1 } else { 2 };
        b.wear = Wear { coat: cold && (h >> 14) % 8 != 0, mask: h % 7 == 0 && lod < 2, grip: false, headless: false, tag: r.tag | (s.deep as u32) << 31, lod };
        r.turn = r.turn.slerp(s.rot, 1.0 - (-dt * 7.0).exp());
        if r.turn.dot(s.rot).abs() < 0.2 && s.act != Act::Walk && dt > 0.02 || s.act == Act::Sit {
            r.turn = s.rot;
        }
        b.pos = s.pos;
        b.rot = r.turn;
        let gap = eye - b.pos;
        if gap.x.hypot(gap.z) < 0.5 && (0.0..2.4).contains(&gap.y) {
            b.pos.y -= 60.0;
        }
        let ds = if s.act == Act::Walk { (s.pos - r.was).length() as f32 } else { 0.0 };
        r.was = s.pos;
        let t = now as f32 + (h & 127) as f32;
        let phone_on = s.act != Act::Walk && h >> 7 & 7 < 5;
        b.bones = match s.act {
            Act::Sit => bench(&all, r.who, t, train::FLOOR + 0.43 - train::FLOOR, phone_on),
            _ => {
                let v = if s.act == Act::Walk { PACE } else { 0.0 };
                let idle = if phone_on { "phone" } else { ["idle", "idle2", "look", "idle"][(h >> 7) as usize % 4] };
                let pose = r.gait.step(dt, v, ds.min(0.3), &all, female, t, idle);
                let mut g = all.solve(r.who, &pose);
                if s.act == Act::Strap {
                    strap(&all, &mut g, t);
                }
                g
            }
        };
        let on = phone_on && d < 9.0;
        match (on, r.phone) {
            (true, p) => {
                let hand = b.bones[if s.act == Act::Strap { bone::L_ARM + 2 } else { bone::R_HAND }];
                let t = Transform::from_translation(o.local(b.pos + (b.rot * (Vec3::from(hand.translation) + Vec3::new(0.0, 0.07, -0.05))).as_dvec3())).with_rotation(b.rot * Quat::from_rotation_x(-0.75));
                match p {
                    Some(e) => if let Ok(mut x) = tf.get_mut(e) { *x = t },
                    None => r.phone = Some(commands.spawn((Mesh3d(phone.0.clone()), MeshMaterial3d(kit.solid.clone()), MeshTag::new(rgb(20, 20, 22) as u32), t)).id()),
                }
            }
            (false, Some(e)) => {
                commands.entity(e).despawn();
                r.phone = None;
            }
            _ => {}
        }
    }
}
