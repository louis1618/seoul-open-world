//! 해와 달, 대기, 날씨, 계절, 노출.
use crate::{clouds::{Cloud, Seats}, gfx::*};
use bevy::{
    camera::{Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    light::{Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, DirectionalLightShadowMap, FogVolume, ShadowFilteringMethod, SunDisk, VolumetricLight, atmosphere::*},
    pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Weather {
    #[default]
    Clear,
    Dust,
    Rain,
    Snow,
    Cloudy,
}
impl Weather {
    pub const ALL: [Weather; 5] = [Weather::Clear, Weather::Cloudy, Weather::Dust, Weather::Rain, Weather::Snow];
    pub fn name(self) -> &'static str {
        ["맑음", "미세먼지", "장마", "눈", "흐림"][self as usize]
    }
    /// 목표값: 안개, 구름, 비, 눈
    fn target(self) -> [f32; 4] {
        match self {
            Weather::Clear => [2.7, 0.30, 0.0, 0.0],
            Weather::Cloudy => [5.0, 0.86, 0.0, 0.0],
            Weather::Dust => [34.0, 0.10, 0.0, 0.0],
            Weather::Rain => [22.0, 1.0, 1.0, 0.0],
            Weather::Snow => [26.0, 1.0, 0.0, 1.0],
        }
    }
}
pub const SEASONS: [&str; 4] = ["봄", "여름", "가을", "겨울"];

#[derive(Resource, Clone, Debug)]
pub struct Climate {
    /// 0~24시
    pub hour: f32,
    /// 게임 속 하루가 흐르는 빠르기 (현실 1초당 게임 초)
    pub flow: f32,
    pub season: usize,
    pub weather: Weather,
    /// 현재 값: 안개, 구름, 비, 눈
    pub now: [f32; 4],
    pub wet: f32,
    pub snow: f32,
    /// 해 높이의 사인값
    pub sun: f32,
    pub clock: f64,
}
impl Default for Climate {
    fn default() -> Self {
        Climate { hour: 16.6, flow: 30.0, season: 2, weather: Weather::Clear, now: Weather::Clear.target(), wet: 0.0, snow: 0.0, sun: 0.5, clock: 0.0 }
    }
}
impl Climate {
    /// 구름까지 셈한 해 높이(사인): 흐린 저녁에는 불이 일찍 켜진다
    fn gloom(&self) -> f32 {
        self.sun - 0.045 * ((self.now[1] - 0.35) / 0.65).clamp(0.0, 1.0)
    }
    /// 날씨가 바뀌는 과정을 건너뛰고 바로 적용한다.
    pub fn settle(&mut self) {
        self.now = self.weather.target();
        self.wet = self.now[2];
        self.snow = self.now[3];
    }
    /// 노면 접지 배수
    pub fn grip(&self) -> f32 {
        1.0 - 0.28 * self.wet - 0.62 * self.snow
    }
    pub fn wind(&self) -> Vec3 {
        let k = [1.2, 0.8, 4.2, 2.6, 2.2][self.weather as usize];
        let g = 1.0 + 0.35 * ((self.clock * 0.31).sin() + 0.5 * (self.clock * 0.83).sin()) as f32;
        Vec3::new(0.86, 0.0, 0.51) * k * g
    }
    /// 해가 있는 방향
    pub fn sun_dir(&self) -> Vec3 {
        let dec = [9.0f32, 22.0, -12.0, -22.0][self.season].to_radians();
        let lat = 37.55f32.to_radians();
        let ha = ((self.hour - 12.5) * 15.0).to_radians();
        let el = lat.sin() * dec.sin() + lat.cos() * dec.cos() * ha.cos();
        let east = -dec.cos() * ha.sin();
        let north = lat.cos() * dec.sin() - lat.sin() * dec.cos() * ha.cos();
        Vec3::new(east, el, -north).normalize()
    }
}

#[derive(Component)]
pub struct Sun;
#[derive(Resource)]
struct Air {
    medium: Handle<ScatteringMedium>,
    haze: f32,
    shut: f32,
}
/// 낮(1)~밤(0) 사이를 셰이더와 게임이 함께 쓴다.
/// 사진기의 자동 흰색 맞춤: 해가 높을 때는 흰 벽이 희게 보이고, 해가 낮아질수록 노란빛을 그대로 둔다.
fn white_balance(sun: f32, much: f32, open: f32) -> (f32, f32) {
    let m = air_mass(sun.max(0.0) + 0.02);
    let f = |tau: f32, sky: f32| (-tau * m).exp() * 0.82 + sky * 0.18;
    let (r, g, b) = (f(0.055, 0.60), f(0.130, 0.80), f(0.275, 1.18));
    let (x, y, z) = (0.4124 * r + 0.3576 * g + 0.1805 * b, 0.2126 * r + 0.7152 * g + 0.0722 * b, 0.0193 * r + 0.1192 * g + 0.9505 * b);
    let k = much * (0.10 * smooth(-0.02, 0.05, sun) + 0.98 * smooth(0.06, 0.42, sun)) / (x + y + z);
    let k0 = k * (x + y + z);
    // 해가 막 진 뒤의 하늘은 보랏빛이 지나치다. 사진기처럼 자주색을 덜어 낸다
    let after = open * smooth(-0.20, -0.09, sun) * smooth(0.05, -0.02, sun);
    (0.31272 * k0 - x * k - 0.006 * after, y * k - 0.32903 * k0 - 0.019 * after)
}
/// 필름의 색 곡선. 엔진의 색 표 한 칸을 우리 것으로 바꿔 끼운다: ACES를 바탕으로, 흰 것은 희게 하늘과 잎은 맑게.
/// 곡선은 같은 자리에서 찍은 서울 사진의 밝기 분포에 맞췄다.
fn film(luts: Res<bevy::core_pipeline::tonemapping::TonemappingLuts>, mut images: ResMut<Assets<Image>>) {
    use bevy::render::render_resource::*;
    if std::env::var("SEOUL_TM").is_ok() {
        return;
    }
    const N: usize = 48;
    let odt = |v: f32| (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081);
    let enc = |v: f32| if v < 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    let dec = |v: f32| if v < 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    let pts = [(0.0, 0.0), (40.0, 38.0), (80.0, 78.0), (128.0, 131.0), (170.0, 188.0), (205.0, 229.0), (235.0, 249.0), (255.0, 255.0)];
    let curve = |y: f32| {
        let y = y * 255.0;
        let w = pts.windows(2).find(|w| y <= w[1].0).unwrap_or(&pts[6..8]);
        (w[0].1 + (w[1].1 - w[0].1) * (y - w[0].0) / (w[1].0 - w[0].0)) / 255.0
    };
    let mut data = Vec::with_capacity(N * N * N * 8);
    for i in 0..N * N * N {
        let at = |k: usize| {
            let t = (k % N) as f32 / (N - 1) as f32;
            (t / (1.0 - t).max(1e-3)).min(1000.0)
        };
        let c = Vec3::new(at(i), at(i / N), at(i / N / N));
        let a = Vec3::new(c.dot(Vec3::new(0.59719, 0.35458, 0.04823)), c.dot(Vec3::new(0.07600, 0.90834, 0.01566)), c.dot(Vec3::new(0.02840, 0.13383, 0.83777)));
        let a = Vec3::new(odt(a.x), odt(a.y), odt(a.z));
        let a = Vec3::new(a.dot(Vec3::new(1.60475, -0.53108, -0.07367)), a.dot(Vec3::new(-0.10208, 1.10813, -0.00605)), a.dot(Vec3::new(-0.00327, -0.07276, 1.07602))).clamp(Vec3::ZERO, Vec3::ONE);
        let e = Vec3::new(enc(a.x), enc(a.y), enc(a.z));
        let y = e.dot(Vec3::new(0.30, 0.59, 0.11)).clamp(0.0, 1.0);
        let y2 = curve(y);
        let v = e * (y2 / y.max(1e-4));
        // 어두운 곳의 색은 그대로 두고 중간 밝기부터 맑게
        let sat = 1.0 + 0.14 * smooth(0.10, 0.35, y);
        let v = (Vec3::splat(y2) + (v - y2) * sat).clamp(Vec3::ZERO, Vec3::ONE);
        for x in [dec(v.x), dec(v.y), dec(v.z), 1.0] {
            data.extend_from_slice(&half::f16::from_f32(x).to_le_bytes());
        }
    }
    let n = N as u32;
    let mut im = Image::new(Extent3d { width: n, height: n, depth_or_array_layers: n }, TextureDimension::D3, data, TextureFormat::Rgba16Float, bevy::asset::RenderAssetUsages::default());
    im.sampler = bevy::image::ImageSampler::linear();
    let _ = images.insert(luts.tony_mc_mapface.id(), im);
}
/// 햇빛이 지나는 공기의 두께(머리 위가 1). el은 해 높이의 사인. 한여름 한낮에는 더해 준 몫 때문에 1을 넘는다
fn air_mass(el: f32) -> f32 {
    let el = el.clamp(0.0, 1.0);
    1.0 / (el + 0.15 * (el.asin().to_degrees() + 3.885).powf(-1.253))
}
#[test]
fn air_mass_is_finite_at_every_height() {
    for i in -20..=120 {
        let m = air_mass(i as f32 * 0.01);
        assert!(m.is_finite() && m > 0.9 && m < 45.0, "{i} {m}");
    }
}
pub fn night_of(sun: f32) -> f32 {
    1.0 - ((sun + 0.10) / 0.16).clamp(0.0, 1.0)
}

pub struct SkyPlugin;
impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Climate>()
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .insert_resource(GlobalAmbientLight::NONE)
            .insert_resource(ClearColor(Color::BLACK))
            .init_resource::<Pupil>()
            .add_systems(Startup, (setup, film))
            .add_systems(PostStartup, curtains)
            .add_systems(Update, ((advance, adapt, light).chain(), lend_sky))
            .add_systems(PostUpdate, (follow, mist).before(TransformSystems::Propagate));
    }
}

