//! 거리마다 다른 정밀도. 타일 하나를 128 m 조각 열여섯으로 나누고, 조각마다 가까이서 볼 메시와 멀리서 볼 메시를 함께 만들어 거리로 골라 그린다.
//! 그림자에는 화면보다 간단한 메시를 넣고, 멀리 갈수록 넣는 물체를 줄인다.
use crate::gfx::*;
use bevy::{
    pbr::generate::{RenderEnvironmentMap, downsampling_system},
    camera::visibility::{CascadesVisibleEntities, RenderLayers, VisibilityRange},
    light::SimulationLightSystems,
    prelude::*,
    render::{Render, RenderApp, RenderSystems, render_asset::RenderAssets, render_resource::{Extent3d, Origin3d, TexelCopyBufferLayout, TextureAspect}, renderer::RenderQueue, texture::GpuImage},
};
use seoul_world::{World, data::TILE, mesh::MeshBuf};

/// 타일 한 변의 조각 수와 조각 한 변(m)
pub const CELLS: usize = 4;
pub const SIDE: f32 = TILE / CELLS as f32;
/// 정밀한 메시를 쓰는 거리와 그다음 메시를 쓰는 거리(m). 조각의 한가운데까지 잰다. 화질 설정에 따라 늘고 준다.
const NEAR: f32 = 190.0;
pub const MID: f32 = 400.0;
/// 화질 설정(Stream::quality 0.55, 0.85, 1.15)에 따른 배율
pub fn scale(q: f32) -> f32 {
    (0.55 + 0.53 * q).clamp(0.6, 1.2)
}
/// 해만 비추는 물체의 층: 화면에는 나오지 않고 그림자만 드리운다.
pub const SHADE: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin { Ground, Walls, Road, Water, Sign, Letters, Solid, Mono, Leaf, Cards, Wire, Glow, Beacon, Shade }
/// 어느 거리에서 보이는지
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Span { All, Near, Mid, Far, UptoMid }
impl Span {
    pub fn range(self, k: f32) -> Option<VisibilityRange> {
        let (a, b) = match self {
            Span::All => return None,
            Span::Near => (0.0, NEAR * k),
            Span::Mid => (NEAR * k, MID * k),
            Span::Far => (MID * k, 1e6),
            Span::UptoMid => (0.0, MID * k),
        };
        Some(range(a, b))
    }
}
pub fn range(a: f32, b: f32) -> VisibilityRange {
    VisibilityRange { start_margin: a..a, end_margin: b..b, use_aabb: false }
}
/// 타일에 딸린 메시 한 조각
pub struct Part {
    pub mesh: Mesh,
    /// 놓을 자리 (타일 좌표)
    pub at: Vec3,
    pub skin: Skin,
    pub span: Span,
    /// 그림자를 드리우는지. Shade는 그림자만 드리운다
    pub cast: bool,
    pub bytes: usize,
}
/// 조각 한가운데의 높이. 정밀도가 다른 메시끼리 같은 점에서 거리를 재야 서로 비거나 겹치지 않는다.
pub struct Pegs([f32; CELLS * CELLS]);
impl Pegs {
    pub fn new(w: &World, o: [f32; 2]) -> Self {
        Pegs(std::array::from_fn(|k| w.height(o[0] + (k % CELLS) as f32 * SIDE + SIDE * 0.5, o[1] + (k / CELLS) as f32 * SIDE + SIDE * 0.5)))
    }
    pub fn at(&self, k: usize) -> Vec3 {
        Vec3::new((k % CELLS) as f32 * SIDE + SIDE * 0.5, self.0[k], (k / CELLS) as f32 * SIDE + SIDE * 0.5)
    }
}
pub fn cell(x: f32, z: f32) -> usize {
    let f = |v: f32| ((v / SIDE).floor().max(0.0) as usize).min(CELLS - 1);
    f(z) * CELLS + f(x)
}
/// 세모의 한가운데가 드는 조각으로 나눈다.
pub fn split(m: &MeshBuf) -> Vec<MeshBuf> {
    m.sort(CELLS * CELLS, |t| {
        let p = [0, 1, 2].map(|i| m.pos[t[i] as usize]);
        Some(cell((p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][2] + p[1][2] + p[2][2]) / 3.0))
    })
}
#[derive(Default)]
pub struct Parts(pub Vec<Part>);
impl Parts {
    pub fn whole(&mut self, m: MeshBuf, skin: Skin, cast: bool) {
        self.put(m, Vec3::ZERO, skin, Span::All, cast);
    }
    pub fn put(&mut self, m: MeshBuf, at: Vec3, skin: Skin, span: Span, cast: bool) {
        let bytes = m.pos.len() * 40 + m.idx.len() * 4;
        if let Some(mesh) = if skin == Skin::Road { road_mesh(m) } else { to_mesh(m) } {
            self.0.push(Part { mesh, at, skin, span, cast, bytes });
        }
    }
    /// 조각으로 나눠 담는다.
    pub fn cells(&mut self, pegs: &Pegs, list: Vec<MeshBuf>, skin: Skin, span: Span, cast: bool) {
        for (k, m) in list.into_iter().enumerate().filter(|(_, m)| !m.idx.is_empty()) {
            let at = pegs.at(k);
            self.put(m.moved([-at.x, -at.y, -at.z]), at, skin, span, cast);
        }
    }
}

