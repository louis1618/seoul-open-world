//! 도로망: 가까운 곳은 차로까지 자세히(교통·시민), 전체는 가볍게(길 안내).
use crate::{data::*, roads::ribbon, util::*};
use std::collections::{BinaryHeap, HashMap};

/// 타일 번호와 타일 안 순서를 묶은 도로 번호.
pub type EdgeId = u32;
pub fn edge_id(m: &Meta, tx: i32, tz: i32, i: usize) -> EdgeId {
    ((((tz - m.tz0) * (m.tx1 - m.tx0) + tx - m.tx0) as u32) << 16) | i as u32
}
pub fn edge_tile(m: &Meta, id: EdgeId) -> (i32, i32, usize) {
    let (t, w) = ((id >> 16) as i32, m.tx1 - m.tx0);
    (m.tx0 + t % w, m.tz0 + t / w, (id & 0xffff) as usize)
}

#[derive(Clone, Debug)]
pub struct NetEdge {
    pub k: u8,
    pub lanes: u32,
    pub oneway: bool,
    pub link: bool,
    pub bus: bool,
    pub bridge: bool,
    pub tunnel: bool,
    pub half: f32,
    pub name: u16,
    pub node: [u32; 2],
    pub trim: [f32; 2],
    /// 달리는 차가 비워 두는 끝의 길이: 골목이 큰길에 닿는 곳은 큰길 가장자리까지 (Net이 이웃을 보고 정한다)
    pub gate: [f32; 2],
    /// 큰길에 비스듬히 합쳐져 신호 대신 양보하고 들어가는 끝 (Net이 정한다)
    pub slip: [bool; 2],
    pub sig: [bool; 2],
    pub axis: [u32; 2],
    /// 월드 좌표 x, y, z와 시작에서의 거리
    pub pts: Vec<[f32; 4]>,
    /// 비탈을 가로지르는 넓은 길: 왼쪽과 오른쪽 가장자리가 가운데보다 얼마나 높은지
    pub side: Vec<[f32; 2]>,
    /// 점마다의 반폭
    pub wide: Vec<f32>,
    pub len: f32,
    /// 안쪽에서 둘째 차로를 막은 중앙정류장 승강장의 시작과 끝
    pub isle: Option<[f32; 2]>,
}
impl NetEdge {
    /// s에서 ahead 앞까지 가는 동안 이 차로가 승강장에 막히는지.
    pub fn shut(&self, lane: u32, s: f32, ahead: f32) -> bool {
        lane == 1 && self.isle.is_some_and(|r| s + ahead > r[0] && s < r[1] + 6.0)
    }
    /// 거리 s에서의 위치와 진행 방향(단위 벡터, x/z).
    pub fn at(&self, s: f32) -> (V3, V2) {
        let n = self.pts.len();
        let i = self.pts.partition_point(|p| p[3] < s).clamp(1, n - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let l = (b[3] - a[3]).max(1e-3);
        // 끝을 넘어가면 그대로 이어 간다
        let t = (s - a[3]) / l;
        let d = norm([b[0] - a[0], b[2] - a[2]]);
        ([lerp(a[0], b[0], t), lerp(a[1], b[1], t.clamp(0.0, 1.0)), lerp(a[2], b[2], t)], d)
    }
    /// 달리는 방향 기준. fwd=false면 b에서 a로 간다. 값: 위치, 방향
    pub fn along(&self, fwd: bool, s: f32) -> (V3, V2) {
        if fwd {
            self.at(s)
        } else {
            let (p, d) = self.at(self.len - s);
            (p, [-d[0], -d[1]])
        }
    }
    /// 가운데에서 오른쪽으로 lat만큼 떨어진 노면이 가운데보다 얼마나 높은지와 그 기울기.
    pub fn tilt(&self, fwd: bool, s: f32, lat: f32) -> (f32, f32) {
        let (s, x) = if fwd { (s, lat) } else { (self.len - s, -lat) };
        let n = self.pts.len();
        let i = self.pts.partition_point(|p| p[3] < s).clamp(1, n - 1);
        let (a, b) = (self.pts[i - 1][3], self.pts[i][3]);
        let t = ((s - a) / (b - a).max(1e-3)).clamp(0.0, 1.0);
        let k = (x > 0.0) as usize;
        let half = lerp(self.wide[i - 1], self.wide[i], t);
        let h = lerp(self.side[i - 1][k], self.side[i][k], t) / half.max(0.5);
        let d = if x > 0.0 { h } else { -h };
        (h * x.abs().min(half + 1.0), if fwd { d } else { -d })
    }
    /// 거리 s에서의 실제 반폭.
    /// 신호를 함께 받는 큰 교차로 안의 짧은 길인지
    pub fn inner(&self) -> bool {
        !self.sig[0] && !self.sig[1] && self.node[0] >> 6 == self.node[1] >> 6
    }
    pub fn half_at(&self, fwd: bool, s: f32) -> f32 {
        let s = if fwd { s } else { self.len - s };
        let i = self.pts.partition_point(|p| p[3] < s).clamp(1, self.pts.len() - 1);
        lerp(self.wide[i - 1], self.wide[i], ((s - self.pts[i - 1][3]) / (self.pts[i][3] - self.pts[i - 1][3]).max(1e-3)).clamp(0.0, 1.0))
    }
    /// 대표 폭으로 셈한 옆거리를 이 자리의 폭에 맞춘다. 차로는 길과 함께 좁아지고, 길 밖의 거리는 그대로다.
    pub fn shift(&self, fwd: bool, s: f32, lat: f32) -> f32 {
        let h = self.half_at(fwd, s);
        lat.signum() * (lat.abs().min(self.half) * h / self.half.max(0.5) + (lat.abs() - self.half).max(0.0))
    }
    /// 한쪽 방향으로 달릴 수 있는 차로 수.
    pub fn lanes_dir(&self) -> u32 {
        if self.oneway { self.lanes.max(1) } else { (self.lanes / 2).max(1) }
    }
    pub fn lane_width(&self) -> f32 {
        2.0 * self.half / self.lanes.max(1) as f32
    }
    /// 달리는 방향의 오른쪽으로 잰 차로 중심. lane 0이 가장 안쪽(왼쪽).
    pub fn lane_x(&self, lane: u32) -> f32 {
        let w = self.lane_width();
        if self.oneway {
            -self.half + w * (lane as f32 + 0.5)
        } else if self.lanes < 2 {
            // 차선이 없는 좁은 길: 오른쪽으로 붙는다
            (self.half * 0.45).min(1.6)
        } else {
            self.half - w * (self.lanes_dir() as f32 - lane as f32 - 0.5)
        }
    }
    pub fn limit(&self) -> f32 {
        [26.0, 21.0, 16.0, 13.9, 11.5, 10.0, 5.5, 10.0, 0.0, 0.0, 0.0][self.k.min(10) as usize]
    }
}

pub fn tile_edges(w: &World, t: &TileData) -> Vec<(EdgeId, NetEdge)> {
    let o = t.origin();
    t.edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.k <= 7 || e.k == 9)
        .filter_map(|(i, e)| {
            let rb = ribbon(w, o, e, 8.0);
            let len = rb.last()?.s;
            if rb.len() < 2 || len < 1.0 {
                return None;
            }
            let pts = rb.iter().map(|r| [r.p[0] + o[0], r.y, r.p[1] + o[1], r.s]).collect();
                        let side = rb.iter().map(|r| [r.side[0] - r.y, r.side[1] - r.y]).collect();
            let wide = rb.iter().map(|r| r.half).collect();
            // 진출입로는 표시를 지운 구간이 길어서, 달리는 길로는 짧게만 비운다
            let cap = if e.link() { 7.0 } else { 40.0f32 }.min(len * 0.45);
            Some((edge_id(&w.meta, t.tx, t.tz, i), NetEdge { k: e.k, lanes: e.lane_count(), oneway: e.oneway(), link: e.link(), bus: e.busway(), bridge: e.bridge(), tunnel: e.tunnel(), half: e.width * 0.5, name: e.name, node: [e.a, e.b], trim: [e.trim[0].min(cap), e.trim[1].min(cap)], gate: [e.trim[0].min(cap), e.trim[1].min(cap)], slip: [false; 2], sig: [e.signal(0), e.signal(1)], axis: [e.axis(0), e.axis(1)], pts, side, wide, len, isle: t.stops.iter().find_map(|s| s.slab.filter(|v| v.0 == i)).map(|v| [v.1, v.2]) }))
        })
        .collect()
}

