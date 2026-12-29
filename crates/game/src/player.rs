//! 플레이어: 걷기, 차, 비행기, 그리고 카메라.
use crate::{gfx::*, input::*, models::*, people, people::*, sky::*, stream::*, town::Town};
use bevy::{math::DVec3, mesh::MeshTag, prelude::*};
use seoul_sim::{Assist, CityEnv, Env, Obstacle, autopilot::*, car::*, driver::*, plane::*, traffic::Blocker, walk::*, wrap};
use seoul_world::{collide::*, data::Runway, net::{Route, nearest}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Mode {
    #[default]
    Walk,
    Car,
    Plane,
}
/// 어디로 옮길지.
#[derive(Clone, Debug)]
pub enum Go {
    /// 직전 안전한 자리로
    Back,
    Place { x: f64, z: f64, yaw: Option<f32>, mode: Mode },
    /// 바로 그 자리에 두 발로
    Stand { x: f64, z: f64, yaw: f32, pitch: f32 },
    /// 높이까지 정한 자리에 두 발로 (역 안)
    Deep { pos: DVec3, yaw: f32, pitch: f32 },
    Runway(Runway, bool),
    Air { pos: DVec3, yaw: f32 },
}
/// 소리로 알릴 일.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Bump(f32),
    Crash,
    Touch(f32),
    Door,
    Click,
    Ok,
    Shutter,
    Step(f32, u8),
    /// 열차 문 종, 열차가 들어오는 가락, 개찰구
    Chime(f32),
    Arrive(f32),
    Beep,
}
pub const CARS: [&str; 3] = ["sedan", "sport", "taxi"];
pub fn spec(i: usize) -> CarSpec {
    [CarSpec::sedan, CarSpec::sport, CarSpec::taxi][i]()
}
const PAINTS: [u16; 3] = [rgb(38, 62, 104), rgb(214, 74, 32), rgb(222, 118, 30)];

#[derive(Resource)]
pub struct Player {
    pub mode: Mode,
    pub walker: Walker,
    pub car: Car,
    pub kind: usize,
    pub car_here: bool,
    pub plane: Plane,
    pub plane_here: bool,
    pub who: usize,
    pub first: bool,
    pub assist: Assist,
    pub sit: bool,
    pub lights: Option<bool>,
    pub blink: i8,
    pub horn: bool,
    pub shake: f32,
    pub cues: Vec<Cue>,
    /// 화면을 덮은 어둠
    pub veil: f32,
    pub go: Option<Go>,
    wait: f32,
    pub pilot: Option<AutoPilot>,
    pub driver: Option<Driver>,
    /// 자리를 옮긴 뒤 자동 주행을 이어 갈지
    resume: bool,
    pub route: Option<Route>,
    pub route_s: f32,
    pub flaps: f32,
    pub throttle: f32,
    pub near: Option<&'static str>,
    pub inside: f32,
    safe: Vec<(DVec3, f32)>,
    safe_t: f32,
    gait: Gait,
    step_t: f32,
    steer: f32,
    pub air_time: f32,
    /// 제목 화면에서는 몸을 그리지 않는다
    pub ghost: bool,
}
impl Player {
    pub fn pos(&self) -> DVec3 {
        match self.mode {
            Mode::Walk => self.walker.pos,
            Mode::Car => self.car.shown().0,
            Mode::Plane => self.plane.shown().0,
        }
    }
    pub fn vel(&self) -> Vec3 {
        match self.mode {
            Mode::Walk => self.walker.vel,
            Mode::Car => self.car.vel,
            Mode::Plane => self.plane.vel,
        }
    }
    pub fn yaw(&self) -> f32 {
        match self.mode {
            Mode::Walk => self.walker.yaw,
            Mode::Car => self.car.yaw(),
            Mode::Plane => self.plane.yaw(),
        }
    }
    pub fn lit(&self, st: &WorldState) -> bool {
        self.lights.unwrap_or(st.lamps > 0.05 || st.rain > 0.4)
    }
}

#[derive(Resource)]
pub struct CamState {
    pub pos: DVec3,
    pub rot: Quat,
    pub fov: f32,
    /// 마우스로 돌린 방향 (걷기: 절대 각도, 탈것: 기체 기준)
    pub yaw: f32,
    pub pitch: f32,
    still: f32,
    view: f32,
    dist: f32,
    chase: f32,
    from: Option<(DVec3, Quat, f32)>,
    blend: f32,
    pub noshake: bool,
    /// 옷을 고르는 동안 앞모습을 비춘다
    pub dress: bool,
    turn: f32,
    pub wide: f32,
    bob: f32,
}
impl CamState {
    /// 지금 화면에서 새 자리로 부드럽게 넘어간다.
    pub fn glide(&mut self) {
        self.from = Some((self.pos, self.rot, self.fov));
        self.blend = 0.0;
    }
}

/// 탈것마다의 운전석 치수 (무게중심 기준).
struct Cabin {
    eye: Vec3,
    seat: Vec3,
    lean: f32,
    wheel: Vec3,
    tilt: f32,
    feet: [Vec3; 2],
}
fn cabin(mode: Mode, kind: usize) -> Cabin {
    match (mode, kind) {
        (Mode::Plane, _) => Cabin { eye: Vec3::new(-0.27, 0.46, 0.06), seat: Vec3::new(-0.27, -0.17, 0.10), lean: 0.10, wheel: Vec3::new(-0.27, -0.035, -0.41), tilt: 0.0, feet: [Vec3::new(-0.355, -0.36, -0.70), Vec3::new(-0.185, -0.36, -0.70)] },
        (_, 1) => Cabin { eye: Vec3::new(-0.37, 1.045 - 0.45, 0.38), seat: Vec3::new(-0.37, 0.46 - 0.45, 0.33), lean: 0.12, wheel: Vec3::new(-0.37, 0.760 - 0.45, -0.085), tilt: 0.40, feet: [Vec3::new(-0.56, 0.31 - 0.45, -0.42), Vec3::new(-0.26, 0.30 - 0.45, -0.44)] },
        _ => Cabin { eye: Vec3::new(-0.37, 1.180 - 0.54, 0.22), seat: Vec3::new(-0.37, 0.58 - 0.54, 0.15), lean: 0.09, wheel: Vec3::new(-0.37, 0.880 - 0.54, -0.285), tilt: 0.40, feet: [Vec3::new(-0.56, 0.43 - 0.54, -0.62), Vec3::new(-0.26, 0.42 - 0.54, -0.64)] },
    }
}

/// 건물에 더해 다른 차와 세워 둔 탈것도 몸으로 막는다.
struct Street<'a> {
    city: CityEnv<'a>,
    round: &'a [(Vec3, f32)],
}
impl Env for Street<'_> {
    fn ground(&self, x: f32, z: f32, y: f32) -> seoul_world::collide::Ground {
        self.city.ground(x, z, y)
    }
    fn road(&self, x: f32, z: f32, y: f32) -> seoul_world::collide::Ground {
        self.city.road(x, z, y)
    }
    fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<[f32; 2]> {
        if let Some(d) = self.city.push_out(x, z, y, h, r) {
            return Some(d);
        }
        self.round.iter().find_map(|(p, q)| {
            let d = Vec2::new(x - p.x, z - p.z);
            let l = d.length();
            ((p.y - y).abs() < 2.4 && l < r + q && l > 1e-3).then(|| (d / l * (r + q - l)).into())
        })
    }
    fn grip(&self) -> f32 {
        self.city.grip
    }
    fn wind(&self) -> Vec3 {
        self.city.wind
    }
}

