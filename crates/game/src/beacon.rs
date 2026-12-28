//! 멀리서도 보이는 등불: 활주로 등, 진입등, 가로등, 높은 건물의 항공 장애등, 비행기 등.
use crate::{gfx::{Mats, to_mesh}, stream::{Map, WorldPos}};
use bevy::{light::NotShadowCaster, math::DVec3, prelude::*};
use seoul_world::{World, data::TileData, mesh::MeshBuf, props};

pub const STREET: u8 = 0;
const RUNWAY: u8 = 1;
const APPROACH: u8 = 2;
const TOWER: u8 = 3;
const STROBE: u8 = 4;
const NAV: u8 = 5;
const RABBIT: u8 = 6;
const TAXI: u8 = 7;
const LANDING: u8 = 8;
const UP: Vec3 = Vec3::Y;
const WHITE: [f32; 3] = [1.0, 0.93, 0.78];
const GREEN: [f32; 3] = [0.10, 1.0, 0.42];
const RED: [f32; 3] = [1.0, 0.07, 0.04];
const AMBER: [f32; 3] = [1.0, 0.62, 0.14];

/// 등불 하나. dir=비추는 쪽 (위쪽이면 사방에서 보인다)
fn dot(m: &mut MeshBuf, p: Vec3, dir: Vec3, c: [f32; 3], kind: u8) {
    let b = m.pos.len() as u32;
    for uv in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
        m.v(p.into(), dir.into(), uv, [c[0], c[1], c[2], (kind as f32 + 0.5) / 16.0]);
    }
    m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
}

/// 타일의 등불: 가로등, 유도로 등, 100 m 넘는 건물 꼭대기의 붉은 등.
pub fn tile(w: &World, t: &TileData, lod: u8, posts: &[[f32; 3]]) -> MeshBuf {
    let mut m = MeshBuf::default();
    let lamp = |i: usize| if i % 5 < 3 { [1.0, 0.72, 0.42] } else { [1.0, 0.88, 0.70] };
    if lod == 0 {
        for (i, p) in posts.iter().enumerate() {
            dot(&mut m, Vec3::from(*p) - UP * 0.05, UP, lamp(i), STREET);
        }
    } else if lod < 3 {
        for (i, p) in props::lamp_points(w, t, lod).into_iter().enumerate() {
            dot(&mut m, p.into(), UP, lamp(i), STREET);
        }
    }
    for p in if lod < 3 { props::taxi_points(w, t, if lod < 2 { 22.0 } else { 44.0 }) } else { vec![] } {
        dot(&mut m, p.into(), UP, [0.12, 0.32, 1.0], TAXI);
    }
    for b in t.buildings.iter().filter(|b| b.height + b.lift > 95.0 && b.kind != 12) {
        let n = b.pts.len() as f32;
        let c = b.pts.iter().fold(Vec2::ZERO, |s, p| s + Vec2::from(*p) / n);
        let top = b.base + b.lift + b.height + 2.2;
        let phase = b.seed as f32 / 255.0;
        // 모서리 가운데 가장 먼 둘
        let far = b.pts.iter().map(|p| Vec2::from(*p)).max_by(|a, b| a.distance(c).total_cmp(&b.distance(c))).unwrap_or(c);
        let other = b.pts.iter().map(|p| Vec2::from(*p)).max_by(|a, b| a.distance(far).total_cmp(&b.distance(far))).unwrap_or(c);
        for q in [far, other] {
            let q = q.lerp(c, 0.06);
            dot(&mut m, Vec3::new(q.x, top, q.y), UP, [1.0, phase, 0.0], TOWER);
        }
    }
    m
}

