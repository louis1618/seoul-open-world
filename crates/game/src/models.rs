//! 차량과 소품 모형을 한 파일에서 읽는다.
use crate::gfx::*;
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    mesh::{Indices, MeshAttributeCompressionFlags, MeshCompressionArgs, PrimitiveTopology},
    prelude::*,
};
use std::collections::HashMap;

#[derive(Resource)]
pub struct Models {
    parts: HashMap<String, Handle<Mesh>>,
    /// 광선용 간단한 차 모형
    pub beams: HashMap<String, Handle<Mesh>>,
    pub body: M3<Vehicle>,
    pub glass: M3<Vehicle>,
    print: M3<Vehicle>,
    shade: MeshMaterial3d<StandardMaterial>,
    quad: Mesh3d,
}
impl Models {
    pub fn get(&self, name: &str) -> Handle<Mesh> {
        self.parts.get(name).unwrap_or_else(|| panic!("모형이 없습니다: {name}")).clone()
    }
    /// 차 밑 그늘 한 장. half: 차 길이와 폭의 절반, y: 바닥 높이
    pub fn under(&self, half: (f32, f32), y: f32) -> impl Bundle + use<> {
        let t = Transform::from_xyz(0.0, y + 0.035, 0.0).with_scale(Vec3::new((half.1 + 0.02) / 0.80, 1.0, (half.0 + 0.02) / 0.86));
        (self.quad.clone(), self.shade.clone(), t, bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver)
    }
    /// 단추 글씨와 바느질 땀: 바탕이 비쳐야 하므로 비치는 재질로 따로 그린다
    pub fn print(&self, name: &str) -> impl Bundle + use<> {
        (Mesh3d(self.get(&format!("{name}_print"))), self.print.clone(), Transform::default(), bevy::light::NotShadowCaster)
    }
}

/// 색과 등화를 담은 꼬리표 (vehicle.wesl과 짝을 맞춘다).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Look {
    pub paint: u16,
    pub low: bool,
    pub brake: bool,
    pub left: bool,
    pub right: bool,
    pub sign: bool,
    pub blue: bool,
    /// 영업용 노란 번호판
    pub cab: bool,
    /// 시동을 끄고 세워 둔 차: 주간등도 꺼진다
    pub off: bool,
    pub id: u8,
}
impl Look {
    pub fn tag(self) -> u32 {
        self.paint as u32 | (self.low as u32) << 16 | (self.brake as u32) << 17 | (self.left as u32) << 18 | (self.right as u32) << 19 | (self.off as u32) << 20 | (self.sign as u32) << 21 | (self.cab as u32) << 22 | (self.blue as u32) << 23 | (self.id as u32) << 24
    }
}
/// 화면 색(0~255)을 16비트로. 셰이더에서 제곱해 선형으로 되돌린다.
pub const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    (r >> 3) << 11 | (g >> 2) << 5 | b >> 3
}

pub struct ModelsPlugin;
impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load.after(crate::gfx::setup).after(crate::dash::setup));
    }
}

fn u32s(b: &[u8]) -> Vec<u32> {
    b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}
pub fn f32s(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}
/// `길이 + json + 자료` 꼴의 파일을 읽는다.
pub fn pack(name: &str) -> (serde_json::Value, Vec<u8>) {
    let p = assets_dir().join(name);
    let b = std::fs::read(&p).unwrap_or_else(|e| panic!("파일을 읽을 수 없습니다: {} ({e})", p.display()));
    let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    (serde_json::from_slice(&b[4..4 + n]).unwrap(), b[4 + n..].to_vec())
}
pub fn small(m: Mesh) -> Mesh {
    let args = MeshCompressionArgs { compress_attributes: MeshAttributeCompressionFlags::COMPRESS_NORMAL, ..MeshCompressionArgs::regular() };
    m.compressed_mesh(&args).unwrap_or_else(|(m, _)| m)
}
pub type V8 = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>);
pub fn split(v: &[f32]) -> V8 {
    let mut o: V8 = default();
    for q in v.chunks_exact(8) {
        o.0.push([q[0], q[1], q[2]]);
        o.1.push([q[3], q[4], q[5]]);
        o.2.push([q[6], q[7]]);
    }
    o
}

