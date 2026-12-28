//! 입체 구름의 재료와 구름 그림자.
//!
//! 구름이 놓일 자리는 `cloud_map.bin` 하나에서 나온다. 하늘에 보이는 구름(cloud.wesl)과 거리에 드리우는 그림자가 같은 지도를 읽으므로
//! 머리 위의 구름과 발밑의 그늘이 맞는다.
use crate::gfx::*;
use crate::sky::Climate;
use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::DirectionalLightTexture,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, MeshPipelineKey},
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
};

/// 자리 지도 한 변(m)과 칸 수 (cloud.wesl의 TILE과 짝을 맞춘다)
pub const TILE: f32 = 17_000.0;
const MAP: usize = 1024;
const H_CLOUD: Handle<Shader> = uuid_handle!("5b1f4c02-6d0a-4a3e-9a51-00000000000a");

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Cloud {
    #[texture(100, sample_type = "float", filterable = false)]
    pub par: Handle<Image>,
    #[uniform(105)]
    pub ext: Vec4,
    #[texture(108, dimension = "3d")]
    pub vol: Handle<Image>,
    #[texture(109)]
    #[sampler(110)]
    pub seat: Handle<Image>,
}
impl MaterialExtension for Cloud {
    fn fragment_shader() -> ShaderRef {
        H_CLOUD.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(_: &MaterialExtensionPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, key: MaterialExtensionKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        // 구름은 땅이나 건물보다 앞에 올 수도 있다. 앞뒤는 셰이더가 깊이 그림을 읽어 가린다
        if key.mesh_key.contains(MeshPipelineKey::DEPTH_PREPASS)
            && let Some(z) = &mut d.depth_stencil
        {
            z.depth_compare = Some(CompareFunction::Always);
        }
        Ok(())
    }
}

/// 구름 자리 지도와 하늘 재료.
#[derive(Resource)]
pub struct Seats {
    px: Vec<u8>,
    pub vol: Handle<Image>,
    pub seat: Handle<Image>,
    shade: Handle<Image>,
}
impl Seats {
    /// 그 자리의 구름 두께 0~1. p는 지도에 붙은 좌표.
    fn thick(&self, p: Vec2, cover: f32) -> f32 {
        let q = (p / TILE).fract_gl() * MAP as f32 - 0.5;
        let (i, f) = (q.floor(), q - q.floor());
        let at = |dx: i32, dy: i32, k: usize| {
            let (x, y) = ((i.x as i32 + dx).rem_euclid(MAP as i32) as usize, (i.y as i32 + dy).rem_euclid(MAP as i32) as usize);
            self.px[(y * MAP + x) * 4 + k] as f32 / 255.0
        };
        let mix = |k| (at(0, 0, k) * (1.0 - f.x) + at(1, 0, k) * f.x) * (1.0 - f.y) + (at(0, 1, k) * (1.0 - f.x) + at(1, 1, k) * f.x) * f.y;
        let s = |a: f32, b: f32, x: f32| {
            let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let m = ((mix(0) - (1.0 - cover)) / (0.12 + cover * 0.70) + 0.10).clamp(0.0, 1.0);
        let g = mix(1);
        let c = s(0.0, 1.0, (mix(0) - (1.0 - cover)) / 0.35);
        let (calm, over) = (s(0.12, 0.50, m) * (0.10 + 0.90 * m.powf(0.8) * (0.06 + 0.94 * g * g)), c * (0.22 + 0.78 * g * c));
        calm + (over - calm) * s(0.45, 1.0, cover)
    }
}

/// 날씨에 맞는 구름층: 바닥 높이(m), 두께(m), 덮은 정도, 짙기(1/m).
pub fn deck(now: [f32; 4]) -> [f32; 4] {
    let s = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let (c, rain, snow) = (now[1], now[2].clamp(0.0, 1.0), now[3].clamp(0.0, 1.0));
    let over = s(0.45, 0.90, c);
    let pts = [(0.0, 0.0), (0.10, 0.05), (0.30, 0.30), (0.86, 1.08), (1.0, 1.7)];
    let mut cover = 1.7;
    for w in pts.windows(2) {
        if c >= w[0].0 && c <= w[1].0 {
            cover = l(w[0].1, w[1].1, (c - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    // 비구름은 낮고 두껍다. 눈구름은 그보다 옅고 고르다
    let lo = l(l(l(1300.0, 900.0, over), 610.0, rain), 700.0, snow);
    let thick = l(l(640.0, 520.0, over), 850.0, rain.max(snow));
    [lo, thick, cover, l(0.0165, 0.020, over)]
}

/// 그림자 지도의 칸 수와 덮는 반지름(m)
const SHADE: usize = 224;
const REACH: f32 = 9000.0;
#[derive(Default)]
struct Last {
    at: Vec3,
    drift: Vec2,
    dir: Vec3,
    cover: f32,
    age: f32,
    origin: Vec2,
}
/// 해에서 본 구름의 그늘을 그려 햇빛에 씌운다. 구름이 흐르는 만큼은 그림을 옮기기만 하고, 해나 날씨가 달라졌을 때 다시 그린다.
#[allow(clippy::too_many_arguments)]
fn shade(time: Res<Time>, c: Res<Climate>, seats: Res<Seats>, st: Res<WorldState>, eye: Query<&Transform, (With<Camera3d>, With<bevy::pbr::AtmosphereSettings>, Without<crate::sky::Sun>)>, mut images: ResMut<Assets<Image>>, mut sun: Query<&mut Transform, With<crate::sky::Sun>>, mut last: Local<Last>) {
    let (Some(eye), Ok(mut t)) = (eye.iter().next(), sun.single_mut()) else { return };
    let dir = t.back().as_vec3();
    let drift = Vec2::new(st.drift.x, st.drift.y);
    let l = &mut *last;
    l.age += time.delta_secs();
    let [lo, thick, cover, _] = st.deck;
    // 지도를 만든 뒤로 구름이 흘러간 거리
    let gone = l.drift - drift;
    let mid = l.at + Vec3::new(gone.x, 0.0, gone.y);
    let far = (eye.translation - mid).with_y(0.0).length() > 1500.0 || l.origin != st.origin;
    let turn = l.dir.dot(dir) < 0.99996;
    if far || (turn || (l.cover - cover).abs() > 0.01) && l.age > 0.4 {
        (l.age, l.at, l.drift, l.dir, l.cover, l.origin) = (0.0, eye.translation.with_y(0.0), drift, dir, cover, st.origin);
        let (x, y) = (t.right().as_vec3(), t.up().as_vec3());
        let mut px = vec![255u8; SHADE * SHADE];
        // 비구름이 하늘을 덮으면 햇빛 자체가 이미 약하므로 그림자를 풀고, 해가 아주 낮을 때도 푼다
        let deep = 0.66 * (1.0 - ((c.now[1] - 0.45) / 0.4).clamp(0.0, 1.0)) * ((dir.y - 0.05) / 0.12).clamp(0.0, 1.0);
        if deep > 0.0 && cover > 0.0 {
            let h = lo + thick * 0.3;
            for j in 0..SHADE {
                for i in 0..SHADE {
                    let u = Vec2::new(i as f32 + 0.5, j as f32 + 0.5) / SHADE as f32 * 2.0 - 1.0;
                    let edge = ((1.0 - u.x.abs().max(u.y.abs())) / 0.08).clamp(0.0, 1.0);
                    // 엔진은 빛의 위쪽을 그림의 아래쪽으로 읽지 않는다: uv = (-x, y) / 2 + 0.5
                    let p = l.at + (x * -u.x + y * u.y) * REACH;
                    let q = p + dir * ((h - p.y) / dir.y);
                    let k = seats.thick(Vec2::new(q.x, q.z) + st.origin + drift, cover);
                    px[j * SHADE + i] = ((1.0 - deep * (1.0 - (-k * 7.0).exp()) * edge) * 255.0) as u8;
                }
            }
        }
        if let Some(mut m) = images.get_mut(&seats.shade) {
            m.data = Some(px);
        }
    }
    let gone = l.drift - drift;
    t.translation = l.at + Vec3::new(gone.x, 0.0, gone.y);
    t.scale = Vec3::splat(REACH);
}

fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let dir = assets_dir().join("textures");
    let repeat = || {
        let r = ImageAddressMode::Repeat;
        ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: r, address_mode_v: r, address_mode_w: r, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, ..default() })
    };
    let raw = |n: &str| std::fs::read(dir.join(n)).unwrap_or_else(|e| panic!("{n}: {e}"));
    let mut vol = Image::new(Extent3d { width: 128, height: 64, depth_or_array_layers: 128 }, TextureDimension::D3, raw("cloud_vol.bin"), TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    vol.sampler = repeat();
    let px = raw("cloud_map.bin");
    let (d, levels) = mips(px.clone(), MAP, MAP, false, false);
    let mut seat = Image::new_uninit(Extent3d { width: MAP as u32, height: MAP as u32, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    seat.data = Some(d);
    seat.texture_descriptor.mip_level_count = levels;
    seat.sampler = repeat();
    let shade = Image::new(Extent3d { width: SHADE as u32, height: SHADE as u32, depth_or_array_layers: 1 }, TextureDimension::D2, vec![255; SHADE * SHADE], TextureFormat::R8Unorm, RenderAssetUsages::all());
    commands.insert_resource(Seats { px, vol: images.add(vol), seat: images.add(seat), shade: images.add(shade) });
}
fn hang(mut commands: Commands, seats: Res<Seats>, sun: Query<Entity, With<crate::sky::Sun>>) {
    for e in &sun {
        commands.entity(e).insert(DirectionalLightTexture { image: seats.shade.clone(), tiled: true });
    }
}

pub struct CloudPlugin;
impl Plugin for CloudPlugin {
    fn build(&self, app: &mut App) {
        let sh = compose(concat!(include_str!("shaders/common.wesl"), include_str!("shaders/cloud.wesl")), "seoul/cloud.wesl");
        app.world_mut().resource_mut::<Assets<Shader>>().insert(&H_CLOUD, sh).unwrap();
        app.add_plugins(MaterialPlugin::<Mat<Cloud>>::default()).add_systems(PreStartup, load).add_systems(PostStartup, hang).add_systems(PostUpdate, shade.before(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deck_follows_weather() {
        let clear = deck([2.7, 0.30, 0.0, 0.0]);
        let rain = deck([22.0, 1.0, 1.0, 0.0]);
        assert!(clear[0] > 1000.0 && clear[2] < 0.5);
        assert!(rain[0] < 700.0 && rain[2] > 1.35, "비 오는 날은 빈틈없이 덮인다");
    }
}
