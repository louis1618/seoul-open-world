//! 화면 되살리기: 3차원 화면은 낮은 해상도로 그리고, 여러 프레임을 쌓아 모니터 해상도로 되살린다. 그래픽 카드가 벅차면 해상도를 스스로 낮춘다.
//!
//! 카메라는 둘이다. `Low`가 붙은 주 카메라는 도시를 작게 그리기만 하고, `Lens`가 붙은 카메라가 그 그림을 키운 뒤
//! 번짐·색 보정·화면 글자를 모니터 해상도로 얹는다. 주 카메라의 크기는 그리는 쪽 세계에서만 줄어, 놀이 쪽 셈은 달라지지 않는다.
use crate::gfx::H_GROW;
use bevy::{
    camera::{CameraMainTextureUsages, CameraOutputMode, Hdr, visibility::RenderLayers},
    core_pipeline::{Core2d, Core2dSystems, FullscreenShader, prepass::{DepthPrepass, MotionVectorPrepass, ViewPrepassTextures}},
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
        camera::{ExtractedCamera, MipBias, TemporalJitter},
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::{binding_types::*, *},
        renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, ViewTarget},
    },
};
use std::sync::{Arc, atomic::{AtomicU32, Ordering}};

/// 도시를 그리는 카메라
#[derive(Component, Clone, Copy, ExtractComponent)]
#[extract_app(RenderApp)]
#[require(TemporalJitter, MipBias, DepthPrepass, MotionVectorPrepass)]
pub struct Low;
/// 그림을 키워 화면에 얹는 카메라
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Lens {
    /// 장면이 바뀌었다: 지난 그림을 버린다
    pub cut: bool,
    /// 셔터가 열린 몫과 번짐 표본 수
    pub open: f32,
    pub n: f32,
}
/// 모니터 해상도에 대한 그리는 해상도의 비
#[derive(Resource, Clone, Copy)]
pub struct Scale {
    pub now: f32,
    /// 스스로 고르는 범위. 둘이 같으면 고정
    pub range: [f32; 2],
    /// 사진과 시험에서는 정한 값을 지킨다
    pub held: bool,
    wait: f32,
    calm: f32,
    /// 그래픽 카드가 한 프레임에 쓴 시간(ms, 고른 값). 잴 수 없으면 0
    pub gpu: f32,
}
#[derive(Resource, Clone, Copy)]
struct Frame {
    scale: f32,
    jit: Vec2,
    n: u32,
}
/// 그래픽 카드 시계
#[derive(Resource, Clone, Default)]
struct Clock(Arc<AtomicU32>);

pub struct UpscalePlugin;
impl Plugin for UpscalePlugin {
    fn build(&self, app: &mut App) {
        // 시험용: SEOUL_SCALE=0.67이면 고정, 0.5-1.0이면 그 안에서 스스로 고른다
        let fixed: Option<Vec<f32>> = std::env::var("SEOUL_SCALE").ok().map(|v| v.split('-').filter_map(|v| v.parse().ok()).collect());
        let held = fixed.is_some();
        let fixed = fixed.filter(|v| !v.is_empty()).unwrap_or(vec![1.0]);
        let (lo, first) = (fixed[0], *fixed.last().unwrap());
        let clock = Clock::default();
        app.insert_resource(Scale { now: first, range: [lo, first], held, wait: 0.0, calm: 0.0, gpu: 0.0 })
            .insert_resource(clock.clone())
            .add_plugins((ExtractComponentPlugin::<Low>::default(), ExtractComponentPlugin::<Lens>::default()))
            .add_systems(Update, tune)
            .add_systems(Last, wobble);
        let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
        r.insert_resource(Frame { scale: 1.0, jit: Vec2::ZERO, n: 0 })
            .insert_resource(clock)
            .add_systems(RenderStartup, (begin, stamps))
            .add_systems(ExtractSchedule, take)
            .add_systems(Render, (shrink.after(RenderSystems::ExtractCommands).before(RenderSystems::PrepareAssets), history.in_set(RenderSystems::PrepareResources), read.in_set(RenderSystems::Cleanup)))
            .add_systems(Core2d, grow.in_set(Core2dSystems::EarlyPostProcess))
            .add_systems(RenderGraph, (tick.in_set(RenderGraphSystems::Begin), tock.after(RenderGraphSystems::Render).before(RenderGraphSystems::Submit)));
    }
}