/// 플레이어 둘레의 도로망.
#[derive(Default)]
pub struct Net {
    pub edges: HashMap<EdgeId, NetEdge>,
    /// 교차점 → (도로, 그 도로의 어느 끝인지)
    pub nodes: HashMap<u32, Vec<(EdgeId, u8)>>,
    tiles: HashMap<(i32, i32), Vec<EdgeId>>,
}
impl Net {
    pub fn insert(&mut self, key: (i32, i32), list: Vec<(EdgeId, NetEdge)>) {
        self.remove(key);
        let mut ids = Vec::with_capacity(list.len());
        for (id, e) in list {
            for q in 0..2 {
                self.nodes.entry(e.node[q]).or_default().push((id, q as u8));
            }
            ids.push(id);
            self.edges.insert(id, e);
        }
        let mut near: Vec<u32> = ids.iter().flat_map(|id| self.edges[id].node).collect();
        near.sort_unstable();
        near.dedup();
        for n in near {
            self.gates(n);
        }
        self.tiles.insert(key, ids);
    }
    /// 작은 길이 더 넓은 길에 닿는 끝을 넓은 길의 가장자리까지 비운다. 비스듬히 합쳐지는 길은 차체가 넓은 길에 걸치기 전까지.
    fn gates(&mut self, node: u32) {
        let Some(inc) = self.nodes.get(&node) else { return };
        let arms: Vec<(EdgeId, usize, V2)> = inc.iter().filter_map(|(id, q)| {
            let e = self.edges.get(id).filter(|e| e.k <= 7)?;
            Some((*id, *q as usize, e.along(*q == 0, 0.1f32.min(e.len * 0.5)).1))
        }).collect();
        let mut set = vec![];
        for (id, q, d) in &arms {
            let e = &self.edges[id];
            let most = (e.len * 0.45).min(45.0);
            let mut cut = 0.0f32;
            let mut slip = false;
            for (o, oq, b) in &arms {
                let w = &self.edges[o];
                let c = dot(*d, *b);
                let less = w.k < e.k || (e.link && !w.link) || (w.half > e.half + 1.0 && c.abs() < 0.9);
                if o == id || !less || c < -0.9 && !e.link {
                    continue;
                }
                // 넓은 길의 가장자리에서 차 한 대 반폭만큼 떨어질 때까지 물러선다
                let mut s = 0.0;
                while s < most {
                    let p = e.along(*q == 0, s).0;
                    let near = (0..=24).map(|i| { let t = w.along(*oq == 0, (i as f32 * 2.0).min(w.len)); ((t.0[0] - p[0]).hypot(t.0[2] - p[2]), i) }).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                    let half = w.half_at(*oq == 0, near.1 as f32 * 2.0);
                    if near.0 > half + 1.3 {
                        break;
                    }
                    s += 1.0;
                }
                cut = cut.max(s.min(most));
                // 진입로가 교차로를 다 지난 큰길에 비스듬히 합쳐지는 끝: 신호를 받지 않고 양보하며 들어간다
                slip |= e.link && *q == 1 && !w.link && *oq == 0 && c < -0.72 && !w.inner() && arms.iter().any(|(m, mq, _)| m != id && m != o && *mq == 1 && !self.edges[m].link);
            }
            set.push((*id, *q, e.trim[*q].max(cut), slip));
        }
        for (id, q, gate, slip) in set {
            if let Some(e) = self.edges.get_mut(&id) {
                (e.gate[q], e.slip[q]) = (gate, slip);
            }
        }
    }
    pub fn remove(&mut self, key: (i32, i32)) {
        for id in self.tiles.remove(&key).unwrap_or_default() {
            let Some(e) = self.edges.remove(&id) else { continue };
            for n in e.node {
                if let Some(v) = self.nodes.get_mut(&n) {
                    v.retain(|q| q.0 != id);
                    if v.is_empty() {
                        self.nodes.remove(&n);
                    }
                }
            }
        }
    }
    pub fn has(&self, key: &(i32, i32)) -> bool {
        self.tiles.contains_key(key)
    }
    pub fn keys(&self) -> Vec<(i32, i32)> {
        self.tiles.keys().copied().collect()
    }
}