fn medium(haze: f32, shut: f32) -> ScatteringMedium {
    // 아주 짙은 연무까지 대기 계산에 맡기면 지평선에 색 띠가 생긴다. 그 몫은 셰이더의 murk가 맡는다.
    // 구름에 덮인 날에는 공기를 비추는 햇빛이 없어, 대기 계산을 그대로 두면 먼 산이 누렇게 어두워지기만 한다 (shut)
    let k = haze.min(8.0) * (1.0 - 0.88 * shut);
    // 황사·미세먼지는 푸른빛을 더 흡수해 누렇게 보인다
    let warm = ((haze - 4.0) / 30.0).clamp(0.0, 1.0);
    ScatteringMedium::new(256, 256, [
        ScatteringTerm { absorption: Vec3::ZERO, scattering: Vec3::new(5.802e-6, 13.558e-6, 33.1e-6) * (1.0 - 0.88 * shut), falloff: Falloff::Exponential { scale: 8.0 / 60.0 }, phase: PhaseFunction::Rayleigh },
        ScatteringTerm { absorption: Vec3::new(0.40e-6, 0.44e-6, 0.44e-6 + 0.45e-6 * warm) * k, scattering: Vec3::new(5.1e-6, 5.05e-6, 4.9e-6 - 1.6e-6 * warm) * k, falloff: Falloff::Exponential { scale: 1.5 / 60.0 }, phase: PhaseFunction::Mie { asymmetry: 0.76 } },
        ScatteringTerm { absorption: Vec3::new(0.65e-6, 1.881e-6, 0.085e-6), scattering: Vec3::ZERO, falloff: Falloff::Tent { center: 0.75, width: 0.3 }, phase: PhaseFunction::Isotropic },
    ])
}

