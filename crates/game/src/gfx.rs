//! 재질과 텍스처. 세상 상태(시각, 날씨, 원점)는 작은 텍스처 하나로 모든 셰이더에 전달한다.
use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{AttributeQuantization, Indices, MeshAttributeCompressionFlags, MeshCompressionArgs, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
};
use seoul_world::mesh::MeshBuf;
use std::path::{Path, PathBuf};

const H_LEAF_PRE: Handle<Shader> = uuid_handle!("5b1f4c02-6d0a-4a3e-9a51-0000000000f5");
const H_SHOP_PRE: Handle<Shader> = uuid_handle!("5b1f4c02-6d0a-4a3e-9a51-0000000000f6");
/// 화질 기법 스위치: 0 잡음, 1 법선 지도, 2 거칠기, 3 구석 그늘, 4 부드러운 그림자, 5 빛 스밈, 6 반사, 7 안개, 8 빛 번짐, 9 톤 매핑, 10 움직임 번짐, 11 렌즈, 12 간접광. 견줄 때만 `SEOUL_FX`로 끈다.
pub fn fx() -> u32 {
    std::env::var("SEOUL_FX").ok().and_then(|v| v.parse().ok()).unwrap_or(u32::MAX)
}
/// 맑은 낮 그늘의 하늘빛을 돋우는 몫. 사진기가 그늘을 살려 담는 만큼이다 (실제 사진의 그늘진 차도는 볕 든 차도 밝기의 40%쯤). 맞출 때만 `SEOUL_FILL`로 바꾼다
fn fill() -> f32 {
    static F: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("SEOUL_FILL").ok().and_then(|v| v.parse().ok()).unwrap_or(0.9))
}
/// 함께 쓰는 조각과 재질의 셰이더를 하나로 묶는다. import 문은 모두 맨 앞에 있어야 한다.
pub fn compose(src: &str, name: &'static str) -> Shader {
    let (mut head, mut body, mut deep) = (String::new(), String::new(), false);
    for l in src.lines() {
        let import = deep || l.starts_with("import ") || l.starts_with("@if(") && l.contains(" import ");
        if import {
            deep = !l.trim_end().ends_with(';');
        }
        let out = if import { &mut head } else { &mut body };
        out.push_str(l);
        out.push('\n');
    }
    head.push_str(&format!("const FX: u32 = {}u;\n", fx()));
    Shader::from_wesl(head + &body, name)
}
macro_rules! ext {
    ($n:ident, $h:ident, $id:literal, $file:literal, $prepass:literal) => {
        #[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
        pub struct $n {
            #[texture(100, sample_type = "float", filterable = false)]
            pub par: Handle<Image>,
            #[texture(101, dimension = "2d_array")]
            #[sampler(102)]
            pub gcol: Handle<Image>,
            #[texture(103, dimension = "2d_array")]
            pub gnor: Handle<Image>,
            #[texture(104, sample_type = "u_int")]
            pub cover: Handle<Image>,
            #[uniform(105)]
            pub ext: Vec4,
            #[texture(106)]
            pub lit: Handle<Image>,
            #[texture(107, sample_type = "float", filterable = false)]
            pub beam: Handle<Image>,
            #[texture(108, dimension = "2d_array")]
            pub warm: Handle<Image>,
        }
        const $h: Handle<Shader> = uuid_handle!($id);
        impl MaterialExtension for $n {
            fn vertex_shader() -> ShaderRef {
                if $h == H_BEACON || $h == H_WIRE { $h.into() } else { ShaderRef::Default }
            }
            fn fragment_shader() -> ShaderRef {
                $h.into()
            }
            fn prepass_fragment_shader() -> ShaderRef {
                if $h == H_LEAF { H_LEAF_PRE.into() } else if $h == H_SHOP { H_SHOP_PRE.into() } else { ShaderRef::Default }
            }
            fn enable_prepass() -> bool {
                $prepass
            }
        }
        impl $n {
            pub fn new(s: &Shared, ext: Vec4) -> Self {
                Self { par: s.par.clone(), gcol: s.gcol.clone(), gnor: s.gnor.clone(), cover: s.cover.clone(), ext, lit: s.lit.clone(), beam: s.rays.clone(), warm: s.glow.clone() }
            }
            fn load(shaders: &mut Assets<Shader>) {
                shaders.insert(&$h, compose(concat!(include_str!("shaders/common.wesl"), include_str!("shaders/leaf_cut.wesl"), include_str!(concat!("shaders/", $file))), concat!("seoul/", $file))).unwrap();
            }
        }
    };
}
pub const H_GROW: Handle<Shader> = uuid_handle!("5b1f4c02-6d0a-4a3e-9a51-0000000000a1");
pub const H_SIGHT: Handle<Shader> = uuid_handle!("5b1f4c02-6d0a-4a3e-9a51-00000000000e");
ext!(Facade, H_FACADE, "5b1f4c02-6d0a-4a3e-9a51-000000000001", "facade.wesl", true);
ext!(Road, H_ROAD, "5b1f4c02-6d0a-4a3e-9a51-000000000002", "road.wesl", true);
ext!(Ground, H_GROUND, "5b1f4c02-6d0a-4a3e-9a51-000000000003", "ground.wesl", true);
ext!(Water, H_WATER, "5b1f4c02-6d0a-4a3e-9a51-000000000004", "water.wesl", true);
ext!(Leaf, H_LEAF, "5b1f4c02-6d0a-4a3e-9a51-000000000005", "leaf.wesl", true);
ext!(Sign, H_SIGN, "5b1f4c02-6d0a-4a3e-9a51-000000000006", "sign.wesl", true);
ext!(Glow, H_GLOW, "5b1f4c02-6d0a-4a3e-9a51-000000000007", "glow.wesl", true);
ext!(Prop, H_PROP, "5b1f4c02-6d0a-4a3e-9a51-000000000008", "prop.wesl", true);
ext!(Mono, H_MONO, "5b1f4c02-6d0a-4a3e-9a51-000000000012", "mono.wesl", true);
ext!(Jet, H_JET, "5b1f4c02-6d0a-4a3e-9a51-000000000013", "jet.wesl", false);
ext!(Spray, H_SPRAY, "5b1f4c02-6d0a-4a3e-9a51-000000000015", "spray.wesl", false);
ext!(Grass, H_GRASS, "5b1f4c02-6d0a-4a3e-9a51-000000000016", "grass.wesl", true);
ext!(Shop, H_SHOP, "5b1f4c02-6d0a-4a3e-9a51-000000000014", "shop.wesl", true);
ext!(Hall, H_HALL, "5b1f4c02-6d0a-4a3e-9a51-000000000018", "hall.wesl", true);
ext!(FarGround, H_FAR, "5b1f4c02-6d0a-4a3e-9a51-000000000009", "far.wesl", false);
ext!(Fall, H_FALL, "5b1f4c02-6d0a-4a3e-9a51-00000000000b", "fall.wesl", false);
ext!(Film, H_FILM, "5b1f4c02-6d0a-4a3e-9a51-000000000017", "film.wesl", false);
ext!(Vehicle, H_VEHICLE, "5b1f4c02-6d0a-4a3e-9a51-00000000000c", "vehicle.wesl", true);
ext!(Person, H_PERSON, "5b1f4c02-6d0a-4a3e-9a51-00000000000d", "person.wesl", true);
ext!(Beacon, H_BEACON, "5b1f4c02-6d0a-4a3e-9a51-00000000000f", "beacon.wesl", false);
ext!(Wire, H_WIRE, "5b1f4c02-6d0a-4a3e-9a51-000000000010", "wire.wesl", false);

