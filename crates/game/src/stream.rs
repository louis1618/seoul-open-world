//! 타일 스트리밍. 가까울수록 자세한 메시를 백그라운드에서 만들어 바꿔 끼우고, 로딩 화면은 없다.
use crate::{gfx::*, lod::*, models::Models, rays::Sort};
use bevy::{
    camera::visibility::RenderLayers,
    mesh::MeshTag,
    light::{NotShadowCaster, NotShadowReceiver},
    math::DVec3,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future},
};
use seoul_world::{World, city, net::{EdgeId, Net, NetEdge, tile_edges}, collide::{Colliders, TileCollider}, data::{TILE, TileData}, mesh::MeshBuf, parked::Car as Parked, props, roads};
use seoul_sim::traffic::Kind;
use std::{collections::HashMap, sync::Arc};

#[derive(Resource, Clone)]
pub struct Map(pub Arc<World>);

/// 화면 좌표의 기준점(월드 미터). 멀리 가면 옮겨서 떨림을 막는다.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Origin(pub DVec3);
impl Origin {
    pub fn local(&self, p: DVec3) -> Vec3 {
        (p - self.0).as_vec3()
    }
}
/// 월드 좌표에 붙어 있는 물체.
#[derive(Component, Clone, Copy)]
pub struct WorldPos(pub DVec3);

/// 지금 보고 있는 곳.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Eye {
    pub pos: DVec3,
    pub vel: Vec3,
}

#[derive(Resource)]
pub struct Col(pub Colliders);

/// 거리 단계: 이 거리(m) 안이면 0,1,2,3
pub const RINGS: [f32; 4] = [450.0, 2300.0, 6200.0, 12500.0];
#[derive(Resource)]
pub struct Stream {
    pub slots: HashMap<(i32, i32), Slot>,
    pub quality: f32,
    pub pending: usize,
    pub ready: bool,
}
#[derive(Default)]
pub struct Slot {
    have: Option<u8>,
    pub entity: Option<Entity>,
    task: Option<(u8, Task<Built>)>,
    /// 다 만들어 조금씩 세우고 있는 타일
    rise: Option<Box<Rise>>,
    /// 바닥 그림의 자리 (lod.rs의 Lots)
    seat: Option<u16>,
    /// 한 그루씩 세우는 나무
    trees: Vec<props::Inst>,
    /// 이 타일의 간판과 가게가 뿌리는 빛
    shine: Option<Arc<Vec<u8>>>,
    /// 간접광을 구할 높이 지도
    slab: Option<Arc<seoul_world::bounce::Slab>>,
    /// 숲 속 나무 자리
    wild: Vec<props::Inst>,
    cars: Vec<Parked>,
    /// 가게 앞 유리 자리와 그것을 나눠 그리는 묶음
    pub shops: Option<crate::shops::Row>,
    /// 가게 앞과 골목에 놓인 물건
    pub items: Vec<seoul_world::clutter::Item>,
}
impl Stream {
    pub fn slabs(&self) -> impl Iterator<Item = (&(i32, i32), &Arc<seoul_world::bounce::Slab>)> {
        self.slots.iter().filter_map(|(k, s)| Some((k, s.slab.as_ref()?)))
    }
}
/// 둘레 3x3 타일의 빛을 더해 둔 빛 지도.
#[derive(Resource, Default)]
pub struct Shine {
    sum: Vec<[f32; 3]>,
    on: HashMap<(i32, i32), Arc<Vec<u8>>>,
}
impl Shine {
    /// 그 자리 땅이 받는 불빛 (흰 간판을 1로). 아직 없으면 None
    pub fn at(&self, x: f32, z: f32) -> Option<f32> {
        let cell = TILE / seoul_world::shine::CELLS as f32;
        let at = |v: f32| ((v / cell).floor() as i64).rem_euclid(LIT as i64) as usize;
        let k = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        let q = self.on.contains_key(&k).then(|| self.sum[at(z) * LIT + at(x)])?;
        Some((q[0] * 0.35 + q[1] * 0.5 + q[2] * 0.15).max(0.0))
    }
    fn add(&mut self, k: (i32, i32), v: &[u8], sign: f32) {
        use seoul_world::shine::*;
        self.sum.resize(LIT * LIT, [0.0; 3]);
        let at = |t: i32, i: usize| (t * CELLS as i32 + i as i32 - EDGE as i32).rem_euclid(LIT as i32) as usize;
        for j in 0..WIDE {
            let row = at(k.1, j) * LIT;
            for i in 0..WIDE {
                let q = &mut self.sum[row + at(k.0, i)];
                for (a, b) in q.iter_mut().zip(&v[(j * WIDE + i) * 3..]) {
                    *a += unpack(*b) * sign;
                }
            }
        }
    }
    /// 있어야 할 타일에 맞춘다. 달라졌으면 새 그림을 돌려준다.
    fn update(&mut self, want: HashMap<(i32, i32), Arc<Vec<u8>>>) -> Option<Vec<u8>> {
        use seoul_world::shine::*;
        let old: Vec<_> = self.on.iter().filter(|(k, v)| !want.get(k).is_some_and(|w| Arc::ptr_eq(w, v))).map(|(k, v)| (*k, v.clone())).collect();
        let new: Vec<_> = want.iter().filter(|(k, _)| !self.on.contains_key(k) || old.iter().any(|o| o.0 == **k)).map(|(k, v)| (*k, v.clone())).collect();
        if old.is_empty() && new.is_empty() {
            return None;
        }
        for (k, v) in &old {
            self.add(*k, v, -1.0);
        }
        for (k, v) in &new {
            self.add(*k, v, 1.0);
        }
        self.on = want;
        let mut d = vec![0u8; LIT * LIT * 4];
        for (o, q) in d.chunks_exact_mut(4).zip(&self.sum) {
            for (a, e) in o.iter_mut().zip(q) {
                *a = pack(*e);
            }
        }
        for k in self.on.keys() {
            let at = |t: i32| (t * CELLS as i32).rem_euclid(LIT as i32) as usize;
            for j in 0..CELLS {
                for i in 0..CELLS {
                    d[((at(k.1) + j) * LIT + at(k.0) + i) * 4 + 3] = 255;
                }
            }
        }
        Some(d)
    }
}
#[derive(Default)]
struct Built {
    /// 가게 앞의 유리 자리
    shops: Option<(MeshBuf, Vec<city::Bay>)>,
    items: Vec<seoul_world::clutter::Item>,
    parts: Parts,
    /// 광선에 비칠 메시
    beams: Option<Mesh>,
    cover: Option<Vec<u8>>,
    inst: Vec<props::Inst>,
    cars: Vec<Parked>,
    /// 세운 차의 수
    parked: usize,
    wild: Vec<props::Inst>,
    trees: Vec<props::Inst>,
    lamps: Vec<[f32; 3]>,
    shine: Option<Vec<u8>>,
    slab: Option<Arc<seoul_world::bounce::Slab>>,
    tile: Option<Arc<TileData>>,
    collider: Option<Arc<TileCollider>>,
    edges: Vec<(EdgeId, NetEdge)>,
}
/// 만들어 둔 타일을 화면에 올리는 일. 한꺼번에 올리면 그 프레임이 멈칫하므로 숨겨 둔 채 여러 프레임에 나눠 세운 뒤 한 번에 바꿔 끼운다.
struct Rise {
    lod: u8,
    root: Entity,
    seat: Option<u16>,
    b: Built,
}
/// 한 프레임에 그래픽 메모리로 넘기는 양(바이트)과 새로 세우는 물체 수
const LOAD: usize = 5 << 20;
const BIRTHS: usize = 260;
/// 되풀이해 세우는 나무와 거리 시설의 메시.
#[derive(Resource)]
pub struct Kit {
    /// 가까이서 보는 나무와 조금 떨어져 보는 나무
    trees: Vec<[Handle<Mesh>; 2]>,
    /// 거리 시설
    things: Vec<Thing>,
}
struct Thing {
    /// 몸체, 유리, 빛나는 면
    mesh: [Option<Handle<Mesh>>; 3],
    /// 세모가 많은 몸체를 멀리서 대신하는 메시와 바뀌는 거리
    low: Option<(Handle<Mesh>, f32)>,
    far: f32,
}
/// 이 거리(m)까지 잎이 촘촘한 나무를, 그다음까지 중간 나무를 쓴다. 더 먼 나무는 조각마다 한 메시로 모은 그림 나무다 (props::cards).
const NEAR_TREE: f32 = 52.0;
const MID_TREE: f32 = 215.0;
fn kit(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    use seoul_world::trees::*;
    let trees = (0..KINDS).flat_map(|k| (0..VARIANTS as u32).map(move |v| (k, v))).map(|(k, v)| [0, 1].map(|l| meshes.add(to_mesh(grow(k, v, l)).unwrap()))).collect();
    commands.insert_resource(Kit { trees, things: things(&mut meshes) });
}
/// models/street.bin: 꼭짓점마다 색표 번호가 붙어 있다.
fn things(meshes: &mut Assets<Mesh>) -> Vec<Thing> {
    let (h, b) = crate::models::pack("models/street.bin");
    // 색 넷과 재질 갈래 (prop.wesl)
    let colors: Vec<[f32; 5]> = h["colors"].as_array().unwrap().iter().map(|c| std::array::from_fn(|i| c[i].as_f64().unwrap() as f32)).collect();
    let part = |name: String| {
        let q: Vec<usize> = h["parts"].get(&name)?.as_array()?.iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let (o, nv, ni) = (q[0], q[1], q[2]);
        let v = crate::models::f32s(&b[o..o + nv * 24]);
        let (ids, shade) = b[o + nv * 24..o + nv * 26].split_at(nv);
        let i = o + (nv * 26).next_multiple_of(4);
        let mut m = MeshBuf { idx: b[i..i + ni * 4].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect(), ..default() };
        for ((p, c), s) in v.chunks_exact(6).zip(ids).zip(shade) {
            let c = colors[*c as usize];
            m.v([p[0], p[1], p[2]], [p[3], p[4], p[5]], [c[4], 1.0 - *s as f32 / 255.0], [c[0], c[1], c[2], c[3]]);
        }
        // 정류장 끝의 광고판: 포스터가 놓일 자리를 적어 둔다 (glow.wesl)
        let ad: Vec<usize> = (0..m.pos.len()).filter(|i| name.ends_with("_l") && m.col[*i][0] > 0.9 && (m.col[*i][2] - 0.15).abs() < 0.02).collect();
        let span = |k: usize| ad.iter().fold((f32::MAX, f32::MIN), |a, i| (a.0.min(m.pos[*i][k]), a.1.max(m.pos[*i][k])));
        let ((y0, y1), (z0, z1)) = (span(1), span(2));
        for i in &ad {
            let (p, n) = (m.pos[*i], m.nor[*i]);
            let u = (p[2] - z0) / (z1 - z0);
            m.uv[*i] = [if n[0] > 0.0 { 1.0 - u } else { u }, (y1 - p[1]) / (y1 - y0)];
        }
        Some(m)
    };
    props::THINGS.iter().map(|(n, far)| {
        let [a, g, l] = ["", "_g", "_l"].map(|s| part(format!("{n}{s}")));
        // 바뀌는 거리에서 한 화소 반쯤 되는 칸으로 뭉친다
        let low = a.as_ref().filter(|m| m.idx.len() > 3 * 1100).and_then(|m| {
            let at = if *far > 200.0 { 90.0 } else { *far * 0.32 };
            Some((meshes.add(to_mesh(m.melt(at * 0.0013))?), at))
        });
        Thing { mesh: [a, g, l].map(|m| m.and_then(to_mesh).map(|m| meshes.add(m))), low, far: *far }
    }).collect()
}
fn plant(c: &mut ChildSpawnerCommands, list: &[props::Inst], kit: &Kit, mats: &Mats, k: f32) {
    let shade = || RenderLayers::layer(SHADE);
    for i in list {
        let t = Transform::from_xyz(i.at[0], i.at[1], i.at[2]).with_rotation(Quat::from_rotation_y((-i.dir[1]).atan2(i.dir[0]))).with_scale(Vec3::splat(i.scale));
        if let Some([_, b]) = kit.trees.get(i.id as usize) {
            // 가까운 나무는 grove가 따로 세운다
            c.spawn((Mesh3d(b.clone()), mats.leaf.clone(), t, MeshTag::new(i.tag), range(NEAR_TREE * k, MID_TREE * k)));
        } else if let Some(Thing { mesh: [a, g, l], low, far }) = kit.things.get((i.id - props::TREES) as usize) {
            let far = *far * k.min(1.05);
            match (a, low) {
                (Some(a), Some((low, at))) => {
                    c.spawn((Mesh3d(a.clone()), mats.prop.clone(), t, range(0.0, *at), NotShadowCaster));
                    c.spawn((Mesh3d(low.clone()), mats.prop.clone(), t, range(*at, far), Reach(3)));
                    c.spawn((Mesh3d(low.clone()), mats.shade.clone(), t, range(0.0, *at), Reach(3), shade()));
                }
                (Some(a), None) => { c.spawn((Mesh3d(a.clone()), mats.prop.clone(), t, range(0.0, far), Reach(3))); }
                _ => {}
            }
            if let Some(m) = g {
                c.spawn((Mesh3d(m.clone()), mats.glass.clone(), t, range(0.0, far), NotShadowCaster));
            }
            if let Some(m) = l {
                c.spawn((Mesh3d(m.clone()), mats.glow.clone(), t, range(0.0, far), NotShadowCaster));
            }
        }
    }
}

