//! 레이 트레이싱 반사: 젖은 길과 유리, 차체에 실제 맞은편 거리가 비친다.
//!
//! 장면 가속 구조는 Bevy Solari의 것을 그대로 쓰고, 화소마다 거울 방향으로 광선을 하나씩 쏘아 닿은 벽·간판·차의 색을 구한다.
//! 광선이 정해진 방향으로만 가므로 자글거림이 없어 따로 노이즈 제거가 필요 없다. 결과는 `Shared::rays`에 담겨 모든 재질이 읽는다.
use crate::gfx::*;
use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    core_pipeline::{core_3d::main_opaque_pass_3d, prepass::{DepthPrepass, NormalPrepass, ViewPrepassTextures}, schedule::{Core3d, Core3dSystems}},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        camera::ExtractedCamera,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        init_gpu_resource,
        render_asset::RenderAssets,
        render_resource::{binding_types::*, *},
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        view::{ViewUniform, ViewUniformOffset, ViewUniforms},
    },
    solari::{SolariPlugins, scene::{RaytracingMesh3d, RaytracingScenePlugin, RaytracingSceneBindings}},
};
use seoul_world::mesh::MeshBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
/// 이번 실행에서 레이 트레이싱을 쓰는지. 설정을 바꾸면 다음 실행부터 바뀐다.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}
static CAN: AtomicBool = AtomicBool::new(false);
/// 그래픽카드가 레이 트레이싱을 할 수 있는지 (설정 화면에 쓴다).
pub fn can() -> bool {
    CAN.load(Ordering::Relaxed)
}
pub fn probe(d: Res<RenderDevice>) {
    CAN.store(d.features().contains(SolariPlugins::required_wgpu_features()), Ordering::Relaxed);
}
/// 반사를 담는 그림의 크기. 더 큰 화면에서는 줄여서 계산하고 늘려 쓴다.
pub const SIZE: [u32; 2] = [2560, 1440];

/// 광선에 비칠 물건의 갈래 (rays.wesl과 짝을 맞춘다).
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Wall = 0,
    Road = 1,
    Sign = 2,
    Solid = 3,
    Car = 5,
}
/// 광선용 메시: 위치, 법선, uv, 그리고 접선 자리에 (uv1, 색 24비트, 색의 넷째 값과 갈래)를 담는다.
pub fn proxy(parts: &[(&MeshBuf, Sort)]) -> Option<Mesh> {
    let n: usize = parts.iter().map(|p| p.0.pos.len()).sum();
    if !on() || n == 0 {
        return None;
    }
    let (mut pos, mut nor, mut uv, mut tan, mut idx) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), vec![]);
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round();
    for (m, k) in parts {
        let b = pos.len() as u32;
        pos.extend_from_slice(&m.pos);
        nor.extend_from_slice(&m.nor);
        uv.extend_from_slice(&m.uv);
        for (i, c) in m.col.iter().enumerate() {
            let e = m.uv1.get(i).copied().unwrap_or([0.0; 2]);
            tan.push([e[0], e[1], q(c[0]) + q(c[1]) * 256.0 + q(c[2]) * 65536.0, q(c[3]) + *k as u32 as f32 * 256.0]);
        }
        idx.extend(m.idx.iter().map(|i| i + b));
    }
    Some(mesh(pos, nor, uv, tan, idx))
}
pub fn mesh(pos: Vec<[f32; 3]>, nor: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, tan: Vec<[f32; 4]>, idx: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tan)
        .with_inserted_indices(Indices::U32(idx))
}
/// 차 한 대의 겉색과 등화를 담는 재질: 금속도 자리에 전조등, 거칠기 자리에 제동등이 들어간다.
pub fn coat(l: &crate::models::Look) -> StandardMaterial {
    let c = [(l.paint >> 11 & 31) as f32 / 31.0, (l.paint >> 5 & 63) as f32 / 63.0, (l.paint & 31) as f32 / 31.0];
    StandardMaterial { base_color: Color::linear_rgb(c[0] * c[0], c[1] * c[1], c[2] * c[2]), metallic: l.low as u8 as f32, perceptual_roughness: l.brake as u8 as f32, ..default() }
}