pub type Mat<E> = ExtendedMaterial<StandardMaterial, E>;
pub type M3<E> = MeshMaterial3d<Mat<E>>;

/// 모든 재질이 함께 쓰는 텍스처.
#[derive(Resource, Clone)]
pub struct Shared {
    pub par: Handle<Image>,
    pub gcol: Handle<Image>,
    pub gnor: Handle<Image>,
    /// 전체 지역 지표 (16 m 칸)
    pub cover: Handle<Image>,
    /// 자세한 타일이 올라온 곳 (먼 지형을 가리는 데 쓴다)
    pub loaded: Handle<Image>,
    /// 잎이 달린 나무와 잎이 진 겨울나무
    pub trees: [Handle<Image>; 2],
    /// 밤거리의 빛 지도: 2 m 칸, 2048 m마다 되풀이된다 (stream.rs가 채운다)
    pub lit: Handle<Image>,
    /// 광선으로 구한 반사 (rays.rs)
    pub rays: Handle<Image>,
    /// 카메라 둘레의 간접광 (bounce.rs)
    pub glow: Handle<Image>,
    /// 외벽 양식표와 글자판
    pub looks: Handle<Image>,
    pub glyphs: Handle<Image>,
}
/// 빛 지도 한 변의 칸 수.
pub const LIT: usize = 1024;
#[derive(Resource, Clone)]
pub struct Mats {
    pub facade: M3<Facade>,
    /// 진짜 방 앞의 유리와 그 방 (stream.rs의 shops)
    pub pane: M3<Facade>,
    pub shop: M3<Shop>,
    /// 건물 안 가게의 방 (늘 불이 켜져 있다)
    pub stall: M3<Shop>,
    /// 거리에 놓인 물건
    pub goods: M3<Shop>,
    pub road: M3<Road>,
    pub water: M3<Water>,
    pub leaf: M3<Leaf>,
    pub sign: M3<Sign>,
    /// 벽에 바로 붙은 글자
    pub letters: M3<Sign>,
    pub glow: M3<Glow>,
    /// 멀리서도 점으로 보이는 등불
    pub beacon: M3<Beacon>,
    pub prop: M3<Prop>,
    pub mono: M3<Mono>,
    pub jet: M3<Jet>,
    pub spray: M3<Spray>,
    pub grass: M3<Grass>,
    pub wire: M3<Wire>,
    /// 정류장과 난간의 유리
    pub glass: MeshMaterial3d<StandardMaterial>,
    /// 16 m 자료를 쓰는 중간 거리 지형
    pub ground: M3<Ground>,
    /// 2 m 칸의 바닥 그림이 있는 가까운 타일 (lod.rs의 Lots)
    pub lot: M3<Ground>,
    /// 그림자만 드리우는 물체
    pub shade: MeshMaterial3d<StandardMaterial>,
    pub far: M3<FarGround>,
}