/// 세워 둔 차의 자세와 꼬리표. 등은 꺼져 있다.
fn still(v: &Parked) -> (Kind, Transform, MeshTag) {
    let kind = Kind::ALL[v.kind as usize];
    let t = Transform::from_xyz(v.at[0], v.at[1], v.at[2]).with_rotation(Quat::from_rotation_y((-v.dir[0]).atan2(-v.dir[1])) * Quat::from_rotation_x(v.pitch));
    (kind, t, MeshTag::new(crate::models::Look { paint: crate::town::coat(kind, v.look), blue: v.look & 1 == 1, id: (v.look >> 12) as u8, off: true, ..default() }.tag()))
}
/// 이보다 가까우면 바퀴까지 따로 있는 모형, 그다음까지는 중간 모형 (garage). 그보다 멀면 타일에 딸린 가벼운 모형, 더 멀면 윤곽만 남긴 모형.
const GARAGE: [f32; 3] = [20.0, 48.0, 150.0];
fn park(c: &mut ChildSpawnerCommands, list: &[Parked], models: &Models, k: f32) {
    for v in list {
        let (kind, t, tag) = still(v);
        let n = crate::town::model(kind);
        for (m, a, b) in [("low", GARAGE[1], GARAGE[2] * k), ("dot", GARAGE[2] * k, 1e6)] {
            c.spawn((Mesh3d(models.get(&format!("{n}_{m}"))), models.body.clone(), t, tag.clone(), range(a, b)));
        }
    }
}
/// 곁의 차만 자세한 모형으로 세운다.
fn garage(mut commands: Commands, eye: Res<Eye>, st: Res<Stream>, models: Res<Models>, mut up: Local<HashMap<Trunk, Entity>>, mut last: Local<(DVec3, usize)>) {
    let n: usize = st.slots.values().map(|s| s.cars.len()).sum();
    if last.0.distance_squared(eye.pos) < 1.0 && last.1 == n {
        return;
    }
    *last = (eye.pos, n);
    let mut want = HashMap::<Trunk, (DVec3, Parked)>::default();
    let r = [GARAGE[0], GARAGE[1]].map(|r| r as f64 + 3.0);
    for (k, s) in &st.slots {
        let o = DVec3::new(k.0 as f64 * TILE as f64, 0.0, k.1 as f64 * TILE as f64);
        let e = eye.pos - o;
        if s.cars.is_empty() || e.x < -r[1] || e.z < -r[1] || e.x > TILE as f64 + r[1] || e.z > TILE as f64 + r[1] {
            continue;
        }
        for (i, v) in s.cars.iter().enumerate() {
            let p = DVec3::new(v.at[0] as f64, v.at[1] as f64, v.at[2] as f64);
            let d = p.distance(e);
            if d < r[0] {
                want.insert((k.0, k.1, i as u32 * 2), (o + p, *v));
            }
            if d < r[1] && d > r[0] - 6.0 {
                want.insert((k.0, k.1, i as u32 * 2 + 1), (o + p, *v));
            }
        }
    }
    up.retain(|k, e| {
        let keep = want.contains_key(k);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for (k, (p, v)) in want {
        up.entry(k).or_insert_with(|| {
            let (kind, t, tag) = still(&v);
            let n = crate::town::model(kind);
            if k.2 & 1 == 1 {
                let range = range(GARAGE[0], GARAGE[1]);
                return commands.spawn((Mesh3d(models.get(&format!("{n}_far"))), models.body.clone(), t, tag, range.clone(), WorldPos(p))).with_child((models.under(kind.size(), 0.0), range)).id();
            }
            let range = range(0.0, GARAGE[0]);
            let wheel = models.get(&n.replace("t_", "w_"));
            commands.spawn((Mesh3d(models.get(n)), models.body.clone(), t, tag.clone(), range.clone(), WorldPos(p))).with_children(|c| {
                c.spawn((models.under(kind.size(), 0.0), range.clone()));
                for (x, y, z) in crate::town::wheels(kind).into_iter().flat_map(|(x, y, z)| [(-x, y, z), (x, y, z)]) {
                    let flip = if x < 0.0 { std::f32::consts::PI } else { 0.0 };
                    c.spawn((Mesh3d(wheel.clone()), models.body.clone(), tag.clone(), Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(flip)), range.clone()));
                }
            }).id()
        });
    }
}

#[derive(Component)]
pub struct TileRoot {
    pub key: (i32, i32),
    pub lod: u8,
    /// 가로등 위치 (타일 좌표)
    pub lamps: Vec<[f32; 3]>,
}
/// 가까운 타일의 원본 자료 (교통, 시민, 지도 표시용).
#[derive(Resource, Default)]
pub struct Tiles(pub HashMap<(i32, i32), Arc<TileData>>);

/// 가까운 도로망.
#[derive(Resource, Default)]
pub struct Roads(pub Net);

/// 원점을 옮기고 물체를 제자리에 놓는 단계.
#[derive(SystemSet, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Placing;

pub struct StreamPlugin;
impl Plugin for StreamPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shine>().insert_resource(Stream { slots: default(), quality: 1.0, pending: 0, ready: false })
            .init_resource::<Tiles>()
            .init_resource::<Roads>()
            .insert_resource(Origin(DVec3::ZERO))
            .add_systems(PreStartup, (kit, crate::shops::load))
            .add_systems(Startup, (far_ground, monuments))
            .add_systems(PostUpdate, (rebase, stream, grove, garage, crate::shops::open, crate::shops::stalls, crate::shops::strew, halls, place).chain().in_set(Placing).before(TransformSystems::Propagate));
    }
}