pub fn load(mut commands: Commands, shared: Res<Shared>, screens: Res<crate::dash::Screens>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Mat<Vehicle>>>, mut plain: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let plate = Some(images.add(crate::gfx::picture(&crate::gfx::assets_dir().join("textures/plate.png"), true)));
    let dash = Some(images.add(crate::gfx::picture(&crate::gfx::assets_dir().join("textures/dash.png"), true)));
    let (h, b) = pack("models/vehicles.bin");
    let mut parts = HashMap::new();
    let mut beams = HashMap::new();
    for (k, v) in h.as_object().unwrap() {
        let q: Vec<usize> = v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let (o, nv, ni) = (q[0], q[1], q[2]);
        let (p, n, uv) = split(&f32s(&b[o..o + nv * 32]));
        let (m, ao) = b[o + nv * 32..o + nv * 34].split_at(nv);
        let i = o + (nv * 34).next_multiple_of(4);
        let inside = if k == "plane_in" || matches!(k.as_str(), "steering_yoke" | "steering_throttle" | "steering_flap") { 0.75 } else if k.ends_with("_in") || k.starts_with("steering") { 1.0 } else { 0.0 };
        let (print, solid): (Vec<[u32; 3]>, Vec<[u32; 3]>) = u32s(&b[i..i + ni * 4]).chunks_exact(3).map(|t| [t[0], t[1], t[2]]).partition(|t| matches!(m[t[0] as usize], 34 | 35));
        let mut mesh = |name: String, tri: Vec<[u32; 3]>| {
            // 쓰는 꼭짓점만 추려 담는다
            let mut to = HashMap::new();
            let mut from = vec![];
            let idx = tri.into_iter().flatten().map(|v| *to.entry(v).or_insert_with(|| { from.push(v as usize); from.len() as u32 - 1 })).collect();
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, from.iter().map(|v| p[*v]).collect::<Vec<_>>())
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, from.iter().map(|v| n[*v]).collect::<Vec<_>>())
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, from.iter().map(|v| uv[*v]).collect::<Vec<_>>())
                .with_inserted_indices(Indices::U32(idx));
            // 색 자리에 부위 번호, 가려진 정도, 실내 여부를 넣는다. 거울은 보통 재질을 쓰므로 뺀다
            if !k.ends_with("_mirror") {
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, from.iter().map(|v| [m[*v] as f32 / 255.0, ao[*v] as f32 / 255.0, inside, 1.0]).collect::<Vec<_>>());
            }
            parts.insert(name, meshes.add(small(mesh)));
        };
        if !print.is_empty() {
            mesh(format!("{k}_print"), print);
        }
        // 150 m 밖의 차: 꼭짓점을 뭉쳐 윤곽만 남긴다
        let dot = (k.ends_with("_low") || k == "t_bike_far").then(|| {
            let mut d = seoul_world::mesh::MeshBuf { idx: solid.iter().flatten().copied().collect(), ..default() };
            for i in 0..p.len() {
                d.v(p[i], n[i], uv[i], [m[i] as f32 / 255.0, ao[i] as f32 / 255.0, inside, 1.0]);
            }
            d.melt(if k == "t_bike_far" { 0.075 } else { 0.24 })
        });
        mesh(k.clone(), solid);
        if let Some(d) = dot {
            let d = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, d.pos)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, d.nor)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, d.uv)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, d.col)
                .with_inserted_indices(Indices::U32(d.idx));
            parts.insert(k.replace("_low", "_dot").replace("_far", "_dot"), meshes.add(small(d)));
        }
        // 광선에는 멀리 있는 차의 간단한 모형이 비친다
        if crate::rays::on() && k.starts_with("t_") && (k.ends_with("_low") || k.ends_with("bike") || k.ends_with("bike_far")) {
            let tan = m.iter().map(|v| [0.0, 0.0, *v as f32, 255.0 + 256.0 * crate::rays::Sort::Car as u32 as f32]).collect();
            beams.insert(k.clone(), meshes.add(crate::rays::mesh(p.clone(), n.clone(), uv.clone(), tan, u32s(&b[i..i + ni * 4]))));
        }
    }
    let print = mats.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Blend, depth_bias: 4.0, base_color_texture: plate.clone(), emissive_texture: dash.clone(), metallic_roughness_texture: Some(screens.map.clone()), occlusion_texture: Some(screens.over.clone()), ..default() }, extension: Vehicle::new(&shared, Vec4::ZERO) });
    let body = mats.add(Mat { base: StandardMaterial { clearcoat: 1.0, base_color_texture: plate, emissive_texture: dash, metallic_roughness_texture: Some(screens.map.clone()), occlusion_texture: Some(screens.over.clone()), ..default() }, extension: Vehicle::new(&shared, Vec4::ZERO) });
    let glass = mats.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, clearcoat: 0.5, ..default() }, extension: Vehicle::new(&shared, Vec4::X) });
    // 차 밑: 해가 없어도 바닥에 닿을 듯한 차체가 하늘빛을 가려 어둡다. 가운데가 짙고 둘레로 옅어지는 판 한 장
    let n = 48;
    let soft = Image::new(
        Extent3d { width: n, height: n, depth_or_array_layers: 1 },
        TextureDimension::D2,
        (0..n * n).flat_map(|i| {
            // 판은 차보다 넓다. 차 둘레(0.80)에서 절반이 되고 바깥에서 사라진다
            let q = [i % n, i / n].map(|v| ((v as f32 + 0.5) / n as f32 * 2.0 - 1.0).abs());
            let e = q.map(|v| 1.0 - ((v - 0.55) / 0.45).clamp(0.0, 1.0)).map(|v| v * v * (3.0 - 2.0 * v));
            [0, 0, 0, (e[0] * e[1] * 200.0) as u8]
        }).collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    let shade = plain.add(StandardMaterial { base_color_texture: Some(images.add(soft)), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Blend, depth_bias: 40.0, ..default() });
    let quad = meshes.add(Plane3d::new(Vec3::Y, Vec2::ONE).mesh().build());
    commands.insert_resource(Models { shade: MeshMaterial3d(shade), quad: Mesh3d(quad), parts, beams, body: MeshMaterial3d(body), glass: MeshMaterial3d(glass), print: MeshMaterial3d(print) });
}