/// 화면에 얹는 카메라에 붙일 묶음. 빛 번짐과 색은 sky.rs가 준다.
pub fn lens() -> impl Bundle {
    (Lens::default(), Camera2d, Camera { order: 1, output_mode: CameraOutputMode::Write { blend_state: Some(BlendState::REPLACE), clear_color: ClearColorConfig::Default }, ..default() }, Hdr, Msaa::Off, RenderLayers::none(), bevy::ui::IsDefaultUiCamera)
}
/// 주 카메라에 붙일 묶음
pub fn low() -> impl Bundle {
    // 같은 창을 보는 두 카메라는 그림판을 나눠 쓰므로, 쓰임새를 달리해 따로 받는다
    let own = CameraMainTextureUsages(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC | TextureUsages::COPY_DST);
    (Low, own, Camera { order: 0, output_mode: CameraOutputMode::Skip, ..default() })
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}
/// 프레임마다 그리는 자리를 화소 안에서 조금씩 옮긴다. 낮은 해상도일수록 더 여러 자리를 돈다.
fn wobble(s: Res<Scale>, mut n: Local<u32>, mut cam: Query<(&mut TemporalJitter, &mut MipBias), With<Low>>) {
    *n = n.wrapping_add(1);
    let round = (8.0 / (s.now * s.now)).ceil() as u32;
    let i = *n % round + 1;
    for (mut j, mut m) in &mut cam {
        j.offset = Vec2::new(halton(i, 2) - 0.5, halton(i, 3) - 0.5);
        m.0 = s.now.log2() - 0.5;
    }
}
/// 그래픽 카드가 한 프레임에 쓰는 시간을 보고 해상도를 고른다.
fn tune(time: Res<Time<Real>>, clock: Res<Clock>, mut s: ResMut<Scale>, screens: Query<&bevy::window::Monitor>) {
    let dt = time.delta_secs().min(0.1);
    let ms = f32::from_bits(clock.0.load(Ordering::Relaxed));
    if ms > 0.0 {
        let k = 1.0 - (-dt / 0.25).exp();
        s.gpu = if s.gpu == 0.0 { ms } else { s.gpu + (ms - s.gpu) * k };
    }
    let [lo, hi] = s.range;
    if lo >= hi || s.gpu == 0.0 {
        let v = if lo >= hi { hi } else { s.now.clamp(lo, hi) };
        if s.now != v { s.now = v }
        return;
    }
    // 화면 주사율을 나눈 값 가운데 90을 넘지 않는 가장 빠른 속도를 목표로 한다 (165Hz면 82, 144Hz면 72, 60Hz면 60)
    let hz = screens.iter().filter_map(|m| m.refresh_rate_millihertz).max().map_or(60.0, |v| v as f32 / 1000.0).max(30.0);
    let goal = 1000.0 / (hz / (hz / 90.0).ceil()) * 0.88;
    s.wait -= dt;
    s.calm = if s.gpu < goal * 0.80 { s.calm + dt } else { 0.0 };
    let want = if s.gpu > goal && s.wait <= 0.0 {
        s.now * (goal * 0.93 / s.gpu).sqrt().max(0.80)
    } else if s.calm > 1.2 && s.wait <= 0.0 {
        s.now * (goal * 0.90 / s.gpu).sqrt().min(1.08)
    } else {
        return;
    };
    let step = |v: f32| (v * 32.0).round() / 32.0;
    let v = step(if want < s.now { want.min(s.now - 0.02) } else { want.max(s.now + 0.02) }).clamp(lo, hi);
    if v != s.now {
        (s.now, s.wait, s.calm) = (v, 0.6, 0.0);
    }
}