/// 이 거리(m) 안의 숲 속 나무는 가지와 잎이 있는 나무로 바꿔 세운다. 겹친 그림은 leaf_cut.wesl이 지운다.
const GROVE: f64 = 38.0;
type Trunk = (i32, i32, u32);
/// 가까운 나무를 한 그루씩 세운다: 숲 속 나무와, 거리의 나무 가운데 잎이 촘촘하게 보일 것.
fn grove(mut commands: Commands, eye: Res<Eye>, st: Res<Stream>, kit: Res<Kit>, mats: Res<Mats>, mut up: Local<HashMap<Trunk, [Entity; 2]>>, mut last: Local<(DVec3, usize)>) {
    let n: usize = st.slots.values().map(|s| s.wild.len() + s.trees.len()).sum();
    if last.0.distance_squared(eye.pos) < 4.0 && last.1 == n {
        return;
    }
    *last = (eye.pos, n);
    let near = NEAR_TREE * scale(st.quality);
    const STREET: u32 = 1 << 31;
    let mut want = HashMap::<Trunk, (DVec3, props::Inst)>::default();
    for (k, s) in &st.slots {
        let o = DVec3::new(k.0 as f64 * TILE as f64, 0.0, k.1 as f64 * TILE as f64);
        let e = eye.pos - o;
        for (list, bit, r) in [(&s.wild, 0, GROVE + 4.0), (&s.trees, STREET, near as f64 + 4.0)] {
            if list.is_empty() || e.x < -r || e.z < -r || e.x > TILE as f64 + r || e.z > TILE as f64 + r {
                continue;
            }
            for (i, w) in list.iter().enumerate() {
                let p = DVec3::new(w.at[0] as f64, w.at[1] as f64, w.at[2] as f64);
                if p.distance_squared(e) < r * r {
                    want.insert((k.0, k.1, i as u32 | bit), (o + p, *w));
                }
            }
        }
    }
    up.retain(|k, e| {
        let keep = want.contains_key(k);
        if !keep {
            e.iter().for_each(|e| commands.entity(*e).despawn());
        }
        keep
    });
    for (k, (p, i)) in want {
        up.entry(k).or_insert_with(|| {
            let t = Transform::from_rotation(Quat::from_rotation_y((-i.dir[1]).atan2(i.dir[0]))).with_scale(Vec3::splat(i.scale));
            let mesh = |l: usize| Mesh3d(kit.trees[i.id as usize][l].clone());
            let tag = MeshTag::new(i.tag);
            let cut = if k.2 & STREET != 0 { near } else { 20.0 };
            // 그림자는 늘 중간 나무가 드리운다
            let a = commands.spawn((mesh(0), mats.leaf.clone(), t, tag.clone(), range(0.0, cut), WorldPos(p), NotShadowCaster)).id();
            let b = commands.spawn((mesh(1), mats.leaf.clone(), t, tag, range(if k.2 & STREET != 0 { 0.0 } else { cut }, if k.2 & STREET != 0 { cut } else { 1e6 }), WorldPos(p))).id();
            if k.2 & STREET != 0 {
                commands.entity(b).insert(RenderLayers::layer(SHADE));
            }
            [a, b]
        });
    }
}

const SNAP: f64 = 2048.0;
pub fn rebase(eye: Res<Eye>, mut o: ResMut<Origin>, mut st: ResMut<WorldState>) {
    let d = eye.pos - o.0;
    if d.x.abs() > SNAP * 0.75 || d.z.abs() > SNAP * 0.75 {
        o.0 = DVec3::new((eye.pos.x / SNAP).round() * SNAP, 0.0, (eye.pos.z / SNAP).round() * SNAP);
    }
    st.origin = Vec2::new(o.0.x as f32, o.0.z as f32);
}
fn place(o: Res<Origin>, mut q: Query<(&WorldPos, &mut Transform)>) {
    for (p, mut t) in &mut q {
        let v = o.local(p.0);
        if t.translation != v {
            t.translation = v;
        }
    }
}