#[derive(Component)]
pub struct Cam;
#[derive(Component)]
enum Bit {
    Car,
    Wheel(usize),
    Under,
    Caliper(usize),
    Steering,
    Plane,
    Prop,
    Yoke,
    Throttle,
    Flap,
    Disc,
}
/// 전조등
#[derive(Component)]
struct Beam(f32);
/// 거울 유리와 거울에 비칠 장면을 그리는 카메라
#[derive(Component)]
struct Glassy;
#[derive(Component)]
struct RearCam;
#[derive(Resource)]
struct Mine {
    umbrella: Entity,
    car: Entity,
    plane: Entity,
    kind: usize,
    mirror: Handle<StandardMaterial>,
}

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CamState { pos: DVec3::ZERO, rot: Quat::IDENTITY, fov: 60.0, yaw: 0.0, pitch: -0.12, still: 9.0, view: 0.0, dist: 5.0, chase: 0.0, from: None, blend: 1.0, noshake: false, dress: false, turn: 0.0, wide: 0.0, bob: 0.0 })
            .add_systems(Startup, setup)
            .add_systems(Update, (travel, drive).chain().in_set(Drive).in_set(Playing))
            .add_systems(Update, camera.after(drive).in_set(Drive).run_if(|ui: Res<crate::ui::Ui>| matches!(ui.screen, crate::ui::Screen::Play | crate::ui::Screen::Who)))
            .add_systems(PostUpdate, mirrors.after(dress_up).before(bevy::camera::CameraUpdateSystems))
            .add_systems(PostUpdate, (dress_up, show).chain().after(Placing).before(Dressing));
    }
}
/// 놀이가 멈춰 있지 않을 때만 도는 단계.
#[derive(SystemSet, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Playing;
#[derive(SystemSet, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Drive;

pub fn new_player(world: &std::sync::Arc<seoul_world::World>) -> Player {
    let _ = world;
    let mut car = Car::new(spec(0), DVec3::ZERO, 0.0);
    car.assist = Assist::Easy;
    Player {
        mode: Mode::Walk, walker: Walker::new(DVec3::ZERO, 0.0), car, kind: 0, car_here: false, plane: Plane::new(DVec3::ZERO, 0.0), plane_here: false, who: 0, first: false, assist: Assist::Easy, sit: false, lights: None, blink: 0, horn: false, shake: 0.0, cues: vec![], veil: 1.0, go: None, wait: 0.0,
        pilot: None, driver: None, resume: false, route: None, route_s: 0.0, flaps: 0.0, throttle: 0.0, near: None, inside: 0.0, safe: vec![], safe_t: 0.0, gait: Gait::default(), step_t: 0.0, steer: 0.0, air_time: 0.0, ghost: true,
    }
}

fn setup(mut commands: Commands, models: Res<Models>, glow: Res<crate::gfx::Mats>, mut meshes: ResMut<Assets<Mesh>>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    use bevy::render::render_resource::{TextureFormat, TextureUsages};
    // 운전석 거울 셋이 나눠 쓰는 뒤쪽 화면
    let mut img = Image::new_target_texture(1536, 384, TextureFormat::Rgba16Float, None);
    img.texture_descriptor.usage |= TextureUsages::TEXTURE_BINDING;
    let img = images.add(img);
    let mirror = mats.add(StandardMaterial { unlit: true, base_color: Color::srgb(0.93, 0.95, 0.96), base_color_texture: Some(img.clone()), ..default() });
    commands.spawn((
        RearCam,
        Camera3d::default(),
        Camera { order: -1, is_active: false, ..default() },
        bevy::camera::RenderTarget::Image(img.into()),
        Projection::Perspective(PerspectiveProjection { fov: 0.50, near: 0.2, far: 5000.0, ..default() }),
        Transform::default(),
        rear_view(),
    ));
    let body = people::spawn(&mut commands, 0, Wear::default());
    commands.entity(body).insert(Me);
    let part = |m: &str| (Mesh3d(models.get(m)), models.body.clone(), Transform::default());
    let umbrella = commands.spawn((part("umbrella"), MeshTag::new(rgb(40, 60, 92) as u32), Visibility::Hidden)).id();
    let car = commands.spawn((Transform::default(), Visibility::Hidden)).id();
    build_car(&mut commands, &models, &mut mats, &mirror, car, 0);
    let plane = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|c| {
            let tag = MeshTag::new(rgb(30, 92, 158) as u32);
            c.spawn((part("plane"), tag.clone(), Bit::Plane));
            c.spawn((Mesh3d(models.get("plane_glass")), models.glass.clone(), tag.clone(), Transform::default(), bevy::light::NotShadowCaster));
            c.spawn((Mesh3d(models.get("prop")), models.body.clone(), tag.clone(), Transform::from_xyz(0.0, -0.1, -2.0), Bit::Prop));
            c.spawn((part("spinner"), tag.clone())).insert(Transform::from_xyz(0.0, -0.1, -2.0));
            c.spawn((Mesh3d(models.get("disc_glass")), models.glass.clone(), tag.clone(), Transform::from_xyz(0.0, -0.1, -2.0), Bit::Disc, bevy::light::NotShadowCaster));
            for x in [-0.27, 0.27] {
                c.spawn((Mesh3d(models.get("steering_yoke")), models.body.clone(), tag.clone(), Transform::from_xyz(x, -0.035, -0.41), Bit::Yoke)).with_child(models.print("steering_yoke"));
            }
            c.spawn((part("plane_in"), tag.clone()));
            c.spawn(models.print("plane_in"));
            c.spawn((part("steering_throttle"), tag.clone(), Bit::Throttle));
            c.spawn((part("steering_flap"), tag.clone(), Bit::Flap));
            beam(c, Vec3::new(0.36, -0.36, -2.0), 0.4, -0.10);
            let m = crate::beacon::craft(Vec3::new(5.56, 0.95, 0.15), Vec3::new(0.0, 1.72, 5.46), Vec3::new(0.0, 1.9, 5.05), Vec3::new(0.36, -0.36, -2.05));
            c.spawn((Mesh3d(meshes.add(crate::gfx::to_mesh(m).unwrap())), glow.beacon.clone(), Transform::default(), bevy::light::NotShadowCaster));
        })
        .id();
    commands.insert_resource(Mine { umbrella, car, plane, kind: 0, mirror });
}
#[derive(Component)]
pub struct Me;
fn beam(c: &mut ChildSpawnerCommands, at: Vec3, k: f32, down: f32) {
    c.spawn((
        Beam(k),
        SpotLight { color: Color::srgb(1.0, 0.95, 0.86), intensity: 0.0, range: 110.0, radius: 0.08, inner_angle: 0.16, outer_angle: 0.62, shadow_maps_enabled: false, ..default() },
        Transform::from_translation(at).looking_to(Vec3::new(0.0, down, -1.0), Vec3::Y),
    ));
}
fn build_car(commands: &mut Commands, models: &Models, plain: &mut Assets<StandardMaterial>, mirror: &Handle<StandardMaterial>, root: Entity, kind: usize) {
    let n = CARS[kind];
    let s = spec(kind);
    let paint = MeshTag::new(PAINTS[kind] as u32);
    commands.entity(root).despawn_related::<Children>().with_children(|c| {
        c.spawn((Mesh3d(models.get(n)), models.body.clone(), paint.clone(), Transform::default(), Bit::Car));
        c.spawn((Mesh3d(models.get(&format!("{n}_in"))), models.body.clone(), paint.clone(), Transform::default(), Bit::Car));
        c.spawn(models.print(&format!("{n}_in")));
        c.spawn((Mesh3d(models.get(&format!("{n}_glass"))), models.glass.clone(), paint.clone(), Transform::default(), bevy::light::NotShadowCaster));
        c.spawn((Mesh3d(models.get(&format!("{n}_mirror"))), MeshMaterial3d(mirror.clone()), Transform::default(), Visibility::Hidden, Glassy, bevy::light::NotShadowCaster));
        for i in 0..4 {
            c.spawn((Mesh3d(models.get(&format!("wheel_{n}"))), models.body.clone(), paint.clone(), Transform::default(), Bit::Wheel(i)));
            c.spawn((Mesh3d(models.get(if kind == 1 { "caliper_sport" } else { "caliper" })), models.body.clone(), paint.clone(), Transform::default(), Bit::Caliper(i)));
        }
        c.spawn((models.under((s.half_len, s.half_wid), -s.cg), Bit::Under));
        let wheel = if kind == 1 { "steering_sport" } else { "steering" };
        c.spawn((Mesh3d(models.get(wheel)), models.body.clone(), paint.clone(), Transform::default(), Bit::Steering)).with_child(models.print(wheel));
        if let Some(m) = models.beams.get(&format!("t_{n}_low")) {
            let coat = plain.add(crate::rays::coat(&crate::models::Look { paint: PAINTS[kind], ..default() }));
            c.spawn((crate::rays::Shape(m.clone(), coat), Transform::default(), Visibility::default()));
        }
        for x in [-0.62, 0.62] {
            beam(c, Vec3::new(x, 0.66 - s.cg, -s.half_len - 0.02), 1.0, -0.055);
        }
    });
}