/// 가장 가까운 도로 위의 자리.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub edge: EdgeId,
    pub s: f32,
    pub dist: f32,
    pub pos: V3,
    pub dir: V2,
}
/// (x,z)에서 가장 가까운 찻길. 다리와 터널은 뒤로 미룬다.
pub fn nearest(w: &World, x: f32, z: f32, maxk: u8, good: impl Fn(&NetEdge) -> bool) -> Option<Spot> {
    let (cx, cz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    let mut best: Option<Spot> = None;
    for r in 0i32..5 {
        for tz in cz - r..=cz + r {
            for tx in cx - r..=cx + r {
                if (tx - cx).abs().max((tz - cz).abs()) != r {
                    continue;
                }
                let Some(t) = w.tile(tx, tz) else { continue };
                for (id, e) in tile_edges(w, &t) {
                    if e.k > maxk || !good(&e) {
                        continue;
                    }
                    for q in e.pts.windows(2) {
                        let (c, u) = closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], [x, z]);
                        let d = len(sub(c, [x, z])) + if e.bridge || e.tunnel { 60.0 } else { 0.0 } + if e.len < 25.0 { 15.0 } else { 0.0 };
                        if best.is_none_or(|b| d < b.dist) {
                            let s = lerp(q[0][3], q[1][3], u);
                            let (pos, dir) = e.at(s);
                            best = Some(Spot { edge: id, s, dist: d, pos, dir });
                        }
                    }
                }
            }
        }
        if let Some(b) = best && b.dist < r as f32 * TILE * 0.8 + 100.0 {
            break;
        }
    }
    best
}