/// 광선에 비칠 물건. 실제 가속 구조에는 `Cast`가 모아 둔 자리에 끼워 넣는다.
#[derive(Component, Clone)]
pub struct Shape(pub Handle<Mesh>, pub Handle<StandardMaterial>);
/// 가속 구조에 올린 자리들. 물건이 사라져도 자리는 지우지 않고 땅속의 작은 조각을 끼워 두었다가 다시 쓴다.
/// 자리를 지우면 가속 구조에 빈칸이 생기는데, 빈칸을 제대로 다루지 못하는 드라이버가 있다.
#[derive(Resource, Default)]
struct Cast {
    none: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
    free: Vec<Entity>,
    used: std::collections::HashMap<Entity, Entity>,
}
const AWAY: Vec3 = Vec3::new(0.0, -9000.0, 0.0);
#[allow(clippy::type_complexity)]
fn cast(mut c: Commands, mut pool: ResMut<Cast>, mut meshes: ResMut<Assets<Mesh>>, plain: Res<Plain>, shapes: Query<(Entity, &Shape, &GlobalTransform, Option<&InheritedVisibility>)>, mut slots: Query<(&mut RaytracingMesh3d, &mut MeshMaterial3d<StandardMaterial>, &mut GlobalTransform), Without<Shape>>) {
    let none = pool.none.get_or_insert_with(|| {
        let m = mesh(vec![[0.0; 3], [0.1, 0.0, 0.0], [0.0, 0.0, 0.1]], vec![[0.0, 1.0, 0.0]; 3], vec![[0.0; 2]; 3], vec![[0.0, 0.0, 0.0, 768.0]; 3], vec![0, 1, 2]);
        (meshes.add(m), plain.0.clone())
    }).clone();
    let gone: Vec<Entity> = pool.used.keys().filter(|e| !shapes.contains(**e)).copied().collect();
    for e in gone {
        let s = pool.used.remove(&e).unwrap();
        if let Ok((mut m, mut k, mut t)) = slots.get_mut(s) {
            (m.0, k.0, *t) = (none.0.clone(), none.1.clone(), GlobalTransform::from_translation(AWAY));
        }
        pool.free.push(s);
    }
    for (e, s, at, seen) in &shapes {
        let at = if seen.is_some_and(|v| !v.get()) { GlobalTransform::from_translation(AWAY) } else { *at };
        if let Some(slot) = pool.used.get(&e) {
            if let Ok((_, _, mut t)) = slots.get_mut(*slot) {
                t.set_if_neq(at);
            }
        } else if let Some(slot) = pool.free.pop() {
            if let Ok((mut m, mut k, mut t)) = slots.get_mut(slot) {
                (m.0, k.0, *t) = (s.0.clone(), s.1.clone(), at);
            }
            pool.used.insert(e, slot);
        } else {
            // GlobalTransform만 두어 엔진의 위치 계산이 덮어쓰지 않게 한다
            let slot = c.spawn((RaytracingMesh3d(s.0.clone()), MeshMaterial3d(s.1.clone()), at)).id();
            pool.used.insert(e, slot);
        }
    }
}

/// 광선을 쏘는 카메라.
#[derive(Component, Clone, Copy, ExtractComponent)]
#[extract_app(RenderApp)]
#[require(DepthPrepass, NormalPrepass)]
pub struct Traced;
/// 땅과 건물처럼 색이 메시에 담긴 물건의 재질.
#[derive(Resource)]
pub struct Plain(pub Handle<StandardMaterial>);
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct Feed {
    out: Handle<Image>,
    par: Handle<Image>,
    looks: Handle<Image>,
    glyphs: Handle<Image>,
    lit: Handle<Image>,
}

const H_RAYS: Handle<Shader> = uuid_handle!("5b1f4c02-6d0a-4a3e-9a51-000000000011");
pub struct RaysPlugin;
impl Plugin for RaysPlugin {
    fn build(&self, app: &mut App) {
        let common = include_str!("shaders/common.wesl");
        // 다른 재질과 같은 잡음·하늘 함수를 그대로 가져온다
        let part = |k: &str| common.split(&format!("// [{k}\n")).nth(1).and_then(|s| s.split(&format!("// {k}]\n")).next()).unwrap().to_string();
        let src = include_str!("shaders/rays.wesl").replace("// {잡음}", &(format!("const FX: u32 = {}u;\nconst DBG: u32 = {}u;\n", crate::gfx::fx(), std::env::var("RT_DBG").is_ok() as u32) + &part("잡음"))).replace("// {하늘}", &part("하늘"));
        app.world_mut().resource_mut::<Assets<Shader>>().insert(&H_RAYS, Shader::from_wesl(src, "seoul/rays.wesl")).unwrap();
        ON.store(true, Ordering::Relaxed);
        app.add_plugins((RaytracingScenePlugin, ExtractComponentPlugin::<Traced>::default(), ExtractResourcePlugin::<Feed>::default())).add_systems(PreStartup, begin.after(crate::gfx::setup)).init_resource::<Cast>().add_systems(PostUpdate, (width, cast.after(TransformSystems::Propagate).after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)));
    }
    fn finish(&self, app: &mut App) {
        let r = app.sub_app_mut(RenderApp);
        if !r.world().resource::<RenderDevice>().features().contains(SolariPlugins::required_wgpu_features()) {
            warn!("이 그래픽카드에서는 레이 트레이싱을 쓸 수 없어 기본 반사로 그립니다");
            ON.store(false, Ordering::Relaxed);
            return;
        }
        // 광선이 메시 버퍼를 통째로 읽으므로, 그래픽카드가 한 번에 묶을 수 있는 크기를 넘지 않게 나눠 담는다
        let cap = r.world().resource::<RenderDevice>().limits().max_storage_buffer_binding_size;
        let mut slab = r.world_mut().resource_mut::<bevy::render::mesh::allocator::MeshAllocatorSettings>();
        slab.max_slab_size = slab.max_slab_size.min(cap);
        slab.large_threshold = slab.large_threshold.min(cap / 2);
        r.add_systems(RenderStartup, pipeline.after(init_gpu_resource::<RaytracingSceneBindings>)).add_systems(Core3d, trace.in_set(Core3dSystems::MainPass).before(main_opaque_pass_3d));
    }
}
fn begin(mut c: Commands, s: Res<Shared>, mut m: ResMut<Assets<StandardMaterial>>) {
    c.insert_resource(Plain(m.add(StandardMaterial::default())));
    c.insert_resource(Feed { out: s.rays.clone(), par: s.par.clone(), looks: s.looks.clone(), glyphs: s.glyphs.clone(), lit: s.lit.clone() });
}