/// 타일 지형을 n칸으로 나눈다. 가장자리에는 나중에 치마를 둘러(hem) 단계가 다른 이웃과의 틈을 막는다.
fn ground_mesh(w: &World, t: &seoul_world::data::TileData, tx: i32, tz: i32, n: usize) -> MeshBuf {
    let mut m = MeshBuf::default();
    let (ox, oz) = (tx as f32 * TILE, tz as f32 * TILE);
    let s = TILE / n as f32;
    let c = [1.0; 4];
    let low = w.graded(t, n);
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (i as f32 * s, j as f32 * s);
            let d = s * 0.5;
            let h = |a: f32, b: f32| w.height(ox + x + a, oz + z + b);
            let nr = seoul_world::util::norm3([h(-d, 0.0) - h(d, 0.0), 2.0 * d, h(0.0, -d) - h(0.0, d)]);
            // 넓은 찻길 밑의 땅은 조금 내려 노면 위로 비치지 않게 한다
            let under = n >= 64 && [(0.0, 0.0), (6.0, 0.0), (-6.0, 0.0), (0.0, 6.0), (0.0, -6.0), (4.3, 4.3), (-4.3, 4.3), (4.3, -4.3), (-4.3, -4.3)].iter().all(|q: &(f32, f32)| { let (a, b) = (x + q.0, z + q.1); a > 0.0 && b > 0.0 && a < TILE && b < TILE && t.cover_at(a, b) & 63 == 40 });
            m.v([x, low[j * (n + 1) + i].min(h(0.0, 0.0) - if under { 0.30 } else { 0.0 }), z], nr, [x / TILE, z / TILE], c);
        }
    }
    let k = (n + 1) as u32;
    for j in 0..n as u32 {
        for i in 0..n as u32 {
            let a = j * k + i;
            m.idx.extend([a, a + k, a + 1, a + 1, a + k, a + k + 1]);
        }
    }
    // 지하차도의 트인 자리는 땅을 도려내고 옹벽을 세운다 (roads.rs의 pit)
    if n >= 32 { for q in w.pits(t, if n > 32 { 9 } else { 3 }) { m.cut4(q) } }
    m
}
fn skirt(n: usize) -> f32 {
    3.0 + TILE / n as f32 * 0.35
}

/// 나무를 한 그루씩 세우지 않는 먼 타일의 숲: 나무 갓이 겹친 울퉁불퉁한 윗면을 땅 위에 덮는다. 산등성이가 매끈한 언덕으로 보이지 않는다.
fn thicket(w: &World, t: &seoul_world::data::TileData, m: &mut MeshBuf) {
    const N: usize = 72;
    let (o, s) = (t.origin(), TILE / N as f32);
    let hash = |i: i32, j: i32| {
        let a = (i.wrapping_mul(374_761_393) ^ j.wrapping_mul(668_265_263)) as u32;
        let a = (a ^ (a >> 13)).wrapping_mul(1_274_126_177);
        ((a ^ (a >> 16)) & 0xFFFF) as f32 / 65535.0
    };
    let noise = |x: f32, z: f32| {
        let (i, j) = (x.floor(), z.floor());
        let f = |a: f32| a * a * (3.0 - 2.0 * a);
        let (u, v, i, j) = (f(x - i), f(z - j), i as i32, j as i32);
        let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
        l(l(hash(i, j), hash(i + 1, j), u), l(hash(i, j + 1), hash(i + 1, j + 1), u), v)
    };
    let c = seoul_world::props::Ctx::new(w, t, false);
    let k = N + 3;
    // 둘레로 한 칸 넓게 셈해 이웃 타일과 이음매 없이 이어진다
    let wood = |x: f32, z: f32| {
        let p = [x.clamp(0.5, TILE - 0.5), z.clamp(0.5, TILE - 0.5)];
        let v = c.cover(p);
        v & 31 == 2 && v & (128 | 32) == 0
    };
    let mut y = vec![0.0; k * k];
    let mut on = vec![false; k * k];
    for j in 0..k {
        for i in 0..k {
            let (x, z) = ((i as f32 - 1.0) * s, (j as f32 - 1.0) * s);
            let (gx, gz) = (o[0] + x, o[1] + z);
            let tall = 6.0 + 4.5 * noise(gx / 27.0, gz / 27.0) + 4.0 * hash((gx / s).round() as i32, (gz / s).round() as i32);
            on[j * k + i] = wood(x, z);
            y[j * k + i] = w.height(gx, gz) + if on[j * k + i] { tall } else { -1.2 };
        }
    }
    let mut id = vec![u32::MAX; k * k];
    for j in 1..k - 2 {
        for i in 1..k - 2 {
            let q = [j * k + i, (j + 1) * k + i, j * k + i + 1, (j + 1) * k + i + 1];
            if q.iter().filter(|q| on[**q]).count() < 2 {
                continue;
            }
            for a in q {
                if id[a] == u32::MAX {
                    let (x, z) = ((a % k) as f32 - 1.0, (a / k) as f32 - 1.0);
                    let nr = seoul_world::util::norm3([y[a - 1] - y[a + 1], 2.0 * s, y[a - k] - y[a + k]]);
                    id[a] = m.v([x * s, y[a], z * s], nr, [x * s / TILE, z * s / TILE], [1.0; 4]);
                }
            }
            let q = q.map(|a| id[a]);
            m.idx.extend([q[0], q[1], q[2], q[2], q[1], q[3]]);
        }
    }
}