/// 셰이더로 보내는 세상 상태.
#[derive(Resource, Clone, Copy, Debug)]
pub struct WorldState {
    pub time: f32,
    pub night: f32,
    pub wet: f32,
    pub snow: f32,
    pub origin: Vec2,
    pub season: f32,
    pub signal: f32,
    pub rain: f32,
    pub wind: f32,
    pub lamps: f32,
    /// 구름을 비추는 햇빛(lux)과 하늘빛(nit), 구름 양
    pub sun: Vec3,
    pub amb: Vec3,
    pub cloud: f32,
    /// 해의 높이(도)
    pub high: f32,
    /// 구름이 흘러간 거리와 해의 수평 방향
    pub drift: Vec4,
    pub hour: f32,
    /// 건물에 둘러싸인 정도 0~1
    pub town: f32,
    /// 계기판: 속도, 회전수(0~1), 기어, 방위 / 앞뒤 기울기, 좌우 기울기, 고도, 상승률
    pub dash: [f32; 8],
    /// 광선 반사를 쓰는 화면의 너비 (쓰지 않으면 0)
    pub rays: f32,
    /// 공기의 뿌연 정도, 구름층 위로 올라온 정도
    pub haze: f32,
    pub above: f32,
    /// 구름층: 바닥 높이, 두께, 덮은 정도, 짙기
    pub deck: [f32; 4],
    /// 8 km 위의 새털구름이 받는 햇빛 (해가 진 뒤에도 잠시 남는다)
    pub high_sun: Vec3,
    /// 땅속에 들어온 정도 (역과 굴 안의 사람과 물건이 등불만 받는다)
    pub under: f32,
    /// 계기판에 더 쓰는 값: 택시 요금, 옆으로 미끄러지는 정도, 시동
    pub more: [f32; 3],
    /// 간접광의 두 단: 창의 한가운데(세상 좌표)와 켜졌는지
    pub glow: [[f32; 4]; 2],
}
impl Default for WorldState {
    fn default() -> Self {
        Self { time: 0.0, night: 0.0, wet: 0.0, snow: 0.0, origin: Vec2::ZERO, season: 1.0, signal: 0.0, rain: 0.0, wind: 0.3, lamps: 0.0, sun: Vec3::ZERO, amb: Vec3::ZERO, cloud: 0.0, high: 40.0, drift: Vec4::ZERO, hour: 12.0, town: 0.0, dash: [0.0; 8], rays: 0.0, more: [0.0; 3], haze: 2.7, above: 0.0, deck: [1250.0, 1000.0, 0.3, 0.04], high_sun: Vec3::ZERO, under: 0.0, glow: [[0.0; 4]; 2] }
    }
}