fn setup(mut commands: Commands, mut media: ResMut<Assets<ScatteringMedium>>) {
    let h = media.add(medium(1.6, 0.0));
    commands.spawn(Atmosphere::earth(h.clone()));
    commands.insert_resource(Air { medium: h, haze: 1.6, shut: 0.0 });
    commands.spawn((
        Sun,
        DirectionalLight { shadow_maps_enabled: true, contact_shadows_enabled: true, illuminance: light_consts::lux::RAW_SUNLIGHT, shadow_depth_bias: 0.04, shadow_normal_bias: 1.6, ..default() },
        SunDisk::EARTH,
        VolumetricLight,
        // 화면에는 나오지 않고 그림자만 드리우는 물체도 비춘다 (lod.rs)
        bevy::camera::visibility::RenderLayers::from_layers(&[0, crate::lod::SHADE]),
        CascadeShadowConfigBuilder { num_cascades: 4, minimum_distance: 0.3, maximum_distance: 900.0, first_cascade_far_bound: 16.0, overlap_proportion: 0.15 }.build(),
        Transform::default(),
    ));
    commands.spawn((Mist, FogVolume { absorption: 0.0, scattering: 1.0, scattering_asymmetry: 0.62, light_intensity: 1.0, ..default() }, Transform::from_scale(MIST)));
}

