//! 발밑의 풀: 지표 칸(2 m)마다 풀잎이 난 조각을 세운다. 공원 잔디, 강변의 억새, 숲 바닥이 저마다 다르다.
use crate::{gfx::*, stream::*};
use bevy::{light::NotShadowCaster, math::DVec3, mesh::MeshTag, prelude::*};
use seoul_world::{
    data::TILE,
    mesh::MeshBuf,
    util::Rng,
};
use std::collections::HashMap;

/// 풀을 세우는 거리(m)와 잎이 촘촘한 거리
const FAR: f32 = 30.0;
const NEAR: f32 = 10.0;
const SIZE: f32 = 2.0;
const SORTS: usize = 4;

#[derive(Resource)]
struct Tufts([Vec<Handle<Mesh>>; 4]);
pub struct GrassPlugin;
impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(PostUpdate, lawn.in_set(Placing).before(TransformSystems::Propagate));
    }
}

/// 2 m 네모에 풀잎을 심는다 (round: 네모를 채우지 않고 둥근 덤불 몇 개로). uv=(잎마다 다른 값, 밑에서 잰 높이 몫), 높이는 최고 1 m
fn patch(seed: u64, blades: usize, wide: f32, fine: bool, round: bool) -> MeshBuf {
    let mut r = Rng::new(seed);
    let mut m = MeshBuf { exact: true, ..default() };
    // 풀은 고르게 나지 않고 포기로 모여 난다
    let hubs: Vec<[f32; 2]> = (0..26).map(|_| [r.range(-1.0, 1.0), r.range(-1.0, 1.0)]).collect();
    for _ in 0..blades {
        let c = hubs[r.below(26) as usize];
        let loose = r.f() < 0.45;
        let mut g = || r.f() + r.f() + r.f() - 1.5;
        let (x, z, k) = if round {
            // 가운데가 우거지고 가로 갈수록 낮고 성근 덤불 다섯
            let (u, v) = (g() * 0.46, g() * 0.46);
            let c = hubs[r.below(5) as usize];
            (c[0] * 0.8 + u, c[1] * 0.8 + v, (1.1 - (u * u + v * v).sqrt() * 1.5).max(0.25))
        } else if loose {
            (r.range(-1.08, 1.08), r.range(-1.08, 1.08), 1.0)
        } else {
            (c[0] + g() * 0.16, c[1] + g() * 0.16, 1.0)
        };
        let a = r.f() * std::f32::consts::TAU;
        let (sn, cs) = a.sin_cos();
        let h = (0.45 + 0.55 * r.f() * r.f().max(0.4)) * k;
        let bend = r.range(0.10, 0.62) * h;
        let w = wide * r.range(0.7, 1.25);
        let id = r.f();
        // 잎은 a 쪽으로 휘고 그와 직각으로 넓다
        let p = |t: f32, side: f32| {
            let o = bend * t * t;
            let k = w * (1.0 - t * 0.85) * side;
            [x + cs * o * 0.14 - sn * k, h * (t - 0.18 * t * t * (bend / h)), z + sn * o * 0.14 + cs * k]
        };
        // 땅과 같은 빛을 받도록 법선은 위를 많이 본다
        let n = Vec3::new(cs * 0.55, 1.0, sn * 0.55).normalize().to_array();
        let b = m.pos.len() as u32;
        let steps: &[f32] = if fine { &[0.0, 0.5] } else { &[0.0] };
        for t in steps {
            for side in [-1.0, 1.0] {
                m.v(p(*t, side), n, [id, *t], [1.0; 4]);
            }
        }
        m.v(p(1.0, 0.0), n, [id, 1.0], [1.0; 4]);
        if fine {
            m.idx.extend([b, b + 1, b + 3, b, b + 3, b + 2, b + 2, b + 3, b + 4]);
        } else {
            m.idx.extend([b, b + 1, b + 2]);
        }
    }
    m
}
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let mut make = |n: usize, w: f32, fine: bool, round: bool| (0..SORTS).map(|i| meshes.add(to_mesh(patch(i as u64 * 7 + n as u64, n, w, fine, round)).unwrap())).collect();
    commands.insert_resource(Tufts([make(1700, 0.0042, true, false), make(520, 0.0105, false, false), make(900, 0.0050, true, true), make(300, 0.0115, false, true)]));
}
/// 지표 갈래마다 풀의 키(m), 난 칸의 몫, 덤불로 나는지.
fn kind(v: u8) -> Option<(f32, f32, bool)> {
    if v & 0xE0 != 0 {
        return None;
    }
    Some(match v & 31 {
        1 | 15 => (0.085, 1.0, false),
        2 => (0.17, 0.30, true),
        5 => (0.36, 0.7, true),
        14 => (0.70, 0.95, true),
        _ => return None,
    })
}
type Key = (i32, i32);
#[allow(clippy::type_complexity)]
fn lawn(mut commands: Commands, st: Res<crate::gfx::WorldState>, eye: Res<Eye>, map: Res<Map>, tiles: Res<Tiles>, save: Res<crate::save::Save>, tufts: Res<Tufts>, mats: Res<Mats>, mut up: Local<HashMap<Key, (Entity, u8, f32, u8)>>, mut last: Local<(DVec3, usize)>, mut tf: Query<&mut Transform>) {
    let (ex, ez) = (eye.pos.x as f32, eye.pos.z as f32);
    let agl = eye.pos.y as f32 - map.0.height(ex, ez);
    let on = agl < 26.0 && save.opts.quality > 0 && st.snow < 0.55; // 눈이 쌓이면 풀은 묻힌다
    if last.0.distance_squared(eye.pos) < 0.25 && last.1 == tiles.0.len() && on != up.is_empty() {
        return;
    }
    *last = (eye.pos, tiles.0.len());
    let far = if save.opts.quality > 1 { FAR + 8.0 } else { FAR };
    let mut want: HashMap<Key, (u8, f32)> = default();
    if on {
        let n = (far / SIZE) as i32 + 1;
        let (cx, cz) = ((ex / SIZE).floor() as i32, (ez / SIZE).floor() as i32);
        for j in -n..=n {
            for i in -n..=n {
                let k = (cx + i, cz + j);
                let p = [(k.0 as f32 + 0.5) * SIZE, (k.1 as f32 + 0.5) * SIZE];
                let d = ((p[0] - ex).powi(2) + (p[1] - ez).powi(2) + agl * agl).sqrt();
                if d < far {
                    want.insert(k, (if d < NEAR + if up.get(&k).is_some_and(|u| u.1 == 0) { 1.5 } else { 0.0 } { 0 } else { 1 }, d));
                }
            }
        }
    }
    up.retain(|k, v| {
        let stay = want.contains_key(k);
        if !stay && v.0 != Entity::PLACEHOLDER {
            commands.entity(v.0).despawn();
        }
        stay
    });
    let cover = |x: f32, z: f32| {
        let t = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        tiles.0.get(&t).map(|q| q.cover_at(x - t.0 as f32 * TILE, z - t.1 as f32 * TILE))
    };
    for (k, (lod, d)) in want {
        // 끝자락에서는 땅에서 서서히 돋아난다
        let rise = ((far - d) / 7.0).clamp(0.02, 1.0);
        if let Some((e, l, tall, set)) = up.get_mut(&k) {
            if *e == Entity::PLACEHOLDER {
                continue;
            }
            if let Ok(mut t) = tf.get_mut(*e) {
                let y = *tall * rise;
                if (t.scale.y - y).abs() > 0.004 {
                    t.scale.y = y;
                }
            }
            if *l != lod {
                *l = lod;
                commands.entity(*e).insert(Mesh3d(tufts.0[(*set + lod) as usize][(k.0 * 3 + k.1 * 5).rem_euclid(SORTS as i32) as usize].clone()));
            }
            continue;
        }
        let (x, z) = ((k.0 as f32 + 0.5) * SIZE, (k.1 as f32 + 0.5) * SIZE);
        let Some(v) = cover(x, z) else { continue };
        let mut r = Rng::new((k.0 as u64) << 32 ^ k.1 as u32 as u64);
        let Some((mut tall, _, bush)) = kind(v).filter(|q| r.f() < q.1) else {
            up.insert(k, (Entity::PLACEHOLDER, 0, 0.0, 0));
            continue;
        };
        tall *= r.range(0.75, 1.3);
        // 길가와 만나는 칸은 밟혀서 낮다
        let edge = [(-SIZE, 0.0), (SIZE, 0.0), (0.0, -SIZE), (0.0, SIZE)].iter().filter(|o| cover(x + o.0, z + o.1).is_none_or(|v| kind(v).is_none())).count();
        if edge > 2 {
            up.insert(k, (Entity::PLACEHOLDER, 0, 0.0, 0));
            continue;
        }
        if edge > 0 {
            tall *= 0.6;
        }
        let h = |x: f32, z: f32| map.0.height(x, z);
        let n = Vec3::new(h(x - 1.0, z) - h(x + 1.0, z), 2.0, h(x, z - 1.0) - h(x, z + 1.0)).normalize();
        // 한강 둔치의 콘크리트 호안과 돌 비탈에는 풀이 드문드문하다 (ground.wesl의 bank와 같은 자리)
        let up_water = h(x, z) - 1.5;
        if up_water < 5.0 && 1.0 - n.y > 0.030 && (up_water < 1.6 || seoul_world::yard::shore(x, z) > 0.0) && r.f() > 0.08 {
            up.insert(k, (Entity::PLACEHOLDER, 0, 0.0, 0));
            continue;
        }
        let turn = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(if bush { r.f() * std::f32::consts::TAU } else { r.below(4) as f32 * std::f32::consts::FRAC_PI_2 });
        let shrink = if edge > 0 { 0.86 } else { 1.0 };
        let t = Transform::from_rotation(turn).with_scale(Vec3::new(shrink, tall * rise, shrink));
        let y = (h(x - 1.0, z) + h(x + 1.0, z) + h(x, z - 1.0) + h(x, z + 1.0)) * 0.25;
        let tag = r.below(256) | (v as u32 & 31) << 8;
        let set = bush as u8 * 2;
        let m = tufts.0[(set + lod) as usize][(k.0 * 3 + k.1 * 5).rem_euclid(SORTS as i32) as usize].clone();
        let e = commands.spawn((Mesh3d(m), mats.grass.clone(), t, MeshTag::new(tag), WorldPos(DVec3::new(x as f64, y as f64 + 0.005, z as f64)), NotShadowCaster)).id();
        up.insert(k, (e, lod, tall, set));
    }
}