pub struct GfxPlugin;
impl Plugin for GfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldState>()
            .add_plugins((
                MaterialPlugin::<Mat<Facade>>::default(),
                MaterialPlugin::<Mat<Road>>::default(),
                MaterialPlugin::<Mat<Ground>>::default(),
                MaterialPlugin::<Mat<Water>>::default(),
                MaterialPlugin::<Mat<Leaf>>::default(),
                MaterialPlugin::<Mat<Sign>>::default(),
                MaterialPlugin::<Mat<Glow>>::default(),
                MaterialPlugin::<Mat<Prop>>::default(),
                (MaterialPlugin::<Mat<Mono>>::default(), MaterialPlugin::<Mat<Jet>>::default(), MaterialPlugin::<Mat<Shop>>::default(), MaterialPlugin::<Mat<Spray>>::default(), MaterialPlugin::<Mat<Grass>>::default(), MaterialPlugin::<Mat<Hall>>::default()),
                MaterialPlugin::<Mat<FarGround>>::default(),
                (MaterialPlugin::<Mat<Fall>>::default(), MaterialPlugin::<Mat<Film>>::default()),
                MaterialPlugin::<Mat<Vehicle>>::default(),
                MaterialPlugin::<Mat<Person>>::default(),
            ))
            .add_plugins((MaterialPlugin::<Mat<Beacon>>::default(), MaterialPlugin::<Mat<Wire>>::default()))
            .add_systems(PreStartup, setup)
            .add_systems(PostUpdate, (upload, shed));
        let mut sh = app.world_mut().resource_mut::<Assets<Shader>>();
        sh.insert(&H_SIGHT, Shader::from_wesl(include_str!("shaders/sight.wesl"), "seoul/sight.wesl")).unwrap();
        sh.insert(&H_GROW, Shader::from_wesl(include_str!("shaders/grow.wesl"), "seoul/grow.wesl")).unwrap();
        Facade::load(&mut sh);
        Road::load(&mut sh);
        Ground::load(&mut sh);
        Water::load(&mut sh);
        Leaf::load(&mut sh);
        sh.insert(&H_LEAF_PRE, Shader::from_wesl(concat!(include_str!("shaders/leaf_pre.wesl"), include_str!("shaders/leaf_cut.wesl")), "seoul/leaf_pre.wesl")).unwrap();
        Sign::load(&mut sh);
        Glow::load(&mut sh);
        Prop::load(&mut sh);
        Shop::load(&mut sh); Mono::load(&mut sh);
        Jet::load(&mut sh); Spray::load(&mut sh); Grass::load(&mut sh); Hall::load(&mut sh);
        FarGround::load(&mut sh);
        Fall::load(&mut sh);
        Film::load(&mut sh);
        sh.insert(&H_SHOP_PRE, Shader::from_wesl(include_str!("shaders/shop_pre.wesl"), "seoul/shop_pre.wesl")).unwrap();
        Vehicle::load(&mut sh);
        Person::load(&mut sh);
        Beacon::load(&mut sh);
        Wire::load(&mut sh);
    }
}

fn upload(s: Res<WorldState>, shared: Res<Shared>, mut images: ResMut<Assets<Image>>) {
    let Some(mut img) = images.get_mut(&shared.par) else { return };
    let v = [s.time, s.night, s.wet, s.snow, s.origin.x, s.origin.y, s.season, s.signal, s.rain, s.hour, s.wind, s.lamps, s.sun.x, s.sun.y, s.sun.z, s.cloud, s.amb.x, s.amb.y, s.amb.z, s.high, s.drift.x, s.drift.y, s.drift.z, s.drift.w, s.dash[0], s.dash[1], s.dash[2], s.dash[3], s.dash[4], s.dash[5], s.dash[6], s.dash[7], s.town, s.more[0], s.more[1], s.more[2], s.rays, s.haze, s.above, fill(), s.deck[0], s.deck[1], s.deck[2], s.deck[3], s.high_sun.x, s.high_sun.y, s.high_sun.z, s.under, s.glow[0][0] - s.origin.x, s.glow[0][1] - s.origin.y, s.glow[0][2], 0.0, s.glow[1][0] - s.origin.x, s.glow[1][1] - s.origin.y, s.glow[1][2], 0.0];
    img.data = Some(v.iter().flat_map(|f| f.to_le_bytes()).collect());
}

