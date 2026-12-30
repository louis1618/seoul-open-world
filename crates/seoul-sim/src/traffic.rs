//! 도로 위의 다른 차들: 차간 거리, 신호, 차로 변경, 양보. 부딪히면 밀려났다가 비상등을 켠다.
use crate::wrap;
use glam::{Vec2, Vec3};
use seoul_world::{net::*, props::*, util::Rng};
use std::collections::HashMap;

/// 차 종류. 화면 모델과 순서를 맞춘다.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Sedan,
    Suv,
    Mini,
    Taxi,
    Van,
    Truck,
    Bus,
    Bike,
    Sport,
}
impl Kind {
    pub const ALL: [Kind; 9] = [Kind::Sedan, Kind::Suv, Kind::Mini, Kind::Taxi, Kind::Van, Kind::Truck, Kind::Bus, Kind::Bike, Kind::Sport];
    /// 반길이, 반너비
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Sedan | Kind::Taxi => (2.42, 0.94),
            Kind::Suv => (2.33, 0.95),
            Kind::Mini => (1.80, 0.80),
            Kind::Van => (2.60, 0.97),
            Kind::Truck => (2.47, 0.88),
            Kind::Bus => (5.45, 1.25),
            Kind::Bike => (0.90, 0.40),
            Kind::Sport => (2.26, 0.97),
        }
    }
    /// 앞바퀴에서 앞 끝까지, 앞바퀴에서 뒤 끝까지 (길 위의 자리 s는 앞바퀴다)
    fn nose(self) -> f32 {
        self.size().0 * 0.425
    }
    fn tail(self) -> f32 {
        self.size().0 * 1.575
    }
    pub fn mass(self) -> f32 {
        match self {
            Kind::Bus => 11_000.0,
            Kind::Bike => 230.0,
            Kind::Truck | Kind::Van => 2200.0,
            _ => 1600.0,
        }
    }
}

/// 교차로 안에서 따라가는 곡선.
#[derive(Clone, Copy, Debug)]
struct Curve {
    p: [Vec3; 4],
    len: f32,
    /// 매개변수를 여덟로 나눈 자리까지의 길이. 모퉁이까지 곧게 갔다 도는 곡선에서도 빠르기가 고르다
    cum: [f32; 9],
}
impl Curve {
    fn new(p: [Vec3; 4]) -> Self {
        let mut k = Curve { p, len: 0.0, cum: [0.0; 9] };
        for j in 1..9 { k.cum[j] = k.cum[j - 1] + (k.raw(j as f32 / 8.0) - k.raw((j - 1) as f32 / 8.0)).length() }
        k.len = k.cum[8].max(0.05);
        k
    }
    /// 곡선을 따라 잰 거리의 몫 u (0~1) 의 자리
    fn at(&self, u: f32) -> Vec3 {
        let s = u.clamp(0.0, 1.0) * self.len;
        let j = self.cum.partition_point(|c| *c < s).clamp(1, 8);
        let (a, b) = (self.cum[j - 1], self.cum[j]);
        self.raw(((j - 1) as f32 + ((s - a) / (b - a).max(1e-4)).clamp(0.0, 1.0)) / 8.0)
    }
    fn raw(&self, u: f32) -> Vec3 {
        let v = 1.0 - u;
        self.p[0] * (v * v * v) + self.p[1] * (3.0 * v * v * u) + self.p[2] * (3.0 * v * u * u) + self.p[3] * (u * u * u)
    }
}
#[derive(Clone, Debug)]
pub struct Vehicle {
    pub id: u32,
    pub kind: Kind,
    /// 색 뽑기용 난수
    pub look: u32,
    edge: EdgeId,
    fwd: bool,
    pub lane: u32,
    /// 도로에서의 거리. 교차로 곡선 위라면 곡선에서의 거리
    s: f32,
    next: Option<(EdgeId, bool)>,
    /// 다음 길에서 달릴 차로
    to: u32,
    /// 큰 교차로에 들어설 때 정해 둔, next 다음의 길과 차로 (교차로를 빠져나간 첫 길까지)
    then: Vec<(EdgeId, bool, u32)>,
    /// 교차로에 들어가도 좋다고 정해졌는지, 아니면 그 까닭
    go: bool,
    held: u8,
    /// 좌회전 화살표를 기다리는지
    arrow: bool,
    /// 정지선부터 교차로를 다 지날 때까지의 거리
    span: f32,
    /// 지난번에 셈한 앞길과 그때의 자리: 서 있는 동안에는 다시 셈하지 않는다
    memo: (Vec<(Vec3, Vec3)>, Spot),
    who: u32,
    /// 교차로를 지나며 모두 합쳐 꺾는 각
    turn: f32,
    /// 지금 길의 회전 차로에 맞게 갈 길을 다시 보았는지
    sure: bool,
    curve: Option<Curve>,
    lat: f32,
    pub v: f32,
    acc: f32,
    /// 앞바퀴 축과 뒷바퀴 축의 위치
    front: Vec3,
    rear: Vec3,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// 옆으로 기운 길에서 차가 기우는 각 (오른쪽이 들리면 양수)
    pub roll: f32,
    pub brake: bool,
    /// -1 왼쪽 0 끔 1 오른쪽 2 비상등
    pub blink: i8,
    /// 부딪혀 밀려난 만큼
    shove: Vec3,
    shove_v: Vec3,
    spin: f32,
    spin_v: f32,
    hurt: f32,
    pub wait: f32,
    /// 지금 빠르기를 막는 것의 갈래 (시험용)
    pub why: u8,
    pub by: u32,
    factor: f32,
    swap: f32,
    /// 멈춰 선 것을 돌아가려고 옆으로 비킨 거리
    side: f32,
    side_to: f32,
    pub horn: bool,
    /// 길을 터 주려고 뒤로 물러나는 남은 시간 (음수면 다시 물러나기 전 쉬는 시간)
    back: f32,
    /// 정지선을 넘는 순간 빨간불이었는지
    pub ran: bool,
    before: bool,
}
/// 교통이 피해야 하는 것 (플레이어의 차, 사람).
#[derive(Clone, Copy, Debug)]
pub struct Blocker {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
}
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub time: f64,
    pub eye: Vec3,
    pub look: Vec3,
    /// 노면 접지 배수
    pub grip: f32,
    pub hour: f32,
    pub blockers: &'a [Blocker],
}

#[derive(Default)]
pub struct Traffic {
    pub list: Vec<Vehicle>,
    pub want: usize,
    seq: u32,
    rng: Option<Rng>,
    pool: Vec<(EdgeId, f32)>,
    pool_age: f32,
    fresh: bool,
}
pub const NEAR: f32 = 70.0;
pub const FAR: f32 = 430.0;
/// 앞길을 살피는 간격
const STEP: f32 = 1.5;
type Lanes = HashMap<(EdgeId, bool, u32), Vec<(f32, usize)>>;
/// 앞길을 셈한 때의 자리와 갈 길
type Spot = Option<(EdgeId, f32, f32, Option<(EdgeId, bool)>, u32, usize, bool, bool, bool)>;


fn v3(p: [f32; 3]) -> Vec3 {
    Vec3::from(p)
}
fn right(d: [f32; 2]) -> Vec3 {
    Vec3::new(-d[1], 0.0, d[0])
}
fn spot(e: &NetEdge, fwd: bool, s: f32, lat: f32) -> Vec3 {
    let (p, d) = e.along(fwd, s);
    let lat = e.shift(fwd, s, lat);
    v3(p) + right(d) * lat + Vec3::Y * e.tilt(fwd, s, lat).0
}
fn leave(e: &NetEdge, fwd: bool) -> f32 {
    e.gate[fwd as usize]
}
fn enter(e: &NetEdge, fwd: bool) -> f32 {
    e.gate[!fwd as usize]
}

