//! 거리의 삶: 다른 차, 시민, 공항에 선 여객기, 한강공원의 텐트, 밤거리의 불빛.
use crate::{gfx::*, models::*, people, people::*, player::*, sky::*, stream::*};
use bevy::{light::NotShadowCaster, math::DVec3, mesh::MeshTag, prelude::*};
use seoul_sim::{crowd::*, traffic::{Blocker, Kind, Scene, Traffic, Vehicle as Auto}};
use seoul_world::{collide::*, util::{Rng, closest}};
use std::collections::HashMap;

#[derive(Resource, Default)]
pub struct Town {
    pub traffic: Traffic,
    pub crowd: Crowd,
    /// 가까이 서 있는 큰 물체 (여객기, 공항 차량)
    pub solid: Vec<(Vec3, f32)>,
    pub amount: f32,
    cars: HashMap<u32, CarView>,
    folk: HashMap<u32, Folk>,
    stands: Vec<Stand>,
    parks: Vec<Park>,
    posts: Vec<Post>,
    posts_t: f32,
    pub jets: Vec<Jet>,
    lights: Vec<(Entity, Option<Vec3>, f32)>,
    lamps_t: f32,
    cost: f32,
    /// 차 불빛 모형: 앞, 뒤, 이륜차 앞, 이륜차 뒤
    beams: Vec<Handle<Mesh>>,
}
impl Town {
    pub fn reset(&mut self) {
        self.traffic.reset();
        self.crowd.reset();
        self.posts_t = 0.0;
    }
}
struct CarView {
    e: Entity,
    lod: u8,
    wheels: Vec<Entity>,
    roll: f32,
    was: Vec3,
    rider: Option<Entity>,
    tag: u32,
    /// 밤에 길을 비추는 앞뒤 불빛
    beam: [Entity; 2],
    shone: bool,
    /// 광선에 비칠 모형의 색과 등화
    coat: Option<Handle<StandardMaterial>>,
}
struct Folk {
    e: Entity,
    who: usize,
    gait: Gait,
    was: f32,
    look: u32,
    umbrella: Option<Entity>,
    phone: Option<Entity>,
    turn: f32,
}
struct Stand {
    pos: Vec3,
    yaw: f32,
    livery: usize,
    shown: Option<Entity>,
}
/// 한강공원 돗자리 자리
struct Park {
    at: Vec2,
    spots: Vec<(Vec3, f32, u32)>,
    shown: Vec<Entity>,
    ready: bool,
}
/// 정해진 길을 따라 뜨고 내리는 여객기.
pub struct Jet {
    e: Entity,
    pub pos: DVec3,
    pub vel: Vec3,
    /// 활주로 번호, 방향, 이륙 여부, 경과 시간
    plan: (usize, bool, bool),
    t: f32,
    wait: f32,
    pub live: bool,
}
#[derive(Component)]
struct Papi(f32);

pub struct TownPlugin;
impl Plugin for TownPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Town { amount: 1.0, ..default() })
            .add_systems(Startup, setup)
            .add_systems(Update, (live, jets).after(crate::player::Drive))
            .add_systems(PostUpdate, (canyon, show_cars, show_folk, airport, parks, street_lights).after(Placing).before(crate::people::Dressing));
    }
}

/// 가상 항공사: 이름과 색
pub const LINES: [(&str, u16, bool); 5] = [("한빛항공", rgb(18, 96, 168), false), ("누리에어", rgb(214, 66, 48), false), ("가온항공", rgb(20, 128, 116), true), ("해솔에어", rgb(236, 148, 28), false), ("미르항공", rgb(86, 58, 142), true)];
const PARKS: [(f64, f64); 9] = [(37.5287, 126.9330), (37.5260, 126.9395), (37.5098, 126.9945), (37.5292, 127.0695), (37.5553, 126.8935), (37.5172, 126.9690), (37.5222, 127.0120), (37.5175, 127.0830), (37.5428, 127.0050)];