/// 셰이더가 거울용 카메라와 헷갈리지 않게 주 화면의 너비를 알려 준다.
fn width(cam: Query<&Camera, With<Traced>>, mut st: ResMut<WorldState>) {
    st.rays = cam.iter().next().filter(|_| on()).and_then(|c| c.physical_viewport_size()).map_or(0.0, |s| s.x as f32);
}

#[derive(Resource)]
struct Line {
    layout: BindGroupLayoutDescriptor,
    id: CachedComputePipelineId,
}
fn pipeline(mut c: Commands, cache: Res<PipelineCache>, scene: Res<RaytracingSceneBindings>) {
    let layout = BindGroupLayoutDescriptor::new(
        "rays",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                uniform_buffer::<ViewUniform>(true),
                texture_depth_2d(),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Uint),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
            ),
        ),
    );
    let id = cache.queue_compute_pipeline(ComputePipelineDescriptor { label: Some("rays".into()), layout: vec![scene.bind_group_layout.clone(), layout.clone()], shader: H_RAYS, ..default() });
    c.insert_resource(Line { layout, id });
}
#[allow(clippy::too_many_arguments)]
fn trace(view: ViewQuery<(&Traced, &ViewPrepassTextures, &ExtractedCamera, &ViewUniformOffset)>, line: Option<Res<Line>>, cache: Res<PipelineCache>, scene: Res<RaytracingSceneBindings>, views: Res<ViewUniforms>, feed: Option<Res<Feed>>, images: Res<RenderAssets<GpuImage>>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (_, pre, cam, off) = view.into_inner();
    let (Some(line), Some(feed)) = (line, feed) else { return };
    let (Some(p), Some(group), Some(size), Some(uni), Some(depth), Some(normal)) = (cache.get_compute_pipeline(line.id), &scene.bind_group, cam.physical_viewport_size, views.uniforms.binding(), pre.depth_only_view(), pre.normal.as_ref()) else { return };
    let (Some(out), Some(par), Some(looks), Some(glyphs), Some(lit)) = (images.get(&feed.out), images.get(&feed.par), images.get(&feed.looks), images.get(&feed.glyphs), images.get(&feed.lit)) else { return };
    let bind = device.create_bind_group(
        "rays",
        &cache.get_bind_group_layout(&line.layout),
        &BindGroupEntries::sequential((uni, depth, &normal.texture.default_view, &par.texture_view, &looks.texture_view, &glyphs.texture_view, &lit.sampler, &lit.texture_view, &out.texture_view)),
    );
    let k = scale(size);
    let n = (size.as_vec2() * k).ceil().as_uvec2();
    let mut pass = ctx.command_encoder().begin_compute_pass(&ComputePassDescriptor { label: Some("rays"), timestamp_writes: None });
    pass.set_pipeline(p);
    pass.set_bind_group(0, group, &[]);
    pass.set_bind_group(1, &bind, &[off.offset]);
    pass.dispatch_workgroups(n.x.div_ceil(8), n.y.div_ceil(8), 1);
}
/// 화면을 반사 그림에 맞춰 줄이는 비율.
pub fn scale(v: UVec2) -> f32 {
    (SIZE[0] as f32 / v.x.max(1) as f32).min(SIZE[1] as f32 / v.y.max(1) as f32).min(1.0)
}
/// 반사를 담을 빈 그림. 쓰지 않을 때는 한 점짜리로 둔다.
pub fn canvas(on: bool) -> Image {
    let s = if on { SIZE } else { [1, 1] };
    let mut i = Image::new_uninit(Extent3d { width: s[0], height: s[1], depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    i.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING | TextureUsages::COPY_DST;
    i
}