const GRID: [usize; 4] = [128, 64, 32, 16];
/// 단계마다의 땅: 지하차도, 출입구, 골짜기와 개천 자리를 도려낸 것
fn earth(w: &World, t: &seoul_world::data::TileData, lod: u8, shops: &[city::Bay]) -> MeshBuf {
    let mut m = ground_mesh(w, t, t.tx, t.tz, GRID[lod as usize]);
    if lod == 0 {
        for e in t.exits.iter().filter(|e| e.hole) {
            m.cut(e.p, e.d, seoul_world::street::HOLE[0], seoul_world::street::HOLE[1]);
        }
        seoul_world::mall::carve(w, t.origin(), &mut m);
        for q in city::dug(w, t.origin(), shops) { m.cut4(q) }
    }
    for v in w.monuments.iter().filter_map(|m| m.valley.as_ref()) {
        v.carve(t.origin(), &mut m);
    }
    if lod < 3 && seoul_world::brook::near(t) && let Some(b) = &w.brook {
        b.carve(t.origin(), &mut m);
        seoul_world::brook::soil(w, t, &mut m);
    }
    m
}
/// 가까운 타일: 조각마다 거리에 맞는 메시를 함께 만든다. 뒤의 수는 그 거리에서 한 화소가 못 되는 너비(m)다.
fn near(w: &World, t: &seoul_world::data::TileData, b: &mut Built) {
    use {Skin::*, Span::*};
    let o = t.origin();
    let pegs = Pegs::new(w, o);
    let mut c = city::build(w, t, true);
    let r = roads::build(w, t, 0);
    let p = props::build(w, t, true);
    b.collider = Some(Arc::new(TileCollider::new(w, t).plant(&p)));
    c.signs.append(&p.signs);
    c.letters.append(&p.letters);
    b.beams = crate::rays::proxy(&[(&c.walls, Sort::Wall), (&c.bays, Sort::Wall), (&r.road, Sort::Road), (&c.signs, Sort::Sign), (&p.solid, Sort::Solid)]);
    let (mut c1, r1, p1) = (city::build(w, t, false), roads::build(w, t, 1), props::build(w, t, false));
    c1.letters.append(&p1.letters);
    let v = &mut b.parts;
    for (lod, span, m) in [(0, UptoMid, earth(w, t, 0, &c.shops)), (1, Far, earth(w, t, 1, &[]))] {
        let mut list = split(&m);
        for (k, m) in list.iter_mut().enumerate() {
            let q = [(k % CELLS) as f32 * SIDE, (k / CELLS) as f32 * SIDE];
            m.hem(q, [q[0] + SIDE, q[1] + SIDE], skirt(GRID[lod]));
        }
        v.cells(&pegs, list, Ground, span, false);
    }
    v.cells(&pegs, split(&c.walls), Walls, Near, false);
    v.cells(&pegs, split(&c.walls.sieve(0.08)), Walls, Mid, true);
    v.cells(&pegs, split(&c1.walls), Walls, Far, true);
    v.cells(&pegs, split(&r.road), Road, Near, false);
    v.cells(&pegs, split(&r.road.sieve(0.08)), Road, Mid, false);
    v.cells(&pegs, split(&r1.road), Road, Far, false);
    v.cells(&pegs, split(&roads::tall(w, o, &r.road)), Shade, UptoMid, true);
    v.cells(&pegs, split(&roads::tall(w, o, &r1.road)), Shade, Far, true);
    v.cells(&pegs, split(&c.signs), Sign, Near, false);
    v.cells(&pegs, split(&c.signs.sieve(0.11)), Sign, Mid, false);
    v.cells(&pegs, split(&c.signs.sieve(0.32)), Sign, Far, false);
    v.cells(&pegs, split(&c.letters), Letters, UptoMid, false);
    v.cells(&pegs, split(&c1.letters), Letters, Far, false);
    v.cells(&pegs, split(&p.solid), Solid, Near, false);
    v.cells(&pegs, split(&p.solid.sieve(0.11)), Solid, Mid, true);
    v.cells(&pegs, split(&p1.solid), Solid, Far, true);
    v.cells(&pegs, split(&p.leaf), Leaf, UptoMid, true);
    v.cells(&pegs, split(&props::cards(&p.inst)), Cards, UptoMid, true);
    v.cells(&pegs, split(&p1.leaf), Leaf, Far, true);
    v.cells(&pegs, split(&p.wire), Wire, UptoMid, false);
    v.whole(r.water, Water, false);
    v.whole(p.mono, Mono, true);
    v.whole(p.glow, Glow, false);
    b.items = c.items;
    b.shops = (!c.shops.is_empty()).then_some((c.bays, c.shops));
    (b.lamps, b.inst, b.cars, b.wild) = (p.lamps, p.inst, p.cars, p.wild);
    b.trees = b.inst.iter().filter(|i| i.id < props::TREES).copied().collect();
    let lamp = |p: &[f32; 3]| seoul_world::shine::Light { p: [p[0], p[2]], y: 8.0, n: [0.0; 2], rgb: [125.0, 102.0, 76.0] };
    c.lit.extend(b.lamps.iter().map(lamp));
    b.shine = Some(seoul_world::shine::raster(&c.lit));
    b.edges = tile_edges(w, t);
}
fn build(w: &World, (tx, tz): (i32, i32), lod: u8) -> Built {
    use Skin::*;
    let t = w.tile(tx, tz).unwrap();
    let mut b = Built::default();
    if lod == 0 {
        near(w, &t, &mut b);
    } else {
        let mut ground = earth(w, &t, lod, &[]);
        ground.hem([0.0; 2], [TILE; 2], skirt(GRID[lod as usize]));
        if lod == 2 {
            thicket(w, &t, &mut ground);
        }
        b.parts.whole(ground, Ground, false);
        if lod == 3 {
            b.parts.whole(city::build_far(&t, 24.0), Walls, false);
            b.parts.whole(roads::build(w, &t, 2).water, Water, false);
        } else {
            let (c, r) = (city::build(w, &t, false), roads::build(w, &t, lod));
            b.parts.whole(c.walls, Walls, lod == 1);
            b.parts.whole(r.road, Road, false);
            b.parts.whole(r.water, Water, false);
            let (mut signs, mut letters) = (c.signs, c.letters);
            if lod == 1 {
                let p = props::build(w, &t, false);
                signs.append(&p.signs);
                letters.append(&p.letters);
                b.parts.whole(p.solid, Solid, true);
                b.parts.whole(p.mono, Mono, true);
                b.parts.whole(p.leaf, Leaf, true);
                b.parts.whole(p.wire, Wire, false);
                b.parts.whole(p.glow, Glow, false);
                (b.lamps, b.inst) = (p.lamps, p.inst);
            }
            b.parts.whole(signs, Sign, false);
            b.parts.whole(letters, Letters, false);
        }
    }
    if lod < 2 {
        b.cover = Some(footing(&rimmed(w, &t)));
        b.slab = Some(Arc::new(seoul_world::bounce::slab(w, &t)));
    }
    b.parts.whole(crate::beacon::tile(w, &t, lod, if lod == 3 { &[] } else { &b.lamps }), Beacon, false);
    // 뒤에서부터 꺼내 세운다
    b.parts.0.reverse();
    if lod == 0 {
        b.tile = Some(Arc::new(t));
    }
    b
}

fn lod_for(d: f32, q: f32, have: Option<u8>) -> Option<u8> {
    RINGS.iter().enumerate().find(|(i, r)| d < **r * if *i == 0 { 1.0 } else { q } * if have == Some(*i as u8) { 1.12 } else { 1.0 }).map(|(i, _)| i as u8)
}