/// 큰 교차로 안의 짧은 토막인지: 양 끝이 한 신호 묶음에 들고, 그 안에서는 신호를 다시 보지 않는다
fn inner(e: &NetEdge) -> bool {
    e.inner()
}
fn angle(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])
}
/// 길 e의 끝과 길 q의 처음에서의 방향
fn heads(e: &NetEdge, fwd: bool, q: &NetEdge, nf: bool) -> ([f32; 2], [f32; 2]) {
    (e.along(fwd, e.len - leave(e, fwd)).1, q.along(nf, enter(q, nf)).1)
}
/// 교차로를 지나 갈 수 있는 길 하나: 지나는 길들(교차로 안의 토막과 빠져나갈 길), 모두 합쳐 꺾는 각(오른쪽이 양수),
/// 여기서 들어갈 수 있는 차로의 처음과 끝, 고를 무게
struct Way {
    path: Vec<(EdgeId, bool)>,
    turn: f32,
    lo: u32,
    hi: u32,
    w: f32,
    /// 화살표가 켜져야 갈 수 있는 좌회전
    arrow: bool,
}
/// 길의 끝에서 갈 수 있는 길들. 왼쪽 차로는 왼쪽 길로, 오른쪽 차로는 오른쪽 길로만 들어가 서로 엇갈리지 않게 한다.
fn ways(net: &Net, kind: Kind, edge: EdgeId, fwd: bool) -> Vec<Way> {
    let Some(e) = net.edges.get(&edge) else { return vec![] };
    let (p0, d) = e.along(fwd, e.len - 0.1);
    let mut list: Vec<(Way, f32, u32)> = vec![];
    let mut todo = vec![(edge, fwd, vec![], 0.0f32, vec![e.node[fwd as usize]])];
    while let Some((at, f0, path, sum, seen)) = todo.pop() {
        let (Some(c), Some(inc)) = (net.edges.get(&at), net.nodes.get(seen.last().unwrap())) else { continue };
        let (_, dc) = c.along(f0, c.len - 0.1);
        for (id, q) in inc {
            let Some(n) = net.edges.get(id) else { continue };
            let f = *q == 0;
            if *id == at || n.k > 6 || (n.oneway && !f) || n.k > c.k + 2 && inc.len() > 2 {
                continue;
            }
            if kind == Kind::Bus && n.k > 4 && inc.len() > 2 {
                continue;
            }
            let t = angle(dc, n.along(f, 0.1).1);
            let far = n.node[f as usize];
            if t.abs() > if c.link || n.link || c.k.min(n.k) <= 3 { 2.0 } else { 2.4 } || (sum + t).abs() > 2.4 || seen.contains(&far) {
                continue;
            }
            let path: Vec<_> = path.iter().copied().chain([(*id, f)]).collect();
            if inner(n) && path.len() < 5 {
                let seen = seen.iter().copied().chain([far]).collect();
                todo.push((*id, f, path, sum + t + angle(n.along(f, 0.1).1, n.along(f, n.len - 0.1).1), seen));
                continue;
            }
            // 같은 길로 나가는 다른 길이 이미 있으면 짧은 쪽만
            if let Some(o) = list.iter_mut().find(|o| o.0.path.last() == path.last()) {
                if path.len() < o.0.path.len() {
                    o.0.path = path;
                }
                continue;
            }
            let turn = sum + t;
            let w = if turn.abs() < 0.6 { 7.0 } else { 1.0 } / (1.0 + (n.k as f32 - e.k as f32).abs());
            // 처음에는 나란하다가 벌어지는 길도 있어 조금 나아간 자리로 좌우를 가린다
            let (p, _) = n.along(f, n.len.min(18.0) - 0.05);
            let side = if turn.abs() < 0.6 { angle(d, [p[0] - p0[0], p[2] - p0[2]]) } else { turn };
            list.push((Way { path, turn, lo: 0, hi: 0, w, arrow: false }, side, n.lanes_dir()));
        }
    }
    // 신호 없이 중앙선이 있는 큰길에 닿는 골목: 우회전으로만 드나든다. 큰길에서 골목으로 좌회전하지도 않는다
    let node = e.node[fwd as usize];
    if !e.sig[fwd as usize] && let Some(inc) = net.nodes.get(&node) {
        let main = |id: EdgeId| net.edges.get(&id).is_some_and(|n| n.k <= 4 && !n.link && n.lanes >= if n.oneway { 2 } else { 4 });
        let arms = inc.iter().filter(|a| main(a.0)).count();
        if arms >= 2 && inc.iter().any(|a| !main(a.0)) {
            let own = main(edge);
            let ok = |w: &Way| if own { w.turn > -0.6 } else { w.turn > 0.6 };
            if list.iter().any(|w| ok(&w.0)) {
                list.retain(|w| ok(&w.0));
            }
        }
    }
    let n0 = e.lanes_dir();
    // 버스가 아니면 버스 차로와 중앙정류장 옆 차로는 쓰지 않는다
    let base = if kind == Kind::Bus { 0 } else if e.isle.is_some() { 2 } else { e.bus as u32 }.min(n0 - 1);
    let any = list.iter().any(|q| q.0.turn.abs() < 0.6);
    // 노면에 좌회전 화살표가 그려진 첫 차로는 좌회전만 한다
    let only = left_only(e.k, n0, e.bus) && e.sig[fwd as usize];
    let own = any && only && n0 - base >= 2 && e.sig[fwd as usize] && kind != Kind::Bus && list.iter().any(|q| q.0.turn < -0.6);
    let from = base + own as u32;
    list.sort_by(|a, b| a.1.total_cmp(&b.1));
    let group = |w: &Way| !any || w.turn.abs() < 0.6;
    let total: u32 = list.iter().filter(|q| group(&q.0)).map(|q| q.2).sum::<u32>().max(1);
    let last = list.iter().rposition(|q| group(&q.0));
    let mut cum = 0;
    for (i, (w, _, n)) in list.iter_mut().enumerate() {
        if group(w) {
            w.lo = from + (n0 - from) * cum / total;
            cum += *n;
            w.hi = if Some(i) == last { n0 - 1 } else { (from + (n0 - from) * cum / total).min(n0 - 1) };
        } else {
            (w.lo, w.hi) = if w.turn > 0.0 { (n0 - 1, n0 - 1) } else { (base, base) };
            w.arrow = only && w.turn < 0.0;
        }
    }
    list.into_iter().map(|q| q.0).collect()
}
/// 길 at의 lane 차로에서 길 to의 어느 차로로 들어가는지. 갈라지거나 합쳐지는 곳에서는 바깥쪽 끝을 맞춘다.
fn lane_into(net: &Net, kind: Kind, at: (EdgeId, bool), lane: u32, to: (EdgeId, bool)) -> u32 {
    let (Some(e), Some(q)) = (net.edges.get(&at.0), net.edges.get(&to.0)) else { return 0 };
    let (n0, n1) = (e.lanes_dir(), q.lanes_dir());
    let (a, b) = heads(e, at.1, q, to.1);
    let t = angle(a, b);
    let (mut left, mut right) = (t > 0.6, t < -0.6);
    if t.abs() <= 0.6 {
        let node = e.node[at.1 as usize];
        let (p0, _) = e.along(at.1, e.len - 0.1);
        let side = |n: &NetEdge, f: bool, out: bool| {
            let (p, _) = n.along(f, if out { n.len.min(18.0) - 0.05 } else { (n.len - 18.0).max(0.0) });
            if out { angle(a, [p[0] - p0[0], p[2] - p0[2]]) } else { angle([-b[0], -b[1]], [p[0] - p0[0], p[2] - p0[2]]) }
        };
        let (mine, from) = (side(q, to.1, true), side(e, at.1, false));
        for (id, end) in net.nodes.get(&node).map_or(&[][..], |l| &l[..]) {
            let Some(n) = net.edges.get(id) else { continue };
            if *id == at.0 || *id == to.0 || n.k > 6 {
                continue;
            }
            // 나란히 갈라져 나가는 길
            if (!n.oneway || *end == 0) && angle(a, n.along(*end == 0, 0.1).1).abs() < 0.6 {
                if side(n, *end == 0, true) < mine { left = true } else { right = true }
            }
            // 나란히 합쳐져 들어오는 길 (뒤를 돌아본 각이라 좌우가 뒤집힌다)
            if (!n.oneway || *end == 1) && angle(n.along(*end == 1, n.len - 0.1).1, b).abs() < 0.6 {
                if side(n, *end == 1, false) > from { left = true } else { right = true }
            }
        }
    }
    let mut lane = match (left, right) {
        (true, false) => (n1 - 1).saturating_sub((n0 - 1).saturating_sub(lane)),
        (false, true) => lane.min(n1 - 1),
        _ => if lane + 1 == n0 { n1 - 1 } else { lane.min(n1 - 1) },
    };
    if q.bus && kind != Kind::Bus {
        lane = lane.max(1).min(n1 - 1);
    }
    // 중앙정류장이 있는 길: 버스는 섬 안쪽, 나머지는 바깥 차로로
    if q.isle.is_some() {
        lane = if kind == Kind::Bus && q.bus { 0 } else { lane.max(2).min(n1 - 1) };
    }
    lane
}

/// 이 끝에서 신호를 지켜야 하는지. 큰길에 비스듬히 합쳐지는 우회전 길은 신호 대신 양보하고 들어간다
fn lit(e: &NetEdge, end: usize) -> bool {
    e.sig[end] && !e.slip[end]
}
/// 정지선까지 남은 거리 (차 앞 끝에서). 신호가 없으면 길 끝까지
fn to_line(e: &NetEdge, c: &Vehicle) -> f32 {
    let half = c.kind.size().0;
    // 큰 교차로에 붙은 짧은 길은 들어서자마자 정지선을 지나므로, 선을 교차로 쪽으로 당겨 잡는다
    let line = if lit(e, c.fwd as usize) { 9.8f32.min((e.len - leave(e, c.fwd) - enter(e, c.fwd) - 2.0 * half) * 0.5).max(0.5) } else { 0.6 };
    e.len - leave(e, c.fwd) - c.s - line - half
}
/// 신호 없는 교차로에서 양보하고 들어가야 하는 길인지
fn minor(net: &Net, e: &NetEdge, id: EdgeId, fwd: bool) -> bool {
    e.k >= 5 || net.nodes.get(&e.node[fwd as usize]).is_some_and(|inc| inc.len() > 2 && inc.iter().any(|(n, end)| *n != id && net.edges.get(n).is_some_and(|n| (!n.oneway || *end == 1) && (n.k < e.k || (e.link && !n.link)))))
}