fn setup(mut commands: Commands, map: Res<Map>, models: Res<Models>, mats: Res<crate::gfx::Mats>, mut meshes: ResMut<Assets<Mesh>>, mut town: ResMut<Town>) {
    let lights = meshes.add(crate::gfx::to_mesh(crate::beacon::craft(Vec3::new(17.15, 5.6, 7.0), Vec3::new(0.0, 5.0, 19.7), Vec3::new(0.0, 5.9, 0.0), Vec3::new(0.0, 1.9, -14.0))).unwrap());
    town.beams = [(true, false), (false, false), (true, true), (false, true)].map(|(f, b)| meshes.add(crate::gfx::to_mesh(crate::beacon::car(f, b)).unwrap())).to_vec();
    let w = &map.0;
    let list: Vec<[f32; 3]> = std::fs::read_to_string(assets_dir().join("world/stands.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    town.stands = list.iter().enumerate().map(|(i, s)| Stand { pos: Vec3::new(s[0], w.height(s[0], s[1]), s[1]), yaw: s[2].to_radians(), livery: (i * 7 + i / 5) % LINES.len(), shown: None }).collect();
    town.parks = PARKS.iter().map(|p| { let q = w.from_latlon(p.0, p.1); Park { at: Vec2::from(q), spots: vec![], shown: vec![], ready: false } }).collect();
    // 진입각 지시등 (활주로 양 끝, 왼쪽에 넷)
    for r in &w.meta.runways {
        for (a, b) in [(r.a, r.b), (r.b, r.a)] {
            let d = (Vec2::from(b) - Vec2::from(a)).normalize();
            let left = Vec2::new(d.y, -d.x);
            let long = (Vec2::from(b) - Vec2::from(a)).length();
            for i in 0..4 {
                let q = Vec2::from(a) + d * (long * 0.13).clamp(110.0, 300.0) + left * (r.w * 0.5 + 9.0 + 7.0 * i as f32);
                let y = w.height(q.x, q.y).max(r.y) + 0.45;
                let tag = Look { paint: 0, id: 3 - i, ..default() }.tag();
                commands.spawn((Papi(0.14), WorldPos(DVec3::new(q.x as f64, y as f64, q.y as f64)), Mesh3d(models.get("lamp")), models.body.clone(), MeshTag::new(tag), Transform::from_rotation(Quat::from_rotation_y(-(-d.x).atan2(d.y))), NotShadowCaster));
            }
        }
    }
    for _ in 0..14 {
        let e = commands.spawn((SpotLight { color: Color::srgb(1.0, 0.88, 0.74), intensity: 0.0, range: 22.0, radius: 0.2, inner_angle: 0.75, outer_angle: 1.32, shadow_maps_enabled: false, ..default() }, Transform::from_xyz(0.0, -500.0, 0.0).looking_to(Vec3::NEG_Y, Vec3::X))).id();
        town.lights.push((e, None, 0.0));
    }
    // 하늘길의 여객기: 김포와 인천에 한 대씩
    for (k, i) in [(0usize, 5usize), (1, 2)] {
        let l = LINES[(k * 3 + 1) % LINES.len()];
        let e = commands.spawn((Mesh3d(models.get("airliner")), models.body.clone(), MeshTag::new(Look { paint: l.1, blue: l.2, low: true, id: 9, ..default() }.tag()), Transform::default(), Visibility::Hidden)).with_child((Mesh3d(lights.clone()), mats.beacon.clone(), Transform::default(), NotShadowCaster)).id();
        town.jets.push(Jet { e, pos: DVec3::ZERO, vel: Vec3::ZERO, plan: (i, false, k == 1), t: 0.0, wait: 6.0 + 25.0 * k as f32, live: false });
    }
}

/// 그 동네, 그 시각의 사람 수.
pub fn rush(w: &seoul_world::World, e: Vec3, hour: f32, clim: &Climate) -> f32 {
    let bump = |h: f32, c: f32, s: f32| (-((h - c + 36.0).rem_euclid(24.0) - 12.0).powi(2) / (2.0 * s * s)).exp();
    let day = 0.10 + 0.9 * (bump(hour, 8.5, 1.3) + bump(hour, 12.5, 1.7) + bump(hour, 18.5, 2.4) + 0.55 * bump(hour, 15.5, 2.5)).min(1.15);
    let near = |lat: f64, lon: f64, r: f32| {
        let q = w.from_latlon(lat, lon);
        (-(Vec2::from(q) - Vec2::new(e.x, e.z)).length_squared() / (r * r)).exp()
    };
    let office = near(37.5230, 126.9255, 900.0).max(near(37.4990, 127.0290, 1100.0)).max(near(37.5665, 126.9820, 900.0)).max(near(37.5080, 127.0600, 700.0));
    let night_out = near(37.5553, 126.9235, 850.0).max(near(37.5345, 126.9940, 600.0)).max(near(37.5445, 127.0560, 700.0)).max(near(37.4990, 127.0290, 800.0)).max(near(37.5636, 126.9850, 600.0)).max(0.8 * near(37.5700, 126.9835, 650.0)).max(0.8 * near(37.5822, 127.0020, 450.0)).max(0.8 * near(37.5130, 127.1010, 600.0));
    let m = day * (0.62 + office * (0.75 * bump(hour, 8.4, 1.4) + 0.6 * bump(hour, 12.4, 1.2) + 0.5 * bump(hour, 18.4, 1.4)) * 1.6) + night_out * (bump(hour, 20.5, 3.2) * 1.5 + 0.5 * bump(hour, 15.0, 3.5));
    m * (1.0 - 0.35 * clim.now[2]) * (1.0 - 0.3 * clim.now[3]) * if clim.now[0] > 20.0 && clim.now[2] < 0.2 { 0.8 } else { 1.0 }
}

#[allow(clippy::too_many_arguments)]
fn live(time: Res<Time>, map: Res<Map>, roads: Res<Roads>, tiles: Res<Tiles>, col: Res<Col>, clim: Res<Climate>, st: Res<Stream>, p: Res<Player>, cam: Res<CamState>, mut town: ResMut<Town>) {
    let dt = time.delta_secs();
    if dt <= 0.0 || !st.ready {
        return;
    }
    let t0 = std::time::Instant::now();
    let e = if p.ghost { cam.pos.as_vec3() } else { p.pos().as_vec3() };
    let agl = e.y - map.0.height(e.x, e.z);
    let town = &mut *town;
    // 높이 날면 거리의 삶은 멈추고 지운다 (보이지 않으므로)
    let low = (1.0 - (agl - 160.0) / 260.0).clamp(0.0, 1.0);
    let h = clim.hour;
    let flow = if !(5.5..23.5).contains(&h) { 0.42 } else if (7.0..9.5).contains(&h) || (17.0..20.0).contains(&h) { 1.0 } else { 0.78 };
    town.traffic.want = (480.0 * flow * low * town.amount) as usize;
    let foot = (1.0 - (agl - 45.0) / 70.0).clamp(0.0, 1.0);
    town.crowd.want = (330.0 * foot * town.amount) as usize;
    let mut block = vec![];
    match p.mode {
        Mode::Walk => block.push(Blocker { pos: p.walker.pos.as_vec3(), vel: p.walker.vel, radius: 0.5 }),
        Mode::Plane if agl < 12.0 => block.push(Blocker { pos: e, vel: p.plane.vel, radius: 4.0 }),
        _ => {}
    }
    if p.car_here {
        let (f, s) = (p.car.forward(), &p.car.spec);
        for k in [-1.0f32, 0.0, 1.0] {
            block.push(Blocker { pos: p.car.pos.as_vec3() + f * (s.half_len - s.half_wid) * k - Vec3::Y * s.cg, vel: p.car.vel, radius: s.half_wid });
        }
    }
    for f in &town.crowd.list {
        if matches!(f.doing, Doing::Cross | Doing::Dodge) && (f.pos - e).length_squared() < 90.0 * 90.0 {
            block.push(Blocker { pos: f.pos, vel: Vec3::ZERO, radius: 0.5 });
        }
    }
    let look = cam.rot * Vec3::NEG_Z;
    let sc = Scene { time: clim.clock, eye: e, look, grip: clim.grip(), hour: h, blockers: &block };
    town.traffic.step(dt, &roads.0, &sc);
    // 사람이 피할 차
    let mut danger: Vec<Danger> = town
        .traffic
        .list
        .iter()
        .filter(|v| v.v > 0.8 && (v.pos - e).length_squared() < 170.0 * 170.0)
        .map(|v| { let (l, w) = v.kind.size(); Danger { pos: v.pos, vel: v.vel(), half_len: l, half_wid: w, yaw: v.yaw } })
        .collect();
    if p.car_here && p.car.vel.length() > 0.5 {
        danger.push(Danger { pos: p.car.pos.as_vec3() - Vec3::Y * p.car.spec.cg, vel: p.car.vel, half_len: p.car.spec.half_len, half_wid: p.car.spec.half_wid, yaw: p.car.yaw() });
    }
    // 버스 정류장과 공원 자리
    town.posts_t -= dt;
    if town.posts_t <= 0.0 {
        town.posts_t = 2.5;
        town.posts.clear();
        for t in tiles.0.values() {
            let o = t.origin();
            for q in t.points.iter().filter(|q| q.t == 1) {
                let c = Vec3::new(o[0] + q.x, 0.0, o[1] + q.z);
                if (c.x - e.x).hypot(c.z - e.z) > 120.0 {
                    continue;
                }
                let mut r = Rng::new(((q.x * 97.0 + q.z * 31.0) as u64).wrapping_add(t.tx as u64));
                let d = Vec2::new(q.ang.cos(), q.ang.sin());
                let n = 2 + r.below(4);
                for i in 0..n {
                    let s = (i as f32 - n as f32 * 0.5) * 0.9 + r.range(-0.2, 0.2);
                    let (x, z) = (c.x + d.x * s, c.z + d.y * s);
                    let g = col.0.ground(x, z, map.0.height(x, z) + 0.6);
                    if g.surface == Surface::Road || col.0.push_out(x, z, g.y, 1.7, 0.25).is_some() {
                        continue;
                    }
                    // 차도 쪽을 본다
                    let side = [Vec2::new(-d.y, d.x), Vec2::new(d.y, -d.x)].into_iter().find(|n| (1..6).any(|k| col.0.cover(x + n.x * k as f32, z + n.y * k as f32) & 32 != 0)).unwrap_or(d);
                    town.posts.push(Post { pos: Vec3::new(x, g.y, z), yaw: side.x.atan2(-side.y) + r.range(-0.3, 0.3), sit: false });
                }
            }
        }
        // 구경거리 앞에 모인 사람들: 사진을 찍거나 둘러서서 이야기한다
        if (7.0..23.0).contains(&clim.hour) {
            for (i, s) in SIGHTS.iter().enumerate() {
                let c = Vec2::from(map.0.from_latlon(s.0, s.1));
                if c.distance(Vec2::new(e.x, e.z)) > 150.0 {
                    continue;
                }
                let mut r = Rng::new(i as u64 * 71 + 9);
                let mut left = s.4;
                while left > 0 {
                    // 한 무리는 한 명에서 네 명
                    let n = (1 + r.below(4)).min(left);
                    left -= n;
                    let g = c + Vec2::new(r.range(-1.0, 1.0) * s.3, r.range(-0.6, 0.6) * s.3);
                    let watch = r.chance(0.55);
                    for k in 0..n {
                        let a = k as f32 / n as f32 * std::f32::consts::TAU + r.range(-0.4, 0.4);
                        let q = g + Vec2::new(a.sin(), -a.cos()) * if n > 1 { 0.62 } else { 0.0 };
                        let f = col.0.ground(q.x, q.y, map.0.height(q.x, q.y) + 0.8);
                        if matches!(f.surface, Surface::Road | Surface::Water | Surface::Roof) || col.0.push_out(q.x, q.y, f.y, 1.7, 0.3).is_some() {
                            continue;
                        }
                        let yaw = if watch || n == 1 { s.2.to_radians() + r.range(-0.35, 0.35) } else { a + std::f32::consts::PI };
                        town.posts.push(Post { pos: Vec3::new(q.x, f.y, q.y), yaw, sit: false });
                    }
                }
            }
        }
        if !town.parks.is_empty() && picnic(&clim) {
            for q in town.parks.iter().filter(|q| q.at.distance(Vec2::new(e.x, e.z)) < 500.0) {
                for (at, yaw, k) in &q.spots {
                    if (*at - e).length() < 130.0 && k % 3 != 0 {
                        for s in 0..1 + (k / 8) % 3 {
                            let a = *yaw + (s as f32 - 0.5) * 0.9;
                            let off = Vec2::new(yaw.cos(), yaw.sin()) * (s as f32 - 0.6) * 0.72;
                            town.posts.push(Post { pos: *at + Vec3::new(off.x, 0.02, off.y), yaw: a, sit: true });
                        }
                    }
                }
            }
        }
    }
    let r = rush(&map.0, e, h, &clim);
    town.crowd.step(dt, &roads.0, &col.0, &sc, &danger, &town.posts, r);
    town.cost += (t0.elapsed().as_secs_f32() - town.cost) * 0.05;
}
/// 사람이 모이는 자리: 위도, 경도, 바라보는 쪽(도), 퍼진 반지름(m), 사람 수
const SIGHTS: [(f64, f64, f32, f32, u32); 13] = [
    (37.57272, 126.97691, 0.0, 9.0, 22),
    (37.57082, 126.97695, 0.0, 8.0, 12),
    (37.57555, 126.97690, 0.0, 12.0, 18),
    (37.56922, 126.97800, 100.0, 9.0, 12),
    (37.56972, 126.98372, 20.0, 6.0, 6),
    (37.56565, 126.97780, 0.0, 16.0, 16),
    (37.56700, 127.00950, 60.0, 14.0, 14),
    (37.55125, 126.98820, 0.0, 9.0, 14),
    (37.55560, 126.92330, 200.0, 8.0, 12),
    (37.49820, 127.02720, 20.0, 8.0, 12),
    (37.51180, 127.05920, 0.0, 12.0, 12),
    (37.51300, 127.10200, 0.0, 12.0, 12),
    (37.56370, 126.98510, 90.0, 10.0, 14),
];
fn picnic(c: &Climate) -> bool {
    c.season != 3 && c.now[2] < 0.2 && c.now[3] < 0.2 && c.now[0] < 18.0 && (10.0..22.5).contains(&c.hour)
}

pub fn model(k: Kind) -> &'static str {
    match k {
        Kind::Sedan => "t_sedan",
        Kind::Suv => "t_suv",
        Kind::Mini => "t_mini",
        Kind::Taxi => "t_taxi",
        Kind::Van => "t_van",
        Kind::Truck => "t_truck",
        Kind::Bus => "t_bus",
        Kind::Bike => "t_bike",
        Kind::Sport => "t_sport",
    }
}
/// 바퀴 자리 (x, 반지름, z)
pub fn wheels(k: Kind) -> [(f32, f32, f32); 2] {
    match k {
        Kind::Sedan | Kind::Taxi => [(0.80, 0.335, -1.42), (0.80, 0.335, 1.42)],
        Kind::Sport => [(0.83, 0.345, -1.30), (0.83, 0.345, 1.30)],
        Kind::Suv => [(0.80, 0.365, -1.35), (0.80, 0.365, 1.35)],
        Kind::Mini => [(0.70, 0.29, -1.15), (0.70, 0.29, 1.15)],
        Kind::Van => [(0.84, 0.34, -1.5), (0.84, 0.34, 1.5)],
        Kind::Truck => [(0.775, 0.32, -1.72), (0.70, 0.30, 1.25)],
        Kind::Bus => [(1.155, 0.48, -2.95), (1.155, 0.48, 2.75)],
        Kind::Bike => [(0.0, 0.25, -0.62), (0.0, 0.25, 0.62)],
    }
}
/// 한국 거리의 차 색: 흰색·검정·회색이 대부분
fn paint(v: &Auto) -> u16 {
    coat(v.kind, v.look)
}
pub fn coat(kind: Kind, look: u32) -> u16 {
    let [r, g, b] = seoul_world::parked::paint(kind as u8, look);
    rgb(r, g, b)
}

#[allow(clippy::too_many_arguments)]
fn show_cars(mut commands: Commands, time: Res<Time>, o: Res<Origin>, cam: Res<CamState>, models: Res<Models>, folks: Res<People>, st: Res<WorldState>, mut town: ResMut<Town>, mut tf: Query<&mut Transform, Without<Body>>, mut body: Query<&mut Body>, mut mesh: Query<(&mut Mesh3d, &mut MeshTag)>, mut last: Local<(bool, f32)>, mut plain: ResMut<Assets<StandardMaterial>>, mats: Res<crate::gfx::Mats>) {
    let town = &mut *town;
    let lit = st.lamps > 0.05 || st.rain > 0.4;
    // 한순간에 모두 켜지지 않고 차마다 조금씩 다르게
    last.1 = if lit == last.0 { last.1 + time.delta_secs() } else { 0.0 };
    last.0 = lit;
    let eye = cam.pos.as_vec3();
    let zoom = (cam.fov.to_radians() * 0.5).tan() / 0.577;
    let Town { traffic, cars, beams, .. } = town;
    cars.retain(|id, v| {
        let ok = traffic.list.iter().any(|c| c.id == *id);
        if !ok {
            commands.entity(v.e).despawn();
            if let Some(r) = v.rider && let Ok(b) = body.get(r) {
                people::despawn(&mut commands, r, b);
            }
        }
        ok
    });
    for c in &traffic.list {
        let d = (c.pos - eye).length() * zoom;
        let have = cars.get(&c.id).map_or(4, |v| v.lod);
        let k = |r: f32, l: u8| r * if have <= l { 1.15 } else { 1.0 };
        let lod = if d < k(24.0, 0) { 0 } else if d < k(54.0, 1) { 1 } else if d < k(150.0, 2) { 2 } else { 3 };
        let r = (c.look >> 8 & 63) as f32 / 63.0;
        let on = if last.1 > r * 2.5 { lit } else { !lit };
        let hazard = c.blink == 2;
        let look = Look { off: false, paint: paint(c), low: on, brake: c.brake, left: c.blink == -1 || hazard, right: c.blink == 1 || hazard, sign: c.kind == Kind::Taxi && c.look % 3 != 0, blue: c.look & 1 == 1, cab: matches!(c.kind, Kind::Taxi | Kind::Bus), id: (c.look >> 12) as u8 };
        let tag = look.tag();
        let base = Transform::from_translation(o.local(c.pos.as_dvec3())).with_rotation(Quat::from_rotation_y(-c.yaw) * Quat::from_rotation_x(c.pitch) * Quat::from_rotation_z(c.roll));
        let v = cars.entry(c.id).or_insert_with(|| {
            let e = commands.spawn((Mesh3d(default()), models.body.clone(), MeshTag::new(tag), base)).id();
            commands.spawn((models.under(c.kind.size(), 0.0), ChildOf(e)));
            let n = model(c.kind);
            let coat = models.beams.get(&format!("{n}_low")).or(models.beams.get(n)).map(|m| {
                let coat = plain.add(crate::rays::coat(&look));
                commands.spawn((crate::rays::Shape(m.clone(), coat.clone()), Transform::default(), ChildOf(e)));
                coat
            });
            let (hl, two) = (c.kind.size().0, if c.kind == Kind::Bike { 2 } else { 0 });
            let beam = [0, 1].map(|i| {
                let z = if i == 0 { -hl } else { hl };
                commands.spawn((Mesh3d(beams[two + i].clone()), mats.beacon.clone(), Transform::from_xyz(0.0, 0.0, z), Visibility::Hidden, bevy::light::NotShadowCaster, ChildOf(e))).id()
            });
            CarView { e, lod: 9, wheels: vec![], roll: 0.0, was: c.pos, rider: None, tag, beam, shone: false, coat }
        });
        let shine = on && st.lamps > 0.02;
        if v.shone != shine {
            v.shone = shine;
            for b in v.beam {
                commands.entity(b).insert(if shine { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        if v.lod != lod {
            v.lod = lod;
            for w in v.wheels.drain(..) {
                commands.entity(w).despawn();
            }
            let n = model(c.kind);
            let part = if c.kind == Kind::Bike { ["", "_far", "_dot", "_dot"] } else { ["", "_far", "_low", "_dot"] };
            let m = models.get(&format!("{n}{}", part[lod as usize]));
            commands.entity(v.e).insert(Mesh3d(m));
            if lod == 0 && c.kind != Kind::Bike {
                let w = models.get(&n.replace("t_", "w_"));
                for (i, (x, y, z)) in wheels(c.kind).into_iter().flat_map(|(x, y, z)| [(-x, y, z), (x, y, z)]).enumerate() {
                    let flip = if i % 2 == 0 { std::f32::consts::PI } else { 0.0 };
                    v.wheels.push(commands.spawn((Mesh3d(w.clone()), models.body.clone(), MeshTag::new(tag), Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(flip)), ChildOf(v.e))).id());
                }
            }
        } else if v.tag != tag && let Ok((_, mut t)) = mesh.get_mut(v.e) {
            v.tag = tag;
            *t = MeshTag::new(tag);
            if let Some(h) = &v.coat {
                let _ = plain.insert(h, crate::rays::coat(&look));
            }
        }
        if let Ok(mut t) = tf.get_mut(v.e) {
            *t = base;
            if c.kind == Kind::Bike {
                // 이륜차는 도는 쪽으로 눕는다
                t.rotation *= Quat::from_rotation_z(-(c.blink.clamp(-1, 1) as f32) * (c.v * 0.03).min(0.22));
            }
        }
        // 바퀴는 달린 거리만큼 돈다
        if lod == 0 {
            v.roll += (c.pos - v.was).length().min(3.0) / wheels(c.kind)[0].1;
            for (i, w) in v.wheels.iter().enumerate() {
                if let Ok(mut t) = tf.get_mut(*w) {
                    let turn = if i < 2 { c.blink.clamp(-1, 1) as f32 * if c.crossing() { 0.35 } else { 0.0 } } else { 0.0 };
                    t.rotation = Quat::from_rotation_y(-turn) * Quat::from_rotation_x(-v.roll) * if i % 2 == 0 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
                }
            }
        }
        v.was = c.pos;
        // 오토바이에는 사람이 탄다
        if c.kind == Kind::Bike {
            let near = d < 70.0;
            let who = 14;
            if near && v.rider.is_none() {
                v.rider = Some(people::spawn(&mut commands, who, Wear { lod: 1, tag: 1, ..default() }));
            } else if !near && d > 80.0 && let Some(r) = v.rider.take() && let Ok(b) = body.get(r) {
                people::despawn(&mut commands, r, b);
            }
            if let Some(r) = v.rider && let Ok(mut b) = body.get_mut(r) {
                b.pos = c.pos.as_dvec3();
                b.rot = Quat::from_rotation_y(-c.yaw) * Quat::from_rotation_x(c.pitch);
                let foot = if c.v < 0.4 { Vec3::new(0.30, 0.10, 0.05) } else { Vec3::new(0.15, 0.46, -0.12) };
                b.bones = drive_pose(&folks, who, 0.02, Vec3::new(0.0, 0.88, 0.14), -0.10, [-1.0f32, 1.0].map(|s| crate::people::Hold(Vec3::new(0.31 * s, 1.0, -0.36), Vec3::new(-s, 0.05, 0.10), Vec3::new(0.0, -0.85, -0.5))), [foot * Vec3::new(-1.0, 1.0, 1.0), Vec3::new(0.15, 0.46, -0.12)]);
            }
        }
    }
}

/// people.bin의 차례로 본 여름 옷차림(반소매, 반바지)과 두꺼운 겉옷차림
const BARE: [usize; 7] = [0, 2, 3, 7, 11, 16, 24];
const HEAVY: [usize; 8] = [1, 4, 8, 10, 17, 18, 19, 25];
/// 누구를 세울지: 회사 많은 동네의 낮에는 정장이 늘고, 옷 색은 사람마다 다르다.
fn dress(look: u32, office: f32) -> (usize, u32) {
    let r = Rng::new(look as u64 * 7 + 3).f();
    let suits = [5usize, 6, 12, 13, 20, 21, 27, 28];
    let plain = [0usize, 1, 2, 3, 4, 7, 8, 9, 10, 11, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26];
    let who = if r < 0.10 + office * 0.55 { suits[(look >> 4) as usize % suits.len()] } else { plain[(look >> 4) as usize % plain.len()] };
    let suit = suits.contains(&who);
    let top = if suit { [0, 1, 0, 3][(look >> 9) as usize & 3] } else { look >> 9 & 7 };
    let low = if suit { 0 } else { look >> 12 & 3 };
    let coat = if (look >> 16) % 10 < 6 { 0 } else { 2 + (look >> 18) % 6 };
    (who, top | low << 3 | coat << 5 | (look >> 21 & 1) << 8)
}

#[allow(clippy::too_many_arguments)]
fn show_folk(mut commands: Commands, time: Res<Time>, o: Res<Origin>, cam: Res<CamState>, models: Res<Models>, all: Res<People>, clim: Res<Climate>, map: Res<Map>, mut town: ResMut<Town>, mut body: Query<&mut Body>, mut tf: Query<&mut Transform, Without<Body>>) {
    let dt = time.delta_secs();
    let now = clim.clock as f32;
    let eye = cam.pos;
    let zoom = (cam.fov.to_radians() * 0.5).tan() / 0.577;
    let Town { crowd, folk, .. } = &mut *town;
    let rain = clim.now[2] > 0.3;
    let snow = clim.now[3] > 0.4;
    let cold = clim.season == 3 || snow;
    let mild = clim.season % 2 == 0;
    let dusty = clim.now[0] > 18.0 && !rain && !snow;
    folk.retain(|id, f| {
        let ok = crowd.list.iter().any(|c| c.id == *id);
        if !ok {
            if let Ok(b) = body.get(f.e) {
                people::despawn(&mut commands, f.e, b);
            }
            for e in [f.umbrella, f.phone].into_iter().flatten() {
                commands.entity(e).despawn();
            }
        }
        ok
    });
    let q = map.0.from_latlon(37.5230, 126.9255);
    let q2 = map.0.from_latlon(37.5000, 127.0300);
    let near = |q: [f32; 2]| (-((eye.x as f32 - q[0]).powi(2) + (eye.z as f32 - q[1]).powi(2)) / 1.4e6).exp();
    let office = near(q).max(near(q2)) * if (7.0..19.5).contains(&clim.hour) { 1.0 } else { 0.25 };
    // 가까운 스무 명만 가장 자세히
    let mut order: Vec<(f32, usize)> = crowd.list.iter().enumerate().map(|(i, c)| ((c.pos.as_dvec3() - eye).length() as f32 * zoom, i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (rank, (d, i)) in order.into_iter().enumerate() {
        let c = &crowd.list[i];
        // 같은 얼굴이나 같은 옷차림이 나란히 걷지 않게, 새로 나타나는 사람은 둘레와 겹치지 않는 모습을 고른다
        let look = if folk.contains_key(&c.id) { (0, 0) } else {
            let mut best = (f32::MAX, dress(c.look, office));
            for t in 0..12u32 {
                let q = dress(c.look.wrapping_add(t.wrapping_mul(0x9E3779)) & 0xFF_FFFF, office);
                let bad: f32 = crowd.list.iter().filter(|v| v.id != c.id).filter_map(|v| {
                    let f = folk.get(&v.id)?;
                    let d = (v.pos - c.pos).length();
                    (f.who == q.0 && d < 40.0).then(|| (40.0 - d) * if f.look & 7 == q.1 & 7 { 3.0 } else { 1.0 })
                }).sum::<f32>() + if mild && BARE.contains(&q.0) { 400.0 } else if clim.season == 1 && HEAVY.contains(&q.0) { 60.0 } else { 0.0 };
                if bad < best.0 { best = (bad, q) }
                if bad == 0.0 { break }
            }
            best.1
        };
        let f = folk.entry(c.id).or_insert_with(|| {
            let (who, look) = look;
            Folk { e: people::spawn(&mut commands, who, Wear { lod: 2, ..default() }), who, gait: Gait { phase: (c.look & 255) as f32 / 255.0, v: c.v, walk: ["walk", "walk2", "brisk", "stroll"][(c.look >> 5) as usize % 4] }, was: c.travel, look, umbrella: None, phone: None, turn: c.yaw }
        });
        let Ok(mut b) = body.get_mut(f.e) else { continue };
        let female = all.who[f.who].female;
        let lod = if d < 15.0 && rank < 20 { 0 } else if d < 42.0 { 1 } else { 2 };
        let covered = c.doing == Doing::Sit;
        let wet = (rain || (snow && c.look & 7 == 0)) && !covered;
        b.wear = Wear { coat: cold && (c.look >> 14) % 8 != 0 && lod < 2 || cold && lod == 2 && (c.look >> 14) % 8 != 0 || mild && BARE.contains(&f.who), mask: (dusty && c.look % 10 < 7 || c.look % 23 == 0) && lod < 2, grip: false, headless: false, tag: f.look, lod };
        f.turn = seoul_sim::wrap(f.turn + seoul_sim::wrap(c.yaw - f.turn) * (1.0 - (-dt * 8.0).exp()));
        b.pos = c.pos.as_dvec3();
        b.rot = Quat::from_rotation_y(-f.turn);
        // 눈앞을 가로막는 사람은 그리지 않는다
        let near = eye - b.pos;
        if near.x.hypot(near.z) < 0.6 && (0.0..2.4).contains(&near.y) {
            b.pos.y -= 60.0;
        }
        let phone = matches!(c.doing, Doing::Stand | Doing::Wait) && c.look % 5 < 3 && !wet;
        // 멀리 있는 사람은 몇 프레임에 한 번만 움직인다
        let skip = if d > 90.0 { 3 } else if d > 45.0 { 2 } else { 1 };
        let ds = c.travel - f.was;
        if (c.id + (now * 60.0) as u32) % skip == 0 || ds > 0.4 {
            f.was = c.travel;
            if covered {
                b.bones = sit_down(&all, f.who, now + (c.look & 63) as f32);
            } else {
                let idle = if phone { "phone" } else { ["idle", "idle2", "look", "idle"][(c.look >> 7) as usize % 4] };
                let mut pose = f.gait.step(dt * skip as f32, c.v, ds, &all, female, now + (c.look & 127) as f32, idle);
                if wet {
                    hold_umbrella(&all, female, &mut pose, now + (c.look & 31) as f32);
                }
                b.bones = all.solve(f.who, &pose);
            }
        }
        // 손에 든 것
        let mut hold = |slot: &mut Option<Entity>, on: bool, name: &str, tag: u32, at: Transform| {
            match (on, *slot) {
                (true, None) => *slot = Some(commands.spawn((Mesh3d(models.get(name)), models.body.clone(), MeshTag::new(tag), at)).id()),
                (true, Some(e)) => {
                    if let Ok(mut t) = tf.get_mut(e) {
                        *t = at;
                    }
                }
                (false, Some(e)) => {
                    commands.entity(e).despawn();
                    *slot = None;
                }
                _ => {}
            }
        };
        let hand = |k: usize, up: Vec3| Transform::from_translation(o.local(b.pos + (b.rot * Vec3::from(b.bones[k].translation)).as_dvec3()) + up).with_rotation(b.rot);
        let colors = [rgb(30, 32, 36), rgb(36, 52, 92), rgb(150, 30, 36), rgb(214, 214, 210), rgb(44, 92, 78), rgb(226, 176, 40), rgb(116, 78, 142), rgb(24, 24, 26)];
        hold(&mut f.umbrella, wet && d < 110.0, "umbrella", colors[(c.look >> 11) as usize & 7] as u32, Transform::from_translation(o.local(b.pos)).with_rotation(b.rot) * people::umbrella_at(&b.bones));
        hold(&mut f.phone, phone && d < 9.0, "phone", 0, hand(bone::R_HAND, Vec3::Y * 0.09) * Transform::from_rotation(Quat::from_rotation_x(-0.7)));
    }
}

/// 보는 자리가 건물에 얼마나 둘러싸였나: 젖은 길과 차체에 비칠 거리 풍경을 정한다.
fn canyon(time: Res<Time>, map: Res<Map>, col: Res<Col>, cam: Res<CamState>, mut st: ResMut<WorldState>, mut goal: Local<f32>, mut wait: Local<f32>) {
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        *wait = 0.35;
        let e = cam.pos.as_vec3();
        let n = (0..16).filter(|i| {
            let (s, c) = (*i as f32 * 0.3927).sin_cos();
            [9.0f32, 16.0, 24.0, 34.0, 46.0, 60.0].iter().any(|r| col.0.cover(e.x + c * r, e.z + s * r) & 128 != 0)
        });
        let up = e.y - map.0.height(e.x, e.z);
        *goal = (n.count() as f32 / 11.0).min(1.0) * (1.0 - ((up - 12.0) / 30.0).clamp(0.0, 1.0));
    }
    let k = 1.0 - (-time.delta_secs() * 2.5).exp();
    st.town += (*goal - st.town) * k;
}

/// 공항: 가까이 갔을 때만 여객기와 지상 장비를 세운다.
fn airport(mut commands: Commands, map: Res<Map>, cam: Res<CamState>, models: Res<Models>, mut town: ResMut<Town>, mut papi: Query<(&Papi, &WorldPos, &mut Transform)>) {
    let eye = cam.pos.as_vec3();
    let town = &mut *town;
    town.solid.clear();
    for (i, s) in town.stands.iter_mut().enumerate() {
        let d = (s.pos - eye).length();
        // 셋 중 하나는 비워 둔다
        let on = d < if s.shown.is_some() { 7500.0 } else { 7000.0 } && i % 7 != 3;
        let q = Quat::from_rotation_y(-s.yaw);
        if on != s.shown.is_some() {
            if let Some(e) = s.shown.take() {
                commands.entity(e).despawn();
                continue;
            }
            let l = LINES[s.livery];
            let tag = MeshTag::new(Look { paint: l.1, blue: l.2, id: i as u8, ..default() }.tag());
            let mut r = Rng::new(i as u64 + 5);
            let gse = |x: f32, z: f32, a: f32| {
                let p = q * Vec3::new(x, 0.0, z);
                Transform::from_xyz(p.x, map.0.height(s.pos.x + p.x, s.pos.z + p.z) - s.pos.y + 0.03, p.z).with_rotation(q * Quat::from_rotation_y(a))
            };
            let spots = [("stairs", gse(-4.6, -13.7, 1.571)), ("tug", gse(r.range(-1.0, 1.0), -23.5, 3.1416 + r.range(-0.2, 0.2))), ("tug", gse(7.6, 6.2, 0.2)), ("cart", gse(7.9, 9.5, 0.12)), ("cart", gse(8.2, 12.8, 0.05)), ("cart", gse(8.3, 16.1, 0.0))];
            let e = commands
                .spawn((WorldPos(s.pos.as_dvec3()), Transform::default(), Visibility::Visible))
                .with_children(|c| {
                    c.spawn((Mesh3d(models.get("airliner")), models.body.clone(), tag, Transform::from_xyz(0.0, AIRLINER_H, 0.0).with_rotation(q)));
                    for (n, t) in spots {
                        let color = if n == "tug" { rgb(232, 190, 40) } else { rgb(70, 96, 130) };
                        c.spawn((Mesh3d(models.get(n)), models.body.clone(), MeshTag::new(color as u32), t));
                    }
                })
                .id();
            s.shown = Some(e);
        }
        if s.shown.is_some() && d < 160.0 {
            for z in [-17.0f32, -12.0, -7.0, -2.0, 3.0, 8.0, 13.0, 18.0] {
                town.solid.push((s.pos + q * Vec3::new(0.0, 0.0, z), 2.0));
            }
            for x in [5.6f32, 10.5, 15.5] {
                for k in [-1.0f32, 1.0] {
                    town.solid.push((s.pos + q * Vec3::new(x * k, 0.0, if x < 6.0 { -2.0 } else { x * 0.42 }), if x < 6.0 { 1.4 } else { 0.4 }));
                }
            }
            for (x, z, r) in [(-4.6f32, -13.7f32, 1.6f32), (0.0, -23.5, 1.0), (7.6, 6.2, 1.0), (7.9, 9.5, 1.0), (8.2, 12.8, 1.0), (8.3, 16.1, 1.0)] {
                town.solid.push((s.pos + q * Vec3::new(x, 0.0, z), r));
            }
        }
    }
    for j in &town.jets {
        if j.live && (j.pos.as_vec3() - eye).length() < 200.0 {
            town.solid.push((j.pos.as_vec3() + Vec3::Y * 3.5, 4.0));
        }
    }
    // 멀리서도 점으로 보이게 거리에 맞춰 키운다
    for (p, w, mut t) in &mut papi {
        let d = (w.0.as_vec3() - eye).length();
        t.scale = Vec3::splat(p.0.max(d * 0.0013).min(9.0));
    }
}
/// 여객기 원점의 땅에서의 높이.
pub const AIRLINER_H: f32 = 0.0;

/// 하늘길: 활주로에 내려앉거나 떠오르는 여객기.
fn jets(time: Res<Time>, map: Res<Map>, o: Res<Origin>, cam: Res<CamState>, p: Res<Player>, mut town: ResMut<Town>, mut q: Query<(&mut Transform, &mut Visibility)>) {
    let dt = time.delta_secs();
    let me = p.pos();
    for j in &mut town.jets {
        let r = &map.0.meta.runways[j.plan.0];
        let (a, b) = if j.plan.1 { (Vec2::from(r.b), Vec2::from(r.a)) } else { (Vec2::from(r.a), Vec2::from(r.b)) };
        let d = (b - a).normalize();
        let mid = (a + b) * 0.5;
        let far = (Vec2::new(me.x as f32, me.z as f32) - mid).length();
        if !j.live {
            j.wait -= dt;
            // 내가 그 활주로를 쓰는 중이면 기다린다
            let (c, _) = closest(r.a, r.b, [me.x as f32, me.z as f32]);
            let mine = p.mode == Mode::Plane && (c[0] - me.x as f32).hypot(c[1] - me.z as f32) < 1500.0 && me.y < 500.0;
            if j.wait <= 0.0 && far < 16_000.0 && !mine {
                j.live = true;
                j.t = 0.0;
                j.plan.2 = !j.plan.2;
            }
        }
        let Ok((mut t, mut v)) = q.get_mut(j.e) else { continue };
        if !j.live {
            v.set_if_neq(Visibility::Hidden);
            continue;
        }
        j.t += dt;
        let was = j.pos;
        let (s, h, pitch): (f32, f32, f32);
        if j.plan.2 {
            // 이륙: 가속 → 부양 → 상승
            let run = 34.0f32;
            let u = j.t;
            if u < run {
                (s, h, pitch) = (60.0 + 1.15 * u * u, 0.0, ((u - run + 3.0) / 3.0).clamp(0.0, 1.0) * 0.14);
            } else {
                let k = u - run;
                (s, h, pitch) = (60.0 + 1.15 * run * run + (78.0 + 0.3 * k) * k, 0.55 * k * k / (1.0 + k * 0.055), 0.14 + 0.08 * (k / 5.0).min(1.0));
            }
            if u > 150.0 {
                (j.live, j.wait) = (false, 45.0);
            }
        } else {
            // 착륙: 3도 진입 → 당김 → 감속
            let v0 = 70.0f32;
            let td = 128.0f32;
            if j.t < td {
                let left = (td - j.t) * v0;
                (s, h, pitch) = (420.0 - left, (left * 0.0524 - 8.0 * (1.0 - (-left / 260.0).exp()) * 0.4).max(0.0), 0.045 + 0.05 * (1.0 - left / 500.0).clamp(0.0, 1.0));
            } else {
                let k = (j.t - td).min(v0 / 1.55);
                (s, h, pitch) = (420.0 + v0 * k - 0.775 * k * k, 0.0, 0.095 * (1.0 - k / 4.0).max(0.0));
                if j.t - td > v0 / 1.55 + 1.0 {
                    (j.live, j.wait) = (false, 60.0);
                }
            }
        }
        let g = a + d * s;
        j.pos = DVec3::new(g.x as f64, (r.y + h + AIRLINER_H) as f64, g.y as f64);
        if j.t > dt * 1.5 && dt > 0.0 {
            j.vel = ((j.pos - was) / dt as f64).as_vec3();
        }
        *t = Transform::from_translation(o.local(j.pos)).with_rotation(Quat::from_euler(EulerRot::YXZ, -d.x.atan2(-d.y), pitch, 0.0));
        // 활주로에서 사라질 때 눈에 띄지 않게: 가까이 보고 있으면 더 세워 둔다
        if !j.live && (j.pos - cam.pos).length() < 2500.0 && !j.plan.2 {
            j.live = true;
        }
        v.set_if_neq(Visibility::Visible);
    }
}

/// 한강공원: 날이 좋으면 텐트와 돗자리가 선다.
fn parks(mut commands: Commands, map: Res<Map>, col: Res<Col>, tiles: Res<Tiles>, clim: Res<Climate>, cam: Res<CamState>, models: Res<Models>, mut town: ResMut<Town>) {
    let eye = Vec2::new(cam.pos.x as f32, cam.pos.z as f32);
    let open = picnic(&clim);
    for k in &mut town.parks {
        let d = k.at.distance(eye);
        let key = ((k.at.x / 512.0).floor() as i32, (k.at.y / 512.0).floor() as i32);
        if d < 480.0 && !k.ready && tiles.0.contains_key(&key) {
            k.ready = true;
            let mut r = Rng::new((k.at.x.abs() * 3.0 + k.at.y.abs()) as u64);
            for _ in 0..900 {
                let (a, l) = (r.f() * std::f32::consts::TAU, r.f().sqrt() * 230.0);
                let (x, z) = (k.at.x + a.cos() * l, k.at.y + a.sin() * l);
                let ok = [(0.0, 0.0), (2.6, 0.0), (-2.6, 0.0), (0.0, 2.6), (0.0, -2.6)].iter().all(|q| col.0.cover(x + q.0, z + q.1) & 191 == 1);
                let h = |a: f32, b: f32| map.0.height(x + a, z + b);
                let flat = (h(1.5, 0.0) - h(-1.5, 0.0)).abs() + (h(0.0, 1.5) - h(0.0, -1.5)).abs() < 0.22;
                if ok && flat && !k.spots.iter().any(|s| s.0.xz().distance(Vec2::new(x, z)) < 4.6) {
                    k.spots.push((Vec3::new(x, h(0.0, 0.0), z), r.f() * std::f32::consts::TAU, r.next_u32()));
                }
                if k.spots.len() > 74 {
                    break;
                }
            }
        }
        let on = open && k.ready && d < 700.0;
        if on && k.shown.is_empty() {
            for (at, yaw, s) in &k.spots {
                let c = [rgb(214, 88, 60), rgb(70, 132, 178), rgb(236, 190, 70), rgb(92, 150, 104), rgb(222, 214, 196), rgb(168, 120, 176)][(s >> 5) as usize % 6];
                let n = if s % 3 == 0 { "tent" } else { "mat" };
                k.shown.push(commands.spawn((WorldPos(at.as_dvec3() + DVec3::Y * 0.02), Mesh3d(models.get(n)), models.body.clone(), MeshTag::new(c as u32), Transform::from_rotation(Quat::from_rotation_y(-yaw)))).id());
            }
        } else if !on {
            for e in k.shown.drain(..) {
                commands.entity(e).despawn();
            }
        }
    }
}

/// 밤에는 가까운 가로등과 앞차의 전조등이 실제로 길을 비춘다.
fn street_lights(time: Res<Time>, o: Res<Origin>, st: Res<WorldState>, cam: Res<CamState>, roots: Query<&TileRoot>, mut town: ResMut<Town>, mut q: Query<(&mut SpotLight, &mut Transform)>) {
    let dt = time.delta_secs().max(0.004);
    let eye = cam.pos.as_vec3() + cam.rot * Vec3::NEG_Z * 12.0;
    let town = &mut *town;
    town.lamps_t -= dt;
    if town.lamps_t <= 0.0 && st.lamps > 0.0 {
        town.lamps_t = 0.25;
        let mut list: Vec<(f32, Vec3)> = roots
            .iter()
            .filter(|r| r.lod == 0)
            .flat_map(|r| r.lamps.iter().map(move |l| Vec3::new(l[0] + r.key.0 as f32 * 512.0, l[1], l[2] + r.key.1 as f32 * 512.0)))
            .map(|p| ((p - eye).length_squared(), p))
            .filter(|p| p.0 < 75.0 * 75.0)
            .collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        list.truncate(town.lights.len());
        let keep: Vec<Vec3> = list.iter().map(|l| l.1).collect();
        // 이미 켜진 등은 그대로 두고 빈 등만 새 자리로
        for l in &mut town.lights {
            if l.1.is_some_and(|p| !keep.contains(&p)) {
                l.1 = None;
            }
        }
        let used: Vec<Vec3> = town.lights.iter().filter_map(|l| l.1).collect();
        let mut fresh = keep.into_iter().filter(|p| !used.contains(p));
        for l in town.lights.iter_mut().filter(|l| l.1.is_none() && l.2 <= 0.02) {
            l.1 = fresh.next();
            if let (Some(p), Ok((_, mut t))) = (l.1, q.get_mut(l.0)) {
                t.translation = o.local(p.as_dvec3());
            }
        }
    }
    for (e, at, k) in &mut town.lights {
        let goal = if at.is_some() { st.lamps } else { 0.0 };
        *k += (goal - *k).clamp(-dt * 2.0, dt * 2.0);
        if let Ok((mut l, mut t)) = q.get_mut(*e) {
            let v = *k * 46_000.0;
            if l.intensity != v {
                l.intensity = v;
            }
            if let Some(p) = at {
                let q = o.local(p.as_dvec3());
                if t.translation != q {
                    t.translation = q;
                }
            }
        }
    }
}