/// 이 물체가 그림자 네 겹 가운데 몇 겹까지 들어가는지 (겹의 끝: 약 16, 61, 235, 900 m)
#[derive(Component, Clone, Copy)]
pub struct Reach(pub u8);
/// 그림자에 넣을 물체를 추린다. 멀리 있는 차와 사람의 그림자는 한 칸도 되지 않는데 물체 수는 가장 많다.
#[allow(clippy::type_complexity)]
fn thin(
    main: Query<Entity, With<crate::player::Cam>>,
    mut sun: Query<&mut CascadesVisibleEntities>,
    kind: Query<(Option<&Reach>, Has<M3<Vehicle>>, Has<M3<Person>>, Has<M3<Shop>>, Has<M3<Facade>>, Has<RenderLayers>)>,
) {
    for mut c in &mut sun {
        for (view, list) in c.entities.iter_mut() {
            let rear = !main.contains(*view);
            for (i, v) in list.iter_mut().enumerate() {
                if i == 0 && !rear {
                    continue;
                }
                v.entities.retain(|e| {
                    let Ok((r, car, man, shop, wall, shade)) = kind.get(*e) else { return true };
                    // 거울 속에는 건물의 그림자만 있으면 된다
                    if rear {
                        return i > 1 && (wall || shade);
                    }
                    i < r.map_or(if man || shop { 2 } else if car { 3 } else { 4 }, |r| r.0) as usize
                });
            }
        }
    }
}

/// 가까운 타일들의 바닥 그림을 한 장에 모은 것. 타일마다 재질을 따로 두면 그리는 명령이 타일 수만큼 나뉜다.
pub const SEAT: u32 = 264;
pub const SEATS: [u32; 2] = [16, 12];
#[derive(Resource)]
pub struct Lots {
    pub image: Handle<Image>,
    free: Vec<u16>,
    queue: Vec<(u16, Vec<u8>)>,
}
impl Lots {
    pub fn new(images: &mut Assets<Image>) -> Self {
        let [a, b] = SEATS;
        Lots { image: images.add(cover_image(vec![0; (a * b * SEAT * SEAT) as usize], a * SEAT, b * SEAT)), free: (0..(a * b) as u16).rev().collect(), queue: vec![] }
    }
    pub fn take(&mut self, data: Vec<u8>) -> Option<u16> {
        let k = self.free.pop()?;
        self.queue.push((k, data));
        Some(k)
    }
    pub fn give(&mut self, k: Option<u16>) {
        self.free.extend(k);
    }
}
/// ground.wesl이 읽는 꼬리표: 바닥 그림의 자리와 타일 번호
pub fn lot_tag(seat: u16, k: (i32, i32)) -> u32 {
    seat as u32 | ((k.0 + 128) as u32 & 255) << 8 | ((k.1 + 128) as u32 & 255) << 16 | 1 << 24
}
#[derive(Resource, Default)]
struct Mail(Option<AssetId<Image>>, Vec<(u16, Vec<u8>)>);
fn carry(mut main: ResMut<bevy::render::MainWorld>, mut mail: ResMut<Mail>) {
    let Some(mut l) = main.get_resource_mut::<Lots>() else { return };
    mail.0 = Some(l.image.id());
    let q = std::mem::take(&mut l.queue);
    mail.1.extend(q);
}
fn post(mut mail: ResMut<Mail>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    let Some(i) = mail.0.and_then(|i| images.get(i)) else { return };
    for (k, d) in std::mem::take(&mut mail.1) {
        let mut to = i.texture.as_image_copy();
        (to.origin, to.aspect) = (Origin3d { x: k as u32 % SEATS[0] * SEAT, y: k as u32 / SEATS[0] * SEAT, z: 0 }, TextureAspect::All);
        queue.write_texture(to, &d, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SEAT), rows_per_image: None }, Extent3d { width: SEAT, height: SEAT, depth_or_array_layers: 1 });
    }
}

/// 하늘빛 지도(확산광과 거친 반사)는 천천히 변하므로 여섯 프레임에 한 번만 다시 굽는다. 쉬는 프레임에는 구울 것을 감춘다.
fn nap(mut commands: Commands, q: Query<Entity, With<RenderEnvironmentMap>>, mut n: Local<u32>) {
    *n = n.wrapping_add(1);
    if !(*n).is_multiple_of(6) {
        for e in &q {
            commands.entity(e).remove::<RenderEnvironmentMap>();
        }
    }
}

pub struct LodPlugin;
impl Plugin for LodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, thin.after(SimulationLightSystems::CheckLightVisibility));
        let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
        r.init_resource::<Mail>().add_systems(ExtractSchedule, carry).add_systems(Render, (post.in_set(RenderSystems::PrepareResources), nap.after(RenderSystems::PrepareBindGroups).before(downsampling_system)));
    }
}