#[allow(clippy::too_many_arguments)]
fn stream(
    mut commands: Commands,
    map: Res<Map>,
    eye: Res<Eye>,
    origin: Res<Origin>,
    mut st: ResMut<Stream>,
    mut tiles: ResMut<Tiles>,
    (mut col, mut roads): (ResMut<Col>, ResMut<Roads>),
    mats: Res<Mats>,
    plain: Option<Res<crate::rays::Plain>>,
    (shared, kit, models): (Res<Shared>, Res<Kit>, Res<Models>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut lots: ResMut<Lots>,
    mut last: Local<Option<(IVec2, i32, f32)>>,
    mut want: Local<Vec<(f32, (i32, i32), u8)>>,
    mut shine: ResMut<Shine>,
) {
    let w = &map.0;
    let st = &mut *st;
    let q = st.quality;
    // 빠르게 움직일 때는 조금 앞을 내다본다
    let ahead = eye.vel.with_y(0.0).clamp_length_max(120.0) * 2.0;
    let e = Vec3::new(eye.pos.x as f32, eye.pos.y as f32, eye.pos.z as f32) + ahead;
    let agl = (e.y - w.height(e.x, e.z)).max(0.0);
    let dist = |k: (i32, i32)| {
        let dx = (k.0 as f32 * TILE - e.x).max(e.x - (k.0 + 1) as f32 * TILE).max(0.0);
        let dz = (k.1 as f32 * TILE - e.z).max(e.z - (k.1 + 1) as f32 * TILE).max(0.0);
        (dx * dx + dz * dz + agl * agl * 0.8).sqrt()
    };
    let cell = (IVec2::new((e.x / 64.0) as i32, (e.z / 64.0) as i32), (agl / 40.0) as i32, q);
    if *last != Some(cell) {
        // 화질을 바꾸면 거리마다의 메시가 바뀌는 자리도 달라진다: 가까운 타일을 다시 세운다 (새것이 설 때까지 옛것이 남는다)
        if last.is_some_and(|l| l.2 != q) {
            for s in st.slots.values_mut().filter(|s| s.have == Some(0) || s.rise.as_ref().is_some_and(|r| r.lod == 0)) {
                s.have = None;
                if let Some(r) = s.rise.take() {
                    commands.entity(r.root).despawn();
                    lots.give(r.seat);
                }
            }
        }
        *last = Some(cell);
        want.clear();
        let far = RINGS[3] * q * 1.12 + 600.0;
        let r = |c: f32, a: i32, b: i32| ((c - far) / TILE).floor().max(a as f32) as i32..((c + far) / TILE).ceil().min(b as f32) as i32;
        for tz in r(e.z, w.meta.tz0, w.meta.tz1) {
            for tx in r(e.x, w.meta.tx0, w.meta.tx1) {
                let k = (tx, tz);
                let d = dist(k);
                if let Some(l) = lod_for(d, q, st.slots.get(&k).and_then(|s| s.have)) {
                    want.push((d, k, l));
                }
            }
        }
        want.sort_by(|a, b| a.0.total_cmp(&b.0));
        let keep: HashMap<(i32, i32), u8> = want.iter().map(|v| (v.1, v.2)).collect();
        st.slots.retain(|k, s| {
            let ok = keep.contains_key(k);
            if !ok {
                for e in s.entity.into_iter().chain(s.rise.as_ref().map(|r| r.root)) {
                    commands.entity(e).despawn();
                }
                lots.give(s.seat.take());
                lots.give(s.rise.as_mut().and_then(|r| r.seat.take()));
            }
            ok
        });
        tiles.0.retain(|k, _| keep.get(k) == Some(&0));
        for k in roads.0.keys() {
            if keep.get(&k) != Some(&0) {
                roads.0.remove(k);
            }
        }
    }
    // 끝난 작업을 화면에 올린다. 놀이 중에는 한 프레임에 넘기는 양을 묶어 둔다
    let k = scale(q);
    let (mut load, mut births) = if st.ready { (LOAD, BIRTHS) } else { (usize::MAX, usize::MAX) };
    let mut running = 0;
    let mut changed = false;
    for (_, key, _) in want.iter() {
        let Some(s) = st.slots.get_mut(key) else { continue };
        let pos = DVec3::new(key.0 as f64 * TILE as f64, 0.0, key.1 as f64 * TILE as f64);
        if let Some((lod, task)) = &mut s.task {
            running += 1;
            if s.rise.is_some() || load == 0 {
                continue;
            }
            let lod = *lod;
            let Some(mut b) = block_on(future::poll_once(task)) else { continue };
            s.task = None;
            running -= 1;
            let root = commands.spawn((WorldPos(pos), Transform::from_translation(origin.local(pos)), Visibility::Hidden)).id();
            s.rise = Some(Box::new(Rise { lod, root, seat: b.cover.take().and_then(|c| lots.take(c)), b }));
        }
        let Some(r) = &mut s.rise else { continue };
        if load == 0 || births == 0 {
            running += 1;
            continue;
        }
        let tag = r.seat.map(|i| lot_tag(i, *key));
        commands.entity(r.root).with_children(|c| {
            while load > 0 && births > 0 && let Some(p) = r.b.parts.0.pop() {
                (load, births) = (load.saturating_sub(p.bytes), births - 1);
                stand(c, p, tag, r.lod, k, &mats, &mut meshes);
            }
            if r.b.parts.0.is_empty() {
                let n = births.min(r.b.inst.len());
                plant(c, &r.b.inst.split_off(r.b.inst.len() - n), &kit, &mats, k);
                births -= n;
                let n = births.min(r.b.cars.len() - r.b.parked);
                park(c, &r.b.cars[r.b.parked..][..n], &models, k);
                (births, r.b.parked) = (births - n, r.b.parked + n);
            }
        });
        if !(r.b.parts.0.is_empty() && r.b.inst.is_empty() && r.b.parked == r.b.cars.len()) {
            running += 1;
            continue;
        }
        // 다 섰다: 옛 타일과 바꿔 끼운다
        let Rise { lod, root, seat, b } = *s.rise.take().unwrap();
        changed = true;
        commands.entity(root).insert((TileRoot { key: *key, lod, lamps: b.lamps }, Visibility::Visible));
        if let (Some(m), Some(p)) = (b.beams, &plain) {
            commands.spawn((crate::rays::Shape(meshes.add(m), p.0.clone()), Transform::default(), ChildOf(root)));
        }
        s.shops = b.shops.map(|(m, b)| crate::shops::Row::new(&mut commands, &mut meshes, &mats, w, (*key, k), root, m, b));
        if let Some(old) = s.entity.replace(root) {
            commands.entity(old).despawn();
        }
        lots.give(std::mem::replace(&mut s.seat, seat));
        s.items = b.items;
        s.have = Some(lod);
        s.shine = b.shine.map(Arc::new);
        s.slab = b.slab;
        s.wild = b.wild;
        s.trees = b.trees;
        s.cars = b.cars;
        if let Some(t) = b.tile {
            tiles.0.insert(*key, t);
            roads.0.insert(*key, b.edges);
        }
        if let Some(c) = b.collider {
            col.0.insert(*key, c);
        }
    }
    // 둘레의 빛 지도를 맞춘다
    let c = ((eye.pos.x as f32 / TILE).floor() as i32, (eye.pos.z as f32 / TILE).floor() as i32);
    let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (c.0 + i, c.1 + j))).filter_map(|k| Some((k, st.slots.get(&k)?.shine.clone()?))).collect();
    if let Some(d) = shine.update(near) && let Some(mut i) = images.get_mut(&shared.lit) {
        i.data = Some(d);
    }
    // 새 작업 시작
    let max = if st.ready { AsyncComputeTaskPool::get().thread_num().max(1) * 2 + 2 } else { 256 };
    let mut missing = 0;
    for (_, k, l) in want.iter() {
        let s = st.slots.entry(*k).or_default();
        if s.have == Some(*l) && s.rise.is_none() || s.task.as_ref().is_some_and(|t| t.0 == *l) || s.rise.as_ref().is_some_and(|r| r.lod == *l) {
            continue;
        }
        missing += 1;
        if running >= max || s.task.is_some() || s.rise.is_some() {
            continue;
        }
        let (w, k, l) = (w.clone(), *k, *l);
        s.task = Some((l, AsyncComputeTaskPool::get().spawn(async move { build(&w, k, l) })));
        running += 1;
    }
    st.pending = missing + running;
    st.ready = st.pending == 0 || st.ready;
    if changed && let Some(mut i) = images.get_mut(&shared.loaded) {
        let (nx, nz) = (w.meta.tx1 - w.meta.tx0, w.meta.tz1 - w.meta.tz0);
        let mut d = vec![0u8; (nx * nz) as usize];
        for (k, s) in &st.slots {
            if s.entity.is_some() {
                d[((k.1 - w.meta.tz0) * nx + k.0 - w.meta.tx0) as usize] = 1;
            }
        }
        i.data = Some(d);
    }
}

/// 메시 한 조각을 제 재질로 세운다.
fn stand(c: &mut ChildSpawnerCommands, p: Part, lot: Option<u32>, lod: u8, k: f32, mats: &Mats, meshes: &mut Assets<Mesh>) {
    let h = meshes.add(p.mesh);
    // 가까운 조각의 그림자는 한 단계 간단한 메시가 드리운다
    if lod == 0 && p.span == Span::Mid && p.cast && matches!(p.skin, Skin::Walls | Skin::Solid) {
        c.spawn((Mesh3d(h.clone()), mats.shade.clone(), Transform::from_translation(p.at), Span::Near.range(k).unwrap(), RenderLayers::layer(SHADE)));
    }
    let mut e = c.spawn((Mesh3d(h), Transform::from_translation(p.at)));
    if let Some(r) = p.span.range(k) {
        e.insert(r);
    }
    if !p.cast {
        e.insert(NotShadowCaster);
    }
    match p.skin {
        Skin::Ground => match lot {
            Some(tag) => { e.insert((mats.lot.clone(), MeshTag::new(tag))); }
            None => { e.insert(mats.ground.clone()); }
        },
        Skin::Walls => { e.insert(mats.facade.clone()); }
        Skin::Road => { e.insert(mats.road.clone()); }
        Skin::Water => { e.insert(mats.water.clone()); }
        Skin::Sign => { e.insert(mats.sign.clone()); }
        Skin::Letters => { e.insert(mats.letters.clone()); }
        Skin::Solid => { e.insert(mats.prop.clone()); }
        Skin::Mono => { e.insert(mats.mono.clone()); }
        Skin::Leaf => {
            e.insert(mats.leaf.clone());
            if lod > 0 || p.span == Span::Far {
                e.insert(NotShadowReceiver);
            }
        }
        // 한 그루씩 선 나무가 끝나는 거리에서 시작한다 (leaf_cut.wesl의 hide)
        Skin::Cards => { e.insert((mats.leaf.clone(), MeshTag::new(512 | ((MID_TREE * k) as u32) << 16), range((MID_TREE - 80.0) * k, MID * k))); }
        Skin::Wire => { e.insert(mats.wire.clone()); }
        Skin::Glow => { e.insert(mats.glow.clone()); }
        Skin::Beacon => { e.insert(mats.beacon.clone()); }
        Skin::Shade => { e.insert((mats.shade.clone(), RenderLayers::layer(SHADE))); }
    }
}