/// 활주로 하나의 등. 원점은 활주로 한가운데.
fn runway(w: &World, r: &seoul_world::data::Runway) -> (DVec3, MeshBuf) {
    let mut m = MeshBuf::default();
    let (a, b) = (Vec2::from(r.a), Vec2::from(r.b));
    let mid = (a + b) * 0.5;
    let at = |q: Vec2, up: f32| Vec3::new(q.x - mid.x, w.height(q.x, q.y).max(r.y) + up, q.y - mid.y);
    let flat = |d: Vec2| Vec3::new(d.x, 0.0, d.y);
    let big = r.w > 40.0;
    let long = a.distance(b);
    for (a, b) in [(a, b), (b, a)] {
        let d = (b - a) / long;
        let side = Vec2::new(-d.y, d.x);
        // 옆줄과 중심선: 끝 600 m는 노랗게, 끝 300 m 중심선은 붉게
        let mut s = 0.0;
        while s <= long {
            let left = long - s;
            let c = if left < 600.0f32.min(long * 0.33) { AMBER } else { WHITE };
            dot(&mut m, at(a + d * s + side * (r.w * 0.5 + 1.2), 0.45), (flat(-d) + UP * 0.25).normalize(), c, RUNWAY);
            dot(&mut m, at(a + d * s - side * (r.w * 0.5 + 1.2), 0.45), (flat(-d) + UP * 0.25).normalize(), c, RUNWAY);
            s += if big { 60.0 } else { 40.0 };
        }
        if big {
            let mut s = 30.0;
            while s < long {
                let left = long - s;
                let c = if left < 300.0 || left < 900.0 && (s / 30.0) as i32 % 2 == 0 { RED } else { WHITE };
                dot(&mut m, at(a + d * s, 0.12), (flat(-d) + UP * 0.25).normalize(), c, TAXI);
                s += 30.0;
            }
            // 접지대
            for i in 1..=15 {
                for k in [-1.0f32, 1.0] {
                    for j in 0..3 {
                        dot(&mut m, at(a + d * (i as f32 * 60.0) + side * k * (9.0 + 1.5 * j as f32), 0.12), (flat(-d) + UP * 0.25).normalize(), WHITE, TAXI);
                    }
                }
            }
        }
        // 활주로 끝: 들어오는 쪽에서는 초록, 안쪽에서는 빨강
        let n = (r.w / 3.0).round() as i32;
        for i in 0..=n {
            let q = side * (i as f32 / n as f32 - 0.5) * r.w;
            dot(&mut m, at(a - d * 1.5 + q, 0.35), (flat(-d) + UP * 0.25).normalize(), GREEN, APPROACH);
            dot(&mut m, at(a - d * 1.0 + q, 0.35), (flat(d) + UP * 0.25).normalize(), RED, RUNWAY);
        }
        if big {
            // 진입등: 30 m마다 다섯 개, 300 m에 가로대, 차례로 달리는 섬광
            for i in 1..=24 {
                let c = a - d * (30.0 * i as f32);
                let y = 0.6 + 0.02 * i as f32;
                for j in -2..=2 {
                    dot(&mut m, at(c + side * (j as f32 * 1.1), y), (flat(-d) + UP * 0.2).normalize(), WHITE, APPROACH);
                }
                if i == 10 {
                    for j in (4..=15).step_by(2) {
                        for k in [-1.0, 1.0] {
                            dot(&mut m, at(c + side * (k * j as f32), y), (flat(-d) + UP * 0.2).normalize(), WHITE, APPROACH);
                        }
                    }
                }
                if i > 10 {
                    dot(&mut m, at(c, y + 0.2), (flat(-d) + UP * 0.2).normalize(), [1.0, 1.0 - i as f32 / 24.0, 1.0], RABBIT);
                }
            }
        } else {
            for k in [-1.0, 1.0] {
                dot(&mut m, at(a - d * 3.0 + side * k * (r.w * 0.5 + 7.0), 0.7), (flat(-d) + UP * 0.2).normalize(), [1.0, 0.0, 1.0], STROBE);
            }
        }
    }
    (DVec3::new(mid.x as f64, 0.0, mid.y as f64), m)
}

/// 비행기 등: 왼쪽 빨강, 오른쪽 초록, 꼬리 흰색, 날개 끝 섬광, 동체 붉은 점멸, 앞의 착륙등.
pub fn craft(tip: Vec3, tail: Vec3, top: Vec3, nose: Vec3) -> MeshBuf {
    let mut m = MeshBuf::default();
    let left = Vec3::new(-tip.x, tip.y, tip.z);
    let ahead = |x: f32| Vec3::new(x, 0.12, -1.0).normalize();
    dot(&mut m, left, ahead(-0.8), RED, NAV);
    dot(&mut m, tip, ahead(0.8), GREEN, NAV);
    dot(&mut m, tail, Vec3::new(0.0, 0.1, 1.0).normalize(), [1.0, 0.95, 0.9], NAV);
    dot(&mut m, left + Vec3::Z * 0.15, UP, [1.0, 0.0, 1.0], STROBE);
    dot(&mut m, tip + Vec3::Z * 0.15, UP, [1.0, 0.0, 1.0], STROBE);
    dot(&mut m, top, UP, [1.0, 0.4, 0.0], TOWER);
    dot(&mut m, nose, Vec3::new(0.0, 0.0, -1.0), [1.0, 0.96, 0.88], LANDING);
    m
}

/// 차의 등화가 길에 드리우는 빛과 눈부심. 원점은 범퍼 아래 땅이고, 앞은 -z를 비춘다 (뒤는 +z).
pub fn car(front: bool, bike: bool) -> MeshBuf {
    let mut m = MeshBuf::default();
    let (hw, l, c, kind) = if front { (2.6, 17.0, [0.34, 0.31, 0.26], 9) } else { (1.7, 4.2, [0.20, 0.010, 0.006], 10) };
    let k = if bike { 0.5 } else { 1.0 };
    let s = if front { -1.0 } else { 1.0 };
    for (x, y) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
        m.v([(x - 0.5) * 2.0 * hw * (0.5 + 0.5 * k), 0.045 + 0.03 * y, s * y * l], [0.0, 1.0, 0.0], [x, y], [c[0] * k, c[1] * k, c[2] * k, (kind as f32 + 0.5) / 16.0]);
    }
    m.idx.extend(if front { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] });
    for x in if bike { vec![0.0f32] } else { vec![-0.64, 0.64] } {
        dot(&mut m, Vec3::new(x, if front { 0.68 } else { 0.82 }, 0.0), Vec3::new(0.0, 0.05, s).normalize(), if front { [1.0, 0.95, 0.86] } else { [1.0, 0.05, 0.03] }, if front { 11 } else { 12 });
    }
    m
}

pub struct BeaconPlugin;
impl Plugin for BeaconPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}
fn setup(mut commands: Commands, map: Res<Map>, mats: Res<Mats>, mut meshes: ResMut<Assets<Mesh>>) {
    for r in &map.0.meta.runways {
        let (at, m) = runway(&map.0, r);
        if let Some(m) = to_mesh(m) {
            commands.spawn((Mesh3d(meshes.add(m)), mats.beacon.clone(), WorldPos(at), Transform::default(), NotShadowCaster));
        }
    }
}
