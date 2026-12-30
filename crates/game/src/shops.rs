//! 가까운 가게에는 그림 대신 진짜 물건이 든 방을 놓는다. 멀어지면 facade.wesl이 그리는 방 그림으로 돌아간다.
use crate::{gfx::*, stream::*};
use bevy::{light::NotShadowCaster, math::DVec3, mesh::MeshTag, prelude::*};
use seoul_world::{city::Bay, data::TILE, mesh::MeshBuf};
use std::collections::{HashMap, HashSet};

/// 방을 놓는 거리(m). 유리는 32 m에서 25 m 사이에 걸쳐 비치기 시작한다 (facade.wesl의 clear)
const OPEN: f32 = 34.0;
/// 한 번에 놓는 방의 수
const MOST: usize = 44;
/// 지어 둔 방의 폭 (tools/21_shops.py)
const WIDTHS: [f32; 3] = [3.6, 4.6, 5.8];

/// 타일 하나의 가게들.
pub struct Row {
    glass: MeshBuf,
    pub bays: Vec<Bay>,
    /// 묶음(lod.rs의 조각): 개체, 놓은 자리, 그 안의 가게 번호
    lots: Vec<(Entity, [f32; 3], Vec<u32>)>,
    lot: Vec<u32>,
    root: Entity,
}
impl Row {
    #[allow(clippy::too_many_arguments)]
    pub fn new(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &Mats, w: &seoul_world::World, (key, k): ((i32, i32), f32), root: Entity, glass: MeshBuf, bays: Vec<Bay>) -> Self {
        let pegs = crate::lod::Pegs::new(w, [key.0 as f32 * TILE, key.1 as f32 * TILE]);
        let mut cells: HashMap<usize, Vec<u32>> = default();
        for (i, b) in bays.iter().enumerate() {
            cells.entry(crate::lod::cell(b.at[0], b.at[2])).or_default().push(i as u32);
        }
        let mut lot = vec![0; bays.len()];
        let lots = cells
            .into_iter()
            .enumerate()
            .map(|(n, (cell, ids))| {
                ids.iter().for_each(|i| lot[*i as usize] = n as u32);
                let at = pegs.at(cell);
                let m = to_mesh(pick(&glass, ids.iter().copied(), at.into())).unwrap();
                // 먼 벽에는 유리 자리가 뚫려 있지 않다: 벽과 함께 바뀐다
                (commands.spawn((Mesh3d(meshes.add(m)), mats.facade.clone(), Transform::from_translation(at), crate::lod::Span::UptoMid.range(k).unwrap(), ChildOf(root))).id(), at.into(), ids)
            })
            .collect();
        Row { glass, bays, lots, lot, root }
    }
}
/// 고른 가게의 유리만 모은다.
fn pick(g: &MeshBuf, ids: impl Iterator<Item = u32>, o: [f32; 3]) -> MeshBuf {
    let mut m = MeshBuf { exact: true, ..default() };
    for i in ids {
        let b = m.pos.len() as u32;
        for v in i as usize * 4..i as usize * 4 + 4 {
            let p = g.pos[v];
            m.v([p[0] - o[0], p[1] - o[1], p[2] - o[2]], g.nor[v], g.uv[v], g.col[v]);
            m.uv1.push(g.uv1[v]);
        }
        m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    m
}

/// 업종마다 폭 셋, 모양 한두 가지로 지어 둔 방.
#[derive(Resource)]
pub struct Rooms(HashMap<(u8, usize), Vec<Handle<Mesh>>>);
/// 거리 물건의 모형 (seoul_world::clutter::NAMES 차례)과 보이는 거리.
#[derive(Resource)]
pub struct Goods(Vec<(Handle<Mesh>, f32)>);
const NAMES: [&str; 14] = ["mart", "cafe", "bakery", "diner", "wear", "drug", "office", "pub", "salon", "tech", "goods", "empty", "-", "lobby"];
/// 모형 묶음을 읽는다: 꼭짓점 하나가 20바이트다 (tools/21_shops.py, 22_clutter.py).
fn read(meshes: &mut Assets<Mesh>, h: &serde_json::Value, b: &[u8], n: &str) -> Option<(Handle<Mesh>, f32)> {
    let q: Vec<usize> = h["parts"].get(n)?.as_array()?.iter().map(|x| x.as_u64().unwrap() as usize).collect();
    const SIZE: usize = 20;
    let (o, nv, ni) = (q[0], q[1], q[2]);
    let i = o + nv * SIZE;
    let mut m = MeshBuf { exact: true, idx: b[i..i + ni * 4].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect(), ..default() };
    let mut size = 0.0f32;
    for v in b[o..i].chunks_exact(SIZE) {
        let p = |k: usize| i16::from_le_bytes([v[k], v[k + 1]]) as f32 / 2000.0;
        let n = |k: usize| v[k] as i8 as f32 / 127.0;
        let u = |k: usize| u16::from_le_bytes([v[k], v[k + 1]]) as f32 / 65535.0;
        let c = |k: usize| (v[k] as f32 / 255.0).powf(2.2);
        size = size.max(p(0).abs()).max(p(2)).max(p(4).abs());
        m.v([p(0), p(2), p(4)], [n(6), n(7), n(8)], [u(10), u(12)], [c(16), c(17), c(18), v[19] as f32 / 255.0]);
        m.uv1.push([v[9] as f32 * 8.0 + v[14] as f32 / 255.0 * 3.0, v[15] as f32 / 255.0]);
    }
    Some((meshes.add(to_mesh(m)?), size))
}
pub fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let (h, b) = crate::models::pack("models/clutter.bin");
    let list = seoul_world::clutter::NAMES.iter().map(|n| read(&mut meshes, &h, &b, &format!("{n}_0_0")).unwrap_or_else(|| panic!("clutter.bin에 {n}이 없다")));
    // 작은 것은 가까이에서만 보인다
    commands.insert_resource(Goods(list.map(|(m, s)| (m, (26.0 + 26.0 * s).min(64.0))).collect()));
    let (h, b) = crate::models::pack("models/shops.bin");
    let mut all = HashMap::default();
    for (t, n) in NAMES.iter().enumerate() {
        for (k, w) in WIDTHS.iter().enumerate() {
            all.insert((t as u8 + 1, k), (0..4).filter_map(|v| Some(read(&mut meshes, &h, &b, &format!("{n}_{}_{v}", (w * 10.0).round() as i32))?.0)).collect());
        }
    }
    commands.insert_resource(Rooms(all));
}