fn take(s: Extract<Res<Scale>>, j: Extract<Query<&TemporalJitter, With<Low>>>, mut f: ResMut<Frame>) {
    f.scale = s.now;
    f.n = f.n.wrapping_add(1);
    f.jit = j.iter().next().map_or(Vec2::ZERO, |j| j.offset);
}
fn low_size(full: UVec2, k: f32) -> UVec2 {
    if k >= 0.999 { full } else { (full.as_vec2() * k / 2.0).round().as_uvec2().max(UVec2::splat(16)) * 2 }.min(full)
}
/// 주 카메라의 화면을 줄인다.
fn shrink(f: Res<Frame>, mut q: Query<(&mut ExtractedCamera, &mut ExtractedView), With<Low>>) {
    for (mut c, mut v) in &mut q {
        let Some(full) = c.physical_target_size else { continue };
        let low = low_size(full, f.scale);
        (c.physical_target_size, c.physical_viewport_size) = (Some(low), Some(low));
        (v.viewport.z, v.viewport.w) = (low.x, low.y);
    }
}

#[derive(ShaderType, Clone, Copy, Default)]
struct Set {
    low: Vec2,
    full: Vec2,
    jit: Vec2,
    fresh: f32,
    open: f32,
    n: f32,
    frame: f32,
    pad: Vec2,
}
#[derive(Resource)]
struct Kit {
    layout: BindGroupLayoutDescriptor,
    lin: Sampler,
    grow: CachedRenderPipelineId,
    smear: CachedRenderPipelineId,
    set: UniformBuffer<Set>,
}
#[derive(Component)]
struct Past {
    read: CachedTexture,
    write: CachedTexture,
    size: UVec2,
    fresh: bool,
}
fn begin(mut commands: Commands, dev: Res<RenderDevice>, full: Res<FullscreenShader>, cache: Res<PipelineCache>) {
    let layout = BindGroupLayoutDescriptor::new("되살리기", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
        texture_2d(TextureSampleType::Float { filterable: true }),
        texture_2d(TextureSampleType::Float { filterable: true }),
        texture_2d(TextureSampleType::Float { filterable: true }),
        texture_depth_2d(),
        sampler(SamplerBindingType::Filtering),
        uniform_buffer::<Set>(false),
    )));
    let lin = dev.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
    let pipe = |entry: &'static str, n: usize| {
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(entry.into()),
            layout: vec![layout.clone()],
            vertex: full.to_vertex_state(),
            fragment: Some(FragmentState { shader: H_GROW, entry_point: Some(entry.into()), targets: vec![Some(ColorTargetState { format: TextureFormat::Rgba16Float, blend: None, write_mask: ColorWrites::ALL }); n], ..default() }),
            ..default()
        })
    };
    let (grow, smear) = (pipe("grow", 2), pipe("smear", 1));
    commands.insert_resource(Kit { layout, lin, grow, smear, set: UniformBuffer::default() });
}
fn history(mut commands: Commands, f: Res<Frame>, dev: Res<RenderDevice>, queue: Res<RenderQueue>, mut kit: ResMut<Kit>, mut cache: ResMut<TextureCache>, q: Query<(Entity, &ExtractedCamera, &Lens, Option<&Past>)>) {
    for (e, c, l, had) in &q {
        let Some(size) = c.physical_target_size else { continue };
        let mut get = |label: &'static str| cache.get(&dev, TextureDescriptor { label: Some(label), size: Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Rgba16Float, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT, view_formats: &[] });
        let (a, b) = (get("지난 그림 1"), get("지난 그림 2"));
        let (read, write) = if f.n % 2 == 0 { (a, b) } else { (b, a) };
        let fresh = l.cut || had.is_none_or(|h| h.size != size);
        let low = low_size(size, f.scale);
        kit.set.set(Set { low: low.as_vec2(), full: size.as_vec2(), jit: f.jit, fresh: fresh as u8 as f32, open: l.open, n: l.n, frame: (f.n % 4096) as f32, pad: Vec2::ZERO });
        kit.set.write_buffer(&dev, &queue);
        commands.entity(e).insert(Past { read, write, size, fresh });
    }
}
fn grow(view: ViewQuery<(&ViewTarget, &Past, &Lens)>, low: Query<(&ViewTarget, &ViewPrepassTextures), With<Low>>, kit: Option<Res<Kit>>, cache: Res<PipelineCache>, mut ctx: RenderContext) {
    let (to, past, lens) = view.into_inner();
    let (Some(kit), Some((from, pre))) = (kit, low.iter().next()) else { return };
    let (Some(p), Some(s), Some(mv), Some(z), Some(set)) = (cache.get_render_pipeline(kit.grow), cache.get_render_pipeline(kit.smear), &pre.motion_vectors, &pre.depth, kit.set.binding()) else { return };
    let _ = past.fresh;
    let layout = cache.get_bind_group_layout(&kit.layout);
    let bind = |ctx: &RenderContext, now: &TextureView| ctx.render_device().create_bind_group("되살리기", &layout, &BindGroupEntries::sequential((now, &past.read.default_view, &mv.texture.default_view, &z.texture.default_view, &kit.lin, set.clone())));
    let paint = |view| Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations::default() });
    {
        let b = bind(&ctx, from.main_texture_view());
        let out = to.post_process_write();
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("되살리기"), color_attachments: &[paint(out.destination), paint(&past.write.default_view)], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
        pass.set_render_pipeline(p);
        pass.set_bind_group(0, &b, &[]);
        pass.draw(0..3, 0..1);
    }
    if lens.open > 0.0 {
        let out = to.post_process_write();
        let b = bind(&ctx, out.source);
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("번짐"), color_attachments: &[paint(out.destination)], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
        pass.set_render_pipeline(s);
        pass.set_bind_group(0, &b, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// 프레임의 처음과 끝에 그래픽 카드의 시각을 적어, 몇 프레임 뒤에 읽는다.
struct Page {
    buf: Buffer,
    /// 0 비었음, 1 적는 중, 2 읽기를 맡김, 3 읽어도 됨
    state: Arc<AtomicU32>,
}
#[derive(Resource)]
struct Stamps {
    set: wgpu::QuerySet,
    tmp: Buffer,
    pages: Vec<Page>,
    i: usize,
}
fn stamps(mut commands: Commands, dev: Res<RenderDevice>) {
    if !dev.features().contains(WgpuFeatures::TIMESTAMP_QUERY | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
        return;
    }
    let set = dev.wgpu_device().create_query_set(&wgpu::QuerySetDescriptor { label: Some("시계"), ty: wgpu::QueryType::Timestamp, count: 2 });
    let buf = |usage| dev.create_buffer(&BufferDescriptor { label: Some("시계"), size: 16, usage, mapped_at_creation: false });
    let tmp = buf(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC);
    let pages = (0..5).map(|_| Page { buf: buf(BufferUsages::COPY_DST | BufferUsages::MAP_READ), state: default() }).collect();
    commands.insert_resource(Stamps { set, tmp, pages, i: 0 });
}
fn tick(s: Option<Res<Stamps>>, mut ctx: RenderContext) {
    let Some(s) = s else { return };
    if s.pages[s.i].state.load(Ordering::Acquire) == 0 {
        ctx.command_encoder().write_timestamp(&s.set, 0);
    }
}
fn tock(s: Option<Res<Stamps>>, mut ctx: RenderContext) {
    let Some(s) = s else { return };
    let p = &s.pages[s.i];
    if p.state.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire).is_ok() {
        let e = ctx.command_encoder();
        e.write_timestamp(&s.set, 1);
        e.resolve_query_set(&s.set, 0..2, &s.tmp, 0);
        e.copy_buffer_to_buffer(&s.tmp, 0, &p.buf, 0, 16);
    }
}
fn read(s: Option<ResMut<Stamps>>, clock: Res<Clock>, queue: Res<RenderQueue>) {
    let Some(mut s) = s else { return };
    for p in &s.pages {
        match p.state.load(Ordering::Acquire) {
            1 => {
                p.state.store(2, Ordering::Release);
                let st = p.state.clone();
                p.buf.slice(..).map_async(MapMode::Read, move |r| st.store(if r.is_ok() { 3 } else { 0 }, Ordering::Release));
            }
            3 => {
                if let Ok(v) = p.buf.slice(..).get_mapped_range() {
                    let t = |i: usize| u64::from_le_bytes(v[i * 8..i * 8 + 8].try_into().unwrap());
                    let ms = t(1).saturating_sub(t(0)) as f32 * queue.get_timestamp_period() / 1e6;
                    if ms > 0.0 && ms < 2000.0 {
                        clock.0.store(ms.to_bits(), Ordering::Relaxed);
                    }
                }
                p.buf.unmap();
                p.state.store(0, Ordering::Release);
            }
            _ => {}
        }
    }
    s.i = (s.i + 1) % s.pages.len();
}