/// 거리에 낀 옅은 물기와 먼지: 건물 사이로 든 햇살이 빛줄기로 보인다. 카메라를 따라다닌다.
#[derive(Component)]
struct Mist;
/// 안개 상자의 한 변(m)
const MIST: Vec3 = Vec3::new(700.0, 260.0, 700.0);
fn mist(c: Res<Climate>, cam: Query<&Transform, (With<Camera3d>, With<AtmosphereSettings>, Without<Mist>)>, mut q: Query<(&mut Transform, &mut FogVolume, &mut Visibility), With<Mist>>) {
    let Some(at) = cam.iter().next() else { return };
    for (mut t, mut f, mut v) in &mut q {
        t.translation = at.translation.with_y(MIST.y * 0.5 - 20.0);
        // 해가 낮을수록 공기가 두꺼워 빛줄기가 짙다. 하늘을 날 때와 해가 진 뒤에는 그리지 않는다
        let low = smooth(0.62, 0.10, c.sun);
        let d = (0.00008 + 0.00030 * low) * (c.now[0] / 1.6).clamp(1.0, 5.0).sqrt() * (1.0 - 0.6 * c.now[1].clamp(0.0, 1.0));
        f.density_factor = d;
        v.set_if_neq(if c.sun > -0.02 && at.translation.y < 220.0 && fx() >> 7 & 1 == 1 { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// 낮과 밤의 빛 번짐 세기. 밤에는 간판 둘레가 뽀얗게 번진다.
const BLOOM: [f32; 2] = [0.06, 0.17];
/// 카메라에 붙일 화면 효과 묶음.
pub fn view() -> impl Bundle {
    let soft = if fx() >> 4 & 1 == 0 { ShadowFilteringMethod::Hardware2x2 } else { ShadowFilteringMethod::Gaussian };
    (
        Hdr,
        Msaa::Off,
        Exposure { ev100: 13.0 },
        Tonemapping::None,
        bevy::core_pipeline::tonemapping::DebandDither::Disabled,
        soft,
        crate::upscale::low(),
        ScreenSpaceAmbientOcclusion::default(),
        // 강물이 화면의 풍경을 비추려고 읽는 그림 (water.wesl)
        bevy::pbr::ScreenSpaceTransmission { steps: 1, quality: bevy::pbr::ScreenSpaceTransmissionQuality::Low },
        AtmosphereSettings { aerial_view_lut_max_distance: 48_000.0, ..default() },
        AtmosphereEnvironmentMapLight::default(),
        AmbientLight { color: Color::srgb(1.0, 0.86, 0.68), brightness: 0.0, ..default() },
    )
}

/// 되살린 그림에 얹을 빛 번짐과 색 (upscale.rs의 둘째 카메라)
pub fn finish() -> impl Bundle {
    let f = |n: &str, d: f32| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let tm = match std::env::var("SEOUL_TM").as_deref() { Ok("agx") => Tonemapping::AgX, Ok("tony") => Tonemapping::TonyMcMapface, Ok("neutral") => Tonemapping::KhronosPbrNeutral, Ok("filmic") => Tonemapping::BlenderFilmic, Ok("aces") => Tonemapping::AcesFitted, _ if fx() >> 9 & 1 == 0 => Tonemapping::None, _ => Tonemapping::TonyMcMapface };
    (
        crate::upscale::lens(),
        tm,
        bevy::core_pipeline::tonemapping::DebandDither::Enabled,
        Bloom { intensity: BLOOM[0], ..Bloom::NATURAL },
        // 그늘의 푸른 기를 눌러 눈으로 보는 느낌에 가깝게
        ColorGrading { global: ColorGradingGlobal { post_saturation: f("SEOUL_SAT", 1.17), exposure: f("SEOUL_EV", 0.0), ..default() }, shadows: ColorGradingSection { saturation: 0.92, contrast: f("SEOUL_CON", 1.05), ..default() }, highlights: ColorGradingSection { contrast: f("SEOUL_CON", 1.05), ..default() }, midtones: ColorGradingSection { saturation: 0.97, contrast: f("SEOUL_CON", 1.05), ..default() }, ..default() },
    )
}

/// 거울용 카메라: 하늘과 노출은 같고 후처리는 하지 않는다.
pub fn rear_view() -> impl Bundle {
    (
        Hdr,
        Msaa::Off,
        Exposure { ev100: 13.0 },
        Tonemapping::None,
        bevy::core_pipeline::tonemapping::DebandDither::Disabled,
        AmbientLight { color: Color::srgb(1.0, 0.86, 0.68), brightness: 0.0, ..default() },
        bevy::camera::visibility::RenderLayers::from_layers(&[0, 5]),
    )
}
/// 거울용 카메라에 주 카메라가 받은 하늘빛을 나눠 준다. 대기 계산을 두 번 하지 않아도 되고, 서로의 계산 결과를 덮어쓰지도 않는다.
fn lend_sky(mut commands: Commands, main: Query<&EnvironmentMapLight, With<AtmosphereSettings>>, rear: Query<Entity, (With<Camera3d>, Without<AtmosphereSettings>, Without<EnvironmentMapLight>)>) {
    if let Ok(m) = main.single() {
        for e in &rear {
            commands.entity(e).insert(m.clone());
        }
    }
}

pub fn advance(time: Res<Time>, ui: Res<crate::ui::Ui>, mut c: ResMut<Climate>, mut st: ResMut<WorldState>) {
    let dt = time.delta_secs();
    c.clock += dt as f64;
    // 첫 화면에서는 시계를 세워 둔다
    if ui.screen != crate::ui::Screen::Title {
        c.hour = (c.hour + dt * c.flow / 3600.0).rem_euclid(24.0);
    }
    let t = c.weather.target();
    for i in 0..4 {
        let k = 1.0 - (-dt / 6.0).exp();
        c.now[i] += (t[i] - c.now[i]) * k;
    }
    c.wet = (c.wet + (c.now[2] - 0.25).signum() * dt / if c.now[2] > 0.25 { 14.0 } else { 90.0 }).clamp(0.0, 1.0);
    c.snow = (c.snow + (c.now[3] - 0.25).signum() * dt / if c.now[3] > 0.25 { 30.0 } else { 60.0 }).clamp(0.0, 1.0);
    c.sun = c.sun_dir().y;
    st.time = (c.clock % 3600.0) as f32;
    st.hour = c.hour;
    st.night = night_of(c.gloom());
    st.lamps = ((0.05 - c.gloom()) / 0.05).clamp(0.0, 1.0);
    st.wet = c.wet;
    st.snow = c.snow;
    st.rain = c.now[2];
    st.season = c.season as f32;
    st.signal = (c.clock / seoul_world::props::CYCLE as f64).fract() as f32;
    st.wind = c.wind().length() / 5.0;
}

/// 눈동자: 보고 있는 거리가 그늘이면 노출을 더 연다 (사진기의 자동 노출).
#[derive(Resource, Default)]
struct Pupil {
    now: f32,
    lit: [bool; 16],
    /// 나무 갓 아래로 보이는 자리
    wood: [bool; 16],
    i: usize,
    /// 밤거리의 밝기에 맞춰 조인 눈 (EV)
    lamp: f32,
}
fn adapt(time: Res<Time>, c: Res<Climate>, map: Res<crate::stream::Map>, col: Res<crate::stream::Col>, cam: Res<crate::player::CamState>, shots: Option<Res<crate::shot::Shots>>, shine: Res<crate::stream::Shine>, mut p: ResMut<Pupil>) {
    let s = c.sun_dir();
    let e = cam.pos.as_vec3();
    let agl = e.y - map.0.height(e.x, e.z);
    let on = smooth(0.02, 0.12, s.y) * smooth(140.0, 40.0, agl);
    if on > 0.0 {
        let look = cam.rot * Vec3::NEG_Z;
        let yaw = look.x.atan2(-look.z);
        for _ in 0..if shots.is_some() { 16 } else { 1 } {
            let i = p.i;
            p.i = (i + 1) % 16;
            let a = yaw + ((i * 7 % 16) as f32 / 15.0 - 0.5) * 1.3;
            let d = 3.0 + 44.0 * ((i as f32 + 0.5) / 16.0).powf(1.4);
            let (x, z) = (e.x + a.sin() * d, e.z - a.cos() * d);
            let (x, z) = if col.0.cover(x, z) & 128 != 0 { (e.x, e.z) } else { (x, z) };
            p.wood[i] = agl < 9.0 && col.0.cover(x, z) & 31 == 2;
            p.lit[i] = !p.wood[i] && !col.0.shaded([x, map.0.height(x, z) + 1.0, z], s.to_array(), 240.0);
        }
    }
    let dark = p.lit.iter().filter(|l| !**l).count() as f32 / 16.0;
    let wood = p.wood.iter().filter(|l| **l).count() as f32 / 16.0;
    let want = (0.06 + 0.72 * dark + 0.28 * wood) * on;
    let k = if shots.is_some() { 1.0 } else { 1.0 - (-time.delta_secs() / 0.8).exp() };
    p.now += (want - p.now) * k;
    // 밤: 앞쪽 40 m 땅이 받는 불빛의 평균에 맞춘다. 간판이 빽빽한 큰길에서는 조이고 어두운 골목에서는 연다
    if night_of(c.gloom()) > 0.0 {
        let look = cam.rot * Vec3::NEG_Z;
        let yaw = look.x.atan2(-look.z);
        let (mut sum, mut n) = (0.0f32, 0.0f32);
        for i in 0..32 {
            let a = yaw + ((i * 7 % 32) as f32 / 31.0 - 0.5) * 1.2;
            let d = 2.0 + 40.0 * ((i as f32 + 0.5) / 32.0).powf(1.3);
            if let Some(e) = shine.at(e.x + a.sin() * d, e.z - a.cos() * d) {
                sum += (e * 20.0 + 1.5).ln();
                n += 1.0;
            }
        }
        let mean = if n > 0.0 { (sum / n).exp() } else { 4.0 };
        // 젖은 바닥은 검어서 그만큼 다시 연다
        let want = ((mean / 6.0).log2() * 0.6 - 0.38 - 0.45 * c.wet).clamp(-1.4, 1.05) * smooth(160.0, 50.0, agl) - 0.95 * smooth(70.0, 260.0, agl);
        if shots.is_some() && (want - p.lamp).abs() > 0.02 {
            info!("밤거리 조도 {mean:.1} 노출 {want:+.2}");
        }
        p.lamp += (want - p.lamp) * k;
    }
}

#[allow(clippy::type_complexity)]
fn light(rail: Res<crate::metro::Rail>, c: Res<Climate>, pupil: Res<Pupil>, at: Res<crate::player::CamState>, mut st: ResMut<WorldState>, mut air: ResMut<Air>, mut media: ResMut<Assets<ScatteringMedium>>, mut sun: Query<(&mut DirectionalLight, &mut Transform, &mut SunDisk), With<Sun>>, mut cam: Query<(&mut Exposure, &mut AmbientLight)>, mut lens: Query<(&mut Bloom, &mut ColorGrading)>, mut haze: Query<(&Atmosphere, &mut GlobalTransform)>) {
    let d = c.sun_dir();
    // 구름층 위로 올라가면 흐린 날에도 해와 푸른 하늘이 나온다
    st.deck = crate::clouds::deck(c.now);
    // 맑은 날의 뭉게구름은 해가 지면 가라앉는다
    st.deck[2] *= 1.0 - 0.55 * night_of(c.gloom()) * (1.0 - smooth(0.45, 0.9, c.now[1]));
    st.haze = c.now[0];
    st.above = smooth(st.deck[0] + st.deck[1] * 0.55, st.deck[0] + st.deck[1] + 60.0, at.pos.y as f32);
    let shut = smooth(0.5, 0.86, c.now[1]) * (1.0 - st.above);
    if (air.haze / c.now[0]).ln().abs() > 0.06 || (air.shut - shut).abs() > 0.04 {
        (air.haze, air.shut) = (c.now[0], shut);
        if let Some(mut m) = media.get_mut(&air.medium) {
            *m = medium(air.haze, shut);
        }
    }
    let cloud = ((c.now[1] - 0.35) / 0.65).clamp(0.0, 1.0) * (1.0 - st.above);
    let night = night_of(c.gloom());
    for (mut l, mut t, mut disk) in &mut sun {
        // 해가 완전히 진 뒤에는 달이 같은 자리를 이어받는다
        let moon = d.y < -0.16;
        let dir = if moon { Vec3::new(0.45, 0.62, 0.55).normalize() } else { d };
        t.look_to(-dir, if dir.y.abs() > 0.99 { Vec3::X } else { Vec3::Y });
        l.illuminance = if moon { 1.6 * ((-0.16 - d.y) / 0.08).clamp(0.0, 1.0) * (1.0 - 0.8 * cloud) } else { light_consts::lux::RAW_SUNLIGHT * (1.0 - 0.985 * cloud) * (1.0 - 0.30 * smooth(9.0, 30.0, c.now[0])) };
        l.color = if moon { Color::srgb(0.62, 0.74, 1.0) } else { Color::WHITE };
        disk.intensity = if moon { 0.0 } else { 1.0 - cloud };
    }
    // 눈이 어둠에 적응하듯 해 높이에 맞춘 노출
    let s = d.y.asin().to_degrees();
    let pts = [(-90.0, 2.7), (-10.0, 2.8), (-6.0, 3.9), (-4.0, 5.5), (-2.0, 8.0), (2.0, 11.4), (10.0, 13.05), (30.0, 13.9), (90.0, 14.2)];
    let mut ev = pts[pts.len() - 1].1;
    // 흐린 날은 해가 낮을 때 그만큼 먼저 어두워진다
    let low = s - 5.5 * cloud * smooth(7.0, -2.0, s);
    for w in pts.windows(2) {
        if low >= w[0].0 && low <= w[1].0 {
            ev = w[0].1 + (w[1].1 - w[0].1) * (low - w[0].0) / (w[1].0 - w[0].0);
        }
    }
    ev -= cloud * 1.45 * (1.0 - night);
    // 건물 사이 그늘에서는 눈이 조금 더 열린다
    let ev = ev - pupil.now * (1.0 - night) * (1.0 - 0.65 * cloud) + pupil.lamp * night;
    // 역 안에서는 형광등 밝기에 눈이 맞춰진다
    st.under = if rail.deep { 1.0 } else { 0.0 };
    // 땅속에는 하늘의 연무가 없다
    for (a, mut t) in &mut haze {
        let k = if rail.deep { 1000.0 } else { 1.0 };
        let want = GlobalTransform::from(Transform::from_xyz(0.0, -a.inner_radius * k, 0.0).with_scale(Vec3::splat(k)));
        if *t != want {
            *t = want;
        }
    }
    let day = ev;
    let ev = ev + (7.2 - ev) * rail.under;
    // 구름이 받는 빛
    let el = (d.y + 0.03).max(0.0);
    // 먼지가 흩은 빛이 섞여, 지평선에 걸린 해도 끝없이 붉어지지는 않는다
    let mass = 11.0 * (1.0 - (-air_mass(el) / 11.0).exp());
    let tau = Vec3::new(0.055, 0.098, 0.178) + Vec3::splat(0.004 * c.now[0]);
    let vis = smooth(-0.035, 0.02, d.y);
    st.sun = Vec3::new((-tau.x * mass).exp(), (-tau.y * mass).exp(), (-tau.z * mass).exp()) * 115_000.0 * vis + Vec3::new(0.34, 0.5, 1.0) * 1.2 * night;
    // 새털구름은 8 km 위에 있어 땅의 해넘이보다 3도쯤 늦게까지 볕을 받는다
    let el = (d.y + 0.052).max(0.0);
    let mass = 0.55 * air_mass(el);
    st.high_sun = Vec3::new((-0.045 * mass).exp(), (-0.10 * mass).exp(), (-0.22 * mass).exp()) * 118_000.0 * smooth(-0.075, -0.01, d.y) + Vec3::new(0.34, 0.5, 1.0) * 1.2 * night;
    // 흐린 날과 비 오는 낮에는 사진기가 하늘이 거의 희게 될 만큼 연다 (젖은 길은 검어서 더)
    let open = 1.0 + cloud * (0.30 * (1.0 - c.now[3].clamp(0.0, 1.0)) + 0.75 * c.now[2].clamp(0.0, 1.0));
    let sky = day.exp2() * (0.36 + 0.80 * cloud) * open * (1.0 - night) + 0.10 * night;
    st.amb = Vec3::new(0.62, 0.76, 1.0).lerp(Vec3::new(0.90, 0.96, 1.0), cloud) * sky;
    st.cloud = c.now[1];
    st.high = s;
    let h = Vec2::new(d.x, d.z).normalize_or_zero() * (0.45 + 0.55 * (1.0 - el));
    let go = (c.clock % 200_000.0) as f32 * 9.0;
    st.drift = Vec4::new(-0.86 * go, -0.51 * go, h.x, h.y);
    for (mut b, mut g) in &mut lens {
        {
            // 그늘에서는 사진기처럼 흰색을 따뜻한 쪽으로 맞춘다
            // (햇빛 색이 변하는 곡선을 따라 두 축을 함께 옮겨야 자줏빛이 돌지 않는다)
            let k = 0.012 * pupil.now * (1.0 - night) * (1.0 - cloud);
            let open = 1.0 - smooth(0.4, 0.8, cloud);
            let (warm, tint) = white_balance(d.y, (1.0 - night) * open, open);
            (g.global.temperature, g.global.tint) = (k + warm, -0.85 * k + tint);
            // 맑은 낮에는 볕과 그늘의 차이를 또렷하게. 엔진의 대비(0.5에서 곧게 벌리기)는 어두운 값을 모두 0으로 잘라
            // 그늘이 새까매지므로, 필름처럼 0.4를 축으로 거듭제곱 곡선을 쓴다
            if std::env::var("SEOUL_CON").is_err() {
                let p = 1.0 + 0.20 * (1.0 - night) * (1.0 - cloud);
                let gain = 0.4f32.powf((1.0 - p) / p);
                let g = &mut *g;
                for s in [&mut g.shadows, &mut g.midtones, &mut g.highlights] {
                    (s.contrast, s.gamma, s.gain) = (1.0, 1.0 / p, gain);
                }
            }
        }
        b.intensity = if fx() >> 8 & 1 == 0 { 0.0 } else { BLOOM[0] + (BLOOM[1] - BLOOM[0]) * night };
    }
    for (mut e, mut a) in &mut cam {
        e.ev100 = ev;
        // 하늘빛만으로는 그늘이 새파래서, 햇빛이 땅과 벽에 되비친 빛을 더한다
        let clear = (d.y.max(0.0) + 0.05 * smooth(-0.07, 0.04, d.y)) * 7400.0;
        a.brightness = night * 2.6 + (1.0 - night) * (clear + (ev.exp2() * 1.65 * open - clear) * cloud);
        a.color = if night > 0.5 { Color::srgb(0.90, 0.90, 1.0) } else { Color::srgb(1.0, 0.94 + 0.04 * cloud, 0.87 + 0.11 * cloud) };
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 카메라를 따라다니는 것: 구름 천장과 비·눈의 장막.
#[derive(Component)]
enum Around {
    Cloud,
    Fall(bool),
    /// 젖은 바닥의 비침을 그리는 화면 막과, 화면을 베껴 두게 하는 빈 물 조각
    Film,
}
#[derive(Resource)]
struct Falling([Handle<Mat<Fall>>; 2], Handle<Mat<Film>>);
/// 지붕이나 터널 아래에서는 비와 눈이 보이지 않는다.
#[derive(Resource, Default)]
pub struct Sheltered(pub bool);

fn curtains(mut commands: Commands, shared: Res<Shared>, seats: Res<Seats>, mut meshes: ResMut<Assets<Mesh>>, mut clouds: ResMut<Assets<Mat<Cloud>>>, mut falls: ResMut<Assets<Mat<Fall>>>, mut films: ResMut<Assets<Mat<Film>>>, mats: Res<Mats>) {
    use bevy::{asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::{NotShadowCaster, NotShadowReceiver}, mesh::Indices};
    commands.init_resource::<Sheltered>();
    let sky = |ext| Cloud { par: shared.par.clone(), ext, vol: seats.vol.clone(), seat: seats.seat.clone() };
    let base = || StandardMaterial { alpha_mode: AlphaMode::Blend, unlit: true, double_sided: true, cull_mode: None, ..default() };
    let dome = Sphere::new(60_000.0).mesh().ico(5).unwrap();
    commands.spawn((Around::Cloud, Mesh3d(meshes.add(dome)), MeshMaterial3d(clouds.add(Mat { base: StandardMaterial { depth_bias: -1000.0, ..base() }, extension: sky(Vec4::ZERO) })), Transform::default(), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
    // 거울에만 보이는 하늘 바탕
    let dome = Sphere::new(2_400.0).mesh().ico(4).unwrap();
    commands.spawn((Around::Cloud, Mesh3d(meshes.add(dome)), MeshMaterial3d(clouds.add(Mat { base: StandardMaterial { depth_bias: -2000.0, ..base() }, extension: sky(Vec4::X) })), Transform::default(), NoFrustumCulling, NotShadowCaster, NotShadowReceiver, bevy::camera::visibility::RenderLayers::layer(5)));
    let (mut p, mut n, mut uv, mut col, mut ix) = (vec![], vec![], vec![], vec![], vec![]);
    for r in [2.6f32, 4.4, 7.2, 11.5] {
        let b = p.len() as u32;
        for i in 0..=48 {
            let u = i as f32 / 48.0;
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            for h in [-1.0f32, 1.0] {
                p.push([c * r, h * r * 1.6, s * r]);
                n.push([-c, 0.0, -s]);
                uv.push([u, h * r * 1.6]);
                col.push([r / 16.0, 0.0, 0.0, 1.0]);
            }
        }
        for i in 0..48 {
            let k = b + i * 2;
            ix.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
        }
    }
    let m = meshes.add(
        Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
            .with_inserted_indices(Indices::U32(ix)),
    );
    let mut hs = vec![];
    for snow in [false, true] {
        let h = falls.add(Mat { base: base(), extension: Fall::new(&shared, Vec4::new(snow as u8 as f32, 0.0, 0.0, 0.0)) });
        commands.spawn((Around::Fall(snow), Mesh3d(m.clone()), MeshMaterial3d(h.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
        hs.push(h);
    }
    let film = films.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Premultiplied, ..base() }, extension: Film::new(&shared, Vec4::ZERO) });
    let sheet = meshes.add(Mesh::from(Rectangle::new(2.0, 2.0)).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 4]));
    commands.spawn((Around::Film, Mesh3d(sheet.clone()), MeshMaterial3d(film.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver)).with_children(|c| {
        c.spawn((Mesh3d(sheet), mats.water.clone(), Transform::from_scale(Vec3::splat(1e-6)), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
    });
    commands.insert_resource(Falling([hs[0].clone(), hs[1].clone()], film));
}

fn follow(c: Res<Climate>, play: Res<crate::player::Player>, eye: Res<crate::stream::Eye>, shelter: Res<Sheltered>, falling: Res<Falling>, st: Res<WorldState>, mut falls: ResMut<Assets<Mat<Fall>>>, mut films: ResMut<Assets<Mat<Film>>>, cam: Query<&Transform, (With<crate::player::Cam>, Without<Around>)>, mut q: Query<(&Around, &mut Transform, &mut Visibility)>) {
    let Some(at) = cam.iter().next() else { return };
    let deck = crate::clouds::deck(c.now);
    for (a, mut t, mut v) in &mut q {
        t.translation = at.translation;
        if let Around::Film = a {
            let on = st.wet > 0.05 && !shelter.0 && fx() >> 6 & 1 == 1;
            v.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden });
            t.translation += at.forward() * 0.09;
            t.rotation = at.rotation;
            t.scale = Vec3::splat(0.5);
            let near = if play.first && play.mode != crate::player::Mode::Walk { 2.6 } else { 0.0 };
            if on && films.get(&falling.1).is_some_and(|m| m.extension.ext.x != near) && let Some(mut m) = films.get_mut(&falling.1) {
                m.extension.ext.x = near;
            }
        }
        if let Around::Fall(snow) = a {
            let k = c.now[if *snow { 3 } else { 2 }] * (1.0 - smooth(deck[0], deck[0] + deck[1] * 0.6, eye.pos.y as f32));
            v.set_if_neq(if k > 0.02 && !shelter.0 { Visibility::Visible } else { Visibility::Hidden });
            // 내 속도까지 더한 방향으로 비스듬히 떨어진다
            let fall = Vec3::NEG_Y * if *snow { 1.5 } else { 9.5 } + c.wind() * if *snow { 0.5 } else { 0.8 } - eye.vel.clamp_length_max(26.0) * 0.8;
            t.rotation = Quat::from_rotation_arc(Vec3::NEG_Y, fall.normalize_or(Vec3::NEG_Y));
            if k > 0.02 && let Some(mut m) = falls.get_mut(&falling.0[*snow as usize]) {
                // 차 안에서는 유리 밖의 빗줄기만 그린다
                let cabin = play.first && play.mode != crate::player::Mode::Walk;
                m.extension.ext = Vec4::new(*snow as u8 as f32, k, 0.0, if cabin { 3.0 } else { 0.0 });
            }
        }
    }
}