impl Traffic {
    /// 멀리 옮겨 갔을 때: 모두 지우고 새로 채운다.
    pub fn reset(&mut self) {
        self.list.clear();
        self.pool_age = 0.0;
        self.fresh = true;
    }
    pub fn step(&mut self, dt: f32, net: &Net, sc: &Scene) {
        let mut rng = self.rng.take().unwrap_or_else(|| Rng::new(7));
        let dt = dt.min(0.1);
        self.populate(dt, net, sc, &mut rng);
        let mut lanes: Lanes = HashMap::with_capacity(self.list.len());
        for (i, c) in self.list.iter().enumerate() {
            match (&c.curve, c.next) {
                // 교차로를 건너는 차는 들어갈 도로의 맨 뒤에 선 것으로 본다
                (Some(k), Some((e, f))) => lanes.entry((e, f, c.lane)).or_default().push((net.edges.get(&e).map_or(0.0, |q| enter(q, f)) - (k.len - c.s), i)),
                _ => lanes.entry((c.edge, c.fwd, c.lane)).or_default().push((c.s, i)),
            }
        }
        for l in lanes.values_mut() {
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, c) in self.list.iter().enumerate() {
            grid.entry(((c.pos.x / 16.0).floor() as i32, (c.pos.z / 16.0).floor() as i32)).or_default().push(i);
        }
        // 교차로 안에 있는 차가 나가서 차지할 길이 (나갈 길의 차로마다)
        let mut claims: HashMap<(EdgeId, bool, u32), f32> = HashMap::new();
        for c in self.list.iter().filter(|c| c.go && c.curve.is_none()) {
            if let Some(n) = c.next.filter(|_| c.then.is_empty()) {
                *claims.entry((n.0, n.1, c.to)).or_default() += 2.0 * c.kind.size().0 + 2.2;
            }
        }
        for c in self.list.iter().filter(|c| !c.then.is_empty()) {
            // 아직 정지선 앞이면 세지 않는다
            if c.curve.is_none() && !c.go {
                continue;
            }
            if let Some(k) = c.then.last() {
                *claims.entry(*k).or_default() += 2.0 * c.kind.size().0 + 2.2;
            }
        }
        let plans: Vec<(f32, i8, bool, f32, u8, u32)> = {
            // 차로가 비스듬히 겹치며 합쳐지는 긴 자리에서는 교차로가 멀어도 옆 길의 차를 본다
            let beside = |c: &Vehicle| {
                let (gx, gz) = ((c.pos.x / 16.0).floor() as i32, (c.pos.z / 16.0).floor() as i32);
                (-1..=1).flat_map(|q| (-1..=1).map(move |p| (gx + p, gz + q))).filter_map(|k| grid.get(&k)).flatten().any(|&j| { let o = &self.list[j]; let d = o.pos - c.pos; o.edge != c.edge && d.y.abs() < 3.0 && d.length_squared() < 18.0 * 18.0 && (o.yaw - c.yaw).cos() > 0.6 })
            };
            let near: Vec<bool> = self.list.iter().map(|c| beside(c)).collect();
            let trails: Vec<_> = self.list.iter_mut().zip(near).map(|(c, near)| {
                let key = Some((c.edge, c.s, c.lat, c.next, c.to, c.then.len(), near, c.v < 0.3, c.curve.is_some()));
                if c.v < 0.3 && c.memo.1 == key {
                    return std::mem::take(&mut c.memo.0);
                }
                c.memo.1 = key;
                c.trail(net, near)
            }).collect();
            // 한 차로로 모여드는 차들을 들어갈 자리에 가까운 차례로 적는다
            let mut merge: Lanes = HashMap::new();
            for (i, c) in self.list.iter().enumerate() {
                let (Some(n), Some(e)) = (c.next, net.edges.get(&c.edge)) else { continue };
                // 곁길에서 기다리다 들어가도 된다고 정해진 차는 큰길의 다음 차보다 먼저 들어간다
                let first = if c.go && c.turn.abs() > 0.6 && !lit(e, c.fwd as usize) { 14.0 } else { 0.0 };
                if let Some(k) = &c.curve {
                    merge.entry((n.0, n.1, c.lane)).or_default().push((k.len - c.s - first, i));
                } else if let Some(q) = net.edges.get(&n.0) && e.len - leave(e, c.fwd) - c.s < 32.0 {
                    let end = e.len - leave(e, c.fwd) - c.s;
                    merge.entry((n.0, n.1, c.to)).or_default().push((end + Vehicle::bend(e, c.fwd, c.lat, q, n.1, c.to.min(q.lanes_dir() - 1)).len - first, i));
                }
            }
            merge.retain(|_, l| l.len() > 1);
            for l in merge.values_mut() {
                l.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            }
            let go = self.admit(net, sc, &lanes, &trails, &claims);
            for (c, (go, held, who)) in self.list.iter_mut().zip(go) {
                (c.go, c.held, c.who) = (go, held, who);
            }
            let plans = (0..self.list.len()).map(|i| self.plan(i, net, sc, &lanes, &grid, &trails, &merge)).collect();
            for (c, t) in self.list.iter_mut().zip(trails) {
                c.memo.0 = t;
            }
            plans
        };
        // 플레이어와 마주 보고 막혔는지, 뒤가 비었는지
        let (mut jam, mut rear) = (vec![false; self.list.len()], vec![false; self.list.len()]);
        for (i, c) in self.list.iter().enumerate().filter(|(_, c)| c.wait > 5.0) {
            let f = Vec3::new(c.yaw.sin(), 0.0, -c.yaw.cos());
            let (h, w) = c.kind.size();
            jam[i] = sc.blockers.iter().any(|b| { let d = b.pos - c.pos; b.radius > 0.6 && b.vel.length() < 1.0 && d.y.abs() < 3.0 && d.dot(f) > 0.0 && d.dot(f) < h + b.radius + 4.5 && (d - f * d.dot(f)).with_y(0.0).length() < w + b.radius + 1.2 });
            rear[i] = (jam[i] || c.back > 0.0) && !self.list.iter().any(|o| { let d = o.pos - c.pos; o.id != c.id && d.y.abs() < 3.0 && d.dot(f) < 0.0 && d.dot(f) > -(h + o.kind.size().0 + 1.6) && (d - f * d.dot(f)).with_y(0.0).length() < w + 1.3 });
        }
        for (i, (acc, blink, horn, side, why, by)) in plans.into_iter().enumerate() {
            let c = &mut self.list[i];
            c.horn = horn;
            c.why = why;
            c.by = by;
            c.side_to = side;
            c.side += (c.side_to - c.side).clamp(-1.0, 1.0) * dt * (c.v * 0.5).clamp(0.25, 1.4);
            c.acc += (acc - c.acc) * (dt * 6.0).min(1.0);
            if acc < -4.0 {
                c.acc = acc;
            }
            c.brake = c.acc < -0.5 || c.v < 0.3;
            c.v = (c.v + c.acc * dt).max(0.0);
            // 서로 막혀 오래 서 있으면 한 대 길이만큼 물러나 길을 터 준다
            if c.back > 0.0 {
                c.back -= dt;
                c.v = 0.0;
                if rear[i] && c.s > 0.4 {
                    c.s -= 1.3 * dt;
                    c.brake = false;
                }
                if c.back <= 0.0 {
                    c.back = -9.0;
                }
            } else {
                c.back = (c.back + dt).min(0.0);
                if c.back == 0.0 && c.wait > 7.0 && jam[i] {
                    c.back = 3.2;
                }
            }
            // 한 뼘씩 움찔거리는 것은 기다림이 끝난 것이 아니다: 실제로 나아간 만큼만 줄인다
            c.wait = if c.v < 0.4 { c.wait + dt } else { (c.wait.min(14.0) - 3.0 * c.v * dt).max(0.0) };
            c.blink = if c.hurt > 0.0 { 2 } else { blink };
            c.settle(net, &mut rng);
            c.advance(dt, net, &mut rng);
            c.lane_change(dt, net, &lanes, i);
            c.shake(dt);
            c.note(net, sc.time);
        }
        // 갈 곳이 없어진 차를 치운다
        let far = |c: &Vehicle| Vec2::new(c.pos.x - sc.eye.x, c.pos.z - sc.eye.z).length();
        self.list.retain(|c| net.edges.contains_key(&c.edge) && c.pos.is_finite() && far(c) < FAR + 60.0 && !(c.wait > 24.0 && (far(c) > 260.0 || (far(c) > 60.0 && (c.pos - sc.eye).dot(sc.look) < 0.0))));
        self.rng = Some(rng);
    }

