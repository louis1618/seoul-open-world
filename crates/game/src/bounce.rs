//! 간접광의 점들을 카메라 둘레에 두고 뒤에서 다시 구해 셰이더에 올린다 (계산은 seoul_world::bounce).
use crate::{gfx::{Shared, WorldState}, sky::Climate, stream::{Eye, Stream}};
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*, render::render_resource::*, tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future}};
use half::f16;
use seoul_world::{bounce::*, data::TILE, util::*};
use std::sync::Arc;

/// 단마다 점 사이 거리(m)와 높이 지도를 뭉치는 칸 수, 다시 구하는 이동 거리(m)
const STEP: [f32; 2] = [2.0, 8.0];
const LUMP: [usize; 2] = [1, 4];
const MOVE: [f32; 2] = [20.0, 80.0];
const LAYERS: usize = LEVELS.len() * SHEETS;

type Lights = Arc<Vec<Probe>>;
#[derive(Default)]
struct Band {
    task: Option<Task<(V2, Lights, Vec<u8>)>>,
    /// 창의 왼쪽 위와 그때의 빛
    have: Option<(V2, Lights)>,
    /// 지금 값을 구한 때의 해와 타일 묶음, 되먹인 횟수
    from: (V3, f32, u64),
    pass: u8,
}
#[derive(Resource, Default)]
struct Bounce([Band; 2]);

pub fn blank() -> Image {
    let n = N * N * LAYERS * 2 * 8;
    let mut i = Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: LAYERS as u32 * 2 }, TextureDimension::D2, vec![0; n], TextureFormat::Rgba16Float, RenderAssetUsages::all());
    i.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    i.sampler = ImageSampler::nearest();
    i
}

pub struct BouncePlugin;
impl Plugin for BouncePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bounce>().add_systems(PostUpdate, run.after(crate::stream::Placing));
    }
}

fn run(mut b: ResMut<Bounce>, st: Res<Stream>, eye: Res<Eye>, map: Res<crate::stream::Map>, c: Res<Climate>, shared: Option<Res<Shared>>, shots: Option<Res<crate::shot::Shots>>, mut ws: ResMut<WorldState>, mut images: ResMut<Assets<Image>>) {
    let Some(sh) = shared else { return };
    let d = c.sun_dir();
    let sun: V3 = [d.x, d.y, d.z];
    let tiles = st.slabs().fold(0u64, |h, (k, s)| h ^ (((k.0 as u64) << 32) ^ k.1 as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left((Arc::as_ptr(s) as usize as u32 >> 4) & 63));
    let share = ws.sun.length() / (ws.sun.length() + ws.amb.length() * 2.2).max(1e-6);
    let (light, sky) = (ws.sun.to_array(), (ws.amb * 2.2).to_array());
    for (z, q) in b.0.iter_mut().enumerate() {
        if let Some(t) = &mut q.task {
            let done = if shots.is_some() { Some(block_on(t)) } else { block_on(future::poll_once(t)) };
            if let Some((at, v, bytes)) = done {
                q.task = None;
                if let Some(mut i) = images.get_mut(&sh.glow) && let Some(data) = &mut i.data {
                    let n = bytes.len();
                    data[z * n..(z + 1) * n].copy_from_slice(&bytes);
                }
                q.have = Some((at, v));
                ws.glow[z] = [at[0] + STEP[z] * N as f32 * 0.5, at[1] + STEP[z] * N as f32 * 0.5, 1.0, 0.0];
            }
        }
        if q.task.is_some() || tiles == 0 || ws.night > 0.97 {
            continue;
        }
        let step = STEP[z];
        // 높은 하늘에서는 성긴 단만 쓴다
        if z == 0 && eye.pos.y as f32 - map.0.height(eye.pos.x as f32, eye.pos.z as f32) > 220.0 {
            continue;
        }
        let p = [eye.pos.x as f32, eye.pos.z as f32];
        let at = p.map(|v| ((v / step).round() - N as f32 * 0.5) * step);
        let moved = q.have.as_ref().is_none_or(|h| (h.0[0] - at[0]).abs().max((h.0[1] - at[1]).abs()) > MOVE[z]);
        let turned = dot3(q.from.0, sun) < 0.99985 || (q.from.1 - share).abs() > 0.04 || q.from.2 != tiles;
        if !moved && !turned && q.pass >= 2 {
            continue;
        }
        q.pass = if turned || q.have.is_none() { 0 } else if moved { 1 } else { q.pass + 1 };
        q.from = (sun, share, tiles);
        let slabs: std::collections::HashMap<(i32, i32), Arc<Slab>> = st.slabs().map(|(k, s)| (*k, s.clone())).collect();
        let prev = q.have.clone();
        q.task = Some(AsyncComputeTaskPool::get().spawn(async move {
            let cell = TILE / CELLS as f32 * LUMP[z] as f32;
            // 창 밖 건물도 그림자를 드리우게 넉넉히 둔다
            let rim = (96.0 / cell) as usize + 16;
            let m = (N as f32 * step / cell) as usize + rim * 2;
            let o = at.map(|v| ((v / cell).floor() - rim as f32) * cell);
            let f = Field::new(|i, j| slabs.get(&(i, j)).cloned(), o, m, LUMP[z], sun);
            let prev = prev.map(|(a, v)| shift(&v, a, at, step));
            let v = solve(&f, at, step, prev.as_deref(), light, sky);
            let bytes = sheets(&v, at, step).iter().flat_map(|f| f16::from_f32(*f).to_le_bytes()).collect();
            (at, Arc::new(v), bytes)
        }));
    }
}
