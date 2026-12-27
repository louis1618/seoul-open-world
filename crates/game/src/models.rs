//! 차량과 소품 모형을 한 파일에서 읽는다.
use crate::gfx::*;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshAttributeCompressionFlags, MeshCompressionArgs, PrimitiveTopology},
    prelude::*,
};
use std::collections::HashMap;

#[derive(Resource)]
pub struct Models {
    parts: HashMap<String, Handle<Mesh>>,
    pub body: M3<Vehicle>,
    pub glass: M3<Vehicle>,
}
impl Models {
    pub fn get(&self, name: &str) -> Handle<Mesh> {
        self.parts.get(name).unwrap_or_else(|| panic!("모형이 없습니다: {name}")).clone()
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
    pub id: u8,
}
impl Look {
    pub fn tag(self) -> u32 {
        self.paint as u32 | (self.low as u32) << 16 | (self.brake as u32) << 17 | (self.left as u32) << 18 | (self.right as u32) << 19 | (self.sign as u32) << 21 | (self.cab as u32) << 22 | (self.blue as u32) << 23 | (self.id as u32) << 24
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

pub fn load(mut commands: Commands, shared: Res<Shared>, screens: Res<crate::dash::Screens>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Mat<Vehicle>>>, mut images: ResMut<Assets<Image>>) {
    let plate = Some(images.add(crate::gfx::picture(&crate::gfx::assets_dir().join("textures/plate.png"), true)));
    let dash = Some(images.add(crate::gfx::picture(&crate::gfx::assets_dir().join("textures/dash.png"), true)));
    let (h, b) = pack("models/vehicles.bin");
    let mut parts = HashMap::new();
    for (k, v) in h.as_object().unwrap() {
        let q: Vec<usize> = v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let (o, nv, ni) = (q[0], q[1], q[2]);
        let (p, n, uv) = split(&f32s(&b[o..o + nv * 32]));
        let (m, ao) = b[o + nv * 32..o + nv * 34].split_at(nv);
        let i = o + (nv * 34).next_multiple_of(4);
        let inside = if k.ends_with("_in") || k.starts_with("steering") { 1.0 } else { 0.0 };
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_indices(Indices::U32(u32s(&b[i..i + ni * 4])));
        // 색 자리에 부위 번호, 가려진 정도, 실내 여부를 넣는다. 거울은 보통 재질을 쓰므로 뺀다
        if !k.ends_with("_mirror") {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, m.iter().zip(ao).map(|(m, a)| [*m as f32 / 255.0, *a as f32 / 255.0, inside, 1.0]).collect::<Vec<_>>());
        }
        parts.insert(k.clone(), meshes.add(small(mesh)));
    }
    let body = mats.add(Mat { base: StandardMaterial { clearcoat: 1.0, base_color_texture: plate, emissive_texture: dash, metallic_roughness_texture: Some(screens.map.clone()), occlusion_texture: Some(screens.over.clone()), ..default() }, extension: Vehicle::new(&shared, Vec4::ZERO) });
    let glass = mats.add(Mat { base: StandardMaterial { alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, clearcoat: 0.5, ..default() }, extension: Vehicle::new(&shared, Vec4::X) });
    commands.insert_resource(Models { parts, body: MeshMaterial3d(body), glass: MeshMaterial3d(glass) });
}