    /// 다음 순간의 가속도, 깜빡이, 경적.
    fn plan(&self, i: usize, net: &Net, sc: &Scene, lanes: &Lanes, grid: &HashMap<(i32, i32), Vec<usize>>, trails: &[Vec<(Vec3, Vec3)>], merge: &Lanes) -> (f32, i8, bool, f32, u8, u32) {
        let c = &self.list[i];
        let Some(e) = net.edges.get(&c.edge) else { return (-3.0, 0, false, 0.0, 0, 0) };
        if c.hurt > 0.0 {
            return (-6.0, 2, false, c.side, 0, 0);
        }
        let half = c.kind.size().0;
        let slow = 0.55 + 0.45 * sc.grip.clamp(0.0, 1.0);
        let heavy = matches!(c.kind, Kind::Bus | Kind::Truck);
        let mut vmax = e.limit() * c.factor * slow * if heavy { 0.88 } else { 1.0 };
        let (amax, comfy) = if heavy { (1.1, 1.8) } else { (1.9, 2.3) };
        let mut acc = f32::MAX;
        // 무엇 때문에 서 있는지 적어 둔다 (시험용)
        let mut why = 0u8;
        let mut by = 0u32;
        macro_rules! cap {
            ($n:expr, $a:expr) => {{
                let a: f32 = $a;
                if a < acc {
                    acc = a;
                    why = $n;
                }
            }};
        }
        // 지능형 운전자 모델: 앞차와의 거리와 속도 차이로 가속도를 정한다
        let idm = |gap: f32, vl: f32, vmax: f32| {
            let dv = c.v - vl;
            let want = 2.2 + (c.v * 1.25 + c.v * dv / (2.0 * (amax * comfy * slow).sqrt())).max(0.0);
            amax * (1.0 - (c.v / vmax.max(0.5)).powi(4) - (want / gap.max(0.25)).powi(2))
        };
        // 다른 길에서 같은 차로로 들어오는 차는 앞차가 아니다 (서로 앞차로 여기면 영영 못 간다). 그런 차는 아래에서 앞길로 살핀다
        let ours = |j: usize| { let o = &self.list[j]; o.curve.is_none() || (o.edge == c.edge && o.fwd == c.fwd) };
        let mut blink = 0i8;
        let to_end;
        if let Some(k) = &c.curve {
            to_end = f32::MAX;
            let turn = turn_angle(k);
            if turn.abs() > 0.4 {
                vmax = vmax.min(if turn.abs() > 1.0 { 5.2 } else { 8.5 });
                blink = if turn > 0.0 { 1 } else { -1 };
            }
            if let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) {
                // 큰 교차로 안의 짧은 토막은 곧바로 또 꺾일 수 있으니 천천히 지난다
                if q.len < 16.0 {
                    vmax = vmax.min(6.0);
                }
                let me = enter(q, nf) - (k.len - c.s);
                if let Some((s, j)) = lanes.get(&(ne, nf, c.lane)).and_then(|l| l.iter().find(|x| ours(x.1) && (x.0 > me + 0.01 || (x.0 > me - 0.01 && x.1 > i)))) {
                    let o = &self.list[*j];
                    if !(c.wait > 12.0 && o.wait > 12.0 && c.id < o.id) {
                        cap!(1, idm(s - me - c.kind.nose() - o.kind.tail(), o.v, vmax));
                    }
                }
            }
        } else {
            to_end = e.len - leave(e, c.fwd) - c.s;
            // 굽은 길에서는 줄인다
            let (_, d0) = e.along(c.fwd, c.s);
            let look = 8.0 + c.v * 1.4;
            let (_, d1) = e.along(c.fwd, (c.s + look).min(e.len - 0.1));
            let a = (d0[0] * d1[1] - d0[1] * d1[0]).atan2(d0[0] * d1[0] + d0[1] * d1[1]).abs();
            if a > 0.06 {
                vmax = vmax.min((2.4 * slow * look / a).sqrt().max(4.0));
            }
            let mut lead = None;
            if let Some(l) = lanes.get(&(c.edge, c.fwd, c.lane)) {
                lead = l.iter().find(|x| x.0 > c.s + 0.01 || (x.0 > c.s - 0.01 && x.1 > i)).map(|x| (x.0 - c.s, x.1));
            }
            let end = c.fwd as usize;
            if lead.is_none() && to_end < 60.0 && let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) {
                let lane = c.to;
                let base = to_end + Vehicle::bend(e, c.fwd, c.lat, q, nf, lane.min(q.lanes_dir() - 1)).len;
                lead = lanes.get(&(ne, nf, lane)).and_then(|l| l.iter().find(|x| ours(x.1))).map(|x| ((x.0 - enter(q, nf)).max(-4.0) + base, x.1));
            }
            if let Some((gap, j)) = lead {
                let o = &self.list[j];
                cap!(2, idm(gap - c.kind.nose() - o.kind.tail(), o.v, vmax));
            }
            if to_end < 70.0 && let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) {
                let (_, a) = e.along(c.fwd, e.len - 0.1);
                let (_, b) = q.along(nf, 0.1);
                let t = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
                if t.abs() > 0.5 {
                    blink = if t > 0.0 { 1 } else { -1 };
                    let vt = if t.abs() > 1.0 { 5.0 } else { 8.0 };
                    vmax = vmax.min((vt * vt + 2.0 * 1.6 * to_end.max(0.0)).sqrt());
                }
            }
            // 신호와 정지선
            let stop = to_line(e, c);
            if inner(e) {
                vmax = vmax.min(9.0);
            } else if lit(e, end) || (to_end < 30.0 && minor(net, e, c.edge, c.fwd)) {
                let st = c.light(e, sc.time);
                let can = c.v * c.v / (2.0 * 3.4 * slow);
                let near = stop < c.v * c.v / 5.0 + 8.0;
                if stop > -1.5 && (st == 0 || (near && !c.go)) {
                    cap!(if st == 0 { 3 } else { 20 + c.held }, idm(stop.max(0.0) + 2.2, 0.0, vmax));
                } else if st == 1 && stop > can && !c.go {
                    cap!(3, idm(stop + 2.2, 0.0, vmax));
                } else if !lit(e, end) {
                    vmax = vmax.min((16.0 + 2.0 * 1.6 * to_end.max(0.0)).sqrt());
                }
            }
        }
        // 나보다 먼저 같은 차로로 들어갈 차를 앞차로 여기고 지퍼처럼 하나씩 들어간다
        let mut after: &[(f32, usize)] = &[];
        if let Some((ne, nf)) = c.next && let Some(l) = merge.get(&(ne, nf, if c.curve.is_some() { c.lane } else { c.to })) && let Some(k) = l.iter().position(|x| x.1 == i) {
            after = &l[k + 1..];
            if let Some((d, j)) = l[..k].iter().rev().find(|x| { let o = &self.list[x.1]; o.go || (o.edge, o.fwd) == (c.edge, c.fwd) }) {
                let o = &self.list[*j];
                cap!(16, idm(l[k].0 - d - c.kind.nose() - o.kind.tail(), o.v, vmax));
            }
        }
        if acc == f32::MAX {
            acc = amax * (1.0 - (c.v / vmax.max(0.5)).powi(4)).max(-1.6);
        } else {
            cap!(5, amax * (1.0 - (c.v / vmax.max(0.5)).powi(4)).max(-2.4));
        }
        // 앞을 막는 것들: 플레이어, 사람, 교차로에서 엇갈리는 차
        let f = Vec3::new(c.yaw.sin(), 0.0, -c.yaw.cos());
        let r = Vec3::new(-f.z, 0.0, f.x);
        let w = c.kind.size().1;
        let reach = half + 5.0 + c.v * 1.8;
        let mut horn = false;
        let mut aside = 0.0f32;
        for b in sc.blockers {
            let d = b.pos - c.pos;
            let ahead = d.dot(f);
            if d.y.abs() > 3.5 || d.length() > 70.0 {
                continue;
            }
            // 교차로에서 내 앞을 지나갈 것 같으면 먼저 보낸다
            let bv = b.vel.length();
            let beside = (b.vel / bv.max(0.1)).dot(f) > 0.85;
            if bv > 3.0 && (c.curve.is_some() || to_end < if beside { 75.0 } else { 26.0 }) && ahead > -2.0 {
                let turning = c.curve.as_ref().map_or(0.0, turn_angle);
                for n in 1..=8 {
                    let t = n as f32 * 0.4;
                    let go = (c.v.max(3.0)) * t;
                    let p = match &c.curve {
                        Some(k) if c.s + go < k.len => k.at((c.s + go) / k.len),
                        Some(k) => k.p[3] + (k.p[3] - k.p[2]).normalize_or(f) * (c.s + go - k.len),
                        None if go > to_end && let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) => {
                            // 아직 들어가기 전: 회전해서 갈 자리를 짐작한다
                            let end = spot(q, nf, enter(q, nf), q.lane_x(c.to));
                            let from = c.pos + f * to_end;
                            from + (end - from).normalize_or(f) * (go - to_end)
                        }
                        None => c.pos + f * go,
                    };
                    let q = b.pos + b.vel * t - p;
                    let same = beside && turning.abs() < 0.4;
                    // 나란히 달리다 한 길로 모이는 자리: 앞선 쪽을 먼저 보낸다
                    if same && n <= 5 && ahead > 0.0 && d.dot(r).abs() > w + b.radius * 0.5 && Vec2::new(q.x, q.z).length() < half * 0.5 + b.radius + 0.9 && c.v > bv - 4.0 {
                        cap!(6, if n <= 3 { -3.4 } else { -1.8 });
                        break;
                    }
                    if !same && to_end.min(if c.curve.is_some() { 0.0 } else { to_end }) < 26.0 && Vec2::new(q.x, q.z).length() < half * 0.75 + b.radius + 1.3 && !(c.curve.is_some() && c.v > 2.0 && n <= 2 && ahead < half + b.radius + 1.5) {
                        cap!(7, if to_end < f32::MAX { idm((to_end - 1.0 - half).max(0.0) + 1.5, 0.0, vmax) } else { -4.5 });
                        break;
                    }
                }
            }
            // 꺾어 도는 동안에는 곧은 앞이 아니라 갈 굽은 길 위에 서 있는 것을 본다
            if bv < 3.0 && let Some(k) = &c.curve && turn_angle(k).abs() > 0.4 {
                let mut on = half;
                while on < reach + b.radius && c.s + on < k.len + 6.0 {
                    let at = c.s + on;
                    let p = if at < k.len { k.at(at / k.len) } else { k.p[3] + (k.p[3] - k.p[2]).normalize_or(f) * (at - k.len) };
                    let q = b.pos - p;
                    if Vec2::new(q.x, q.z).length() < w + b.radius + 0.3 {
                        cap!(8, idm((on - half - 0.4).max(0.0), 0.0, vmax));
                        break;
                    }
                    on += 1.0;
                }
            }
            if ahead < 0.0 || ahead > reach + b.radius {
                continue;
            }
            let t = (ahead / (c.v + 2.0)).min(1.6);
            let side = (d + b.vel * t * 0.8).dot(r).abs().min(d.dot(r).abs());
            if side < w + b.radius + 0.25 {
                cap!(9, idm(ahead - half - b.radius, b.vel.dot(f).max(0.0), vmax));
                // 멈춰 선 것은 잠시 기다렸다가 천천히 돌아간다
                if bv < 0.6 && b.radius > 0.6 && (c.wait > 3.5 || c.side_to != 0.0) && ahead < half + b.radius + 9.0 {
                    let s = d.dot(r) - c.side;
                    let go = s - (w + b.radius + 0.75) * if s > 0.0 { 1.0 } else { -1.0 };
                    if go.abs() < 4.2 && (aside == 0.0 || go.abs() > aside.abs()) {
                        aside = go;
                    }
                }
                horn |= c.wait > 5.0 && c.wait < 5.6 && b.radius > 0.6;
            }
        }
        // 교차로 둘레: 내가 갈 길(곡선과 그다음 차로) 위에 있거나 곧 들어올 차
        let mine = &trails[i];
        if !mine.is_empty() {
            let (gx, gz) = ((c.pos.x / 16.0).floor() as i32, (c.pos.z / 16.0).floor() as i32);
            let nose = c.kind.nose();
            for &j in (-2..=2).flat_map(|q| (-2..=2).map(move |p| (gx + p, gz + q))).filter_map(|k| grid.get(&k)).flatten() {
                let o = &self.list[j];
                let d = o.pos - c.pos;
                // 같은 차로의 앞차는 위에서 보았다
                if j == i || d.y.abs() > 3.0 || (o.edge == c.edge && o.fwd == c.fwd && o.lane == c.lane && o.curve.is_none() && c.curve.is_none() && (o.lat - c.lat).abs() < 0.3) {
                    continue;
                }
                let (oh, ow) = o.kind.size();
                let of = Vec3::new(o.yaw.sin(), 0.0, -o.yaw.cos());
                // 이미 겹쳤으면 번호가 빠른 차가 먼저 빠져나간다
                if overlap(c.pos, f, (half, w), o.pos, of, (oh, ow)) {
                    if c.id > o.id && d.dot(f) > -0.5 && c.wait < 20.0 {
                        cap!(10, -4.0);
                    }
                    continue;
                }
                // 내 길이 닿지 않는 차는 건너뛴다
                let apart = d.with_y(0.0).length();
                if apart > mine.len() as f32 * STEP + nose + oh + w + 1.5 + o.v * 3.3 {
                    continue;
                }
                let into = |p: Vec3| { let q = p - o.pos; let a = q.dot(of); (a.abs() < oh + 0.35 && (q - of * a).with_y(0.0).length() < ow + 0.25).then_some(()) };
                let close = (oh + ow + w + 1.0).powi(2);
                let hit = mine.iter().enumerate().find(|(_, (p, g))| {
                    let p = *p + *g * nose;
                    if (p - o.pos).with_y(0.0).length_squared() > close {
                        return false;
                    }
                    let r = Vec3::new(-g.z, 0.0, g.x) * w;
                    into(p).or_else(|| into(p + r)).or_else(|| into(p - r)).is_some()
                });
                if let Some((n, (_, g))) = hit {
                    // 서로 막아 멈췄으면 번호가 빠른 차부터 빠져나간다. 보는 이가 가까이 있으면 겹치는 대신 더 기다린다
                    let free = (c.wait > 2.5 && after.iter().any(|x| x.1 == j)) || c.wait > 3.0 && o.wait > 3.0 && c.id < o.id && (n as f32 * STEP > 2.5 || (c.wait > 9.0 && (c.wait > 24.0 || (c.pos - sc.eye).length() > 110.0)));
                    if !free {
                        let was = acc;
                        cap!(11, idm(n as f32 * STEP - 0.6, (o.v * of.dot(*g)).max(0.0), vmax));
                        if acc < was {
                            by = o.id;
                        }
                    }
                    continue;
                }
                // 움직이는 차: 같은 때에 같은 자리를 지나면 뒤에 닿을 쪽이 먼저 보낸다
                let other = &trails[j];
                if other.is_empty() || o.v < 0.8 || after.iter().any(|x| x.1 == j) || (o.edge == c.edge && o.fwd == c.fwd && o.curve.is_none() == c.curve.is_none() && o.next == c.next) {
                    continue;
                }
                for n in 1..=8 {
                    let t = n as f32 * 0.4;
                    let (m, k) = ((c.v.max(2.5) * t / STEP) as usize, (o.v * t / STEP) as usize);
                    let (Some((p, g)), Some((q, h))) = (mine.get(m), other.get(k)) else { break };
                    if overlap(*p - *g * half * 0.575, *g, (half + 0.4, w + 0.25), *q - *h * oh * 0.575, *h, (oh + 0.4, ow + 0.15)) {
                        let (a, b) = (d.dot(f), -d.dot(of));
                        if a > b + 0.3 || (a > b - 0.3 && c.id > o.id) {
                            cap!(12, idm((m as f32 * STEP - nose - 1.0).max(0.0), if g.dot(*h) > 0.7 { o.v * 0.8 } else { 0.0 }, vmax));
                        }
                        break;
                    }
                }
            }
        }
        // 비키는 동안에는 사람 걸음보다 조금 빠르게
        if aside != 0.0 || c.side.abs() > 0.3 {
            let near = sc.blockers.iter().any(|b| b.radius > 0.6 && (b.pos - c.pos).length() < half + b.radius + 6.0);
            if aside == 0.0 && near {
                aside = c.side_to;
            }
            if aside != 0.0 && (c.side - aside).abs() > 0.35 {
                acc = if c.v < 1.0 { 0.8 } else { -1.0 };
            } else {
                cap!(13, amax * (1.0 - (c.v / 4.5).powi(4)));
            }
        }
        (acc.clamp(-8.0 * slow, amax), blink, horn, aside, why, by)
    }
    /// 교차로에 들어갈 차를 하나씩 정한다: 나갈 길에 자리가 있고, 이미 들어선 차의 길과 엇갈리지 않아야 한다.
    /// 그래서 안에 들어선 차는 언제나 빠져나갈 수 있고, 서로 막아 꼼짝 못 하는 일이 생기지 않는다.
    fn admit(&self, net: &Net, sc: &Scene, lanes: &Lanes, trails: &[Vec<(Vec3, Vec3)>], claims: &HashMap<(EdgeId, bool, u32), f32>) -> Vec<(bool, u8, u32)> {
        let mut out = vec![(false, 0u8, 0u32); self.list.len()];
        let mut inside = vec![];
        let mut ask = vec![];
        for (i, c) in self.list.iter().enumerate() {
            let Some(e) = net.edges.get(&c.edge) else { continue };
            let sig = lit(e, c.fwd as usize);
            let stop = to_line(e, c);
            if c.curve.is_some() || inner(e) || ((sig || e.len - leave(e, c.fwd) - c.s < 30.0) && stop < -1.0) {
                out[i].0 = true;
                inside.push(i);
            } else if stop < c.v * c.v / 5.0 + 8.0 {
                if !sig && !minor(net, e, c.edge, c.fwd) {
                    out[i].0 = true;
                    continue;
                }
                let st = c.light(e, sc.time);
                let can = c.v * c.v / (2.0 * 3.4 * (0.55 + 0.45 * sc.grip.clamp(0.0, 1.0)));
                // 이미 허락받았거나 이제는 설 수 없는 차
                if (c.go && st == 2) || (c.v > 2.0 && stop < can * 0.8 && st > 0) || (c.go && st == 1 && (stop < can || c.turn < -0.6)) {
                    out[i].0 = true;
                    inside.push(i);
                } else if st == 2 || (st == 1 && c.turn < -0.6 && stop < 2.5) {
                    // 곧은 차, 우회전, 좌회전 차례로 정한다
                    // 마주 보는 두 좌회전은 주기마다 번갈아 먼저 간다
                    let turn = (c.yaw.sin() + 0.5 * c.yaw.cos() > 0.0) as u8 ^ (sc.time / CYCLE as f64) as u8 & 1;
                    // 한 차례를 넘게 기다린 차가 먼저 간다
                    ask.push((if c.wait > 70.0 { 0 } else if c.turn.abs() < 0.6 { 0 } else if c.turn > 0.0 { 1 } else { 2 + turn }, sig, if c.wait > 70.0 { -c.wait as i32 } else { stop as i32 }, c.id, i));
                }
            }
        }
        ask.sort_by_key(|a| (a.0, !a.1, a.2, a.3));
        // 자리가 날 때를 기다리는 곧은 차: 좌회전 차가 먼저 들어가면 끝없이 밀리므로 그 앞을 지나지 않는다
        let mut pend: Vec<usize> = vec![];
        for (rank, .., i) in ask {
            let c = &self.list[i];
            let Some(e) = net.edges.get(&c.edge) else { continue };
            let w = c.kind.size().1;
            let mut who = 0;
            let held = if !self.room(c, net, lanes, claims) {
                1
            } else if !lit(e, c.fwd as usize) && c.wait < 7.0 && self.busy(i, net, e.node[c.fwd as usize], e.k, c.pos) {
                2
            } else if c.wait < 70.0 && c.late(e, sc.time) {
                4
            } else if let Some(&j) = inside.iter().chain(pend.iter().filter(|j| rank >= 2 || self.list[**j].wait > 70.0)).find(|&&j| {
                let o = &self.list[j];
                let d = o.pos - c.pos;
                if d.y.abs() > 3.0 || d.length_squared() > 90.0 * 90.0 {
                    return false;
                }
                let near = (w + o.kind.size().1 + 0.9).powi(2);
                trails[i].iter().step_by(2).any(|(p, g)| trails[j].iter().step_by(2).any(|(q, h)| g.dot(*h) < 0.9 && (*p - *q).with_y(0.0).length_squared() < near))
            }) {
                who = self.list[j].id;
                3
            } else {
                0
            };
            out[i] = (held == 0, held, who);
            if held == 0 {
                inside.push(i);
            } else if held == 3 && rank < 3 {
                pend.push(i);
            }
        }
        out
    }
    /// 교차로를 다 지나 나갈 길에 이 차가 설 자리가 있는지.
    fn room(&self, c: &Vehicle, net: &Net, lanes: &Lanes, claims: &HashMap<(EdgeId, bool, u32), f32>) -> bool {
        let Some(key) = c.then.last().copied().or(c.next.map(|(e, f)| (e, f, c.to))) else { return true };
        let Some(q) = net.edges.get(&key.0) else { return true };
        let mut pack = claims.get(&key).copied().unwrap_or(0.0);
        for (s, j) in lanes.get(&key).map_or(&[][..], |l| &l[..]) {
            let o = &self.list[*j];
            if o.v < 2.0 {
                return s - o.kind.tail() - enter(q, key.1) - pack > 2.0 * c.kind.size().0 + 1.5;
            }
            pack += 2.0 * o.kind.size().0 + 2.2;
        }
        true
    }
    /// 교차점으로 다가오는 더 큰 길의 차가 있는지.
    fn busy(&self, i: usize, net: &Net, node: u32, k: u8, at: Vec3) -> bool {
        let Some(inc) = net.nodes.get(&node) else { return false };
        let c = &self.list[i];
        let slip = net.edges.get(&c.edge).is_some_and(|e| e.slip[c.fwd as usize]);
        self.list.iter().enumerate().any(|(j, o)| {
            if j == i || o.v < 1.5 || (o.pos - at).length_squared() > 55.0 * 55.0 {
                return false;
            }
            if slip && !(o.next == c.next && if o.curve.is_some() { o.lane } else { o.to } == c.to) {
                return false; // 합쳐질 차로로 오는 차만 본다
            }
            if let Some(cv) = &o.curve {
                return o.next.is_some_and(|n| inc.iter().any(|q| q.0 == n.0)) && (cv.p[3] - at).length() < 25.0;
            }
            let Some(e) = net.edges.get(&o.edge) else { return false };
            (e.k < k || slip) && e.node[o.fwd as usize] == node && e.len - o.s < 6.0 + o.v * if slip { 2.0 } else { 3.0 }
        })
    }

    fn populate(&mut self, dt: f32, net: &Net, sc: &Scene, rng: &mut Rng) {
        self.pool_age -= dt;
        let e2 = Vec2::new(sc.eye.x, sc.eye.z);
        if self.pool_age <= 0.0 {
            self.pool_age = 1.0;
            self.pool.clear();
            let mut sum = 0.0;
            let mut ids: Vec<_> = net.edges.iter().filter(|(_, e)| e.k <= 6 && e.len > 14.0).collect();
            ids.sort_by_key(|q| *q.0);
            for (id, e) in ids {
                let (p, _) = e.at(e.len * 0.5);
                if (Vec2::new(p[0], p[2]) - e2).length() < FAR + 40.0 {
                    sum += e.len * e.lanes.max(1) as f32 * [1.6, 2.2, 2.2, 1.8, 0.9, 0.30, 0.03][e.k as usize];
                    self.pool.push((*id, sum));
                }
            }
        }
        let total = self.pool.last().map_or(0.0, |p| p.1);
        // 도로가 적은 곳에서는 차도 적게, 밤에는 한산하게
        let busy = [0.35, 0.25, 0.22, 0.2, 0.25, 0.45, 0.7, 1.0, 1.0, 0.95, 0.85, 0.85, 0.9, 0.9, 0.9, 0.9, 0.95, 1.0, 1.0, 1.0, 0.9, 0.8, 0.65, 0.5][(sc.hour as usize).min(23)];
        let want = ((total / 21.0) as usize).min(self.want) as f32 * busy;
        let fresh = std::mem::take(&mut self.fresh) || (self.list.is_empty() && total > 0.0);
        if self.pool.is_empty() {
            self.fresh = fresh;
            return;
        }
        let tries = if fresh { want as usize * 14 } else { 10 };
        for _ in 0..tries {
            if self.list.len() >= want as usize {
                break;
            }
            let x = rng.f() * total;
            let k = self.pool.partition_point(|p| p.1 < x).min(self.pool.len() - 1);
            let id = self.pool[k].0;
            let Some(e) = net.edges.get(&id) else { continue };
            let fwd = e.oneway || rng.chance(0.5);
            let (a, b) = (enter(e, fwd) + 3.0, e.len - leave(e, fwd) - 12.0);
            if b <= a {
                continue;
            }
            // 빨간불 앞에는 줄이 서 있다
            let q = fwd as usize;
            let red = lit(e, q) && signal_state(e.node[q], e.axis[q], sc.time) == 0;
            let s = if red && rng.chance(0.55) { b - rng.f() * (b - a).min(75.0) } else { rng.range(a, b) };
            let queue = red && b - s < 80.0;
            let n = e.lanes_dir();
            let roll = rng.f();
            let night = sc.hour < 5.5 || sc.hour > 23.0;
            // 큰길에는 버스와 배달 오토바이가 많고, 골목에는 승용차와 짐차가 많다 (종로3가 사진: 여덟 대 가운데 버스 석 대)
            let share: [(f32, Kind); 9] = if e.k <= 4 && e.k >= 2 {
                [(0.28, Kind::Sedan), (0.17, Kind::Suv), (0.05, Kind::Mini), (0.15, Kind::Taxi), (0.06, Kind::Van), (0.07, Kind::Truck), (0.12, Kind::Bus), (0.09, Kind::Bike), (0.01, Kind::Sport)]
            } else {
                [(0.35, Kind::Sedan), (0.21, Kind::Suv), (0.09, Kind::Mini), (0.11, Kind::Taxi), (0.06, Kind::Van), (0.07, Kind::Truck), (0.03, Kind::Bus), (0.07, Kind::Bike), (0.01, Kind::Sport)]
            };
            let mut left = roll;
            let mut kind = share.iter().find(|(w, _)| { left -= w; left <= 0.0 }).map_or(Kind::Sedan, |x| x.1);
            if kind == Kind::Bus && (e.k > 4 || night) {
                kind = Kind::Taxi;
            }
            let mut lane = if kind == Kind::Truck { n - 1 } else { rng.below(n) };
            if e.bus {
                lane = if kind == Kind::Bus { 0 } else { lane.max(1).min(n - 1) };
            } else if kind == Kind::Bus {
                lane = n - 1;
            }
            if e.isle.is_some() && kind != Kind::Bus {
                lane = lane.max(2).min(n - 1);
            }
            let p = spot(e, fwd, s, e.lane_x(lane));
            let d = p - sc.eye;
            let flat = Vec2::new(d.x, d.z).length();
            let seen = d.normalize_or_zero().dot(sc.look) > 0.45;
            // 처음 채울 때는 눈에 드는 가까운 길부터 붐비게
            if if fresh { flat > 200.0 && rng.chance(0.80) } else { flat > 300.0 && rng.chance(0.75) } {
                continue;
            }
            if flat > FAR || flat < if fresh { 22.0 } else if seen { 260.0 } else { NEAR } {
                continue;
            }
            let gap = if queue { 2.6 + kind.size().0 } else if fresh { 6.5 } else { 9.0 };
            if self.list.iter().any(|o| (o.pos - p).length() < if queue && (o.lane != lane || o.edge != id) { 3.0 + (kind.size().0 - 2.4).max(0.0) + (o.kind.size().0 - 2.4).max(0.0) } else { gap + o.kind.size().0 }) || sc.blockers.iter().any(|b| (b.pos - p).length() < 16.0) {
                continue;
            }
            let (_, dir) = e.along(fwd, s);
            let f = Vec3::new(dir[0], 0.0, dir[1]);
            // 신호 앞에 새로 놓을 때는 정지선에서 설 수 있는 빠르기로, 선을 넘은 자리에는 놓지 않는다
            let room = if lit(e, fwd as usize) { e.len - leave(e, fwd) - s - 9.8 - kind.size().0 } else { f32::MAX };
            if room < 1.0 {
                continue;
            }
            self.seq += 1;
            let mut c = Vehicle { id: self.seq, kind, look: rng.below(1 << 24), edge: id, fwd, lane, s, next: None, to: lane, then: vec![], go: false, held: 0, arrow: false, span: 20.0, memo: (vec![], None), who: 0, turn: 0.0, sure: false, curve: None, lat: e.lane_x(lane), v: (e.limit() * 0.7).min((5.0 * (room - 1.0)).sqrt()) * if queue { 0.08 } else { 1.0 }, acc: 0.0, front: p, rear: p - f * kind.size().0 * 1.15, pos: p, yaw: 0.0, pitch: 0.0, roll: e.tilt(fwd, s, e.lane_x(lane)).1.atan(), brake: false, blink: 0, shove: Vec3::ZERO, shove_v: Vec3::ZERO, spin: 0.0, spin_v: 0.0, hurt: 0.0, wait: 0.0, why: 0, by: 0, factor: rng.range(0.82, 1.08), swap: rng.range(2.0, 12.0), side: 0.0, side_to: 0.0, horn: false, back: 0.0, ran: false, before: false };
            // 강남대로 가운데 차로에는 경기도를 오가는 빨간 광역버스가 줄을 잇는다 (강남역 사진 두 장)
            if kind == Kind::Bus && (1900.0..6200.0).contains(&p.z) && (p.x - 9208.0 - (p.z - 3286.0) * 0.387).abs() < 60.0 && c.look % 100 < 45 {
                c.look = c.look / 1000 * 1000 + 920;
            }
            c.choose(net, rng);
            c.pose();
            self.list.push(c);
        }
        // 도로가 줄면 뒤쪽 먼 차부터 조용히 줄인다
        if self.list.len() > want as usize + 12 && let Some(k) = self.list.iter().position(|c| (c.pos - sc.eye).length() > 220.0 && (c.pos - sc.eye).dot(sc.look) < 0.0) {
            self.list.swap_remove(k);
        }
    }
    /// 다른 것과 부딪혀 밀려난다. push=밀리는 거리, dv=속도 변화
    pub fn hit(&mut self, i: usize, push: Vec3, dv: Vec3, at: Vec3) {
        let c = &mut self.list[i];
        c.shove += Vec3::new(push.x, 0.0, push.z);
        c.shove_v += Vec3::new(dv.x, 0.0, dv.z);
        let arm = at - c.pos;
        c.spin_v += (arm.z * dv.x - arm.x * dv.z) * 0.12;
        c.spin_v = c.spin_v.clamp(-2.5, 2.5);
        if dv.length() > 0.8 {
            c.hurt = c.hurt.max(3.0 + dv.length().min(10.0) * 0.5);
        }
        c.v *= 0.4;
    }
}
/// 위에서 본 두 차체가 겹치는지 (가운데, 앞 방향, 반길이와 반너비)
fn overlap(p: Vec3, f: Vec3, h: (f32, f32), q: Vec3, g: Vec3, k: (f32, f32)) -> bool {
    let d = Vec2::new(q.x - p.x, q.z - p.z);
    if d.length_squared() > (h.0 + k.0 + 2.0).powi(2) {
        return false;
    }
    let (f, g) = (Vec2::new(f.x, f.z), Vec2::new(g.x, g.z));
    [f, f.perp(), g, g.perp()].iter().all(|n| d.dot(*n).abs() < f.dot(*n).abs() * h.0 + f.perp().dot(*n).abs() * h.1 + g.dot(*n).abs() * k.0 + g.perp().dot(*n).abs() * k.1)
}
fn turn_angle(k: &Curve) -> f32 {
    let (a, b) = (k.p[1] - k.p[0], k.p[3] - k.p[2]);
    (a.x * b.z - a.z * b.x).atan2(a.x * b.x + a.z * b.z)
}

