//! 움직임과 물기: 셔터가 열린 동안의 번짐, 렌즈 가장자리, 젖은 길에서 바퀴가 올리는 물보라.
use crate::{gfx::*, player::*, stream::*, town::Town};
use bevy::{
    light::NotShadowCaster,
    math::DVec3,
    mesh::MeshTag,
    post_process::{
        effect_stack::{ChromaticAberration, Vignette},
        motion_blur::MotionBlur,
    },
    prelude::*,
};
use seoul_world::mesh::MeshBuf;

pub struct LensPlugin;
impl Plugin for LensPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(PostUpdate, (shutter, spray).after(Placing).before(TransformSystems::Propagate));
    }
}

/// 셔터가 열려 있는 시간(초). 1/110초쯤이면 옆으로 스치는 거리만 가볍게 번진다
const OPEN: f32 = 1.0 / 110.0;
#[allow(clippy::type_complexity)]
fn shutter(mut commands: Commands, time: Res<Time>, save: Res<crate::save::Save>, eye: Res<Eye>, cs: Res<CamState>, cam: Query<(Entity, Option<&MotionBlur>, Has<Vignette>), With<Cam>>, mut last: Local<(DVec3, Quat)>) {
    let Ok((e, now, lens)) = cam.single() else { return };
    let dt = time.delta_secs().max(1e-3);
    // 장면이 바뀌거나 자리를 옮긴 순간에는 번지지 않는다
    let cut = (cs.pos - last.0).length() as f32 > 3.0 + eye.vel.length() * dt * 3.0 || cs.rot.angle_between(last.1) > 0.35;
    *last = (cs.pos, cs.rot);
    let fine = save.opts.quality > 0;
    if save.opts.blur && fx() >> 10 & 1 == 1 {
        let m = MotionBlur { shutter_angle: if cut { 0.0 } else { (OPEN / dt).min(0.5) }, samples: if fine { 4 } else { 2 } };
        if now.is_none_or(|n| n.shutter_angle != m.shutter_angle || n.samples != m.samples) {
            commands.entity(e).insert(m);
        }
    } else if now.is_some() {
        commands.entity(e).remove::<MotionBlur>();
    }
    if !lens && fx() >> 11 & 1 == 1 {
        commands.entity(e).insert((Vignette { intensity: 0.16, radius: 0.95, smoothness: 3.0, ..default() }, ChromaticAberration { intensity: 0.0016, ..default() }));
    }
}

/// 물보라 자리. 차마다 하나씩 빌려 쓴다.
#[derive(Resource)]
struct Plumes(Vec<Entity>);
const MOST: usize = 14;
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mats: Res<Mats>) {
    // 뒷바퀴 축에서 뒤로 뻗는 얇은 막들: 옆에서는 세로 막이, 뒤에서는 가로 막이 보인다. uv=(축에서 잰 거리, 높이 몫), 색 r=좌우
    let mut m = MeshBuf { exact: true, ..default() };
    let mut sheet = |p: [[f32; 3]; 4], n: [f32; 3], u: [[f32; 2]; 4], r: [f32; 4]| {
        let b = m.pos.len() as u32;
        for i in 0..4 {
            m.v(p[i], n, u[i], [r[i], 0.0, 0.0, 1.0]);
        }
        m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    };
    let (len, tall) = (6.4f32, |z: f32| 0.55 + 0.20 * z);
    for x in [-1.0f32, -0.55, 0.55, 1.0] {
        for i in 0..4 {
            let (a, b) = (i as f32 / 4.0 * len, (i + 1) as f32 / 4.0 * len);
            let w = |z: f32| x * (0.86 + 0.10 * z);
            sheet([[w(a), 0.0, a], [w(b), 0.0, b], [w(b), tall(b), b], [w(a), tall(a), a]], [x.signum(), 0.0, 0.0], [[a, 0.0], [b, 0.0], [b, 1.0], [a, 1.0]], [x * 0.5 + 0.5; 4]);
        }
    }
    for z in [0.35f32, 0.8, 1.35, 2.0, 2.8, 3.8, 5.0] {
        let w = 1.05 + 0.13 * z;
        for (l, r) in [(-1.0f32, 0.0f32), (0.0, 1.0)] {
            sheet([[l * w, 0.0, z], [r * w, 0.0, z], [r * w, tall(z), z], [l * w, tall(z), z]], [0.0, 0.0, 1.0], [[z, 0.0], [z, 0.0], [z, 1.0], [z, 1.0]], [l * 0.5 + 0.5, r * 0.5 + 0.5, r * 0.5 + 0.5, l * 0.5 + 0.5]);
        }
    }
    let mesh = meshes.add(to_mesh(m).unwrap());
    let list = (0..MOST).map(|_| commands.spawn((Mesh3d(mesh.clone()), mats.spray.clone(), Transform::default(), Visibility::Hidden, MeshTag::new(0), NotShadowCaster)).id()).collect();
    commands.insert_resource(Plumes(list));
}
fn spray(o: Res<Origin>, st: Res<WorldState>, cam: Res<CamState>, p: Res<Player>, town: Res<Town>, pool: Res<Plumes>, mut q: Query<(&mut Transform, &mut Visibility, &mut MeshTag)>) {
    let wet = ((st.wet - 0.35) / 0.4).clamp(0.0, 1.0);
    let mut list: Vec<(f32, Transform, u32)> = vec![];
    if wet > 0.0 {
        let mut add = |at: DVec3, rot: Quat, v: f32, axle: f32, half: f32, tall: f32, seed: u32| {
            let force = wet * ((v - 5.0) / 14.0).clamp(0.0, 1.0);
            let d = (at - cam.pos).length() as f32;
            if force > 0.02 && d < 110.0 {
                let long = 0.45 + 0.55 * (v / 20.0).min(1.3);
                let t = Transform::from_translation(o.local(at) + rot * Vec3::new(0.0, 0.02, axle)).with_rotation(rot).with_scale(Vec3::new(half / 0.86, tall, long));
                list.push((d, t, (force * 255.0) as u32 | (seed & 255) << 8));
            }
        };
        if p.car_here {
            let (cp, cq) = p.car.shown();
            let low = p.car.wheels.iter().filter(|w| w.contact).count() > 1;
            if low {
                let r = p.car.hub(2);
                add(cp - (cq * Vec3::Y * (p.car.spec.radius - r.y)).as_dvec3(), cq, p.car.speed().abs(), r.z, r.x.abs(), 1.0, 7);
            }
        }
        for c in &town.traffic.list {
            let r = crate::town::wheels(c.kind)[1];
            let big = matches!(c.kind, seoul_sim::traffic::Kind::Bus | seoul_sim::traffic::Kind::Truck);
            add(c.pos.as_dvec3(), Quat::from_rotation_y(-c.yaw) * Quat::from_rotation_x(c.pitch), c.v, r.2, r.0.max(0.14), if big { 1.45 } else { 1.0 }, c.look);
        }
    }
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, e) in pool.0.iter().enumerate() {
        let Ok((mut t, mut v, mut tag)) = q.get_mut(*e) else { continue };
        if let Some(x) = list.get(i) {
            *t = x.1;
            tag.set_if_neq(MeshTag::new(x.2));
            v.set_if_neq(Visibility::Visible);
        } else {
            v.set_if_neq(Visibility::Hidden);
        }
    }
}