fn city<'a>(col: &'a Col, c: &Climate) -> CityEnv<'a> {
    CityEnv { col: &col.0, grip: c.grip(), wind: c.wind() }
}
/// 길 위에 차를 놓을 자리: 가까운 큰길의 바깥 차로.
fn on_road(w: &seoul_world::World, x: f32, z: f32, yaw: Option<f32>) -> Option<([f32; 3], f32)> {
    let s = nearest(w, x, z, 5, |e| !e.tunnel && e.len > 22.0 && e.half > 2.0).or_else(|| nearest(w, x, z, 6, |e| !e.tunnel))?;
    let (tx, tz, _) = seoul_world::net::edge_tile(&w.meta, s.edge);
    let e = seoul_world::net::tile_edges(w, &w.tile(tx, tz)?).into_iter().find(|e| e.0 == s.edge)?.1;
    let q = s.s.clamp((e.trim[0] + 6.0).min(e.len * 0.4), (e.len - e.trim[1] - 6.0).max(e.len * 0.6));
    let (_, d) = e.at(q);
    let fwd = e.oneway || yaw.is_none_or(|y| y.sin() * d[0] - y.cos() * d[1] >= 0.0);
    let (p, d) = e.along(fwd, if fwd { q } else { e.len - q });
    let l = e.lane_x(e.lanes_dir() - 1);
    Some(([p[0] - d[1] * l, p[1], p[2] + d[0] * l], d[0].atan2(-d[1])))
}
/// 될 수 있으면 바로 그 자리. 막혀 있거나 물이면 가까운 보도.
fn stand(w: &seoul_world::World, col: &mut Colliders, x: f32, z: f32) -> Vec3 {
    col.ensure(x, z);
    let g = col.ground(x, z, w.height(x, z) + 0.6);
    if g.surface != Surface::Water && col.push_out(x, z, g.y, 1.8, 0.5).is_none() { Vec3::new(x, g.y, z) } else { on_foot(w, col, x, z) }
}
/// 걷기 시작할 자리: 가까운 보도.
fn on_foot(w: &seoul_world::World, col: &mut Colliders, x: f32, z: f32) -> Vec3 {
    col.ensure(x, z);
    for r in 0..40 {
        for a in 0..12 {
            let (s, c) = (a as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
            let (px, pz) = (x + c * r as f32 * 1.5, z + s * r as f32 * 1.5);
            let g = col.ground(px, pz, w.height(px, pz) + 0.6);
            if matches!(g.surface, Surface::Walk | Surface::Grass | Surface::Dirt) && !g.deck && col.push_out(px, pz, g.y, 1.8, 0.8).is_none() && col.cover(px, pz) & (32 | 128) == 0 {
                return Vec3::new(px, g.y, pz);
            }
            if r == 0 {
                break;
            }
        }
    }
    Vec3::new(x, col.ground(x, z, w.height(x, z) + 0.6).y, z)
}

/// 도착해서 처음 보는 장면이 벽이 아니도록, 근처에서 앞이 트인 자리와 방향을 고른다.
fn vantage(w: &seoul_world::World, col: &mut Colliders, x: f32, z: f32, want: Option<f32>) -> (Vec3, f32) {
    for reach in [75.0, 170.0, 330.0] {
        if let Some(v) = look_out(w, col, x, z, want, reach) {
            return v;
        }
    }
    (on_foot(w, col, x, z), want.unwrap_or(0.0))
}
fn look_out(w: &seoul_world::World, col: &mut Colliders, x: f32, z: f32, want: Option<f32>, reach: f32) -> Option<(Vec3, f32)> {
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        col.ensure(x + a * reach, z + b * reach);
    }
    let open = |q: Vec3, yaw: f32, far: f32| -> f32 {
        let (s, c) = yaw.sin_cos();
        let (mut d, mut wood) = (1.5, 0);
        while d < far {
            let (px, pz) = (q.x + s * d, q.z - c * d);
            if col.solid(px, q.y + 1.9 + d * 0.02, pz) || w.height(px, pz) > q.y + 2.0 + d * 0.04 {
                break;
            }
            // 숲은 두 걸음 안쪽부터 시야를 막는다
            wood += (col.cover(px, pz) & 31 == 2 && w.height(px, pz) + 9.0 > q.y + 1.9) as i32;
            if wood > 3 {
                break;
            }
            d += 1.5 + d * 0.06;
        }
        d.min(far)
    };
    let mut best: Option<(f32, Vec3, f32)> = None;
    for i in 0..220 {
        // 가운데부터 고르게 퍼지는 나선
        let r = reach * (i as f32 / 220.0).sqrt();
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let (px, pz) = (x + c * r, z + s * r);
        if col.cover(px, pz) & (32 | 128) != 0 {
            continue;
        }
        let g = col.ground(px, pz, w.height(px, pz) + 0.6);
        if !matches!(g.surface, Surface::Walk | Surface::Grass | Surface::Dirt) || g.deck || col.push_out(px, pz, g.y, 1.8, 1.0).is_some() {
            continue;
        }
        let q = Vec3::new(px, g.y, pz);
        let ray: [f32; 32] = std::array::from_fn(|k| open(q, k as f32 / 32.0 * std::f32::consts::TAU, 220.0));
        for k in 0..32 {
            let yaw = k as f32 / 32.0 * std::f32::consts::TAU;
            let at = |d: i32| ray[(k as i32 + d).rem_euclid(32) as usize];
            // 앞은 멀리 트이고 좌우에는 볼거리가 있으며 등 뒤에는 카메라가 설 자리가 있어야 한다
            let front = at(0).min(220.0) * 0.5 + (at(-1) + at(1)).min(240.0) * 0.25;
            let side = [-3, -2, 2, 3].iter().map(|d| if (8.0..90.0).contains(&at(*d)) { 6.0 } else { 0.0 }).sum::<f32>();
            let back = if at(16) < 5.0 { 40.0 } else { 0.0 };
            let turn = want.map_or(0.0, |y| (1.0 - (yaw - y).cos()) * 45.0);
            let walk = if g.surface == Surface::Walk { 10.0 } else { 0.0 };
            let v = front + side + walk - back - turn - r * 26.0 / reach;
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, q, yaw));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// 어둠 속에서 자리를 옮긴다: 걸음을 멈추게 하는 로딩 화면 대신 짧은 암전.
#[allow(clippy::too_many_arguments)]
fn travel(time: Res<Time<Real>>, map: Res<Map>, tiles: Res<Tiles>, mut st: ResMut<Stream>, mut eye: ResMut<Eye>, mut col: ResMut<Col>, clim: Res<Climate>, mut p: ResMut<Player>, mut town: ResMut<Town>, mut cam: ResMut<CamState>) {
    let dt = time.delta_secs().min(0.05);
    let Some(go) = p.go.clone() else {
        // 발밑 타일이 준비되면 걷힌다
        let e = p.pos();
        let here = ((e.x / 512.0).floor() as i32, (e.z / 512.0).floor() as i32);
        let high = e.y as f32 - map.0.height(e.x as f32, e.z as f32) > 300.0;
        p.wait += dt;
        if tiles.0.contains_key(&here) || high || p.wait > 4.0 || !map.0.has_tile(here.0, here.1) {
            p.veil = (p.veil - dt * 2.2).max(0.0);
        }
        return;
    };
    p.veil = (p.veil + dt * 3.6).min(1.0);
    if p.veil < 1.0 {
        return;
    }
    p.go = None;
    p.wait = 0.0;
    p.sit = false;
    p.shake = 0.0;
    let was = p.pos();
    let w = map.0.clone();
    let clim = &*clim;
    let place_car = |p: &mut Player, col: &mut Col, x: f64, z: f64, yaw: Option<f32>| {
        if let Some((q, y)) = on_road(&w, x as f32, z as f32, yaw) {
            col.0.ensure(q[0], q[2]);
            let env = CityEnv { col: &col.0, grip: clim.grip(), wind: Vec3::ZERO };
            p.car.place(&env, q[0] as f64, q[2] as f64, q[1] + 0.8, y);
            p.car_here = true;
            p.driver = None;
        }
    };
    match go {
        Go::Back => match p.mode {
            Mode::Walk => {
                let q = on_foot(&w, &mut col.0, p.walker.pos.x as f32, p.walker.pos.z as f32);
                p.walker = Walker::new(q.as_dvec3(), p.walker.yaw);
            }
            Mode::Car => {
                let q = p.safe.first().map_or(p.car.pos, |s| s.0);
                let y = p.safe.first().map_or(p.car.yaw(), |s| s.1);
                place_car(&mut p, &mut col, q.x, q.z, Some(y));
            }
            Mode::Plane => {
                let (q, y) = p.safe.first().copied().unwrap_or((p.plane.pos + DVec3::Y * 200.0, p.plane.yaw()));
                let floor = terrain_floor(&w, q, y) as f64;
                let guide = p.plane.guide.clone();
                p.plane = Plane::in_air(DVec3::new(q.x, q.y.max(floor + 60.0), q.z), y, 48.0);
                p.plane.guide = guide;
                p.throttle = 0.62;
                p.flaps = 0.0;
                p.pilot = None;
            }
        },
        Go::Place { x, z, yaw, mode } => {
            p.mode = mode;
            p.pilot = None;
            match mode {
                Mode::Walk => {
                    let (q, yaw) = vantage(&w, &mut col.0, x as f32, z as f32, yaw);
                    p.walker = Walker::new(q.as_dvec3(), yaw);
                    cam.yaw = yaw;
                    cam.pitch = -0.08;
                }
                Mode::Car => place_car(&mut p, &mut col, x, z, yaw),
                Mode::Plane => {
                    let h = w.height(x as f32, z as f32) as f64;
                    let floor = terrain_floor(&w, DVec3::new(x, h, z), yaw.unwrap_or(0.0)) as f64;
                    p.plane = Plane::in_air(DVec3::new(x, (h + 420.0).max(floor + 120.0), z), yaw.unwrap_or(0.0), 50.0);
                    (p.throttle, p.flaps, p.plane_here) = (0.62, 0.0, true);
                }
            }
        }
        Go::Stand { x, z, yaw, pitch } => {
            (p.mode, p.pilot) = (Mode::Walk, None);
            p.walker = Walker::new(stand(&w, &mut col.0, x as f32, z as f32).as_dvec3(), yaw);
            (cam.yaw, cam.pitch) = (yaw, pitch);
        }
        Go::Deep { pos, yaw, pitch } => {
            (p.mode, p.pilot) = (Mode::Walk, None);
            p.walker = Walker::new(pos, yaw);
            (cam.yaw, cam.pitch) = (yaw, pitch);
        }
        Go::Runway(r, rev) => {
            p.mode = Mode::Plane;
            let q = if rev { r.b } else { r.a };
            col.0.ensure(q[0], q[1]);
            p.plane = Plane::on_runway(&r, rev, &city(&col, clim));
            (p.throttle, p.flaps, p.plane_here, p.pilot) = (0.0, 0.0, true, None);
        }
        Go::Air { pos, yaw } => {
            p.mode = Mode::Plane;
            p.plane = Plane::in_air(pos, yaw, 50.0);
            (p.throttle, p.flaps, p.plane_here, p.pilot) = (0.62, 0.0, true, None);
        }
    }
    p.safe.clear();
    if (p.pos() - was).length() > 250.0 {
        town.reset();
        st.ready = false;
        p.driver = None;
    }
    if std::mem::take(&mut p.resume) && p.mode == Mode::Car && let Some(r) = &p.route {
        p.driver = Some(Driver::start(r, p.car.pos.as_vec3()));
    }
    let q = p.pos();
    col.0.ensure(q.x as f32, q.z as f32);
    *eye = Eye { pos: q, vel: Vec3::ZERO };
    (cam.from, cam.blend, cam.still) = (None, 1.0, 9.0);
    if p.mode != Mode::Walk {
        (cam.yaw, cam.pitch, cam.chase) = (0.0, 0.0, p.yaw());
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(time: Res<Time>, mut rail: ResMut<crate::metro::Rail>, c: Res<Ctl>, map: Res<Map>, tiles: Res<Tiles>, mut col: ResMut<Col>, clim: Res<Climate>, st: Res<WorldState>, mut town: ResMut<Town>, mut p: ResMut<Player>, mut cam: ResMut<CamState>, people: Res<People>) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let p = &mut *p;
    let q = p.pos();
    col.0.ensure(q.x as f32, q.z as f32);
    let grip = clim.grip();
    // 가까운 차들을 원기둥으로
    let me = q.as_vec3();
    let (mut things, mut obs, mut round) = (vec![], vec![], vec![]);
    let reach = if p.mode == Mode::Car { 95.0 } else { 14.0 };
    for v in &town.traffic.list {
        if (v.pos - me).length_squared() < reach * reach {
            for (at, r) in v.circles() {
                things.push(Blocker { pos: at, vel: v.vel(), radius: r });
                if (at - me).length_squared() < 14.0 * 14.0 {
                    obs.push(Obstacle { pos: (at + Vec3::Y * 0.6).as_dvec3(), vel: v.vel(), radius: r, mass: v.kind.mass() });
                    round.push((at, r));
                }
            }
        }
    }
    for (at, r) in &town.solid {
        if (*at - me).length_squared() < 60.0 * 60.0 {
            obs.push(Obstacle { pos: (*at + Vec3::Y * 0.6).as_dvec3(), vel: Vec3::ZERO, radius: *r, mass: 40_000.0 });
            things.push(Blocker { pos: *at, vel: Vec3::ZERO, radius: *r });
            round.push((*at, *r));
        }
    }
    if p.car_here && p.mode != Mode::Car {
        let (f, s) = (p.car.forward(), &p.car.spec);
        for k in [-1.0f32, -0.33, 0.33, 1.0] {
            round.push((p.car.pos.as_vec3() + f * (s.half_len - s.half_wid) * k - Vec3::Y * s.cg, s.half_wid));
        }
    }
    if p.plane_here && p.mode != Mode::Plane {
        for k in [-1.3f32, -0.4, 0.5] {
            round.push((p.plane.pos.as_vec3() + p.plane.forward() * -k - Vec3::Y, 0.62));
        }
    }
    let env = Street { city: city(&col, &clim), round: &round };
    let idle = CarInput { handbrake: true, ..default() };
    match p.mode {
        Mode::Walk => {
            // 카메라가 보는 쪽이 앞
            let (s, co) = cam.yaw.sin_cos();
            let dir = Vec2::new(s, -co) * c.stick.y + Vec2::new(co, s) * c.stick.x;
            if c.stick.length() > 0.2 || c.jump {
                p.sit = false;
            }
            if c.sit && p.walker.speed() < 0.3 {
                p.sit = !p.sit;
            }
            if p.first && c.stick.length() < 0.1 && wrap(cam.yaw - p.walker.yaw).abs() > 0.9 {
                p.walker.yaw = wrap(p.walker.yaw + wrap(cam.yaw - p.walker.yaw) * (dt * 6.0).min(1.0));
            }
            let from = p.walker.travel;
            if !p.sit {
                let was = rail.ride.and_then(|r| rail.pose(r.line, r.track, r.id, r.car));
                p.walker.step(dt, &WalkInput { dir, run: c.run, jump: c.jump }, &crate::metro::Below { city: &env, rail: &rail, w: &map.0 });
                crate::metro::board(&mut rail, &mut p.walker.pos, was);
            }
            // 발소리
            p.step_t += p.walker.travel - from;
            if p.step_t > if p.walker.speed() > 2.6 { 1.15 } else { 0.72 } && p.walker.grounded {
                p.step_t = 0.0;
                p.cues.push(Cue::Step(p.walker.speed(), p.walker.surface as u8));
            }
            if p.car_here && p.car.vel.length() > 0.02 {
                p.car.step(dt, &idle, &env.city, &obs);
            }
            // 탈것 옆에 서면 알려 준다
            let w = p.walker.pos;
            let near_car = p.car_here && (p.car.pos - w).length() < 3.6;
            let near_plane = p.plane_here && (p.plane.pos - w).length() < 5.0;
            let strip = map.0.runway_at(w.x as f32, w.z as f32).is_some();
            p.near = if near_car { Some("차 타기") } else if near_plane || strip { Some("비행기 타기") } else { None };
            let door = if p.near.is_none() { crate::metro::portal(&rail, &tiles, w) } else { None };
            if let Some((say, go)) = door {
                p.near = Some(say);
                if c.enter && p.go.is_none() {
                    p.go = Some(go);
                }
            } else if c.enter && p.near.is_some() && p.go.is_none() {
                p.cues.push(Cue::Door);
                cam.glide();
                (cam.yaw, cam.pitch, cam.still) = (0.0, 0.0, 9.0);
                p.safe.clear();
                if near_car {
                    p.mode = Mode::Car;
                    cam.chase = p.car.yaw();
                } else {
                    if !near_plane {
                        // 활주로에 서서 부르면 가까운 쪽 끝을 바라보고 세워 둔다
                        let r = map.0.meta.runways.iter().min_by(|a, b| off_line(a, w).total_cmp(&off_line(b, w))).unwrap();
                        let d = Vec2::new(r.b[0] - r.a[0], r.b[1] - r.a[1]).normalize();
                        let t = (Vec2::new(w.x as f32, w.z as f32) - Vec2::from(r.a)).dot(d);
                        let l = Vec2::new(r.b[0] - r.a[0], r.b[1] - r.a[1]).length();
                        let y = if t < l * 0.5 { d } else { -d };
                        let at = Vec2::from(r.a) + d * t.clamp(20.0, l - 20.0);
                        let g = env.city.ground(at.x, at.y, w.y as f32 + 0.6);
                        p.plane = Plane::new(DVec3::new(at.x as f64, (g.y + GEAR_H - 0.03) as f64, at.y as f64), y.x.atan2(-y.y));
                        p.plane_here = true;
                    }
                    p.mode = Mode::Plane;
                    (p.throttle, p.flaps, p.pilot) = (0.0, 0.0, None);
                    cam.chase = p.plane.yaw();
                }
            }
        }
        Mode::Car => {
            p.near = None;
            let mut i = CarInput { throttle: c.throttle, brake: c.brake, steer: c.stick.x, handbrake: c.hand, shift_up: c.tab > 0, shift_down: c.tab < 0 };
            if p.assist == Assist::Real && !c.pad {
                // 자판에서는 Q/E가 변속
            } else if p.assist != Assist::Real {
                (i.shift_up, i.shift_down) = (false, false);
            }
            if let (Some(d), Some(r)) = (&mut p.driver, &p.route) {
                if c.brake > 0.3 || c.stick.x.abs() > 0.5 || c.throttle > 0.6 || d.done {
                    p.driver = None;
                } else {
                    i = d.control(dt, &p.car, r, &things, clim.clock, grip);
                    // 길이 막혀 못 가면 잠깐 어두워졌다가 조금 앞에서 이어 간다
                    if let (Some(q), true) = (d.rescue, p.go.is_none()) {
                        p.go = Some(Go::Place { x: q[0] as f64, z: q[1] as f64, yaw: Some(q[2]), mode: Mode::Car });
                        p.resume = true;
                    }
                }
            }
            p.car.assist = p.assist;
            let before = p.car.vel;
            p.car.step(dt, &i, &env.city, &obs);
            p.steer += (p.car.steer - p.steer) * (1.0 - (-dt * 18.0).exp());
            // 다른 차도 밀린다
            let (f, s) = (p.car.forward(), p.car.spec.clone());
            let mine: Vec<Vec3> = [-1.0f32, 0.0, 1.0].iter().map(|k| p.car.pos.as_vec3() + f * (s.half_len - s.half_wid) * *k).collect();
            for k in 0..town.traffic.list.len() {
                let v = town.traffic.list[k].clone();
                if (v.pos - me).length_squared() > 12.0 * 12.0 || (v.pos.y - me.y).abs() > 3.0 {
                    continue;
                }
                let mut hit: Option<(f32, Vec3, Vec3)> = None;
                for (at, r) in v.circles() {
                    for m in &mine {
                        let d = (at - *m).with_y(0.0);
                        let l = d.length().max(0.01);
                        let pen = r + s.half_wid + 0.03 - l;
                        if pen > 0.0 && hit.is_none_or(|h| pen > h.0) {
                            hit = Some((pen, d / l, at));
                        }
                    }
                }
                if let Some((pen, n, at)) = hit {
                    let rel = (before - v.vel()).dot(n).max(0.0);
                    let share = s.mass / (s.mass + v.kind.mass());
                    town.traffic.hit(k, n * pen * share, n * rel * share * 1.2, at);
                }
            }
            if p.car.events.impact > 1.2 {
                p.cues.push(Cue::Bump(p.car.events.impact));
                p.shake = p.shake.max((p.car.events.impact / 12.0).min(1.0));
                if p.car.events.impact > 4.0 {
                    p.driver = None;
                }
            }
            if p.car.events.drowned && p.go.is_none() {
                p.go = Some(Go::Back);
            }
            if c.reset && p.go.is_none() {
                p.go = Some(Go::Back);
                p.safe.insert(0, (p.car.pos, p.car.yaw()));
            }
            p.safe_t += dt;
            if p.safe_t > 1.0 && p.car.up().y > 0.9 && p.car.wheels.iter().all(|w| w.contact) && !p.car.events.drowned && p.car.wet_time == 0.0 {
                p.safe_t = 0.0;
                p.safe.push((p.car.pos, p.car.yaw()));
                if p.safe.len() > 3 {
                    p.safe.remove(0);
                }
            }
            if c.enter && p.car.speed().abs() < 3.0 && p.go.is_none() {
                // 왼쪽 문으로 내린다. 막혀 있으면 오른쪽
                let l = -p.car.right();
                let out = |s: f32| p.car.pos.as_vec3() + l * s * 1.75 - Vec3::Y * p.car.spec.cg;
                let free = |v: Vec3| env.push_out(v.x, v.z, v.y + 0.2, 1.6, 0.3).is_none();
                let at = if free(out(1.0)) { out(1.0) } else { out(-1.0) };
                let g = env.ground(at.x, at.z, at.y + 0.6);
                p.walker = Walker::new(DVec3::new(at.x as f64, g.y as f64, at.z as f64), p.car.yaw());
                p.mode = Mode::Walk;
                p.driver = None;
                p.cues.push(Cue::Door);
                cam.glide();
                (cam.yaw, cam.pitch) = (p.walker.yaw, -0.1);
            }
        }
        Mode::Plane => {
            p.near = None;
            let on = p.plane.on_ground;
            if c.up || c.down {
                p.throttle = (p.throttle + dt * 0.55 * (c.up as i32 as f32 * if c.pad { c.throttle } else { 1.0 } - c.down as i32 as f32 * if c.pad { c.brake } else { 1.0 })).clamp(0.0, 1.0);
            }
            if c.flaps {
                p.flaps = if p.flaps > 0.9 { 0.0 } else { p.flaps + 0.5 };
                p.cues.push(Cue::Click);
            }
            let sgn = -1.0;
            let brake = if on && (c.down || (!c.pad && c.hand)) && p.throttle < 0.05 { 1.0 } else if c.hand && on { 1.0 } else { 0.0 };
            let mut i = PlaneInput { pitch: c.stick.y * sgn, roll: c.stick.x, yaw: c.yaw + if on { c.stick.x } else { 0.0 }, throttle: p.throttle, flaps: p.flaps, brake };
            if let Some(a) = &mut p.pilot {
                if c.stick.length() > 0.45 {
                    p.pilot = None;
                } else {
                    let floor = terrain_floor(&map.0, p.plane.pos, p.plane.yaw());
                    i = a.control(&p.plane, floor);
                    (p.throttle, p.flaps) = (i.throttle, i.flaps);
                    if a.phase == Phase::Done {
                        p.pilot = None;
                        p.throttle = 0.0;
                    }
                }
            }
            p.plane.assist = p.assist;
            p.air_time = p.plane.airborne_time;
            // 착륙할 만한 활주로를 스스로 골라 둔다
            let at = p.plane.pos;
            if !on && p.pilot.is_none() {
                p.plane.guide = map.0.meta.runways.iter().filter(|r| off_line(r, at) < 1.0e9).filter_map(|r| {
                    let g = Glide::of(&p.plane, r)?;
                    (g.dist > -200.0 && g.dist < 9000.0 && g.angle.abs() < 0.7 && g.off.abs() < 300.0 + g.dist * 0.35).then_some((g.dist.abs() + g.off.abs() * 3.0, r))
                }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1.clone());
            }
            p.plane.step(dt, &i, &env.city);
            if let Some(v) = p.plane.events.touchdown {
                p.cues.push(Cue::Touch(v));
                p.shake = p.shake.max((v / 5.0).clamp(0.08, 0.7));
            }
            let nose = (at.as_vec3() + p.plane.vel * dt).with_y(0.0);
            let bang = town.solid.iter().any(|(q, r)| (q.with_y(0.0) - nose).length() < r + 1.2 && (q.y - at.y as f32).abs() < 4.0) && p.plane.vel.length() > 3.0;
            if (p.plane.events.crash || bang) && p.go.is_none() {
                p.cues.push(Cue::Crash);
                p.shake = 1.0;
                p.veil = 1.0;
                p.go = Some(Go::Back);
                // 부딪히기 몇 초 전 자리로
                if p.safe.is_empty() {
                    let (f, h) = (p.plane.forward(), DVec3::Y * 160.0);
                    p.safe.push((p.plane.pos - (f * 500.0).as_dvec3() + h, p.plane.yaw()));
                }
            }
            p.safe_t += dt;
            if p.safe_t > 1.5 && p.plane.agl > 45.0 && !p.plane.stall {
                p.safe_t = 0.0;
                p.safe.push((p.plane.pos, p.plane.yaw()));
                if p.safe.len() > 6 {
                    p.safe.remove(0);
                }
            }
            if c.reset && p.go.is_none() {
                p.go = Some(Go::Back);
            }
            if c.enter && on && p.plane.vel.length() < 4.0 && p.go.is_none() {
                let l = -p.plane.right();
                let at = p.plane.pos.as_vec3() + l * 1.7 + p.plane.forward() * -0.2 - Vec3::Y;
                let g = env.city.ground(at.x, at.z, at.y + 0.6);
                p.walker = Walker::new(DVec3::new(at.x as f64, g.y as f64, at.z as f64), p.plane.yaw());
                p.plane.vel = Vec3::ZERO;
                p.throttle = 0.0;
                p.mode = Mode::Walk;
                p.cues.push(Cue::Door);
                cam.glide();
                (cam.yaw, cam.pitch) = (p.walker.yaw, -0.1);
            }
        }
    }
    if c.lights && p.mode != Mode::Walk {
        p.lights = Some(!p.lit(&st));
        p.cues.push(Cue::Click);
    }
    if c.blink != 0 {
        p.blink = if p.blink == c.blink { 0 } else { c.blink };
    }
    p.horn = c.horn && p.mode == Mode::Car;
    if c.view && p.go.is_none() {
        p.first = !p.first;
    }
    p.shake *= (-dt * 3.4).exp();
    // 길 안내: 지금까지 온 거리
    if p.route.is_some() {
        let v = p.pos();
        let r = p.route.as_ref().unwrap();
        let (s, d) = r.project([v.x as f32, v.z as f32], (p.route_s - 60.0).max(0.0), p.route_s + 400.0);
        let end = r.length();
        p.route_s = s;
        if end - s < 14.0 || (d > 260.0 && p.mode != Mode::Plane) {
            if end - s < 14.0 {
                p.cues.push(Cue::Ok);
            }
            p.route = None;
            p.driver = None;
        }
    }
    let _ = (&tiles, &people);
}
fn off_line(r: &Runway, w: DVec3) -> f32 {
    let (c, _) = seoul_world::util::closest(r.a, r.b, [w.x as f32, w.z as f32]);
    (c[0] - w.x as f32).hypot(c[1] - w.z as f32)
}

/// 건물이나 땅에 가리지 않게 카메라를 당긴다.
fn clear(col: &dyn Env, from: DVec3, dir: Vec3, dist: f32) -> f32 {
    let n = (dist / 0.35).ceil() as i32;
    for i in 1..=n {
        let t = dist * i as f32 / n as f32;
        let q = from + (dir * t).as_dvec3();
        let (x, y, z) = (q.x as f32, q.y as f32, q.z as f32);
        let g = col.ground(x, z, y + 0.1);
        if col.push_out(x, z, y - 0.1, 0.2, 0.22).is_some() || (y < g.y + 0.22) {
            return (t - 0.4).max(0.35);
        }
    }
    dist
}

fn camera(time: Res<Time>, real: Res<Time<Real>>, c: Res<Ctl>, col: Res<Col>, rail: Res<crate::metro::Rail>, map: Res<Map>, mut p: ResMut<Player>, mut cam: ResMut<CamState>, mut eye: ResMut<Eye>) {
    let dt = time.delta_secs().min(0.05);
    let cam = &mut *cam;
    let city = CityEnv { col: &col.0, grip: 1.0, wind: Vec3::ZERO };
    let env = crate::metro::Below { city: &city, rail: &rail, w: &map.0 };
    let look = c.look;
    cam.still = if look.length() > 0.0005 { 0.0 } else { cam.still + dt };
    cam.view = (cam.view + real.delta_secs().min(0.05) * if p.first && !cam.dress { 1.0 } else { -1.0 } / 0.26).clamp(0.0, 1.0);
    let t = cam.view * cam.view * (3.0 - 2.0 * cam.view);
    let (mut third, first): ((DVec3, Quat, f32), (DVec3, Quat, f32));
    match p.mode {
        Mode::Walk => {
            cam.yaw = wrap(cam.yaw + look.x);
            cam.pitch = (cam.pitch - look.y).clamp(-1.25, 1.2);
            let rot = Quat::from_euler(EulerRot::YXZ, -cam.yaw, cam.pitch, 0.0);
            let feet = p.walker.pos;
            let h: f32 = if p.sit { 0.85 } else { 1.58 };
            let pivot = feet + DVec3::Y * h as f64;
            let side = rot * Vec3::X;
            let s = clear(&env, pivot, side, 0.46);
            let base = pivot + (side * s.min(0.46)).as_dvec3();
            let want = (2.9 + p.walker.speed() * 0.12 - cam.wide).clamp(1.4, 6.0);
            let free = clear(&env, base, rot * Vec3::Z, want);
            cam.dist = if free < cam.dist { free } else { cam.dist + (free - cam.dist) * (1.0 - (-dt * 5.0).exp()) };
            third = (base + (rot * Vec3::Z * cam.dist).as_dvec3() + DVec3::Y * 0.12, rot, 58.0);
            cam.turn = (cam.turn + real.delta_secs().min(0.05) * if cam.dress { 2.6 } else { -2.6 }).clamp(0.0, 1.0);
            if cam.turn > 0.0 {
                let k = cam.turn * cam.turn * (3.0 - 2.0 * cam.turn);
                let a = p.walker.yaw + std::f32::consts::PI * k + (1.0 - k) * wrap(cam.yaw - p.walker.yaw) + 0.30 * k;
                let r = Quat::from_euler(EulerRot::YXZ, -a, cam.pitch * (1.0 - k) - 0.05 * k, 0.0);
                let far = clear(&env, pivot, r * Vec3::Z, 3.3 * k + cam.dist * (1.0 - k));
                third = (pivot - DVec3::Y * (0.52 * k) as f64 + (r * Vec3::Z * far - r * Vec3::X * (0.62 * k - 0.46 * (1.0 - k))).as_dvec3(), r, 58.0 - 12.0 * k);
            }
            // 걸음마다 살짝 흔들리는 눈높이
            let sp = (p.walker.speed() / 1.7).min(1.6);
            cam.bob += (sp - cam.bob) * (1.0 - (-dt * 8.0).exp());
            let ph = p.gait.phase * std::f32::consts::TAU * 2.0;
            let bob = if cam.noshake { 0.0 } else { cam.bob };
            let up = Vec3::Y * (h + 0.05 + ph.sin() * 0.016 * bob) + side * ((ph * 0.5).sin() * 0.010 * bob);
            let f = Vec3::new(cam.yaw.sin(), 0.0, -cam.yaw.cos());
            first = (feet + (up + f * 0.10).as_dvec3(), rot, 72.0);
        }
        Mode::Car | Mode::Plane => {
            let car = p.mode == Mode::Car;
            let (pos, q) = if car { p.car.shown() } else { p.plane.shown() };
            let v = p.vel();
            let sp = v.length();
            cam.yaw = wrap(cam.yaw + look.x);
            cam.pitch = (cam.pitch - look.y).clamp(-1.2, 1.1);
            // 손을 떼면 천천히 앞을 본다
            if cam.still > if p.first { 2.5 } else { 1.6 } && (sp > 2.0 || cam.still > 5.0) {
                let k = 1.0 - (-dt * 2.4).exp();
                cam.yaw -= cam.yaw * k;
                cam.pitch -= cam.pitch * k;
            }
            let f = q * Vec3::NEG_Z;
            let head = seoul_sim::heading(f);
            let track = if sp > 6.0 && v.dot(f) > 0.0 { seoul_sim::heading(v) } else { head };
            let goal = wrap(head + wrap(track - head) * 0.35);
            cam.chase = wrap(cam.chase + wrap(goal - cam.chase) * (1.0 - (-dt * if car { 5.5 } else { 3.2 }).exp()));
            let (dist, up, fov) = if car { (6.7 + (sp * 0.050).min(2.6), 0.74, 57.0 + (sp * 0.32).min(17.0)) } else { (11.5 + (sp * 0.03).min(2.5), 1.9, 60.0 + (sp * 0.10).min(9.0)) };
            let tip = if car { f.y.asin() * 0.75 } else { f.y.clamp(-0.9, 0.9).asin() * 0.8 };
            let lift = if car { -0.17 } else { -0.13 };
            let rot = Quat::from_euler(EulerRot::YXZ, -(cam.chase + cam.yaw), (tip + lift + cam.pitch).clamp(-1.35, 1.2), 0.0);
            let pivot = pos + DVec3::Y * up;
            let want = (dist - cam.wide * 1.5).clamp(3.5, 22.0);
            let free = clear(&env, pivot, rot * Vec3::Z, want);
            cam.dist = if free < cam.dist { free } else { cam.dist + (free - cam.dist) * (1.0 - (-dt * 4.0).exp()) };
            third = (pivot + (rot * Vec3::Z * cam.dist).as_dvec3(), rot, fov);
            let cb = cabin(p.mode, p.kind);
            let turn = Quat::from_euler(EulerRot::YXZ, -cam.yaw.clamp(-2.3, 2.3), (cam.pitch - if car { 0.09 } else { 0.12 }).clamp(-0.82, 0.9), 0.0);
            let lean = Vec3::new(cam.yaw.sin() * 0.10, 0.0, 0.0);
            first = (pos + (q * (cb.eye + lean)).as_dvec3(), q * turn, 66.0 + if car { (sp * 0.12).min(6.0) } else { 0.0 });
        }
    }
    cam.wide = (cam.wide + c.zoom * 0.35).clamp(-3.0, 1.4);
    let mut pos = third.0.lerp(first.0, t as f64);
    let mut rot = third.1.slerp(first.1, t);
    let mut fov = third.2 + (first.2 - third.2) * t;
    if let Some((a, b, f)) = cam.from {
        cam.blend += dt / 0.55;
        let k = cam.blend.clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        pos = a.lerp(pos, k as f64);
        rot = b.slerp(rot, k);
        fov = f + (fov - f) * k;
        if cam.blend >= 1.0 {
            cam.from = None;
        }
    }
    if p.shake > 0.01 && !cam.noshake {
        let w = time.elapsed_secs() * 31.0;
        let a = p.shake * 0.05;
        rot *= Quat::from_euler(EulerRot::YXZ, (w * 1.3).sin() * a, (w * 1.7 + 1.0).sin() * a, (w * 1.1 + 2.0).sin() * a * 0.7);
    }
    (cam.pos, cam.rot, cam.fov) = (pos, rot, fov);
    p.inside = if p.mode == Mode::Walk { 0.0 } else { t };
    *eye = Eye { pos, vel: if p.mode == Mode::Plane { p.plane.vel } else { p.vel() } };
}

/// 내 몸과 탈것을 화면에 맞춘다.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn dress_up(mut commands: Commands, mut plain: ResMut<Assets<StandardMaterial>>, time: Res<Time>, o: Res<Origin>, models: Res<Models>, people: Res<People>, clim: Res<Climate>, mut st: ResMut<WorldState>, mut p: ResMut<Player>, cam: Res<CamState>, mut mine: ResMut<Mine>, mut body: Query<(&mut Body, &mut Visibility), With<Me>>, mut tf: Query<(&mut Transform, &mut Visibility), (Without<Me>, Without<Bit>)>, mut bits: Query<(&Bit, &mut Transform, &mut MeshTag, &ChildOf), (Without<Me>, Without<Body>)>, mut beams: Query<(&Beam, &mut SpotLight)>) {
    let dt = time.delta_secs();
    let p = &mut *p;
    if mine.kind != p.kind {
        mine.kind = p.kind;
        build_car(&mut commands, &models, &mut plain, &mine.mirror, mine.car, p.kind);
    }
    let lit = p.lit(&st);
    let vis = |b: bool| if b { Visibility::Visible } else { Visibility::Hidden };
    let near = |q: DVec3| (q - cam.pos).length() < 900.0;
    let (cp, cq) = p.car.shown();
    let (pp, pq) = p.plane.shown();
    if let Ok((mut t, mut v)) = tf.get_mut(mine.car) {
        *t = Transform::from_translation(o.local(cp)).with_rotation(cq);
        v.set_if_neq(vis(p.car_here && near(cp)));
    }
    if let Ok((mut t, mut v)) = tf.get_mut(mine.plane) {
        *t = Transform::from_translation(o.local(pp)).with_rotation(pq);
        v.set_if_neq(vis(p.plane_here && near(pp)));
    }
    let look = Look { off: false, paint: PAINTS[p.kind], low: lit, brake: p.mode == Mode::Car && p.car.wheels[0].contact && (p.car.throttle_out <= 0.0 && p.car.speed() > 0.5 && p.driver.is_some() || p.car.vel.dot(p.car.forward()) > 0.3 && braking(p)), left: p.blink == -1, right: p.blink == 1, sign: p.kind == 2 && p.mode != Mode::Car, blue: false, cab: p.kind == 2, id: 77 };
    for (b, mut t, mut tag, parent) in &mut bits {
        if parent.parent() == mine.car {
            tag.set_if_neq(MeshTag::new(look.tag()));
        }
        match b {
            Bit::Under => {
                // 바퀴가 떠 있으면 그늘도 멀어지며 사라진다
                let c = &p.car;
                t.translation.y = (0..4).map(|i| c.hub(i).y).sum::<f32>() * 0.25 - c.spec.radius + if c.wheels.iter().any(|w| w.contact) { 0.035 } else { 60.0 };
            }
            Bit::Wheel(i) => {
                let w = &p.car.wheels[*i];
                let turn = if *i < 2 { p.car.steer } else { 0.0 };
                let left = i % 2 == 0;
                t.translation = p.car.hub(*i);
                // 바퀴 모형의 바깥은 +x. 왼쪽은 반 바퀴 돌려 끼운다
                t.rotation = Quat::from_rotation_y(-turn) * Quat::from_rotation_x(-w.angle) * if left { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
            }
            Bit::Caliper(i) => {
                let turn = if *i < 2 { p.car.steer } else { 0.0 };
                t.translation = p.car.hub(*i);
                t.rotation = Quat::from_rotation_y(-turn) * if i % 2 == 0 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
            }
            Bit::Steering => {
                let c = cabin(Mode::Car, p.kind);
                t.translation = c.wheel;
                t.rotation = Quat::from_rotation_x(-c.tilt) * Quat::from_rotation_z(-p.steer * 5.0);
            }
            // 천천히 돌 때는 날개가, 빨리 돌 때는 흐릿한 원판이 보인다
            Bit::Prop => {
                t.rotation = Quat::from_rotation_z(-p.plane.prop);
                t.scale = Vec3::splat(if p.plane.rpm > 700.0 { 0.0 } else { 1.0 });
            }
            Bit::Disc => t.scale = Vec3::splat(if p.plane.rpm > 700.0 { 1.0 } else { 0.0 }),
            Bit::Yoke => {
                t.rotation = Quat::from_rotation_z(-p.plane.surfaces.y * 2.2);
                t.translation.z = -0.41 + p.plane.surfaces.x * 0.12;
            }
            // 스로틀은 밀수록 들어가고 플랩 손잡이는 내릴수록 내려간다
            Bit::Throttle => t.translation = Vec3::new(0.022, -0.128, -0.665 + 0.062 * (1.0 - p.throttle)),
            Bit::Flap => t.translation = Vec3::new(0.168, -0.074 - 0.066 * p.flaps, -0.6615),
            _ => {}
        }
    }
    for (b, mut l) in &mut beams {
        let on = lit && if b.0 == 1.0 { p.car_here && p.mode == Mode::Car } else { p.mode == Mode::Plane };
        let v = if on { 150_000.0 * if b.0 == 1.0 { 1.0 } else { 3.0 } } else { 0.0 };
        if l.intensity != v {
            l.intensity = v;
        }
    }
    // 계기판
    let (v, y) = (p.vel(), p.yaw().to_degrees().rem_euclid(360.0));
    st.dash = match p.mode {
        Mode::Plane => [p.plane.airspeed, p.plane.rpm / 2700.0, 0.0, y, p.plane.pitch(), p.plane.bank(), p.plane.pos.y as f32, v.y],
        _ => [p.car.speed().abs() * 3.6, p.car.rpm / p.car.spec.redline, p.car.gear as f32, y, 0.0, 0.0, 0.0, 0.0],
    };
    // 몸
    let Ok((mut b, mut bv)) = body.single_mut() else { return };
    let who = p.who.min(people.who.len() - 1);
    let f = people.who[who].female;
    let now = clim.clock as f32;
    b.who = who;
    let rain = clim.now[2] > 0.3;
    let head = p.first && cam.view > 0.55;
    let cold = clim.season == 3 || clim.now[3] > 0.5;
    // 반바지 차림은 봄가을에도 겉옷을 걸친다
    let cool = clim.season % 2 == 0 && matches!(who, 3 | 7);
    b.wear = Wear { coat: (cold || cool) && p.mode == Mode::Walk && !head, mask: clim.now[0] > 18.0 && !rain && clim.now[3] < 0.3, headless: head, grip: p.mode != Mode::Walk, tag: if st.under > 0.5 && p.mode == Mode::Walk { 1 << 31 } else { 0 }, lod: 0 };
    let mut held = false;
    match p.mode {
        Mode::Walk => {
            let w = &p.walker;
            let ds = w.speed() * dt;
            if p.sit {
                b.bones = sit_down(&people, who, now);
            } else {
                let mut pose = p.gait.step(dt, w.speed(), ds, &people, f, now, "idle");
                if !w.grounded {
                    pose = p.gait_air(&people, f, pose);
                }
                if rain && st.under < 0.5 {
                    hold_umbrella(&people, f, &mut pose, now);
                    held = true;
                }
                b.bones = people.solve(who, &pose);
            }
            b.pos = w.pos;
            b.rot = Quat::from_rotation_y(-w.yaw);
        }
        m => {
            let c = cabin(m, p.kind);
            let (at, q) = if m == Mode::Car { (cp, cq) } else { (pp, pq) };
            // 손은 핸들과 함께 돌다가, 많이 돌리면 테를 따라 미끄러진다
            let turn = if m == Mode::Car { 1.25 * (p.steer * 5.0 / 1.25).tanh() } else { (p.plane.surfaces.y * 2.2).clamp(-0.9, 0.9) };
            let tilt = Quat::from_rotation_x(-c.tilt);
            let grip = |s: f32| {
                let lift = if m == Mode::Car { 0.30 } else { 0.40 };
                let a = if s < 0.0 { std::f32::consts::PI - lift } else { lift } - turn;
                let r = if m == Mode::Car { 0.1845 } else { 0.143 };
                let out = Vec3::new(a.cos(), a.sin(), 0.0);
                let at = c.wheel + tilt * (out * r) + if m == Mode::Plane { Vec3::new(0.0, 0.0, p.plane.surfaces.x * 0.12) } else { Vec3::ZERO };
                Hold(at, tilt * Vec3::new(-out.y * s, out.x * s, 0.0), tilt * (-out * 0.95 - Vec3::Z * 0.30))
            };
            b.bones = drive_pose(&people, who, 0.02, c.seat, c.lean, [grip(-1.0), grip(1.0)], c.feet);
            b.pos = at;
            b.rot = q;
        }
    }
    // 카메라가 몸속으로 들어오면 몸을 감춘다
    let gap = cam.pos - b.pos;
    let clash = p.mode == Mode::Walk && cam.view < 0.05 && gap.x.hypot(gap.z) < 0.45 && (0.0..2.2).contains(&gap.y);
    bv.set_if_neq(vis(!p.ghost && !clash));
    if let Ok((mut t, mut v)) = tf.get_mut(mine.umbrella) {
        v.set_if_neq(vis(held && !p.ghost));
        if held {
            *t = Transform::from_translation(o.local(b.pos)).with_rotation(b.rot) * umbrella_at(&b.bones);
        }
    }
}
fn braking(p: &Player) -> bool {
    p.car.brake_lamp
}
impl Player {
    fn gait_air(&self, people: &People, f: bool, pose: Pose) -> Pose {
        pose.mix(&people.clip(f, "run").at(0.18), 0.75)
    }
}
/// 운전석에 앉아 있을 때만 거울에 뒤쪽을 비춘다.
fn mirrors(o: Res<Origin>, p: Res<Player>, mut n: Local<u32>, mut cam: Query<(&mut Transform, &mut Camera), With<RearCam>>, mut glass: Query<&mut Visibility, With<Glassy>>, eye: Query<&Camera, (With<Cam>, Without<RearCam>)>) {
    let on = p.mode == Mode::Car && p.inside > 0.5 && !p.ghost && eye.single().is_ok_and(|c| c.is_active);
    *n = if on { *n + 1 } else { 0 };
    for (mut t, mut c) in &mut cam {
        // 한 프레임 걸러 그려 짐을 던다
        let now = on && *n % 2 == 1;
        if c.is_active != now {
            c.is_active = now;
        }
        if on {
            let (pos, q) = p.car.shown();
            t.translation = o.local(pos) + q * Vec3::new(0.0, 0.62, p.car.spec.half_len + 0.1);
            t.rotation = q * Quat::from_euler(EulerRot::YXZ, std::f32::consts::PI, -0.02, 0.0);
        }
    }
    for mut v in &mut glass {
        v.set_if_neq(if *n > 2 { Visibility::Inherited } else { Visibility::Hidden });
    }
}
fn show(o: Res<Origin>, cam: Res<CamState>, mut q: Query<(&mut Transform, &mut Projection), With<Cam>>) {
    for (mut t, mut pr) in &mut q {
        t.translation = o.local(cam.pos);
        t.rotation = cam.rot;
        if let Projection::Perspective(p) = &mut *pr {
            // 넓은 화면에서도 세로 시야를 지킨다
            p.fov = (cam.fov.to_radians() * 0.5).tan().atan() * 2.0 * 0.80;
        }
    }
}