impl Vehicle {
    /// 지금 가는 길 끝에서 이 차가 따르는 신호. 신호가 없으면 초록
    fn light(&self, e: &NetEdge, time: f64) -> u8 {
        let q = self.fwd as usize;
        if !lit(e, q) {
            return 2;
        }
        let st = signal_state(e.node[q], e.axis[q], time);
        if self.turn < -0.6 && signal_left(e.node[q], e.axis[q], time) { 2 } else if self.arrow { 0 } else { st }
    }
    /// 지금 들어가면 신호가 바뀌어 다른 방향이 움직일 때까지 교차로를 다 지나지 못하는지
    fn late(&self, e: &NetEdge, time: f64) -> bool {
        let q = self.fwd as usize;
        if !lit(e, q) {
            return false;
        }
        let t = signal_time(e.node[q], e.axis[q], time);
        let left = if t < 33.0 && self.turn > -0.6 { 35.0 - t } else { 52.0 - t };
        self.span / 9.0 + (9.0 - self.v).max(0.0) * 0.3 > left + 1.0
    }
    /// 정지선을 넘는 순간의 신호를 적어 둔다.
    fn note(&mut self, net: &Net, time: f64) {
        let Some(e) = net.edges.get(&self.edge) else { return };
        let end = self.fwd as usize;
        if self.curve.is_some() || !lit(e, end) || inner(e) {
            return;
        }
        let half = self.kind.size().0;
        let line = 9.8f32.min((e.len - leave(e, self.fwd) - enter(e, self.fwd) - 2.0 * half) * 0.5).max(0.5);
        if e.len - leave(e, self.fwd) - self.s - line - half > -1.4 {
            (self.before, self.ran) = (true, false);
        } else if std::mem::take(&mut self.before) {
            self.ran = self.light(e, time) == 0;
        }
    }
    /// 이 도로가 끝나면 갈 길. 큰 교차로로 들어서면 빠져나갈 길까지 한꺼번에 정한다.
    fn choose(&mut self, net: &Net, rng: &mut Rng) {
        if !self.then.is_empty() {
            let (e, f, _) = self.then.remove(0);
            self.next = Some((e, f));
            return self.aim(net);
        }
        let Some(e) = net.edges.get(&self.edge) else { return };
        // 갈 길이 많이 남았으면 차로를 옮길 틈이 있으니 어느 쪽이든 고른다
        let roomy = e.len - self.s > 110.0 && self.kind != Kind::Bus;
        let list = ways(net, self.kind, self.edge, self.fwd);
        let w = |q: &Way| q.w * if roomy || (q.lo..=q.hi).contains(&self.lane) { 1.0 } else { 0.02 };
        let mut x = rng.f() * list.iter().map(w).sum::<f32>();
        if let Some(q) = list.iter().find(|q| { x -= w(q); x <= 0.0 }).or(list.last()) {
            self.next = Some(q.path[0]);
            self.then = q.path[1..].iter().map(|p| (p.0, p.1, 0)).collect();
            (self.turn, self.arrow) = (q.turn, q.arrow);
        } else {
            self.next = (!e.oneway).then_some((self.edge, !self.fwd));
            (self.turn, self.arrow) = (0.0, false);
        }
        // 정지선에서 교차로 끝까지: 안쪽 짧은 길들의 길이에 앞뒤 여유를 더한다
        let whole = self.next.iter().copied().chain(self.then.iter().map(|p| (p.0, p.1))).filter_map(|p| net.edges.get(&p.0)).filter(|q| inner(q)).map(|q| q.len);
        let last = whole.clone().last().unwrap_or(0.0);
        self.span = 24.0 + whole.sum::<f32>() - (last - 16.0).max(0.0);
        self.aim(net);
    }
    /// 지금 고른 길
    fn way(&self, net: &Net) -> Option<Way> {
        let end = self.then.last().map(|p| (p.0, p.1)).or(self.next)?;
        ways(net, self.kind, self.edge, self.fwd).into_iter().find(|w| w.path.last() == Some(&end))
    }
    /// 정해 둔 길마다 달릴 차로를 지금 차로에 맞춘다.
    fn aim(&mut self, net: &Net) {
        let Some(n) = self.next else { return };
        self.to = lane_into(net, self.kind, (self.edge, self.fwd), self.lane, n);
        let (mut at, mut lane) = (n, self.to);
        for q in &mut self.then {
            q.2 = lane_into(net, self.kind, at, lane, (q.0, q.1));
            (at, lane) = ((q.0, q.1), q.2);
        }
    }
    /// 지금 차로에서 갈 수 없는 길이면 다시 고른다 (바깥 차로에서 좌회전하지 않는다)
    fn settle(&mut self, net: &Net, rng: &mut Rng) {
        let Some(e) = net.edges.get(&self.edge) else { return };
        if self.sure || self.curve.is_some() || inner(e) || e.len - leave(e, self.fwd) - self.s > 34.0 {
            return;
        }
        self.sure = true;
        if self.way(net).is_some_and(|w| !(w.lo..=w.hi).contains(&self.lane)) {
            self.then.clear();
            self.choose(net, rng);
        }
    }
    /// 길 e의 끝에서 길 q의 lane 차로로 들어가는 곡선
    fn bend(e: &NetEdge, fwd: bool, lat: f32, q: &NetEdge, nf: bool, lane: u32) -> Curve {
        let (a, b) = heads(e, fwd, q, nf);
        let p0 = spot(e, fwd, e.len - leave(e, fwd), lat);
        let p3 = spot(q, nf, enter(q, nf), q.lane_x(lane));
        let h = seoul_world::net::swing([p0.x, p0.z], a, [p3.x, p3.z], b);
        Curve::new([p0, p0 + Vec3::new(a[0], 0.0, a[1]) * h[0], p3 - Vec3::new(b[0], 0.0, b[1]) * h[1], p3])
    }
    /// 교차로 둘레에서 앞으로 지나갈 자리 (1.5 m마다 앞바퀴의 자리와 방향). 교차로에서 먼 차는 비어 있다
    fn trail(&self, net: &Net, beside: bool) -> Vec<(Vec3, Vec3)> {
        let Some(e) = net.edges.get(&self.edge) else { return vec![] };
        let far = (self.kind.nose() + 6.0 + self.v * 2.2).min(34.0);
        let n = (far / STEP) as usize + 1;
        let mut out = Vec::with_capacity(n + 1);
        let on = |e: &NetEdge, fwd: bool, s: f32, lat: f32| { let s = s.min(e.len - 0.05); let (_, d) = e.along(fwd, s); (spot(e, fwd, s, lat), Vec3::new(d[0], 0.0, d[1])) };
        let curve = |k: &Curve, s: f32| { let p = k.at(s / k.len); let q = k.at((s + 0.4).min(k.len) / k.len) - k.at((s - 0.4).max(0.0) / k.len); (p, q.with_y(0.0).normalize_or((k.p[3] - k.p[0]).normalize_or(Vec3::X))) };
        // 교차로에 들어섰거나 곧 들어설 차는 빠져나갈 때까지의 길을 모두 본다
        let whole = self.curve.is_some() || inner(e) || to_line(e, self) < self.v * self.v / 5.0 + 8.0;
        if self.curve.is_none() && !beside && !whole && self.s > enter(e, self.fwd) + 14.0 {
            return out;
        }
        // 지금 길(또는 곡선)에서 시작해 정해 둔 길을 따라간다. at은 지금 토막에서의 거리, i는 다음 길의 차례
        let step = |i: usize| if i == 0 { self.next.map(|(e, f)| (e, f, self.to)) } else { self.then.get(i - 1).copied() }.and_then(|(ne, nf, l)| net.edges.get(&ne).map(|q| (q, nf, l)));
        let (mut e, mut fwd, mut lat, mut i, mut at) = (e, self.fwd, self.lat, 0, self.s);
        let mut k = self.curve;
        while out.len() <= n || (whole && out.len() < 112 && !(i > self.then.len() && k.is_none() && at > enter(e, fwd) + 2.0 * self.kind.size().0)) {
            if let Some(q) = &k {
                if at < q.len {
                    out.push(curve(q, at));
                    at += STEP;
                    continue;
                }
                at -= q.len;
                k = None;
                if i == 0 {
                    let Some((ne, nf)) = self.next else { break };
                    let Some(q) = net.edges.get(&ne) else { break };
                    (e, fwd, lat) = (q, nf, q.lane_x(self.lane));
                    i = 1;
                }
                at += enter(e, fwd);
                continue;
            }
            if at < e.len - leave(e, fwd) {
                out.push(on(e, fwd, at, lat));
                at += STEP;
                continue;
            }
            // 아직 갈 길을 모르면 곧장 가는 것으로 본다
            let Some((q, nf, l)) = step(i) else {
                let (p, g) = on(e, fwd, at, lat);
                out.push((p + g * (at - e.len).max(0.0), g));
                at += STEP;
                continue;
            };
            at -= e.len - leave(e, fwd);
            let b = Self::bend(e, fwd, lat, q, nf, l);
            (e, fwd, lat, k) = (q, nf, q.lane_x(l), Some(b));
            i += 1;
        }
        out
    }
    fn advance(&mut self, dt: f32, net: &Net, rng: &mut Rng) {
        let mut ds = self.v * dt;
        for _ in 0..4 {
            if let Some(k) = self.curve {
                if self.s + ds < k.len {
                    self.s += ds;
                    break;
                }
                ds -= k.len - self.s;
                self.curve = None;
                let Some((ne, nf)) = self.next else { break };
                let Some(q) = net.edges.get(&ne) else { self.edge = u32::MAX; break };
                (self.edge, self.fwd, self.s) = (ne, nf, enter(q, nf));
                self.lat = q.lane_x(self.lane);
                self.sure = false;
                self.choose(net, rng);
            } else {
                let Some(e) = net.edges.get(&self.edge) else { return };
                let end = e.len - leave(e, self.fwd);
                if self.s + ds < end {
                    self.s += ds;
                    break;
                }
                ds = (ds - (end - self.s)).max(0.0);
                if self.next.is_none() {
                    self.choose(net, rng);
                }
                let Some((ne, nf)) = self.next else {
                    // 자료가 끊긴 곳
                    self.edge = u32::MAX;
                    return;
                };
                let Some(q) = net.edges.get(&ne) else { self.edge = u32::MAX; return };
                let k = Self::bend(e, self.fwd, self.lat, q, nf, self.to.min(q.lanes_dir() - 1));
                self.lane = self.to.min(q.lanes_dir() - 1);
                self.s = 0.0;
                self.curve = Some(k);
            }
        }
        let p = match (&self.curve, net.edges.get(&self.edge)) {
            (Some(k), _) => k.at((self.s / k.len).clamp(0.0, 1.0)),
            (None, Some(e)) => {
                let x = e.lane_x(self.lane.min(e.lanes_dir() - 1));
                self.lat += (x - self.lat).clamp(-1.1 * dt * (self.v / 8.0).min(1.0), 1.1 * dt * (self.v / 8.0).min(1.0));
                spot(e, self.fwd, self.s, self.lat)
            }
            _ => return,
        };
        let lean = match (&self.curve, net.edges.get(&self.edge)) { (None, Some(e)) => e.tilt(self.fwd, self.s, self.lat).1.atan(), _ => 0.0 };
        self.roll += (lean - self.roll) * (dt * 3.0).min(1.0);
        self.front = p;
        self.pose();
    }
    /// 뒷바퀴는 앞바퀴를 따라온다: 돌 때 차 방향이 자연스럽게 바뀐다.
    fn pose(&mut self) {
        let base = self.kind.size().0 * 1.15;
        let d = self.front - self.rear;
        let l = d.length();
        self.rear = if l > base * 3.0 || l < 0.01 { self.front - Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos()) * base } else { self.front - d / l * base };
        let d = (self.front - self.rear).normalize_or(Vec3::NEG_Z);
        self.yaw = wrap(d.x.atan2(-d.z) + self.spin);
        self.pitch = d.y.clamp(-0.5, 0.5).asin();
        self.pos = (self.front + self.rear) * 0.5 + self.shove + Vec3::new(-d.z, 0.0, d.x) * self.side;
    }
    fn lane_change(&mut self, dt: f32, net: &Net, lanes: &Lanes, me: usize) {
        self.swap -= dt;
        if self.swap > 0.0 || self.curve.is_some() || self.v < 3.0 {
            return;
        }
        let Some(e) = net.edges.get(&self.edge) else { return };
        let n = e.lanes_dir();
        self.swap = 2.5;
        if n < 2 || e.len - self.s < 45.0 + self.v || self.s < 15.0 || (self.lat - e.lane_x(self.lane)).abs() > 0.2 {
            return;
        }
        let free = |lane: u32| -> f32 {
            let Some(l) = lanes.get(&(self.edge, self.fwd, lane)) else { return 200.0 };
            let ahead = l.iter().find(|x| x.0 >= self.s && x.1 != me).map_or(200.0, |x| x.0 - self.s);
            let behind = l.iter().rev().find(|x| x.0 < self.s && x.1 != me).map_or(200.0, |x| self.s - x.0);
            if behind < 14.0 { 0.0 } else { ahead }
        };
        // 갈 길에 맞는 차로로 미리 옮기고, 아니면 앞이 느릴 때만 바꾼다
        let mut goal = None;
        let mut may = 0..=n - 1;
        if let Some(w) = self.way(net) {
            if w.turn.abs() > 0.6 || !(w.lo..=w.hi).contains(&self.lane) {
                goal = Some(self.lane.clamp(w.lo, w.hi));
            }
            if e.len - self.s < 160.0 {
                may = w.lo..=w.hi;
            }
        }
        let here = free(self.lane);
        let lo = if e.isle.is_some_and(|r| self.s < r[1] + 6.0) { 2 } else if e.bus && self.kind != Kind::Bus { 1 } else { 0 };
        let cand: Vec<u32> = match goal {
            Some(g) if g != self.lane => vec![if g > self.lane { self.lane + 1 } else { self.lane - 1 }],
            Some(_) => vec![],
            None if here < 26.0 && !matches!(self.kind, Kind::Bus | Kind::Truck) => [self.lane.wrapping_sub(1), self.lane + 1].into_iter().filter(|l| *l < n && *l >= lo && may.contains(l)).collect(),
            _ => vec![],
        };
        for l in cand {
            if e.shut(l, self.s, f32::MAX) {
                continue;
            }
            let f = free(l);
            if f > 16.0 && (goal.is_some() || f > here + 14.0) {
                self.lane = l;
                self.swap = 9.0;
                self.aim(net);
                break;
            }
        }
    }
    fn shake(&mut self, dt: f32) {
        self.hurt = (self.hurt - dt).max(0.0);
        self.shove += self.shove_v * dt;
        self.spin += self.spin_v * dt;
        let k = (-3.2 * dt).exp();
        self.shove_v *= k;
        self.spin_v *= k;
        self.shove = self.shove.clamp_length_max(7.0);
        if self.hurt <= 0.0 && (self.shove != Vec3::ZERO || self.spin != 0.0) {
            // 다시 출발하면서 제 차로로 돌아온다
            let q = (-dt * (self.v * 0.16).min(0.9)).exp();
            self.shove *= q;
            self.spin *= q;
            if self.shove.length() < 0.02 && self.spin.abs() < 0.004 {
                self.shove = Vec3::ZERO;
                self.spin = 0.0;
            }
        }
    }
    pub fn vel(&self) -> Vec3 {
        let y = self.yaw;
        Vec3::new(y.sin(), 0.0, -y.cos()) * self.v + self.shove_v
    }
    /// 차체를 덮는 원들 (위치, 반지름).
    pub fn circles(&self) -> Vec<(Vec3, f32)> {
        let (h, w) = self.kind.size();
        let f = Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos());
        let n = (h / w).ceil().max(1.0) as i32;
        (0..n).map(|i| (self.pos + f * ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * (h - w * 0.15) * if n > 1 { (n - 1) as f32 / n as f32 * 1.35 } else { 1.0 }.min(1.0), w)).collect()
    }
    /// 시험에서 들여다보는 상태 한 줄.
    pub fn tell(&self) -> String {
        format!("들 {}{}/{} 꺾 {:.1} 길 {}{} 차로 {} s {:.1} 곡선 {:?} 다음 {:?} 기다림 {:.0} 까닭 {}/{} 가속 {:.1} 비킴 {:.1}→{:.1} 뒤 {:.1}", self.go as u8, self.held, self.who, self.turn, self.edge, if self.fwd { "+" } else { "-" }, self.lane, self.s, self.curve.as_ref().map(|k| k.len), self.next, self.wait, self.why, self.by, self.acc, self.side, self.side_to, self.back)
    }
    /// 교차로를 건너는 중인지.
    pub fn crossing(&self) -> bool {
        self.curve.is_some()
    }
    pub fn on(&self) -> EdgeId {
        self.edge
    }
}