type Key = (Entity, u32);
#[allow(clippy::too_many_arguments)]
pub fn open(
    mut commands: Commands,
    eye: Res<Eye>,
    st: Res<Stream>,
    rooms: Res<Rooms>,
    mats: Res<Mats>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut up: Local<HashMap<Key, [Entity; 2]>>,
    mut last: Local<(DVec3, u64)>,
) {
    let stamp = st.slots.values().filter_map(|s| s.shops.as_ref()).map(|r| r.root.to_bits()).fold(0u64, |a, b| a.wrapping_add(b.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    if last.0.distance_squared(eye.pos) < 0.5 && last.1 == stamp {
        return;
    }
    *last = (eye.pos, stamp);
    let reach = OPEN * st.quality.clamp(0.5, 1.0).sqrt();
    let mut want: Vec<(f32, Key, (i32, i32))> = vec![];
    for (k, r) in st.slots.iter().filter_map(|(k, s)| Some((k, s.shops.as_ref()?))) {
        let e = eye.pos - DVec3::new(k.0 as f64 * TILE as f64, 0.0, k.1 as f64 * TILE as f64);
        let far = (reach + 6.0) as f64;
        if e.x < -far || e.z < -far || e.x > TILE as f64 + far || e.z > TILE as f64 + far {
            continue;
        }
        let e = e.as_vec3();
        for (i, b) in r.bays.iter().enumerate().filter(|(_, b)| b.deep > 0.0 && b.trade > 0) {
            let d = e - Vec3::from(b.at);
            let key = (r.root, i as u32);
            let limit = if up.contains_key(&key) { reach + 3.0 } else { reach };
            if d.length_squared() < limit * limit && d.x * b.out[0] + d.z * b.out[1] > 0.1 {
                want.push((d.length_squared(), key, *k));
            }
        }
    }
    want.sort_by(|a, b| a.0.total_cmp(&b.0));
    want.truncate(MOST);
    let keep: HashSet<Key> = want.iter().map(|w| w.1).collect();
    // 달라진 묶음의 유리를 다시 짠다
    let mut stale: HashSet<Key> = default();
    let row = |root: Entity| st.slots.values().filter_map(|s| s.shops.as_ref()).find(|r| r.root == root);
    up.retain(|k, e| {
        let stay = keep.contains(k);
        if !stay {
            e.iter().for_each(|e| commands.entity(*e).despawn());
            if let Some(r) = row(k.0) {
                stale.insert((k.0, r.lot[k.1 as usize]));
            }
        }
        stay
    });
    for (_, key, tile) in want {
        if up.contains_key(&key) {
            continue;
        }
        let Some(r) = st.slots.get(&tile).and_then(|s| s.shops.as_ref()) else { continue };
        let b = r.bays[key.1 as usize];
        let k = (0..3).min_by(|a, c| (WIDTHS[*a] / b.wide).ln().abs().total_cmp(&(WIDTHS[*c] / b.wide).ln().abs())).unwrap();
        let Some(list) = rooms.0.get(&(b.trade, k)).filter(|l| !l.is_empty()) else { continue };
        let mesh = list[(b.seed as usize + b.cell as usize / 2) % list.len()].clone();
        let at = DVec3::new(tile.0 as f64 * TILE as f64 + b.at[0] as f64, b.at[1] as f64, tile.1 as f64 * TILE as f64 + b.at[2] as f64);
        let turn = Transform::from_rotation(Quat::from_rotation_y(b.out[0].atan2(b.out[1]))).with_scale(Vec3::new(b.wide / WIDTHS[k], b.tall, b.deep));
        let tag = b.seed as u32 | (b.cell as u32) << 8 | (b.trade as u32) << 16;
        let room = commands.spawn((Mesh3d(mesh), mats.shop.clone(), turn, MeshTag::new(tag), WorldPos(at), NotShadowCaster)).id();
        let glass = to_mesh(pick(&r.glass, [key.1].into_iter(), b.at)).unwrap();
        let pane = commands.spawn((Mesh3d(meshes.add(glass)), mats.pane.clone(), Transform::default(), WorldPos(at), NotShadowCaster)).id();
        up.insert(key, [room, pane]);
        stale.insert((r.root, r.lot[key.1 as usize]));
    }
    for (root, lot) in stale {
        let Some(r) = row(root) else { continue };
        let (e, at, ids) = &r.lots[lot as usize];
        let left = to_mesh(pick(&r.glass, ids.iter().copied().filter(|i| !up.contains_key(&(root, *i))), *at));
        match left {
            Some(m) => commands.entity(*e).insert((Mesh3d(meshes.add(m)), Visibility::Inherited)),
            None => commands.entity(*e).insert(Visibility::Hidden),
        };
    }
}

/// 큰 건물 안의 가게들도 가까이 가면 같은 방을 놓는다.
pub fn stalls(mut commands: Commands, eye: Res<Eye>, st: Res<Stream>, map: Res<Map>, rooms: Res<Rooms>, mats: Res<Mats>, mut up: Local<HashMap<(usize, usize), Entity>>, mut last: Local<DVec3>) {
    if last.distance_squared(eye.pos) < 0.5 {
        return;
    }
    *last = eye.pos;
    let e = eye.pos;
    let q = st.quality.clamp(0.4, 1.0);
    let mut want: Vec<(f32, (usize, usize))> = vec![];
    for (i, m) in map.0.malls.iter().enumerate().filter(|(_, m)| m.near(e.x as f32, e.z as f32, 30.0)) {
        for (j, s) in m.stalls.iter().enumerate() {
            let d = (e - DVec3::from(s.at.map(f64::from))).as_vec3();
            // 다른 층의 가게는 뚫린 자리 너머로만 보인다
            let r = d.x.hypot(d.z) + (d.y - 1.6).abs() * 1.6;
            if r < 62.0 * q.sqrt() && d.x * s.out[0] + d.z * s.out[1] > 0.1 {
                want.push((r, (i, j)));
            }
        }
    }
    want.sort_by(|a, b| a.0.total_cmp(&b.0));
    want.truncate((MOST as f32 * 2.0 * q) as usize);
    let keep: HashSet<(usize, usize)> = want.iter().map(|w| w.1).collect();
    up.retain(|k, e| {
        let stay = keep.contains(k);
        if !stay {
            commands.entity(*e).despawn();
        }
        stay
    });
    for (_, k) in want {
        if up.contains_key(&k) {
            continue;
        }
        let s = &map.0.malls[k.0].stalls[k.1];
        let w = (0..3).min_by(|a, c| (WIDTHS[*a] / s.wide).ln().abs().total_cmp(&(WIDTHS[*c] / s.wide).ln().abs())).unwrap();
        let Some(list) = rooms.0.get(&(s.trade, w)).filter(|l| !l.is_empty()) else { continue };
        let turn = Transform::from_rotation(Quat::from_rotation_y(s.out[0].atan2(s.out[1]))).with_scale(Vec3::new(s.wide / WIDTHS[w], 1.0, 1.0));
        let at = DVec3::new((s.at[0] - s.out[0] * 0.03) as f64, s.at[1] as f64 + 0.004, (s.at[2] - s.out[1] * 0.03) as f64);
        up.insert(k, commands.spawn((Mesh3d(list[s.seed as usize % list.len()].clone()), mats.stall.clone(), turn, MeshTag::new(s.seed as u32 | (s.trade as u32) << 16), WorldPos(at), NotShadowCaster)).id());
    }
}

/// 한 번에 세우는 거리 물건의 수
const HEAP: usize = 560;
/// 가까운 거리 물건을 세우고 멀어진 것을 거둔다.
pub fn strew(mut commands: Commands, eye: Res<Eye>, st: Res<Stream>, goods: Res<Goods>, mats: Res<Mats>, mut up: Local<HashMap<Key, Entity>>, mut last: Local<(DVec3, u64)>) {
    let stamp = st.slots.values().filter_map(|s| s.entity).fold(0u64, |a, b| a.wrapping_add(b.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    if last.0.distance_squared(eye.pos) < 0.8 && last.1 == stamp {
        return;
    }
    *last = (eye.pos, stamp);
    let q = st.quality.clamp(0.4, 1.0).sqrt();
    let mut want: Vec<(f32, Key, (i32, i32))> = vec![];
    for (k, s) in &st.slots {
        let Some(root) = s.entity.filter(|_| !s.items.is_empty()) else { continue };
        let e = eye.pos - DVec3::new(k.0 as f64 * TILE as f64, 0.0, k.1 as f64 * TILE as f64);
        if e.x < -70.0 || e.z < -70.0 || e.x > TILE as f64 + 70.0 || e.z > TILE as f64 + 70.0 {
            continue;
        }
        let e = e.as_vec3();
        for (i, x) in s.items.iter().enumerate() {
            let far = goods.0[x.id as usize].1 * q;
            let key = (root, i as u32);
            let far = if up.contains_key(&key) { far + 3.0 } else { far };
            let d = e.distance_squared(Vec3::from(x.at));
            if d < far * far {
                want.push((d / (far * far), key, *k));
            }
        }
    }
    want.sort_by(|a, b| a.0.total_cmp(&b.0));
    want.truncate((HEAP as f32 * q) as usize);
    let keep: HashSet<Key> = want.iter().map(|w| w.1).collect();
    up.retain(|k, e| {
        let stay = keep.contains(k);
        if !stay {
            commands.entity(*e).despawn();
        }
        stay
    });
    for (_, key, tile) in want {
        if up.contains_key(&key) {
            continue;
        }
        let x = st.slots[&tile].items[key.1 as usize];
        let at = DVec3::new(tile.0 as f64 * TILE as f64 + x.at[0] as f64, x.at[1] as f64, tile.1 as f64 * TILE as f64 + x.at[2] as f64);
        let turn = Transform::from_rotation(Quat::from_rotation_y(x.out[0].atan2(x.out[1]))).with_scale(Vec3::splat(x.scale));
        let tag = x.seed as u32 | ((x.lift.max(0.0) * 4.0) as u32).min(255) << 8;
        up.insert(key, commands.spawn((Mesh3d(goods.0[x.id as usize].0.clone()), mats.goods.clone(), turn, MeshTag::new(tag), WorldPos(at))).id());
    }
}