pub fn assets_dir() -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.join("assets")));
    match exe {
        Some(p) if p.join("world/world.json").exists() => p,
        _ => PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets")),
    }
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, world: Res<crate::stream::Map>, m: (ResMut<Assets<Mat<Facade>>>, ResMut<Assets<Mat<Road>>>, ResMut<Assets<Mat<Water>>>, ResMut<Assets<Mat<Leaf>>>, ResMut<Assets<Mat<Sign>>>, ResMut<Assets<Mat<Glow>>>, ResMut<Assets<Mat<Prop>>>, ResMut<Assets<Mat<Ground>>>, ResMut<Assets<Mat<FarGround>>>, ResMut<Assets<Mat<Beacon>>>, ResMut<Assets<Mat<Wire>>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Mat<Mono>>>, ResMut<Assets<Mat<Jet>>>, ResMut<Assets<Mat<Shop>>>, (ResMut<Assets<Mat<Spray>>>, ResMut<Assets<Mat<Grass>>>))) {
    let dir = assets_dir().join("textures");
    let w = &world.0;
    let mut par = Image::new(Extent3d { width: 14, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, vec![0; 224], TextureFormat::Rgba32Float, RenderAssetUsages::all());
    par.sampler = ImageSampler::nearest();
    let (cols, nors) = std::thread::scope(|s| {
        let (a, b) = (dir.clone(), dir.clone());
        let c = s.spawn(move || array(&a, "c", true));
        let n = s.spawn(move || array(&b, "n", false));
        (c.join().unwrap(), n.join().unwrap())
    });
    let nx = (w.meta.nx - 1) as u32;
    let nz = (w.meta.nz - 1) as u32;
    let trees = ["leaves.png", "twigs.png"].map(|n| images.add(picture(&dir.join(n), false)));
    let sh = Shared {
        trees: trees.clone(),
        rays: images.add(crate::rays::canvas(crate::rays::on())),
        glow: images.add(crate::bounce::blank()),
        looks: images.add(looks(&w.looks)),
        glyphs: images.add(glyphs(&dir.join("glyphs.png"))),
        lit: images.add(Image::new(Extent3d { width: LIT as u32, height: LIT as u32, depth_or_array_layers: 1 }, TextureDimension::D2, vec![0; LIT * LIT * 4], TextureFormat::Rgba8Unorm, RenderAssetUsages::all())),
        par: images.add(par),
        gcol: images.add(cols),
        gnor: images.add(nors),
        cover: images.add(cover_image(w.cover16.clone(), nx, nz)),
        loaded: images.add(cover_image(vec![0; ((w.meta.tx1 - w.meta.tx0) * (w.meta.tz1 - w.meta.tz0)) as usize], (w.meta.tx1 - w.meta.tx0) as u32, (w.meta.tz1 - w.meta.tz0) as u32)),
    };
    let lots = crate::lod::Lots::new(&mut images);
    let glyphs = sh.glyphs.clone();
    let posters = images.add(picture(&dir.join("posters.jpg"), true));
    let ads = images.add(picture(&dir.join("ads.jpg"), true));
    let looks = sh.looks.clone();
    let base = || StandardMaterial { perceptual_roughness: 0.9, ..default() };
    let o = Vec2::new(w.meta.tx0 as f32, w.meta.tz0 as f32) * 512.0;
    let (mut facade, mut road, mut water, mut leaf, mut sign, mut glow, mut prop, mut ground, mut far, mut beacon, mut wire, mut plain, mut mono, mut jet, mut shop, (mut spray, mut grass)) = m;
    let mask = |t: Handle<Image>| StandardMaterial { base_color_texture: Some(t), alpha_mode: AlphaMode::Mask(0.42), ..base() };
    let mut fg = FarGround::new(&sh, Vec4::new(o.x, o.y, 16.0, 1.0));
    fg.gnor = sh.gnor.clone();
    let goods = images.add(stack(&dir.join("kit.jpg")));
    commands.insert_resource(Mats {
        pane: MeshMaterial3d(facade.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Premultiplied, ..base() }, extension: Facade { cover: looks.clone(), ..Facade::new(&sh, Vec4::new(0.0, 0.0, 0.0, 7.0)) } })),
        goods: MeshMaterial3d(shop.add(Mat { base: base(), extension: Shop { gcol: goods.clone(), ..Shop::new(&sh, Vec4::new(0.0, 0.0, 0.0, 1.0)) } })),
        stall: MeshMaterial3d(shop.add(Mat { base: base(), extension: Shop { gcol: goods.clone(), ..Shop::new(&sh, Vec4::new(0.0, 0.0, 0.0, -1.0)) } })),
        shop: MeshMaterial3d(shop.add(Mat { base: base(), extension: Shop { gcol: goods, ..Shop::new(&sh, Vec4::ZERO) } })),
        facade: MeshMaterial3d(facade.add(Mat { base: base(), extension: Facade { cover: looks.clone(), ..Facade::new(&sh, Vec4::ZERO) } })),
        road: MeshMaterial3d(road.add(Mat { base: base(), extension: Road::new(&sh, Vec4::ZERO) })),
        // 이미 그린 화면을 읽어 물에 비추려고 투과 단계에서 그린다 (water.wesl의 mirror)
        water: MeshMaterial3d(water.add(Mat { base: StandardMaterial { specular_transmission: 0.001, ..base() }, extension: Water::new(&sh, Vec4::ZERO) })),
        leaf: MeshMaterial3d(leaf.add(Mat { base: StandardMaterial { double_sided: true, cull_mode: None, diffuse_transmission: 0.3, ..mask(trees[0].clone()) }, extension: Leaf::new(&sh, Vec4::ZERO) })),
        sign: MeshMaterial3d(sign.add(Mat { base: StandardMaterial { base_color_texture: Some(glyphs.clone()), emissive_texture: Some(posters.clone()), ..base() }, extension: Sign { cover: looks.clone(), ..Sign::new(&sh, Vec4::ZERO) } })),
        letters: MeshMaterial3d(sign.add(Mat { base: StandardMaterial { base_color_texture: Some(glyphs), emissive_texture: Some(posters), alpha_mode: AlphaMode::Blend, ..base() }, extension: Sign { cover: looks, ..Sign::new(&sh, Vec4::X) } })),
        glow: MeshMaterial3d(glow.add(Mat { base: StandardMaterial { emissive_texture: Some(ads), double_sided: true, cull_mode: None, ..base() }, extension: Glow::new(&sh, Vec4::ZERO) })),
        beacon: MeshMaterial3d(beacon.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Add, double_sided: true, cull_mode: None, unlit: true, ..default() }, extension: Beacon::new(&sh, Vec4::ZERO) })),
        wire: MeshMaterial3d(wire.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..base() }, extension: Wire::new(&sh, Vec4::ZERO) })),
        glass: MeshMaterial3d(plain.add(StandardMaterial { base_color: Color::linear_rgba(0.35, 0.50, 0.47, 0.16), perceptual_roughness: 0.06, reflectance: 0.6, alpha_mode: AlphaMode::Blend, ..default() })),
        prop: MeshMaterial3d(prop.add(Mat { base: base(), extension: Prop::new(&sh, Vec4::ZERO) })),
        grass: MeshMaterial3d(grass.add(Mat { base: StandardMaterial { double_sided: true, cull_mode: None, ..base() }, extension: Grass::new(&sh, Vec4::ZERO) })),
        spray: MeshMaterial3d(spray.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..base() }, extension: Spray::new(&sh, Vec4::ZERO) })),
        jet: MeshMaterial3d(jet.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..base() }, extension: Jet::new(&sh, Vec4::ZERO) })),
        mono: MeshMaterial3d(mono.add(Mat { base: base(), extension: Mono::new(&sh, Vec4::ZERO) })),
        ground: MeshMaterial3d(ground.add(Mat { base: base(), extension: Ground::new(&sh, Vec4::new(o.x, o.y, 16.0, 1.0)) })),
        lot: MeshMaterial3d(ground.add(Mat { base: base(), extension: Ground { cover: lots.image.clone(), ..Ground::new(&sh, Vec4::new(0.0, 0.0, 2.0, 0.0)) } })),
        shade: MeshMaterial3d(plain.add(StandardMaterial::default())),
        far: MeshMaterial3d(far.add(Mat { base: base(), extension: FarGround { par: sh.par.clone(), gcol: sh.gcol.clone(), gnor: sh.gnor.clone(), cover: sh.loaded.clone(), lit: sh.lit.clone(), beam: sh.rays.clone(), warm: sh.glow.clone(), ext: Vec4::new(o.x, o.y, 512.0, 2.0) } })),
    });
    commands.insert_resource(sh);
    commands.insert_resource(lots);
}