/// 서울 전체 도로망 (길 안내용). 만드는 데 몇 초 걸려서 백그라운드에서 만든다.
pub struct Graph {
    pub ids: Vec<EdgeId>,
    ends: Vec<[u32; 2]>,
    cost: Vec<f32>,
    oneway: Vec<bool>,
    start: Vec<u32>,
    adj: Vec<u32>,
    pos: Vec<V2>,
    /// 양 끝에서 도로가 뻗는 방향 (안쪽을 향함)
    dir: Vec<[V2; 2]>,
}
#[derive(PartialEq)]
struct Q(f32, u32);
impl Eq for Q {}
impl PartialOrd for Q {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Q {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0)
    }
}
const FAST: f32 = 24.0;
impl Graph {
    pub fn build(w: &World) -> Graph {
        // 끝에서 15 m쯤까지의 방향
        let ends = |p: &[[f32; 3]]| -> [V2; 2] {
            let go = |mut it: Box<dyn Iterator<Item = &[f32; 3]> + '_>| {
                let a = *it.next().unwrap();
                let mut b = a;
                for q in it {
                    b = *q;
                    if len([b[0] - a[0], b[2] - a[2]]) > 15.0 {
                        break;
                    }
                }
                norm([b[0] - a[0], b[2] - a[2]])
            };
            [go(Box::new(p.iter())), go(Box::new(p.iter().rev()))]
        };
        let m = &w.meta;
        let n = ((m.tx1 - m.tx0) * (m.tz1 - m.tz0)) as usize;
        let th = std::thread::available_parallelism().map_or(2, |v| v.get().clamp(1, 4) - 1).max(1);
        type Row = (EdgeId, u32, u32, f32, bool, V2, V2, [V2; 2]);
        let rows: Vec<Vec<Row>> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..th)
                .map(|q| {
                    s.spawn(move || {
                        let mut out: Vec<Row> = vec![];
                        for i in (q..n).step_by(th) {
                            let (tx, tz) = (m.tx0 + i as i32 % (m.tx1 - m.tx0), m.tz0 + i as i32 / (m.tx1 - m.tx0));
                            let Some(t) = w.tile(tx, tz) else { continue };
                            let o = t.origin();
                            for (j, e) in t.edges.iter().enumerate() {
                                if e.k > 7 {
                                    continue;
                                }
                                let (a, b) = (e.pts[0], e.pts[e.pts.len() - 1]);
                                // 골목과 좁은 길은 덜 고르게 한다
                                let v = [25.0, 21.0, 15.0, 12.5, 10.0, 8.0, 3.5, 11.0][e.k as usize];
                                let stop = if e.signal(0) || e.signal(1) { 6.0 } else { 0.0 };
                                out.push((edge_id(m, tx, tz, j), e.a, e.b, e.length() / v + stop, e.oneway(), [a[0] + o[0], a[2] + o[1]], [b[0] + o[0], b[2] + o[1]], ends(&e.pts)));
                            }
                        }
                        out
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut rows: Vec<Row> = rows.concat();
        rows.sort_by_key(|r| r.0);
        let nn = rows.iter().map(|r| r.1.max(r.2)).max().unwrap_or(0) as usize + 1;
        let mut pos = vec![[0.0f32; 2]; nn];
        let mut start = vec![0u32; nn + 1];
        for r in &rows {
            pos[r.1 as usize] = r.5;
            pos[r.2 as usize] = r.6;
            start[r.1 as usize + 1] += 1;
            start[r.2 as usize + 1] += 1;
        }
        for i in 0..nn {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut adj = vec![0u32; rows.len() * 2];
        for (i, r) in rows.iter().enumerate() {
            for v in [r.1, r.2] {
                adj[fill[v as usize] as usize] = i as u32;
                fill[v as usize] += 1;
            }
        }
        Graph { ids: rows.iter().map(|r| r.0).collect(), ends: rows.iter().map(|r| [r.1, r.2]).collect(), cost: rows.iter().map(|r| r.3).collect(), oneway: rows.iter().map(|r| r.4).collect(), start, adj, pos, dir: rows.iter().map(|r| r.7).collect() }
    }
    pub fn len(&self) -> usize {
        self.ids.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
    /// 가장 빠른 길. 값: (도로, a→b 방향인지). 시작 도로와 끝 도로를 포함한다.
    pub fn route(&self, from: EdgeId, fwd: bool, to: EdgeId) -> Option<Vec<(EdgeId, bool)>> {
        let f = self.ids.binary_search(&from).ok()?;
        let t = self.ids.binary_search(&to).ok()?;
        if f == t {
            return Some(vec![(from, fwd)]);
        }
        let goal = self.pos[self.ends[t][0] as usize];
        let h = |n: u32| len(sub(self.pos[n as usize], goal)) / FAST;
        // 상태는 '어느 길을 어느 쪽으로 달리는 중인지'다. 갈림길에서 꺾을 수 있는 각을 정확히 따진다
        let key = |e: usize, d: bool| (e as u32) << 1 | d as u32;
        let mut best: HashMap<u32, (f32, u32)> = HashMap::new();
        let mut q = BinaryHeap::new();
        // 가던 방향이 먼저, 막히면 돌아서 간다
        for (dir, pen) in [(fwd, 0.0), (!fwd, 45.0)] {
            if !dir && self.oneway[f] {
                continue;
            }
            best.insert(key(f, dir), (pen, u32::MAX));
            q.push(Q(pen + h(self.ends[f][dir as usize]), key(f, dir)));
        }
        let mut seen: std::collections::HashSet<u32> = Default::default();
        while let Some(Q(_, c)) = q.pop() {
            if !seen.insert(c) {
                continue;
            }
            let (via, came) = ((c >> 1) as usize, c & 1 == 1);
            if via == t {
                let mut out = vec![];
                let mut c = c;
                loop {
                    out.push((self.ids[(c >> 1) as usize], c & 1 == 1));
                    match best[&c].1 {
                        u32::MAX => break,
                        p => c = p,
                    }
                }
                out.reverse();
                return Some(out);
            }
            let (g, _) = best[&c];
            let n = self.ends[via][came as usize];
            let back = self.dir[via][came as usize];
            for &e in &self.adj[self.start[n as usize] as usize..self.start[n as usize + 1] as usize] {
                let e = e as usize;
                if e == via {
                    continue;
                }
                let en = self.ends[e];
                for d in [true, false] {
                    if en[!d as usize] != n || (!d && self.oneway[e]) || seen.contains(&key(e, d)) {
                        continue;
                    }
                    // 뒤로 꺾어 되돌아가는 길은 다른 길이 없을 때만, 좌회전은 조금 덜 고른다
                    let out = self.dir[e][!d as usize];
                    let a = dot(back, out);
                    let turn = if a > 0.8 { 900.0 } else if a > 0.5 { 240.0 } else if back[0] * out[1] - back[1] * out[0] > 0.6 { 4.0 } else { 0.0 };
                    let v = g + self.cost[e] + turn;
                    if best.get(&key(e, d)).is_none_or(|b| v < b.0) {
                        best.insert(key(e, d), (v, c));
                        q.push(Q(v + if e == t { 0.0 } else { h(en[d as usize]) }, key(e, d)));
                    }
                }
            }
        }
        None
    }
}

/// 안내할 길: 이어 붙인 선과 돌아야 할 곳.
#[derive(Clone, Debug, Default)]
pub struct Route {
    /// x, y, z, 누적 거리
    pub line: Vec<[f32; 4]>,
    pub turns: Vec<Turn>,
    /// 실제로 달릴 차로: x, z, 제한 속도, 누적 거리(line 기준)
    pub lane: Vec<[f32; 4]>,
    /// 신호가 있는 교차로: 누적 거리, 교차점 번호, 신호 축
    pub stops: Vec<Stop>,
}
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    pub s: f32,
    /// 오른쪽 +, 왼쪽 - (라디안)
    pub angle: f32,
    pub name: u16,
}
/// 이 각도로 돌 때 두 차로의 선이 만나는 점에서 물러나야 하는 거리 (오른쪽은 작게, 왼쪽은 크게 돈다)
fn tangent(angle: f32) -> f32 {
    (if angle > 0.0 { 9.5 } else { 15.0 }) * (angle.abs().min(2.2) * 0.5).tan()
}
/// p0에서 a쪽으로 떠나 p3에 b쪽으로 닿는 3차 곡선의 손잡이 길이. 정지선이 모퉁이에서 멀면 모퉁이까지 곧게 가서 돈다.
/// 멀리서부터 비스듬히 자르면 보도를 밟는다
pub fn swing(p0: V2, a: V2, p3: V2, b: V2) -> [f32; 2] {
    let (d, sin) = (sub(p3, p0), cross(a, b));
    let t = sin.atan2(dot(a, b));
    if t.abs() < 0.35 { return [0.35 * len(d); 2] }
    let far = [cross(d, b) / sin, cross(a, d) / sin];
    if !far.iter().all(|v| (0.5..90.0).contains(v)) || t.abs() > 2.6 { return [0.42 * len(d); 2] }
    far.map(|v| (v * ((4.0 - 2.218 * tangent(t) / v) / 3.0)).max(0.42 * len(d)).min(v * 0.97))
}
/// 가는 길에서 만나는 신호: 거리, 신호 묶음과 축, 화살표를 받아야 하는 좌회전인지
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub s: f32,
    pub node: u32,
    pub axis: u32,
    pub left: bool,
}
impl Route {
    pub fn make(w: &World, path: &[(EdgeId, bool)], from: V2, to: V2) -> Route {
        let mut tiles: HashMap<(i32, i32), HashMap<EdgeId, NetEdge>> = HashMap::new();
        let mut line: Vec<[f32; 4]> = vec![];
        let mut turns: Vec<Turn> = vec![];
        let mut prev: Option<(V2, u16, u32)> = None;
        let mut lane: Vec<[f32; 4]> = vec![];
        let mut stops = vec![];
        let mut turned = 9.0f32;
        let mut came = 0.0f32;
        for (k_, (id, fwd)) in path.iter().enumerate() {
            for (id, _) in &path[k_.saturating_sub(1)..(k_ + 7).min(path.len())] {
                let (tx, tz, _) = edge_tile(&w.meta, *id);
                tiles.entry((tx, tz)).or_insert_with(|| w.tile(tx, tz).map(|t| tile_edges(w, &t).into_iter().collect()).unwrap_or_default());
            }
            let find = |id: EdgeId| {
                let (tx, tz, _) = edge_tile(&w.meta, id);
                tiles.get(&(tx, tz)).and_then(|t| t.get(&id))
            };
            let Some(e) = find(*id) else { continue };
            // 이 길 끝에서 꺾는 각도
            let bend = path.get(k_ + 1).and_then(|q| find(q.0).map(|e2| {
                let (_, a) = e.along(*fwd, e.len - 0.1);
                let (_, b) = e2.along(q.1, 0.1);
                (a[0] * b[1] - a[1] * b[0]).atan2(dot(a, b))
            })).unwrap_or(0.0);
            let s0 = line.last().map_or(0.0, |p| p[3]);
            let mut p: Vec<[f32; 4]> = e.pts.clone();
            if !fwd {
                p.reverse();
            }
            let d0 = norm([p[1][0] - p[0][0], p[1][2] - p[0][2]]);
            let m = p.len();
            let d1 = norm([p[m - 1][0] - p[m - 2][0], p[m - 1][2] - p[m - 2][2]]);
            if let Some((d, name, k)) = prev {
                let a = (d[0] * d0[1] - d[1] * d0[0]).atan2(dot(d, d0));
                if a.abs() > 0.62 || (e.k as u32 != k && e.name != name && a.abs() > 0.35) {
                    turns.push(Turn { s: s0, angle: a, name: e.name });
                }
            }
            prev = Some((d1, e.name, e.k as u32));
            for q in &p {
                let s = line.last().map_or(0.0, |l| l[3] + len([q[0] - l[0], q[2] - l[2]]));
                if line.last().is_none_or(|l| s - l[3] > 0.05) {
                    line.push([q[0], q[1], q[2], s]);
                }
            }
            // 가운데쯤 차로로 달린다. 교차로 안은 비워 두면 양쪽을 이은 선이 곧 회전 궤적이 된다
            let n = e.lanes_dir();
            let l = if e.bus { (n / 2).max(1).min(n - 1) } else { n / 2 };
            // 곧게 이어지거나 갈라지는 곳은 다음 길 입구와 가장 잘 맞는 차로로
            let fit = path.get(k_ + 1).filter(|_| bend.abs() <= 0.6).and_then(|q| find(q.0).map(|e2| (e2, q.1))).map(|(e2, f2)| {
                let (p, d) = e.along(*fwd, e.len);
                let (q, d2) = e2.along(f2, (e2.trim[!f2 as usize] + 1.0).min(e2.len * 0.45));
                let n2 = e2.lanes_dir();
                let cost = |l: u32| (0..n2).map(|m| {
                    let x = e2.shift(f2, (e2.trim[!f2 as usize] + 1.0).min(e2.len * 0.45), e2.lane_x(m));
                    let v = sub([q[0] - d2[1] * x, q[2] + d2[0] * x], [p[0], p[2]]);
                    let side = -v[0] * d[1] + v[1] * d[0] - (v[0] * d[0] + v[1] * d[1]) * bend.tan() * 0.5;
                    (side - e.shift(*fwd, e.len, e.lane_x(l))).abs() + 0.5 * (m as f32 - (n2 / 2) as f32).abs()
                }).fold(f32::MAX, f32::min) + 0.6 * (l as f32 - (n / 2) as f32).abs() + if e.bus && l == 0 { 6.0 } else { 0.0 };
                (0..n).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(l)
            });
            // 되돌아가는 회전은 안쪽 차로에서 왼쪽으로
            let bend = if bend.abs() > 2.5 { -3.0 } else { bend };
            let l = if bend > 0.6 { n - 1 } else if bend < -0.6 { (e.bus && n > 1) as u32 } else { fit.unwrap_or(l) };
            // 중앙정류장 승강장이 있는 길은 그 바깥 차로로
            let l = if e.isle.is_some() { l.max(2) } else { l };
            // 차선 없는 좁은 길은 거의 가운데로 달려 담과 건물 모서리를 피한다
            let x = e.lane_x(l.min(n - 1)) * if e.lanes < 2 && !e.oneway && e.half < 2.8 { 0.35 } else { 1.0 };
            let stop = e.trim[*fwd as usize];
            // 정지선이 멀어도 모퉁이 가까이까지는 제 차로로 곧게 간다
            let near = |angle: f32, id: Option<&(EdgeId, bool)>| if angle.abs() < 0.35 { f32::MAX } else { tangent(angle) + id.and_then(|q| find(q.0)).map_or(0.0, |f| f.half) };
            let (t0, t1) = (e.trim[!*fwd as usize].min(near(came, k_.checked_sub(1).and_then(|k| path.get(k)))), stop.min(near(bend, path.get(k_ + 1))));
            came = bend;
            let (a, b) = ((t0 + 1.0).min(e.len * 0.45), (e.len - t1 - 1.0).max(e.len * 0.55));
            let k = ((b - a) / 6.0).ceil().max(1.0) as i32;
            // 앞 길에서 달리던 자리에서 이어 간다
            let x_was = lane.last().filter(|_| turned < 0.6).map(|q| {
                let (p, d) = e.along(*fwd, a);
                let k = e.half / e.half_at(*fwd, a).max(0.5);
                ((-(q[0] - p[0]) * d[1] + (q[1] - p[2]) * d[0]) * k).clamp(-e.half + 1.3, e.half - 1.3)
            });
            turned = bend.abs();
            // 교차로 안의 짧은 토막은 건너뛴다: 앞뒤 길을 바로 이은 선이 더 자연스럽다
            if e.len - t0 - t1 < 3.0 && !lane.is_empty() && k_ + 1 < path.len() {
                turned = 9.0;
                continue;
            }
            for i in 0..=k {
                let s = lerp(a, b, i as f32 / k as f32);
                let (p, d) = e.along(*fwd, s);
                // 차로는 천천히 옮긴다
                let u = smoothstep(0.0, 1.0, ((s - a) / (b - a).clamp(1.0, e.isle.map_or(70.0, |r| (r[0] - a - 2.0).clamp(4.0, 70.0)))).min(1.0));
                let x = x_was.filter(|q| (q - x).abs() < 7.5).map_or(x, |q| lerp(q, x, u));
                let x = e.shift(*fwd, s, x);
                lane.push([p[0] - d[1] * x, p[2] + d[0] * x, e.limit(), s0 + s]);
            }
            let end = *fwd as usize;
            if e.sig[end] {
                // 교차로를 다 지나 나갈 때까지 꺾는 각
                let dir = |e: &NetEdge, f: bool, s: f32| e.along(f, s).1;
                let (mut at, mut sum) = (dir(e, *fwd, e.len - 0.1), 0.0);
                for (id, f) in &path[k_ + 1..] {
                    let Some(q) = find(*id) else { break };
                    let b = dir(q, *f, 0.1);
                    sum += cross(at, b).atan2(dot(at, b));
                    at = dir(q, *f, q.len - 0.1);
                    if q.sig[0] || q.sig[1] || q.node[0] >> 6 != q.node[1] >> 6 {
                        break;
                    }
                }
                stops.push(Stop { s: s0 + e.len - stop, node: e.node[end], axis: e.axis[end], left: sum < -0.6 && crate::props::left_only(e.k, e.lanes_dir(), e.bus) });
            }
        }
        let mut r = Route { line, turns, lane, stops };
        r.cut(from, to);
        r
    }
    fn cut(&mut self, from: V2, to: V2) {
        if self.line.len() < 2 {
            return;
        }
        let (a, _) = self.project(from, 0.0, 1e9);
        let (b, _) = self.project(to, a, 1e9);
        let mut l: Vec<[f32; 4]> = vec![self.point(a)];
        l.extend(self.line.iter().filter(|p| p[3] > a + 0.5 && p[3] < b - 0.5));
        l.push(self.point(b.max(a + 0.1)));
        for p in &mut l {
            p[3] -= a;
        }
        self.line = l;
        self.lane.retain(|p| p[3] > a - 1.0 && p[3] < b + 1.0);
        for p in &mut self.lane {
            p[3] -= a;
        }
        self.stops.retain(|p| p.s > a && p.s < b);
        for p in &mut self.stops {
            p.s -= a;
        }
        self.turns.retain(|t| t.s > a + 3.0 && t.s < b - 3.0);
        for t in &mut self.turns {
            t.s -= a;
        }
    }
    pub fn length(&self) -> f32 {
        self.line.last().map_or(0.0, |p| p[3])
    }
    pub fn point(&self, s: f32) -> [f32; 4] {
        let i = self.line.partition_point(|p| p[3] < s).clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[i - 1], self.line[i]);
        let t = ((s - a[3]) / (b[3] - a[3]).max(1e-3)).clamp(0.0, 1.0);
        [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)]
    }
    /// 길 위에서 가장 가까운 자리(누적 거리)와 떨어진 거리. s0~s1 구간만 본다.
    pub fn project(&self, q: V2, s0: f32, s1: f32) -> (f32, f32) {
        let mut best = (s0, f32::MAX);
        for p in self.line.windows(2) {
            if p[1][3] < s0 || p[0][3] > s1 {
                continue;
            }
            let (c, t) = closest([p[0][0], p[0][2]], [p[1][0], p[1][2]], q);
            let d = len(sub(c, q));
            if d < best.1 {
                best = (lerp(p[0][3], p[1][3], t), d);
            }
        }
        best
    }
}