/// 가운데에서 가장 먼 꼭짓점까지의 수평 거리
fn girth(m: &MeshBuf) -> f32 {
    m.pos.iter().map(|p| p[0].hypot(p[2])).fold(0.0, f32::max)
}
/// 큰 구조물 하나를 거리 셋으로 나눈다. 바뀌는 거리에서 한 화소가 못 되는 만큼만 뭉친다. flat: 평평한 벽은 뭉치지 않고 가는 조각만 뺀다 (외벽 무늬의 좌표가 어긋나지 않게).
fn tiers(m: MeshBuf, flat: bool) -> Vec<(MeshBuf, bevy::camera::visibility::VisibilityRange)> {
    if m.idx.len() < 3 * 900 {
        return vec![(m, range(0.0, 1e6))];
    }
    let r = girth(&m);
    let less = |g: f32| if flat { m.sieve(g) } else { m.trim(g) };
    let (a, b) = (less(0.45), less(1.5));
    vec![(a, range(700.0 + r, 2400.0 + r)), (b, range(2400.0 + r, 1e6)), (m, range(0.0, 700.0 + r))]
}

/// 랜드마크와 큰 다리. 수가 적어서 언제나 세워 둔다.
fn monuments(mut commands: Commands, map: Res<Map>, mats: Res<Mats>, plain: Option<Res<crate::rays::Plain>>, mut meshes: ResMut<Assets<Mesh>>) {
    use seoul_world::landmarks;
    // 거리마다의 메시를 줄이는 셈은 여러 코어가 나눠 한다
    type Tiers = Vec<(Mesh, bevy::camera::visibility::VisibilityRange)>;
    let ready = |m: MeshBuf, flat: bool| -> Tiers { tiers(m, flat).into_iter().filter_map(|(m, r)| Some((to_mesh(m)?, r))).collect() };
    let pool = bevy::tasks::ComputeTaskPool::get();
    let put = |commands: &mut Commands, meshes: &mut Assets<Mesh>, p: DVec3, [solid, prop, mono]: [Tiers; 3]| {
        commands.spawn((WorldPos(p), Transform::default(), Visibility::Visible)).with_children(|c| {
            for (i, m) in [solid, prop, mono].into_iter().enumerate() {
                for (m, r) in m {
                    let mut e = c.spawn((Mesh3d(meshes.add(m)), r));
                    match i {
                        0 => e.insert(mats.facade.clone()),
                        1 => e.insert(mats.prop.clone()),
                        _ => e.insert(mats.mono.clone()),
                    };
                }
            }
        });
    };
    // 사진과 치수로 만든 모형. '_d'가 붙은 잔부품은 가까이에서만 그린다
    let (h, b) = crate::models::pack("models/monuments.bin");
    let pal: Vec<[f32; 5]> = h["colors"].as_array().unwrap().iter().map(|c| std::array::from_fn(|i| c[i].as_f64().unwrap() as f32)).collect();
    let part = |name: &str| {
        let q: Vec<usize> = h["parts"].get(name)?.as_array()?.iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let (o, nv, ni) = (q[0], q[1], q[2]);
        let v = crate::models::f32s(&b[o..o + nv * 32]);
        let (ids, shade) = b[o + nv * 32..o + nv * 34].split_at(nv);
        let i = o + (nv * 34).next_multiple_of(4);
        let mut m = MeshBuf { idx: b[i..i + ni * 4].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect(), ..default() };
        for ((p, c), s) in v.chunks_exact(8).zip(ids).zip(shade) {
            let c = pal[*c as usize];
            m.v([p[0], p[1], p[2]], [p[3], p[4], p[5]], [p[6], p[7]], [c[0], c[1], c[2], c[3]]);
            m.uv1.push([c[4], *s as f32 / 255.0]);
        }
        // 광선에 비칠 모습: 잔부품을 뺀 덩어리의 모양과 색만
        let ghost = (!name.ends_with("_d") && !name.ends_with("_j")).then(|| {
            let mut g = m.clone();
            (g.uv, g.uv1) = (vec![[0.0; 2]; g.pos.len()], vec![]);
            crate::rays::proxy(&[(&g, Sort::Solid)])
        });
        Some((m, ghost.flatten()))
    };
    let part = &part;
    let mut bodies = pool.scope(|s| {
        for m in &map.0.monuments {
            s.spawn(async move { part(&m.part).map(|(m, ghost)| (ready(m, false), ghost)) });
        }
    }).into_iter();
    for m in &map.0.monuments {
        let (jet, body, bits) = (part(&format!("{}_j", m.part)), bodies.next().flatten(), part(&format!("{}_d", m.part)));
        commands.spawn((WorldPos(DVec3::new(m.x as f64, m.y.unwrap_or(0.0) as f64, m.z as f64)), Transform::default(), Visibility::Visible)).with_children(|c| {
            if let Some(m) = jet.and_then(|j| to_mesh(j.0)) {
                c.spawn((Mesh3d(meshes.add(m)), mats.jet.clone(), NotShadowCaster, range(0.0, 4000.0)));
            }
            if let Some((mesh, ghost)) = body {
                if let (Some(g), Some(p)) = (ghost, &plain) {
                    c.spawn((crate::rays::Shape(meshes.add(g), p.0.clone()), Transform::default()));
                }
                for (m, r) in mesh {
                    c.spawn((Mesh3d(meshes.add(m)), mats.mono.clone(), r));
                }
            }
            if let Some((mesh, _)) = bits {
                let far = 700.0 + girth(&mesh);
                if let Some(m) = to_mesh(mesh) {
                    c.spawn((Mesh3d(meshes.add(m)), mats.mono.clone(), range(0.0, far)));
                }
            }
        });
    }
    // 전각: 멀리서 볼 얼개는 늘 세워 두고, 정밀한 모형은 다가갈 때 짓는다 (halls)
    for l in &map.0.meta.landmarks {
        let Some(j) = &l.hall else { continue };
        let mut s = seoul_world::palace::jeon(j, false);
        s.solid.uv1.resize(s.solid.pos.len(), [0.0; 2]);
        commands.spawn((WorldPos(DVec3::new(l.x as f64, l.y as f64, l.z as f64)), Transform::default(), Visibility::Visible, Jeon { id: l.id, near: false, job: None })).with_children(|c| {
            for (m, mat) in [(s.solid, None), (s.mono, Some(()))] {
                let Some(m) = to_mesh(m) else { continue };
                let mut e = c.spawn((Mesh3d(meshes.add(m)), Rough));
                if mat.is_some() { e.insert(mats.mono.clone()) } else { e.insert(mats.facade.clone()) };
            }
        });
    }
    for l in map.0.meta.landmarks.iter().filter(|l| l.hall.is_none() && !map.0.monuments.iter().any(|m| m.id == l.id as u32)) {
        let mut s = landmarks::build(l);
        s.solid.uv1.resize(s.solid.pos.len(), [0.0; 2]);
        put(&mut commands, &mut meshes, DVec3::new(l.x as f64, l.y as f64, l.z as f64), [ready(s.solid, true), ready(s.prop, false), ready(s.mono, false)]);
    }
    let ready = &ready;
    let spans = pool.scope(|s| {
        for b in &map.0.bridges {
            s.spawn(async move { ready(landmarks::bridge(b), false) });
        }
    });
    for (b, m) in map.0.bridges.iter().zip(spans) {
        put(&mut commands, &mut meshes, DVec3::new(b.pts[0][0] as f64, 0.0, b.pts[0][2] as f64), [vec![], m, vec![]]);
    }
}