/// 겨울이 되면 넓은잎나무를 가지만 남은 그림으로 바꾼다. 그림자와 깊이 단계도 같은 그림을 쓴다.
pub fn shed(st: Res<WorldState>, sh: Option<Res<Shared>>, mats: Option<Res<Mats>>, mut leaf: ResMut<Assets<Mat<Leaf>>>, mut was: Local<usize>) {
    let (Some(sh), Some(mats)) = (sh, mats) else { return };
    let now = (st.season > 2.5) as usize;
    if now != *was && let Some(mut m) = leaf.get_mut(&mats.leaf.0) {
        m.base.base_color_texture = Some(sh.trees[now].clone());
        *was = now;
    }
}

pub fn cover_image(data: Vec<u8>, w: u32, h: u32) -> Image {
    let mut i = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::R8Uint, RenderAssetUsages::RENDER_WORLD);
    i.sampler = ImageSampler::nearest();
    i
}

fn sampler(repeat: bool) -> ImageSampler {
    let a = if repeat { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge };
    ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: a, address_mode_v: a, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, anisotropy_clamp: 8, ..default() })
}
/// 밉맵까지 이어 붙인 RGBA8 자료.
pub fn mips(mut px: Vec<u8>, mut n: usize, mut h: usize, srgb: bool, mask: bool) -> (Vec<u8>, u32) {
    let lut: Vec<f32> = (0..256).map(|i| if srgb { (i as f32 / 255.0).powf(2.2) } else { i as f32 / 255.0 }).collect();
    let mut out = px.clone();
    let mut levels = 1;
    const CUT: f32 = 0.42 * 255.0;
    // 가로 넷, 세로 둘로 나눈 칸 하나에서 남는 화소의 비율
    let cover = |p: &[u8], w: usize, c: usize, cut: f32| {
        let (mut a, mut b) = (0, 0);
        let rows = p.len() / (w * 4);
        for row in p.chunks_exact(w * 4).skip(rows / 2 * (c / 4)).take(rows / 2) {
            for q in row[w * (c % 4)..w * (c % 4 + 1)].chunks_exact(4) {
                a += (q[3] as f32 >= cut) as usize;
                b += 1;
            }
        }
        a as f32 / b.max(1) as f32
    };
    let full: [f32; 8] = std::array::from_fn(|c| if mask { cover(&px, n, c, CUT) } else { 0.0 });
    while n > 1 || h > 1 {
        let (m, k) = ((n / 2).max(1), (h / 2).max(1));
        let mut q = vec![0u8; m * k * 4];
        for y in 0..k {
            for x in 0..m {
                let mut s = [0f32; 4];
                let mut wa = 0.0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = ((y * 2 + dy).min(h - 1) * n + (x * 2 + dx).min(n - 1)) * 4;
                    let a = px[i + 3] as f32 / 255.0;
                    let w = if mask { a + 0.02 } else { 1.0 };
                    for c in 0..3 {
                        s[c] += lut[px[i + c] as usize] * w;
                    }
                    s[3] += a;
                    wa += w;
                }
                let j = (y * m + x) * 4;
                for c in 0..3 {
                    let v = s[c] / wa;
                    q[j + c] = ((if srgb { v.powf(1.0 / 2.2) } else { v }) * 255.0 + 0.5) as u8;
                }
                q[j + 3] = (s[3] * 0.25 * 255.0 + 0.5) as u8;
            }
        }
        let from = out.len();
        out.extend_from_slice(&q);
        // 잎처럼 잘라 내는 그림은 멀어져도 숱이 그대로이게, 네 칸마다 남는 넓이를 원본과 맞춘다
        if mask && m >= 8 {
            // 빈 데가 없는 칸은 그대로 둔다: 사람의 몸 칸에는 옷과 살갗의 표시가 적혀 있다
            for c in (0..8).filter(|c| full[*c] < 0.995) {
                // 겨울 가지처럼 성긴 그림은 부풀리면 점으로 뭉친다
                let (mut lo, mut hi) = (0.5f32, if full[c] < 0.20 { 1.15 } else { 6.0f32 });
                for _ in 0..12 {
                    let k = (lo + hi) * 0.5;
                    if cover(&q, m, c, CUT / k) < full[c] { lo = k } else { hi = k }
                }
                for (_, a) in out[from..].iter_mut().enumerate().filter(|(i, _)| i % 4 == 3 && i / 4 % m * 4 / m + i / 4 / m * 2 / k * 4 == c) {
                    *a = (*a as f32 * lo).min(255.0) as u8;
                }
            }
        }
        (px, n, h) = (q, m, k);
        levels += 1;
    }
    (out, levels)
}
pub fn image(data: Vec<u8>, w: u32, h: u32, layers: u32, levels: u32, srgb: bool, repeat: bool) -> Image {
    let mut i = Image::new_uninit(Extent3d { width: w, height: h, depth_or_array_layers: layers }, TextureDimension::D2, if srgb { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm }, RenderAssetUsages::RENDER_WORLD);
    i.data = Some(data);
    i.texture_descriptor.mip_level_count = levels;
    i.sampler = sampler(repeat);
    if layers > 1 {
        i.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    }
    i
}
pub fn open(p: &Path) -> image::RgbaImage {
    image::open(p).unwrap_or_else(|e| panic!("그림을 열 수 없습니다: {} ({e})", p.display())).to_rgba8()
}
/// 바닥·벽 재질의 장수. tools/06_textures.py 의 차례와 같다 (17~20은 06d_bark.py의 나무껍질, 21은 25_sky.py의 구름 자리).
const LAYERS: u32 = 27;
fn array(dir: &Path, kind: &str, srgb: bool) -> Image {
    let parts: Vec<(Vec<u8>, u32)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..LAYERS).map(|i| { let p = dir.join(format!("g{i}_{kind}.jpg")); s.spawn(move || { let a = open(&p); let (w, h) = a.dimensions(); mips(a.into_raw(), w as usize, h as usize, srgb, false) }) }).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let levels = parts[0].1;
    image(parts.into_iter().flat_map(|p| p.0).collect(), 1024, 1024, LAYERS, levels, srgb, true)
}
/// 정사각형 그림을 세로로 쌓은 파일을 배열로 읽는다 (가게와 거리의 물건).
fn stack(p: &Path) -> Image {
    let a = open(p);
    let n = a.width() as usize;
    let parts: Vec<_> = a.as_raw().chunks_exact(n * n * 4).map(|c| mips(c.to_vec(), n, n, true, false)).collect();
    let (count, levels) = (parts.len() as u32, parts[0].1.min(7));
    let keep: usize = (0..levels).map(|i| (n >> i) * (n >> i) * 4).sum();
    image(parts.into_iter().flat_map(|mut p| { p.0.truncate(keep); p.0 }).collect(), n as u32, n as u32, count, levels, true, true)
}
/// 그림 한 장. 색이 아닌 값(잎)은 선형으로 읽고, 멀어져도 숱이 남게 줄인다.
pub fn picture(p: &Path, srgb: bool) -> Image {
    let a = open(p);
    let (w, h) = a.dimensions();
    let (d, l) = mips(a.into_raw(), w as usize, h as usize, srgb, !srgb);
    image(d, w, h, 1, l, srgb, false)
}
/// 간판 글자판 (거리장). 칸이 섞이지 않게 여덟째 단계까지만 줄인다.
fn glyphs(p: &Path) -> Image {
    let a = open(p);
    let (w, h) = a.dimensions();
    let (mut d, l) = mips(a.into_raw(), w as usize, h as usize, false, false);
    let l = l.min(6);
    d.truncate((0..l).map(|i| ((w >> i) * (h >> i) * 4) as usize).sum());
    image(d, w, h, 1, l, false, false)
}
/// 외벽 양식표와 간판 글자색을 셰이더가 읽는 정수 텍스처로. 한 줄에 양식 하나, 160번째 줄부터 색.
fn looks(l: &seoul_world::data::Looks) -> Image {
    let (w, h) = (11usize, 224usize);
    let mut d = vec![0f32; w * h * 4];
    for (i, r) in l.rows.iter().enumerate() {
        d[i * w * 4..i * w * 4 + r.len()].copy_from_slice(r);
    }
    for (i, c) in l.inks.iter().enumerate() {
        for (k, v) in c.iter().enumerate() {
            d[(160 + i) * w * 4 + k] = (*v as f32 / 255.0).powf(2.2);
        }
    }
    let mut i = Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, d.iter().flat_map(|f| f.to_bits().to_le_bytes()).collect(), TextureFormat::Rgba32Uint, RenderAssetUsages::RENDER_WORLD);
    i.sampler = ImageSampler::nearest();
    i
}