/// 궁궐과 절의 전각 한 채
#[derive(Component)]
pub struct Jeon {
    id: u32,
    near: bool,
    job: Option<bevy::tasks::Task<(Option<Mesh>, Option<Mesh>)>>,
}
#[derive(Component)]
struct Rough;
#[derive(Component)]
struct Fine;
/// 다가가면 공포와 서까래까지 다 있는 모형으로 갈아 세우고, 멀어지면 치운다
fn halls(mut commands: Commands, map: Res<Map>, mats: Res<Mats>, mut meshes: ResMut<Assets<Mesh>>, eye: Res<Eye>, mut q: Query<(Entity, &WorldPos, &mut Jeon, &Children)>, mut rough: Query<&mut Visibility, With<Rough>>, fine: Query<Entity, With<Fine>>) {
    for (e, p, mut h, kids) in &mut q {
        let d = (p.0 - eye.pos).length();
        if h.near && d > 760.0 {
            for k in kids.iter() {
                if fine.contains(k) {
                    commands.entity(k).despawn();
                } else if let Ok(mut v) = rough.get_mut(k) {
                    *v = Visibility::Inherited;
                }
            }
            h.near = false;
        } else if !h.near && h.job.is_none() && d < 620.0 {
            let (w, id) = (map.0.clone(), h.id);
            h.job = Some(bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                let Some(j) = w.meta.landmarks.iter().find(|l| l.id == id).and_then(|l| l.hall.as_ref()) else { return (None, None) };
                let mut s = seoul_world::palace::jeon(j, true);
                s.solid.uv1.resize(s.solid.pos.len(), [0.0; 2]);
                (to_mesh(s.solid), to_mesh(s.mono))
            }));
        }
        let Some(job) = &mut h.job else { continue };
        let Some((solid, mono)) = bevy::tasks::block_on(bevy::tasks::poll_once(job)) else { continue };
        h.job = None;
        h.near = true;
        for k in kids.iter() {
            if let Ok(mut v) = rough.get_mut(k) {
                *v = Visibility::Hidden;
            }
        }
        commands.entity(e).with_children(|c| {
            if let Some(m) = solid {
                c.spawn((Mesh3d(meshes.add(m)), mats.facade.clone(), Fine));
            }
            if let Some(m) = mono {
                c.spawn((Mesh3d(meshes.add(m)), mats.mono.clone(), Fine));
            }
        });
    }
}

/// 수평선까지 이어지는 먼 지형.
fn far_ground(mut commands: Commands, map: Res<Map>, mats: Res<Mats>, mut meshes: ResMut<Assets<Mesh>>) {
    let w = &map.0;
    let n = w.meta.far_n as i32;
    let cs = w.meta.far_cell;
    const K: i32 = 48;
    let (cx, cz) = ((w.meta.tx0 + w.meta.tx1) as f32 * 256.0, (w.meta.tz0 + w.meta.tz1) as f32 * 256.0);
    for cj in 0..n / K {
        for ci in 0..n / K {
            let mut m = MeshBuf::default();
            let o = w.far_node_pos(ci * K, cj * K);
            for j in 0..=K {
                for i in 0..=K {
                    let (a, b) = ((ci * K + i).min(n - 1), (cj * K + j).min(n - 1));
                    let h = |a: i32, b: i32| w.far_node(a.clamp(0, n - 1), b.clamp(0, n - 1));
                    let y = h(a, b);
                    let nr = seoul_world::util::norm3([h(a - 1, b) - h(a + 1, b), 2.0 * cs, h(a, b - 1) - h(a, b + 1)]);
                    let p = w.far_node_pos(a, b);
                    // 인천·수원·의정부 쪽 낮은 땅은 시가지로 본다
                    let d = ((p[0] - cx) / 42_000.0).hypot((p[1] - cz) / 34_000.0);
                    let flat = 1.0 - ((1.0 - nr[1]) * 400.0).min(1.0);
                    let town = (1.4 - d).clamp(0.0, 1.0) * flat * if y > 1.0 { 0.8 } else { 0.0 };
                    m.v([p[0] - o[0], y - 1.0, p[1] - o[1]], nr, [town, if y < 0.6 { 1.0 } else { 0.0 }], [1.0; 4]);
                }
            }
            let k = (K + 1) as u32;
            for j in 0..K as u32 {
                for i in 0..K as u32 {
                    let a = j * k + i;
                    m.idx.extend([a, a + k, a + 1, a + 1, a + k, a + k + 1]);
                }
            }
            if let Some(m) = to_mesh(m) {
                commands.spawn((Mesh3d(meshes.add(m)), mats.far.clone(), WorldPos(DVec3::new(o[0] as f64, 0.0, o[1] as f64)), Transform::default(), NotShadowCaster));
            }
        }
    }
}

/// 땅바닥 그림은 옆 타일의 칸까지 네 칸씩 더 읽는다. 자기 칸만 보면 타일 경계에서 길과 잔디의 가장자리가 어긋난다
const RIM: usize = 4;
fn rimmed(w: &World, t: &seoul_world::TileData) -> Vec<u8> {
    let (n, m) = (256usize, 256 + 2 * RIM);
    let near: Vec<Option<Vec<u8>>> = (0..9).map(|k| if k == 4 { Some(t.cover.clone()) } else { w.cover_raw(t.tx + k % 3 - 1, t.tz + k / 3 - 1) }).collect();
    (0..m * m).map(|k| {
        let (i, j) = (k % m + n - RIM, k / m + n - RIM);
        let own = |v: usize| (v.clamp(n, 2 * n - 1)) - n;
        near[j / n * 3 + i / n].as_ref().map_or_else(|| t.cover[own(j) * n + own(i)], |c| c[j % n * n + i % n])
    }).collect()
}
/// 건물 발치 두 칸은 바로 앞의 바닥을 이어받는다. 벽 아래로 다른 바닥이 새어 보이지 않는다.
fn footing(c: &[u8]) -> Vec<u8> {
    let n = 256 + 2 * RIM;
    let mut out = c.to_vec();
    // 나란한 두 길 사이의 한 칸짜리 틈은 길과 같은 포장으로 잇는다. 두면 칸이 걸리는 데만 동그란 얼룩이 줄지어 남는다
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let k = j * n + i;
            let on = |d: usize| c[k - d] & c[k + d] & 32 != 0;
            if c[k] & (128 | 32) == 0 && c[k] & 31 != 16 && (on(1) || on(n) || on(n + 1) || on(n - 1)) { out[k] = c[k] & 96 | 32 }
        }
    }
    for _ in 0..2 {
        let old = out.clone();
        for (k, v) in out.iter_mut().enumerate().filter(|(_, v)| **v & 128 != 0) {
            let (i, j) = ((k % n) as i32, (k / n) as i32);
            for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let (a, b) = (i + x, j + z);
                if (0..n as i32).contains(&a) && (0..n as i32).contains(&b) && old[b as usize * n + a as usize] & (128 | 32) == 0 {
                    *v = old[b as usize * n + a as usize];
                    break;
                }
            }
        }
    }
    out
}