/// 월드 메시를 엔진 메시로. 위치·법선·좌표를 16비트로 줄여 그래픽 메모리를 아낀다.
pub fn to_mesh(m: MeshBuf) -> Option<Mesh> {
    squeeze(m, false)
}
/// 노면 메시: 꼭짓점 색에 길의 반 폭과 겹친 정도가 실려 있어 8비트로 줄이면 선이 12 cm씩 떨린다. 16비트로 보낸다.
pub fn road_mesh(m: MeshBuf) -> Option<Mesh> {
    squeeze(m, true)
}
fn squeeze(m: MeshBuf, deep: bool) -> Option<Mesh> {
    if m.idx.is_empty() {
        return None;
    }
    let mut out = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, m.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, m.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, m.col);
    // 외벽의 둘째 좌표에는 양식 번호와 정확한 길이가 실려 있어 줄이지 않는다
    let exact = m.exact;
    if !m.uv1.is_empty() {
        out.insert_attribute(Mesh::ATTRIBUTE_UV_1, m.uv1);
    }
    out.insert_indices(Indices::U32(m.idx));
    // 위치는 압축하지 않는다: 엔진이 렌더 쪽으로 메시를 넘기면서 압축 기준 상자를 잃어버린다 (Mesh::take_gpu_data)
    let f = MeshAttributeCompressionFlags::COMPRESS_NORMAL | MeshAttributeCompressionFlags::COMPRESS_UV0 | if exact { MeshAttributeCompressionFlags::empty() } else { MeshAttributeCompressionFlags::COMPRESS_UV1 };
    let mut args = MeshCompressionArgs { compress_attributes: f, ..MeshCompressionArgs::regular() };
    if deep { args.quantize_attributes = vec![(Mesh::ATTRIBUTE_COLOR.id, AttributeQuantization::Unorm16)].into() }
    Some(out.compressed_mesh(&args).unwrap_or_else(|(m, e)| {
        warn!("메시 압축 실패: {e:?}");
        m
    }))
}
