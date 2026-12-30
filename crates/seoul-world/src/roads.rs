//! 도로·다리·터널·보도·물·활주로 메시.
//!
//! 도로 정점: uv=(중심선에서 오른쪽으로 m, 시작에서 m), uv1=(시작 정지선까지 m, 끝 정지선까지 m),
//! 색 r=재질/16 g=차로 수/16 b=반너비/32 a=깃발/255 (1 일방 2 진입로 4 시작 신호 8 끝 신호 16 다리 32 버스전용)
use crate::{data::*, mesh::*, util::*};

pub const M_CROSS: u8 = 15;
pub const M_CONC: u8 = 14;
pub const M_LAMP: u8 = 13;
pub const M_WALK: u8 = 12;
pub const M_RUNWAY: u8 = 11;
/// 땅 위 도로와 보도가 지형보다 높은 정도.
pub const ROAD_LIFT: f32 = 0.05;
pub const WALK_LIFT: f32 = 0.17;

pub fn mat(k: u8, lanes: u32, half: f32, flags: u8) -> [f32; 4] {
    [k as f32 / 16.0, lanes.min(15) as f32 / 16.0, (half / 32.0).min(1.0), flags as f32 / 255.0]
}

/// 도로 중심선을 잘게 나눈 점.
#[derive(Clone, Copy)]
pub struct Rib {
    pub p: V2,
    pub y: f32,
    /// 땅과 맞닿은 자리: 높이가 적혀 있어도 땅에서 조금밖에 뜨지 않았으면 땅 위의 길로 본다
    pub on_ground: bool,
    /// 적힌 높이 없이 땅을 그대로 따르는 자리
    pub bare: bool,
    pub n: V2,
    pub s: f32,
    pub vf: u8,
    /// 이 자리의 반폭
    pub half: f32,
    /// 가로로 얼마나 판판한가: 0이면 땅의 기울기를 그대로 따르고 1이면 다리처럼 수평이다
    pub flat: f32,
    /// 가운데 아래 땅 (노면 높이로)
    pub gy: f32,
    /// 가운데에서 왼쪽과 오른쪽으로 1 m 갈 때마다 달라지는 높이
    pub lean: V2,
    /// 왼쪽과 오른쪽 끝의 높이
    pub side: V2,
    /// 구간 끝까지, 그리고 땅에 그대로 깔린 길로 바뀌는 자리까지 남은 거리
    pub end: V2,
    /// 구간의 맨 끝 점에만: 거기서 만나는 길이 함께 따르는 기울기. 끝을 지난 둥근 자리도 이 비탈 위에 놓인다
    pub plane: Option<V2>,
}
impl Rib {
    /// 가운데에서 오른쪽으로 x(m)인 자리와 그 노면 높이.
    pub fn at(&self, w: &World, o: V2, x: f32) -> V3 {
        let p = add(self.p, mul(self.n, x));
        [p[0], self.level(x, || w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT), p[1]]
    }
    /// 가로로 x(m)인 자리의 노면 높이. 높이가 적히지 않은 길은 그 자리의 땅 ground에 그대로 깔린다
    pub fn level(&self, x: f32, ground: impl FnOnce() -> f32) -> f32 {
        if self.bare { ground() } else { self.y + self.lean[(x > 0.0) as usize] * x.abs() }
    }
}
/// 구간 끝을 a(m) 지난 둥근 자리의 높이. 끝 높이 y를 그대로 펴면 비탈에서 반폭만큼의 턱이 된다.
/// 길이 땅으로 이어지는 곳에서는 끝의 비탈 grade로 이어 간 사이에서 땅을 따르고, 땅과 멀리 떨어진 다리 끝은 평평하게 둔다
pub fn beyond(y: f32, grade: f32, a: f32, ground: f32) -> f32 {
    let (g, m) = (grade * a, 0.08 * a + 0.03);
    let c = ground.clamp(y + g.min(0.0) - m, y + g.max(0.0) + m);
    lerp(c, y, smoothstep(0.3, 0.9, (ground - c).abs()))
}
/// 노면이 가로로 기울 수 있는 한도: 땅이 비스듬해도 큰길일수록 판판하다 (급 0~7). 넘는 만큼은 땅을 깎고 돋운다 (terrain.rs의 graded)
pub const CAMBER: [f32; 11] = [0.060, 0.070, 0.090, 0.110, 0.160, 0.180, 0.300, 0.350, 0.040, 0.300, 0.040];
/// 마디에서 이만큼(m)까지는 마디의 기울기 그대로, 이만큼 가면 제 기울기 (tools/tilt.py의 NEAR, FAR와 같게)
const TILT: (f32, f32) = (6.0, 28.0);
/// 거리 s에서의 반폭.
pub fn half_at(rb: &[Rib], s: f32) -> f32 {
    let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
    lerp(rb[i - 1].half, rb[i].half, ((s - rb[i - 1].s) / (rb[i].s - rb[i - 1].s).max(1e-3)).clamp(0.0, 1.0))
}
/// 두 점 사이에 끼운 점의 표시. 지하차도는 두 점이 모두 파인 토막만 굴이고, 그 밖의 표시는 토막이 시작하는 점의 것을 따른다
fn between(a: u8, b: u8) -> u8 {
    if (a | b) & PIT != 0 && a & b & 2 == 0 { a & 1 } else { (a | b) & 3 | a & !3 }
}
/// 두 점 사이의 토막이 굴이나 지하차도인지
pub fn bored(a: &Rib, b: &Rib) -> bool {
    dug(a.vf, b.vf)
}
pub fn dug(a: u8, b: u8) -> bool {
    if (a | b) & PIT != 0 { a & b & 2 != 0 } else { (a | b) & 2 != 0 }
}
pub fn ribbon(w: &World, o: V2, e: &Edge, step: f32) -> Vec<Rib> {
    let mut out: Vec<Rib> = Vec::new();
    let n = e.pts.len();
    let gy = |p: V2| w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT;
    // 노면의 가로 기울기는 길을 놓을 때 본 땅으로 잰다. 길가를 고른 땅으로 재면 맞붙은 길끼리 기울기가 어긋난다
    let hy = |p: V2| w.hills(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT;
    let mut s = 0.0;
    for i in 0..n {
        let p = [e.pts[i][0], e.pts[i][2]];
        let y = e.pts[i][1];
        if i > 0 {
            let q = [e.pts[i - 1][0], e.pts[i - 1][2]];
            let l = len(sub(p, q));
            if l < 0.05 {
                continue;
            }
            let k = (l / step).ceil().max(1.0) as i32;
            let yq = e.pts[i - 1][1];
            for j in 1..=k {
                let t = j as f32 / k as f32;
                let m = add(q, mul(sub(p, q), t));
                let ground = y.is_nan() && yq.is_nan();
                let a = if yq.is_nan() { gy(q) } else { yq };
                let b = if y.is_nan() { gy(p) } else { y };
                let ym = if ground { gy(m) } else { lerp(a, b, t) };
                out.push(Rib { half: lerp(e.wide[i - 1], e.wide[i], t) * 0.5, flat: 0.0, gy: 0.0, lean: [0.0; 2], side: [0.0; 2], end: [99.0; 2], plane: None, p: m, y: ym, on_ground: false, bare: ground || (j == k && y.is_nan()), n: [0.0; 2], s: s + l * t, vf: if j < k { between(e.vflags[i - 1], e.vflags[i]) } else { e.vflags[i] } });
            }
            s += l;
        } else {
            out.push(Rib { half: e.wide[0] * 0.5, flat: 0.0, gy: 0.0, lean: [0.0; 2], side: [0.0; 2], end: [99.0; 2], plane: None, p, y: if y.is_nan() { gy(p) } else { y }, on_ground: false, bare: y.is_nan(), n: [0.0; 2], s: 0.0, vf: e.vflags[0] });
        }
    }
    let m = out.len();
    for i in 0..m {
        let a = if i > 0 { norm(sub(out[i].p, out[i - 1].p)) } else { norm(sub(out[(i + 1).min(m - 1)].p, out[i].p)) };
        let b = if i + 1 < m { norm(sub(out[i + 1].p, out[i].p)) } else { a };
        let h = norm(add(a, b));
        let c = dot(h, a).max(0.55);
        out[i].n = mul(right(h), 1.0 / c);
        // 땅에 가까운 자리는 땅의 기울기를 따르다가, 뜨거나 묻힐수록 판판해진다
        let mut r = out[i];
        r.gy = hy(r.p);
        let d = r.y - r.gy;
        r.on_ground = r.bare || (r.y - gy(r.p)).abs() < 0.6 && r.vf & 3 == 0;
        r.flat = if r.bare { 0.0 } else if r.vf & 2 != 0 { smoothstep(0.1, 1.2, d.abs()) } else if d > 0.0 { smoothstep(0.3, 3.2, d) } else { smoothstep(0.2, 1.6, -d) };
        out[i] = r;
    }
    // 섞는 몫이 옅어질 자리까지의 거리. 마디의 높이가 땅과 같으면 거기서 만나는 길은 땅에 깔린 길이다
    let total = out.last().map_or(0.0, |r| r.s);
    let mut to = f32::MAX;
    // 마디마다 정해 둔 기울기가 있으면 거기 닿는 길은 모두 높이가 적힌 길이다
    let tilt = [e.a, e.b].map(|n| w.tilt.get(&n).copied());
    if m > 0 { out[m - 1].plane = tilt[1]; out[0].plane = tilt[0]; }
    // 교차로 안에서 짧게 꺾이는 넓은 연결로: 두 마디의 기울기 면을 그대로 따라간다. 점마다 높이가 다르면 꺾인 안쪽에서 앞뒤 노면이 어긋나 턱이 선다
    if let [Some(pa), Some(pb)] = tilt && m > 2 && total < 45.0 && e.width > 6.0 && !out.iter().any(|r| r.bare || r.vf & 3 != 0) {
        let turn: f32 = out.windows(3).map(|q| { let (a, b) = (norm(sub(q[1].p, q[0].p)), norm(sub(q[2].p, q[1].p))); cross(a, b).atan2(dot(a, b)).abs() }).sum();
        let (a, b) = (out[0], out[m - 1]);
        let y: Vec<f32> = out.iter().map(|r| lerp(a.y + dot(pa, sub(r.p, a.p)), b.y + dot(pb, sub(r.p, b.p)), smoothstep(0.0, 1.0, r.s / total.max(0.1)))).collect();
        if turn > 1.0 && out.iter().zip(&y).all(|(r, y)| (r.y - y).abs() < 0.5) {
            for (r, y) in out.iter_mut().zip(y) { r.y = y }
        }
    }
    for i in (0..m).chain((0..m).rev()) {
        let r = out[i];
        if r.bare || (i == 0 && tilt[0].is_none() || i == m - 1 && tilt[1].is_none()) && r.vf & 3 == 0 && (r.y - r.gy).abs() < 0.06 { to = r.s }
        let d = if to == f32::MAX { 99.0 } else { (r.s - to).abs() };
        out[i].end = [r.s.min(total - r.s), out[i].end[1].min(d)];
    }
    // 땅의 가로 기울기를 급의 한도 안에서만 따른다. 땅에 그대로 깔린 길로 바뀌는 자리에서는 그 기울기와 이어진다
    for r in &mut out {
        let cam = CAMBER[e.k.min(10) as usize].min(if r.vf & 1 != 0 { 0.045 } else { 1.0 });
        let h = r.half.max(0.5);
        // 마디 가까이에서는 거기 닿는 길이 모두 같은 기울기로 눕는다. 갈라지고 합쳐지는 길이 서로의 위로 판처럼 솟지 않는다
        let pull = [r.s, total - r.s].map(|s| 1.0 - smoothstep(TILT.0, TILT.1, s));
        let (wa, wb) = (tilt[0].map_or(0.0, |_| pull[0]), tilt[1].map_or(0.0, |_| pull[1]));
        let (own, g) = ((1.0 - wa) * (1.0 - wb), dot(add(mul(tilt[0].unwrap_or_default(), wa), mul(tilt[1].unwrap_or_default(), wb)), r.n) / (wa + wb).max(1e-6));
        for (k, x) in [-h, h].into_iter().enumerate() {
            let p = add(r.p, mul(r.n, x));
            let l = (hy(p) - r.gy) / h * (1.0 - r.flat);
            // 땅에 그대로 깔린 길과 만나는 끝에서는 길가를 고른 지금의 땅을 따른다
            let near = if r.end[1] < 14.0 { (gy(p) - gy(r.p)) / h } else { l };
            r.lean[k] = lerp(near, l.clamp(-cam, cam), smoothstep(0.0, 14.0, r.end[1])) * own + g * x.signum() * (1.0 - own);
        }
        r.side = [r.at(w, o, -r.half)[1], r.at(w, o, r.half)[1]];
    }
    out
}

/// 겹친 두 노면은 이 만큼(m) 안에서만 하나로 섞는다. 더 벌어지면 위아래로 지나는 길이다
pub const MELD: f32 = 1.2;
/// 겹친 자리에서 이 노면이 차지하는 몫. 옆 가장자리와 구간 끝에서 0이 되어, 한 길에서 다른 길로 넘어갈 때 턱이 생기지 않는다.
/// side: 옆 가장자리까지, end: 구간 끝까지와 땅에 깔린 길까지 남은 거리 (Rib.end)
pub fn share(side: f32, end: V2) -> f32 {
    smoothstep(0.0, 1.8, side) * (0.25 + 0.75 * smoothstep(0.0, 3.0, end[0])) * smoothstep(0.0, 4.0, end[1]) + 1e-4
}
/// 노면 띠의 한 칸(가운데 a→b, 가로 방향 na·nb)에서 p가 놓인 자리: 세로 몫 t와 가로 거리 x. 칸끼리 가로선을 나눠 가져 굽은 길에서도 틈과 겹침이 없다
pub fn foot(a: V2, b: V2, na: V2, nb: V2, p: V2) -> Option<(f32, f32)> {
    let (d, w, dn) = (sub(b, a), sub(p, a), sub(nb, na));
    let (qa, qb, qc) = (-cross(d, dn), cross(w, dn) - cross(d, na), cross(w, na));
    let disc = qb * qb - 4.0 * qa * qc;
    if disc < 0.0 { return None }
    let q = -0.5 * (qb + qb.signum() * disc.sqrt());
    if q.abs() < 1e-6 { return None }
    let t = qc / q;
    let n = add(na, mul(dn, t));
    Some((t, dot(sub(w, mul(d, t)), n) / dot(n, n).max(0.2)))
}
/// 모퉁이를 메운 면의 바깥 점 높이: 땅에 거의 닿으면 길 가장자리처럼 땅에 붙는다
/// moved: 그 자리의 땅을 길가에 맞추느라 옮긴 높이. 옮긴 땅은 이미 노면에 맞춘 것이라 거꾸로 노면이 따라가지 않는다
pub fn settle(y: f32, g: f32, moved: f32) -> f32 {
    lerp(g, y, smoothstep(0.35, 0.6, (y - g).abs()).max(smoothstep(0.02, 0.10, moved.abs())))
}
/// 높이 차 dy인 두 노면을 섞는 몫. 한계에서 갑자기 꺼지면 그 자리가 턱이 되므로 서서히 옅어진다
pub fn kin(dy: f32) -> f32 {
    1.0 - smoothstep(MELD * 0.55, MELD, dy.abs())
}
/// 땅에 거의 닿은 노면(y)의 가장자리가 땅(g)에 붙는 몫. side: 노면 가장자리까지 남은 거리.
/// 가장자리에서만 갑자기 붙으면 몇 cm 턱이 되므로 한 걸음 반 너비에 걸쳐 풀어진다
pub fn tie(y: f32, g: f32, side: f32, moved: f32) -> f32 {
    (0.02 + 0.35 * (1.0 - smoothstep(0.5, 1.8, side))) * (1.0 - smoothstep(0.35, 0.6, (y - g).abs())) * (1.0 - smoothstep(0.02, 0.10, moved.abs()))
}
/// 뜬 교차로의 모퉁이 면을 맞닿은 길의 실제 가장자리에 붙인다. 지도에 적힌 높이는 길의 가운데 높이라, 기울거나 땅에 닿은 가장자리와 몇십 cm 어긋난다.
/// 길에 닿지 않는 바깥 점은 둘레의 닿은 점들이 움직인 만큼 따라간다.
pub fn mend(w: &World, o: V2, edges: &[Edge], fills: &mut [Fill]) {
    let mut ribs: Vec<Option<Vec<Rib>>> = vec![None; edges.len()];
    let boxes: Vec<[f32; 4]> = if fills.is_empty() { vec![] } else {
        edges.iter().map(|e| {
            let h = e.wide.iter().fold(0.0f32, |m, v| m.max(*v)) * 0.5 + 1.0;
            let (a, b) = crate::collide::bounds(&e.pts.iter().map(|p| [p[0], p[2]]).collect::<Vec<_>>());
            [a[0] - h, a[1] - h, b[0] + h, b[1] + h]
        }).collect()
    };
    let near: Vec<Vec<usize>> = fills.iter().map(|f| {
        let (a, b) = crate::collide::bounds(&f.tris.iter().flatten().map(|v| [v[0], v[2]]).collect::<Vec<_>>());
        (0..edges.len()).filter(|i| { let (e, q) = (&edges[*i], boxes[*i]); e.k <= 7 && !e.low() && q[0] <= b[0] && q[2] >= a[0] && q[1] <= b[1] && q[3] >= a[1] }).collect()
    }).collect();
    for i in near.iter().flatten() { ribs[*i].get_or_insert_with(|| ribbon(w, o, &edges[*i], 4.0)); }
    // 노면은 겹친 길끼리, 그리고 땅과 섞여 그려진다. 모퉁이 면도 그렇게 섞인 높이에 붙어야 노면 위로 조각이 솟지 않는다
    let meld = Meld::new(&ribs, |_| true);
    for (f, near) in fills.iter_mut().zip(&near) {
        let soil = |p: V3| { let v = w.verge(o[0] + p[0], o[1] + p[2]); (w.hills(o[0] + p[0], o[1] + p[2]) + v + ROAD_LIFT, v) };
        // 점마다 한 번만 잰다
        let key = |p: V3| ((p[0] * 32.0).round() as i32, (p[2] * 32.0).round() as i32);
        let mut at: std::collections::BTreeMap<(i32, i32), (V3, Option<f32>)> = f.tris.iter().flatten().chain(f.rims.iter().flatten()).map(|p| (key(*p), (*p, None))).collect();
        for (v, d) in at.values_mut() {
            let p = [v[0], v[2]];
            let (mut sy, mut sw) = (0.0, 0.0);
            for i in near {
                let mut best: Option<(f32, f32, f32, V2, bool)> = None;
                for q in ribs[*i].as_ref().unwrap().windows(2) {
                    let Some((t, x)) = foot(q[0].p, q[1].p, q[0].n, q[1].n, p) else { continue };
                    if !(-0.02..=1.02).contains(&t) { continue }
                    let half = lerp(q[0].half, q[1].half, t);
                    let out = (x.abs() - half).max(0.0);
                    if out > 0.18 || best.is_some_and(|b| b.0 <= x.abs()) { continue }
                    let side = (x > 0.0) as usize;
                    let mid = lerp(q[0].y, q[1].y, t);
                    let y = mid + (lerp(q[0].side[side], q[1].side[side], t) - mid) * (x.abs() / half.max(0.5)).min(1.0);
                    if (y - v[1]).abs() < 1.1 { best = Some((x.abs(), y, half, [lerp(q[0].end[0], q[1].end[0], t), lerp(q[0].end[1], q[1].end[1], t)], bored(&q[0], &q[1]))) }
                }
                let Some((x, y, half, end, tube)) = best else { continue };
                let k = 1.0 / (0.01 + (x - half).max(0.0).powi(2));
                sy += meld.y(p, y, *i, (half - x).max(0.0), end, (!tube).then(|| soil(*v))) * k;
                sw += k;
            }
            if sw > 0.0 { *d = Some(sy / sw - v[1]) }
        }
        let known: Vec<(V2, f32)> = at.values().filter_map(|(v, d)| d.map(|d| ([v[0], v[2]], d))).collect();
        let bridge = f.bridge;
        let shift = |p: V3| match at[&key(p)].1 {
            Some(d) => p[1] + d,
            None => {
                let (s, k) = known.iter().fold((0.0, 1e-9), |(s, k), q| { let r = 1.0 / (0.05 + { let v = sub(q.0, [p[0], p[2]]); dot(v, v) }); (s + q.1 * r, k + r) });
                let y = p[1] + s / k;
                if bridge { y } else { let g = soil(p); settle(y, g.0, g.1) }
            }
        };
        for p in f.tris.iter_mut().flatten() { p[1] = shift(*p) }
        for p in f.rims.iter_mut().flatten() { p[1] = shift(*p) }
        // 파인 길이나 비스듬히 낮아지는 길 위로 차 높이도 안 되게 걸친 조각은 버린다. 두면 차도 위에 얇은 판이 떠 있다
        let over = |p: V3| near.iter().any(|i| ribs[*i].as_ref().unwrap().windows(2).any(|q| {
            let Some((t, x)) = foot(q[0].p, q[1].p, q[0].n, q[1].n, [p[0], p[2]]) else { return false };
            let half = lerp(q[0].half, q[1].half, t);
            if !(0.0..=1.0).contains(&t) || x.abs() > half - 0.12 { return false }
            let mid = lerp(q[0].y, q[1].y, t);
            let side = (x > 0.0) as usize;
            let y = mid + (lerp(q[0].side[side], q[1].side[side], t) - mid) * (x.abs() / half.max(0.5)).min(1.0);
            (0.32..3.0).contains(&(p[1] - y))
        }));
        // 걸친 세모는 잘게 나누어 걸친 쪽만 버린다
        let mut todo: Vec<([V3; 3], u8)> = std::mem::take(&mut f.tris).into_iter().map(|q| (q, 0)).collect();
        while let Some((q, n)) = todo.pop() {
            let mix = |a: f32, b: f32, c: f32| [0, 1, 2].map(|k| q[0][k] * a + q[1][k] * b + q[2][k] * c);
            let hit = [[1.0 / 3.0; 3], [0.7, 0.15, 0.15], [0.15, 0.7, 0.15], [0.15, 0.15, 0.7], [0.5, 0.5, 0.0], [0.0, 0.5, 0.5], [0.5, 0.0, 0.5]].map(|m| over(mix(m[0], m[1], m[2])));
            let c = hit.iter().filter(|v| **v).count();
            let long = (0..3).map(|i| { let (a, b) = (q[i], q[(i + 1) % 3]); (a[0] - b[0]).hypot(a[2] - b[2]) }).fold(0.0, f32::max);
            if c == 0 || c < 7 && (n == 5 || long < 0.5) && hit[..4].iter().filter(|v| **v).count() < 2 { f.tris.push(q) }
            else if c < 7 && n < 5 && long >= 0.5 {
                let (x, y, z) = (mix(0.5, 0.5, 0.0), mix(0.0, 0.5, 0.5), mix(0.5, 0.0, 0.5));
                todo.extend([[q[0], x, z], [x, q[1], y], [z, y, q[2]], [x, y, z]].map(|t| (t, n + 1)));
            }
        }
        f.rims.retain(|q| !over([0, 1, 2].map(|k| (q[0][k] + q[1][k]) * 0.5)));
    }
}
/// 한 타일 안에서 겹친 노면들. 바닥(collide.rs)과 그림이 같은 식으로 높이를 섞는다.
pub struct Meld {
    seg: Vec<(u16, Rib, Rib)>,
    grid: std::collections::HashMap<(i16, i16), Vec<u32>>,
}
impl Meld {
    pub fn new(ribs: &[Option<Vec<Rib>>], ok: impl Fn(usize) -> bool) -> Self {
        let mut m = Meld { seg: vec![], grid: Default::default() };
        // 땅에 그대로 깔린 길이 지나는 칸: 그 길은 높이가 적힌 길과 겹치면 그쪽 노면을 따른다
        let mut soil = std::collections::HashSet::<(i16, i16)>::new();
        for (i, rb) in ribs.iter().enumerate().filter(|q| ok(q.0)) {
            let Some(rb) = rb else { continue };
            for q in rb.windows(2) {
                let bare = q[0].bare && q[1].bare;
                let h = (q[0].half * len(q[0].n)).max(q[1].half * len(q[1].n));
                let c = |v: f32| (v / 12.0).floor() as i16;
                for x in c(q[0].p[0].min(q[1].p[0]) - h)..=c(q[0].p[0].max(q[1].p[0]) + h) {
                    for z in c(q[0].p[1].min(q[1].p[1]) - h)..=c(q[0].p[1].max(q[1].p[1]) + h) { if bare { soil.insert((x, z)); } else { m.grid.entry((x, z)).or_default().push(m.seg.len() as u32) } }
                }
                if !bare { m.seg.push((i as u16, q[0], q[1])) }
            }
        }
        // 한 길뿐인 칸은 섞을 것이 없다
        m.grid.retain(|c, v| soil.contains(c) || v.iter().any(|k| m.seg[*k as usize].0 != m.seg[v[0] as usize].0));
        m
    }
    /// p를 덮는 다른 길의 노면 가운데 y에 가장 가까운 높이
    fn other(&self, p: V2, y: f32, own: usize) -> Option<f32> {
        let l = self.grid.get(&((p[0] / 12.0).floor() as i16, (p[1] / 12.0).floor() as i16))?;
        l.iter().filter_map(|k| {
            let (e, a, b) = &self.seg[*k as usize];
            let (t, x) = if *e as usize == own { return None } else { foot(a.p, b.p, a.n, b.n, p)? };
            if !(-0.02..=1.02).contains(&t) || x.abs() > lerp(a.half, b.half, t) + 0.1 { return None }
            let mid = lerp(a.y, b.y, t);
            let side = (x > 0.0) as usize;
            Some(mid + (lerp(a.side[side], b.side[side], t) - mid) * (x.abs() / lerp(a.half, b.half, t).max(0.5)).min(1.0))
        }).min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
    }
    /// p가 다른 차도 안에 들어가 있는 정도(0~1): [위에 놓인 길 안, 아래에 놓인 길 안]. 나란히 맞닿은 두 길의 조금 겹친 가장자리는 치지 않는다
    fn cover(&self, p: V2, y: f32, own: usize, tops: &[f32]) -> V2 {
        let mut out = [0.0f32; 2];
        let Some(l) = self.grid.get(&((p[0] / 12.0).floor() as i16, (p[1] / 12.0).floor() as i16)) else { return out };
        for k in l {
            let (e, a, b) = &self.seg[*k as usize];
            let e = *e as usize;
            if e == own { continue }
            let Some((t, x)) = foot(a.p, b.p, a.n, b.n, p) else { continue };
            if !(-0.02..=1.02).contains(&t) { continue }
            let deep = lerp(a.half, b.half, t) - x.abs();
            if deep < 0.35 { continue }
            let side = (x > 0.0) as usize;
            let mid = lerp(a.y, b.y, t);
            let there = mid + (lerp(a.side[side], b.side[side], t) - mid) * (x.abs() / lerp(a.half, b.half, t).max(0.5)).min(1.0);
            if (there - y).abs() > 0.7 { continue }
            let i = ((tops[e], e) < (tops[own], own)) as usize;
            out[i] = out[i].max(smoothstep(0.35, 0.95, deep));
        }
        out
    }
    /// 이 토막이 지나는 칸에 섞을 다른 노면이 있는지
    fn busy(&self, a: &Rib, b: &Rib) -> bool {
        let h = a.half.max(b.half) * 1.05;
        let c = |v: f32| (v / 12.0).floor() as i16;
        (c(a.p[0].min(b.p[0]) - h)..=c(a.p[0].max(b.p[0]) + h)).any(|x| (c(a.p[1].min(b.p[1]) - h)..=c(a.p[1].max(b.p[1]) + h)).any(|z| self.grid.contains_key(&(x, z))))
    }
    /// 길 own의 노면 y(p 자리)를 겹친 길들, 그리고 맞닿은 땅 land의 높이와 섞은 높이. side: 노면 가장자리까지, end: 구간 끝까지 남은 거리
    pub fn y(&self, p: V2, y: f32, own: usize, side: f32, end: V2, land: Option<(f32, f32)>) -> f32 {
        let mine = share(side, end);
        let none = |side: f32, sy: f32, sw: f32| { let g = land.map_or(0.0, |g| tie(y, g.0, side, g.1)); (sy + land.map_or(0.0, |l| l.0) * g) / (sw + g) };
        let land = land.map(|g| g.0);
        let (mut sy, mut sw, mut wide) = (y * mine, mine, side);
        let Some(l) = self.grid.get(&((p[0] / 12.0).floor() as i16, (p[1] / 12.0).floor() as i16)) else { return none(wide, sy, sw) };
        let mut near: [(u16, f32, f32, f32); 8] = [(u16::MAX, f32::MAX, 0.0, 0.0); 8];
        let mut n = 0;
        for k in l {
            let (e, a, b) = &self.seg[*k as usize];
            if *e as usize == own { continue }
            let Some((t, x)) = foot(a.p, b.p, a.n, b.n, p) else { continue };
            let (d, half) = (x.abs(), lerp(a.half, b.half, t.clamp(0.0, 1.0)));
            if d > half { continue }
            if !(-1e-3..=1.001).contains(&t) {
                // 끝의 둥근 자리
                let r = if t < 0.0 { a } else { b };
                let d = len(sub(p, r.p));
                if r.end[0] > 0.01 || d > r.half { continue }
                let i = near[..n].iter().position(|v| v.0 == *e).unwrap_or(n);
                if i >= 8 || i < n && near[i].1 <= d { continue }
                n = n.max(i + 1);
                let q = if t < 0.0 { b } else { a };
                let l = len(sub(r.p, q.p)).max(0.5);
                let y = r.level(dot(sub(p, r.p), norm(r.n)), || land.unwrap_or(r.y));
                let y = if let Some(g) = r.plane.filter(|_| !r.bare) { r.y + dot(g, sub(p, r.p)) } else { land.filter(|_| r.end[1] < 0.5).map_or(y, |g| beyond(y, (r.y - q.y) / l, (dot(sub(p, r.p), sub(r.p, q.p)) / l).max(0.0), g)) };
                near[i] = (*e, d, y, share(r.half - d, r.end));
                if kin(near[i].2 - y) > 0.5 { wide = wide.max(r.half - d) }
                continue;
            }
            let i = near[..n].iter().position(|v| v.0 == *e).unwrap_or(n);
            if i >= 8 || i < n && near[i].1 <= d { continue }
            n = n.max(i + 1);
            let side = (x > 0.0) as usize;
            let mid = lerp(a.y, b.y, t);
            near[i] = (*e, d, mid + (lerp(a.side[side], b.side[side], t) - mid) * (x.abs() / half.max(0.5)).min(1.0), share(half - d, [lerp(a.end[0], b.end[0], t), lerp(a.end[1], b.end[1], t)]));
            if kin(near[i].2 - y) > 0.5 { wide = wide.max(half - d) }
        }
        for v in &near[..n] {
            let k = v.3 * kin(v.2 - y);
            sy += v.2 * k;
            sw += k;
        }
        none(wide, sy, sw)
    }
}

#[derive(Default)]
pub struct RoadMesh {
    /// 노면, 보도, 다리 구조물.
    pub road: MeshBuf,
    pub water: MeshBuf,
}

fn push(m: &mut MeshBuf, p: V3, n: V3, uv: V2, uv1: V2, c: [f32; 4]) -> u32 {
    m.uv1.push(uv1);
    m.v(p, n, uv, c)
}
fn quad1(m: &mut MeshBuf, p: [V3; 4], uv: [V2; 4], c: [f32; 4]) {
    m.quad(p, uv, c);
    m.uv1.extend([[0.0; 2]; 4]);
}
fn sync(m: &mut MeshBuf) {
    m.uv1.resize(m.pos.len(), [0.0; 2]);
}

/// lod 0: 모든 도로와 보도, 1: 골목까지 노면만, 2: 큰길만.
pub fn build(w: &World, t: &TileData, lod: u8) -> RoadMesh {
    let mut r = RoadMesh::default();
    let o = t.origin();
    let step = [4.0, 16.0, 40.0][lod as usize];
    let maxk = [10, 10, 3][lod as usize];
    let extra = [0.0, 0.10, 0.5][lod as usize];
    let ribs: Vec<Option<Vec<Rib>>> = t.edges.iter().map(|e| (!e.low() && e.k <= maxk && (lod < 2 || e.k != 9) && (lod == 0 || !shaded(t, e))).then(|| ribbon(w, o, e, step))).collect();
    let mut lanes = None;
    let (fences, rims) = fences(w, t, &ribs, lod);
    let meld = Meld::new(if lod == 0 { &ribs } else { &[] }, |i| t.edges[i].k <= 7);
    let tops: Vec<f32> = t.edges.iter().enumerate().map(|(i, e)| top(e, i)).collect();
    for (i, e) in t.edges.iter().enumerate() {
        let Some(rb) = &ribs[i] else { continue };
        if rb.len() < 2 {
            continue;
        }
        surface(w, t, o, e, rb, &mut r.road, lod, extra, &meld, &tops, i);
        if lod < 2 {
            structure(w, o, e, rb, t, &ribs, i, lanes.get_or_insert_with(|| crate::props::Lanes::new(w, t)), &mut r.road, lod, &meld, &fences[i]);
        } else if rb.iter().any(|r| r.vf & PIT != 0) {
            pit(&mut r.road, rb, &|p| w.height(o[0] + p[0], o[1] + p[1]), lod);
        }
    }
    if lod < 2 {
        for (f, k) in t.fills.iter().zip(&rims) {
            corner(w, o, f, extra, k, &mut r.road);
        }
    }
    if lod == 0 {
        planks(t, &ribs, &mut r.road);
    }
    if lod == 0 {
        if t.points.iter().any(|p| p.t == 3) {
            let k = |i: u32| (r.road.col[i as usize][0] * 16.0).round() as u8;
            let tris: Vec<[V3; 3]> = r.road.idx.chunks_exact(3).filter(|q| k(q[0]) <= 7 && r.road.nor[q[0] as usize][1] > 0.7).map(|q| [0, 1, 2].map(|j| r.road.pos[q[j] as usize])).collect();
            for p in t.points.iter().filter(|p| p.t == 3) {
                crossing(w, o, p, &tris, &mut r.road);
            }
        }
        let mut s = MeshBuf::default();
        for (k, p) in &t.corners {
            let col = mat(*k, 0, 1.0, 0);
            // 긴 세모가 비탈을 뚫고 지나가지 않게 잘게 나누어 땅에 붙인다
            let y = |q: V2| w.height(o[0] + q[0], o[1] + q[1]) + ROAD_LIFT + (10 - k) as f32 * 0.004 - 0.003;
            // 땅보다 낮게 지나는 차도(지하차도 어귀) 위로 내민 자리는 버린다. 두면 차도 위에 얇은 판이 떠 있다
            let over = |q: V2| meld.other(q, y(q), usize::MAX).is_some_and(|v| (0.2..3.0).contains(&(y(q) - v)));
            let mut c = MeshBuf::default();
            c.drape(&p.rings, 2.5, y, col);
            let mid = |c: &MeshBuf, t: &[u32]| { let q = [0, 1, 2].map(|i| c.pos[t[i] as usize]); [(q[0][0] + q[1][0] + q[2][0]) / 3.0, (q[0][2] + q[1][2] + q[2][2]) / 3.0] };
            if c.pos.iter().any(|v| over([v[0], v[2]])) || c.idx.chunks(3).any(|t| over(mid(&c, t))) {
                c = MeshBuf::default();
                c.drape(&p.rings, 0.7, y, col);
                c.idx = c.idx.chunks(3).filter(|t| !over(mid(&c, t))).flatten().copied().collect();
            }
            r.road.append(&c);
            sync(&mut r.road);
        }
        for p in &t.sidewalks {
            sidewalk(w, t, o, p, &mut s);
        }
        if let Some(b) = w.brook.as_ref().filter(|_| crate::brook::near(t)) {
            b.carve(o, &mut s);
        }
        r.road.append(&s);
        for e in t.exits.iter().filter(|e| e.hole) {
            r.road.cut(e.p, e.d, crate::street::HOLE[0], crate::street::HOLE[1]);
        }
        crate::mall::carve(w, o, &mut r.road);
    }
    for rw in &w.meta.runways {
        runway(w, o, rw, &mut r.road, extra);
    }
    for q in &t.waters {
        // 개천은 땅의 높낮이를 따라 흐른다. 성기게 덮으면 물이 다리 위로 솟는다
        if q.sloped {
            r.water.drape(&q.poly.rings, if lod == 0 { 8.0 } else { 24.0 }, |p| w.height(o[0] + p[0], o[1] + p[1]) + 0.12, [1.0; 4]);
        } else {
            r.water.polygon(&q.poly.rings, |_| q.level, [1.0; 4]);
        }
    }
    weir(w, t, o, &mut r, lod);
    crate::brook::floor(w, t, &mut r, if t.tx > 17 { 3 } else { lod });
    for (p, uv) in r.water.pos.iter().zip(r.water.uv.iter_mut()) {
        *uv = [p[0] + o[0], p[2] + o[1]];
    }
    r
}

/// 철길 건널목: 길과 같은 높이로 가로지르는 선로를 보판과 레일로 노면 위에 잇는다. 그러지 않으면 선로가 길 밑으로 사라진다
fn planks(t: &TileData, ribs: &[Option<Vec<Rib>>], m: &mut MeshBuf) {
    // 이 자리의 노면 높이: 가장 높은 땅 위 차도
    let deck = |p: V2, y: f32| {
        let mut best: Option<f32> = None;
        for rb in t.edges.iter().zip(ribs).filter(|(e, _)| e.k <= 7).filter_map(|(_, r)| r.as_ref()) {
            for s in rb.windows(2) {
                let (a, b) = (&s[0], &s[1]);
                if bored(a, b) || a.vf & PIT != 0 || p[0] < a.p[0].min(b.p[0]) - a.half - 1.0 || p[0] > a.p[0].max(b.p[0]) + a.half + 1.0 { continue }
                let Some((f, x)) = foot(a.p, b.p, a.n, b.n, p) else { continue };
                let half = lerp(a.half, b.half, f);
                if !(0.0..=1.0).contains(&f) || x.abs() > half { continue }
                let k = (x > 0.0) as usize;
                let v = lerp(lerp(a.y, b.y, f), lerp(a.side[k], b.side[k], f), x.abs() / half.max(0.5));
                if (v - y).abs() < 0.9 && best.is_none_or(|h| v > h) { best = Some(v) }
            }
        }
        best
    };
    for (_, rb) in t.edges.iter().zip(ribs).filter(|(e, _)| e.k == 8) {
        let Some(rb) = rb else { continue };
        for s in rb.windows(2) {
            let (a, b) = (&s[0], &s[1]);
            if (a.vf | b.vf) & 3 != 0 { continue }
            let l = len(sub(b.p, a.p));
            let n = l.ceil().max(1.0) as i32;
            let at = |i: i32| { let f = i as f32 / n as f32; (add(a.p, mul(sub(b.p, a.p), f)), lerp(a.y, b.y, f), a.s + l * f) };
            for i in 0..n {
                let (p, q) = (at(i), at(i + 1));
                let (Some(yp), Some(yq)) = (deck(p.0, p.1), deck(q.0, q.1)) else { continue };
                // 좌우 x0~x1 띠를 노면에서 h만큼 띄워 깐다
                let mut band = |x0: f32, x1: f32, h: f32, id: f32| {
                    let v = |c: &(V2, f32, f32), nn: V2, y: f32, x: f32| { let g = add(c.0, mul(nn, x)); [g[0], deck(g, y).unwrap_or(y) + h, g[1]] };
                    let (na, nb) = (norm(a.n), norm(b.n));
                    quad1(m, [v(&p, na, yp, x0), v(&p, na, yp, x1), v(&q, nb, yq, x1), v(&q, nb, yq, x0)], [[x0, p.2], [x1, p.2], [x1, q.2], [x0, q.2]], mat(M_CONC, 0, id, 0));
                };
                band(-1.25, 1.25, 0.052, 11.0);
                for x in [-0.74f32, 0.74] {
                    band(x - 0.036, x + 0.036, 0.066, 9.0);
                }
            }
        }
    }
}

/// 돌을 깐 걷고 싶은 거리들.
const PAVED: [&str; 18] = ["종로12길", "종로10길", "명동길", "명동8길", "명동6길", "명동4길", "인사동길", "정동길", "덕수궁길", "어울마당로", "홍익로6길", "북촌로11길", "북촌로11가길", "북촌로11나길", "북촌로11다길", "북촌로12길", "돈화문로11나길", "돈화문로11다길"];
/// 겹친 두 노면 가운데 어느 쪽이 위에 놓이는가: 큰길, 본선, 차로가 많은 길 순서
fn top(e: &Edge, i: usize) -> f32 {
    (10 - e.k.min(10)) as f32 * 0.004 - if e.link() { 0.002 } else { 0.0 } + e.lane_count().min(7) as f32 * 0.0002 + (i % 4) as f32 * 0.0001
}
/// 산책로의 땅 위 구간 양옆이 거의 다 포장된 바닥인가
fn paved(t: &TileData, rb: &[Rib]) -> bool {
    let (mut n, mut hit) = (0, 0);
    for r in rb.iter().filter(|r| r.vf & 3 == 0) {
        for d in [-1.0f32, 1.0] {
            let q = add(r.p, mul(r.n, d * (r.half + 0.3)));
            let c = t.cover_at(q[0], q[1]);
            n += 1;
            hit += (c & 160 == 0 && matches!(c & 31, 6 | 9 | 12)) as u32;
        }
    }
    n > 0 && hit * 10 > n * 6
}
#[allow(clippy::too_many_arguments)]
fn surface(w: &World, t: &TileData, o: V2, e: &Edge, rb: &[Rib], m: &mut MeshBuf, lod: u8, extra: f32, meld: &Meld, tops: &[f32], me: usize) {
    let total = rb.last().unwrap().s;
    let most = rb.iter().fold(0.0f32, |m, r| m.max(r.half));
    let flags = (e.flags & 3) | (e.signal(0) as u8) << 2 | (e.signal(1) as u8) << 3 | (e.bridge() as u8) << 4 | (e.busway() as u8) << 5 | (e.k >= 3 && PAVED.contains(&w.name(e.name))) as u8 * 64;
    // 공원 바닥이 이미 포장된 곳의 산책로는 경계석을 두르지 않고 둘레의 포장과 이어 그린다
    let flags = flags | if e.k == 9 && e.lane_count() != 14 && lod == 0 && paved(t, rb) { 128 } else { 0 };
    let col = |half: f32| mat(e.k, e.lane_count(), half, flags);
    // 큰길 노면이 작은 길 위에 오도록 아주 조금씩 높이를 달리한다
    let pr = extra + tops[me];
    // 넓은 길은 가로로도 나누어 땅의 굽이를 따른다
    let n = if lod == 0 && most > 2.0 { (most / 2.4).ceil().max(1.0) as i32 * 2 } else if lod == 1 && most > 9.0 { 2 } else { 1 };
    let mut cols: Vec<f32> = (0..=n).map(|i| i as f32 / n as f32 * 2.0 - 1.0).collect();
    if lod == 0 && e.k <= 7 && most > 3.0 && rb.iter().any(|r| !r.bare) {
        // 겹친 길로 넘어가는 옆 띠는 촘촘히
        cols.extend([-1.0 + 0.9 / most, 1.0 - 0.9 / most]);
        cols.sort_by(f32::total_cmp);
    }
    let nc = cols.len() as u32;
    let land = |r: &Rib, p: V2| (r.vf & 2 == 0).then(|| { let q = add(o, p); let v = w.verge(q[0], q[1]); (w.hills(q[0], q[1]) + v + ROAD_LIFT, v) });
    // 경의선숲길 산책로는 양 끝이 땅속으로 묻힌다
    let sink = |s: f32| if e.k == 9 && e.lane_count() == 14 && (s < 0.1 || s > total - 0.1) { 0.22 } else { 0.0 };
    // 다른 노면과 겹쳐 높이가 굽이치는 토막은 1 m 남짓으로 잘게 나눈다. 성기면 같은 식으로 섞은 두 노면이 그물 사이에서 어긋나 한쪽이 조각처럼 솟는다
    let blend = e.k <= 7 && lod == 0;
    let height = |r: &Rib, p: V3, side: f32, end: V2| if blend { meld.y([p[0], p[2]], p[1], me, side, end, land(r, [p[0], p[2]])) } else { p[1] };
    let mid = |a: &Rib, b: &Rib, f: f32, c: f32| {
        let (p, q) = (a.at(w, o, c * a.half), b.at(w, o, c * b.half));
        let half = lerp(a.half, b.half, f);
        let v = [lerp(p[0], q[0], f), lerp(p[1], q[1], f), lerp(p[2], q[2], f)];
        (v, height(a, v, half * (1.0 - c.abs()), [lerp(a.end[0], b.end[0], f), lerp(a.end[1], b.end[1], f)]))
    };
    let rows: Vec<Vec<f32>> = rb.iter().map(|r| cols.iter().map(|c| { let p = r.at(w, o, c * r.half); height(r, p, r.half * (1.0 - c.abs()), r.end) }).collect()).collect();
    // 갈라지고 합쳐지는 자리에서 다른 차도 위로 새어 나온 차선은 지우고, 위에 놓인 본선의 가장자리 선은 끊어 그린다
    let lined = blend && (e.k <= 5 && e.lane_count() > 0 || e.k == 6);
    let cover = |p: V3, y: f32, s: f32| if lined && s > e.trim[0] - 1.5 && total - s > e.trim[1] - 1.5 { meld.cover([p[0], p[2]], y, me, tops) } else { [0.0; 2] };
    let busy: Vec<bool> = (0..rb.len() - 1).map(|i| blend && {
        let (a, b) = (&rb[i], &rb[i + 1]);
        meld.busy(a, b) && ((0..cols.len() * 3 - 3).any(|q| {
            let (k, f) = (q / 3, [0.2, 0.5, 0.8][q % 3]);
            let flat = (lerp(rows[i][k], rows[i + 1][k], f) + lerp(rows[i][k + 1], rows[i + 1][k + 1], f)) * 0.5;
            (mid(a, b, f, (cols[k] + cols[k + 1]) * 0.5).1 - flat).abs() > 0.006
        }) || lined && {
            let steps = (len(sub(b.p, a.p)) / 1.5).ceil().max(1.0) as usize;
            let (mut lo, mut hi) = ([1.0f32; 2], [0.0f32; 2]);
            for j in 0..=steps {
                let f = j as f32 / steps as f32;
                for c in &cols {
                    let (p, y) = mid(a, b, f, *c * 0.985);
                    let v = cover(p, y, lerp(a.s, b.s, f));
                    for q in 0..2 { lo[q] = lo[q].min(v[q]); hi[q] = hi[q].max(v[q]) }
                }
            }
            hi[0] - lo[0] > 0.3 || hi[1] - lo[1] > 0.3
        })
    }).collect();
    let put = |m: &mut MeshBuf, p: V3, y: f32, c: f32, half: f32, s: f32| {
        let (mut q, v) = (col(half), cover(p, y, s));
        q[3] += v[0] * 0.4 / 255.0;
        q[1] += v[1] * 0.4 / 16.0;
        push(m, [p[0], y + pr - sink(s), p[2]], [0.0, 1.0, 0.0], [c * half, s], [s - e.trim[0], total - s - e.trim[1]], q)
    };
    let mut base = vec![];
    for (r, y) in rb.iter().zip(&rows) {
        base.push(m.pos.len() as u32);
        for (c, y) in cols.iter().zip(y) { put(m, r.at(w, o, c * r.half), *y, *c, r.half, r.s); }
    }
    for i in 0..rb.len() - 1 {
        let (a, b) = (&rb[i], &rb[i + 1]);
        if !busy[i] {
            for c in 0..nc - 1 {
                let (p, q) = (base[i] + c, base[i + 1] + c);
                m.idx.extend([p, p + 1, q + 1, p, q + 1, q]);
            }
            continue;
        }
        // 이웃 토막과 만나는 줄에서는 성긴 그물의 곧은 변 위에 점을 놓아 틈이 벌어지지 않게 한다
        let half = a.half.max(b.half);
        let mut fine: Vec<(usize, f32, f32)> = vec![];
        for k in 0..cols.len() - 1 {
            let q = (((cols[k + 1] - cols[k]) * half / 0.9).ceil() as usize).max(1);
            fine.extend((0..q).map(|j| (k, j as f32 / q as f32, lerp(cols[k], cols[k + 1], j as f32 / q as f32))));
        }
        fine.push((cols.len() - 2, 1.0, 1.0));
        let steps = ((len(sub(b.p, a.p)) / 1.0).ceil() as usize).max(1);
        let first = m.pos.len() as u32;
        for j in 0..=steps {
            let f = j as f32 / steps as f32;
            for (k, g, c) in &fine {
                let (p, mut y) = mid(a, b, f, *c);
                if (j == 0 && (i == 0 || !busy[i - 1])) || (j == steps && (i + 2 == rb.len() || !busy[i + 1])) { let row = &rows[if j == 0 { i } else { i + 1 }]; y = lerp(row[*k], row[*k + 1], *g) }
                put(m, p, y, *c, lerp(a.half, b.half, f), lerp(a.s, b.s, f));
            }
        }
        let nf = fine.len() as u32;
        for j in 0..steps as u32 {
            for c in 0..nf - 1 { let p = first + j * nf + c; m.idx.extend([p, p + 1, p + nf + 1, p, p + nf + 1, p + nf]) }
        }
    }
    // 둥근 끝: 교차로와 꺾인 곳의 틈을 메운다
    if e.k <= 7 && lod < 2 {
        for end in [0usize, 1] {
            let r = if end == 0 { rb[0] } else { rb[rb.len() - 1] };
            let nn = norm(r.n);
            let f = if end == 0 { [-nn[1], nn[0]] } else { [nn[1], -nn[0]] };
            let (half, col) = (r.half, col(r.half));
            let q = if end == 0 { rb[1] } else { rb[rb.len() - 2] };
            let grade = (r.y - q.y) / len(sub(r.p, q.p)).max(0.5);
            let gy = |p: V2| {
                let g = || w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT;
                if let Some(g) = r.plane.filter(|_| !r.bare) { return r.y + dot(g, sub(p, r.p)) }
                let y = r.level(dot(sub(p, r.p), nn), g);
                if r.bare || r.vf & 2 != 0 || r.end[1] >= 0.5 { y } else { beyond(y, grade, dot(sub(p, r.p), f).max(0.0), g()) }
            };
            let k = if lod == 0 { ((half * 2.4) as u32).clamp(8, 28) } else { 4 };
            let rings = if lod == 0 { ((half / 1.3).ceil() as u32).clamp(1, 9) } else { 1 };
            let dot_ = |m: &mut MeshBuf, d: f32, a: f32| {
                let (s, c) = a.sin_cos();
                let p = add(r.p, add(mul(nn, c * d), mul(f, s * d)));
                let y = gy(p);
                push(m, [p[0], if lod == 0 { meld.y(p, y, me, half - d, r.end, land(&r, p)) } else { y } + pr - 0.004, p[1]], [0.0, 1.0, 0.0], [c * d, 0.0], [-9.0; 2], col)
            };
            let c0 = dot_(m, 0.0, 0.0);
            for q in 1..=rings { for i in 0..=k { dot_(m, half * q as f32 / rings as f32, i as f32 / k as f32 * std::f32::consts::PI); } }
            for i in 0..k {
                if end == 1 { m.idx.extend([c0, c0 + 1 + i, c0 + 2 + i]) } else { m.idx.extend([c0, c0 + 2 + i, c0 + 1 + i]) }
                for q in 1..rings {
                    let a = c0 + 1 + (q - 1) * (k + 1) + i;
                    let b = a + k + 1;
                    if end == 1 { m.idx.extend([a, b, b + 1, a, b + 1, a + 1]) } else { m.idx.extend([a, b + 1, b, a, a + 1, b + 1]) }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn structure(w: &World, o: V2, e: &Edge, rb: &[Rib], t: &TileData, ribs: &[Option<Vec<Rib>>], me: usize, lanes: &crate::props::Lanes, m: &mut MeshBuf, lod: u8, meld: &Meld, rails: &[[u8; 2]]) {
    let conc = |l: f32| mat(M_CONC, 0, l, 0);
    let g = |p: V2| w.height(o[0] + p[0], o[1] + p[1]);
    let mut next_pier = 14.0;
    let river = span(w, o, e, rb);
    // 사람만 다니는 다리: 땅에서 낮게 뜬 숲길은 나무 데크, 길 위로 높이 건너는 육교는 쇠 난간이다
    let walk = e.k == 9;
    let wood = walk && !rb.iter().any(|r| r.vf & 1 != 0 && r.y - g(r.p) > 4.4);
    if rb.iter().any(|r| r.vf & PIT != 0) { pit(m, rb, &g, lod) }
    // 갓길: 나란한 두 차도 사이의 한 뼘 틈으로 땅속이 비치지 않게 노면보다 살짝 낮은 포장을 바깥으로 조금 내민다. 땅 위의 큰길은 갓길만큼 넓고, 난간이 선 쪽은 난간이 끝이다
    if e.k <= 4 && lod == 0 {
        let col = |half: f32| mat(e.k, e.lane_count(), half, (e.flags & 3) | (e.bridge() as u8) << 4);
        for i in 0..rb.len() - 1 {
            let (a, b) = (&rb[i], &rb[i + 1]);
            if a.bare || b.bare || (a.vf | b.vf) & 2 != 0 { continue }
            for k in (0..2).filter(|k| rails[i][*k] != 1) {
                let sd = [-1.0f32, 1.0][k];
                let at = |r: &Rib, x: f32| add(r.p, mul(r.n, sd * (r.half + x)));
                let step = |r: &Rib, x: f32| meld.other(at(r, x), r.side[k], me).is_some_and(|y| (y - r.side[k]).abs() > 0.22);
                if [a, b].iter().any(|r| step(r, 0.7)) { continue }
                let far = [a, b].iter().any(|r| step(r, 1.2) || step(r, 1.75));
                let out = |r: &Rib| if e.k <= 3 && r.vf & 1 == 0 && !far && (r.side[k] - g(add(r.p, mul(r.n, sd * r.half)))).abs() < 0.6 { 0.85 } else { 0.34 };
                // 옆 노면이 높거나 낮은 자리에 내밀면 그 위로 얇은 판이 뜬다. 거의 같은 높이면 그 밑으로 살짝 들어간다
                // 노면의 가장자리도 그림에서는 둘레와 섞인 높이다. 띠는 그 높이에서 시작한다
                let edge = |r: &Rib, x: f32, y: f32| { let p = at(r, x); let q = add(o, p); let v = w.verge(q[0], q[1]); meld.y(p, y, me, 0.0, r.end, Some((w.hills(q[0], q[1]) + v + ROAD_LIFT, v))) };
                let v = |m: &mut MeshBuf, r: &Rib, x: f32, d: f32| {
                    let p = at(r, x);
                    let e0 = edge(r, 0.0, r.side[k]);
                    let y = if x > 0.0 && meld.other(p, e0, me).is_some() { edge(r, x, e0).min(e0) - 0.012 } else { e0 - d };
                    // 교차로의 모퉁이 면 밑으로 들어간다
                    let y = if x > 0.0 && r.end[0] < 30.0 { t.fills.iter().filter_map(|f| f.at(p, 0.1)).filter(|q| (q.0 - y).abs() < 0.8).fold(y, |y, q| y.min(q.0 - 0.02)) } else { y };
                    push(m, [p[0], y + (10 - e.k) as f32 * 0.004, p[1]], [0.0, 1.0, 0.0], [sd * r.half * 0.5, r.s], [-9.0; 2], col(r.half))
                };
                let i = [v(m, a, -0.05, 0.004), v(m, a, out(a), 0.018), v(m, b, out(b), 0.018), v(m, b, -0.05, 0.004)];
                if k == 0 { m.idx.extend([i[0], i[2], i[1], i[0], i[3], i[2]]) } else { m.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]) }
            }
        }
    }
    for i in 0..rb.len() - 1 {
        let (a, b) = (rb[i], rb[i + 1]);
        let half = (a.half + b.half) * 0.5;
        if a.vf & 2 != 0 && b.vf & 2 != 0 {
            if a.vf & PIT == 0 { tunnel(m, a, b, half, i) }
            continue;
        }
        if a.on_ground && b.on_ground {
            continue;
        }
        let bridge = (a.vf | b.vf) & 1 != 0;
        // 육교로 오르내리는 가파른 길은 미끄럼틀이 아니라 계단이다: 비탈 위에 디딤판을 얹는다
        let rise = b.y - a.y;
        if walk && lod == 0 && !wood && rise.abs() > 0.2 * (b.s - a.s) && b.s - a.s > 0.2 {
            let n = (rise.abs() / 0.165).ceil().max(1.0) as u32;
            let at = |f: f32, x: f32, y: f32| { let (p, n) = (add(a.p, mul(sub(b.p, a.p), f)), add(a.n, mul(sub(b.n, a.n), f))); [p[0] + n[0] * x, y, p[1] + n[1] * x] };
            let w = half - 0.10;
            for k in 0..n {
                let (f, g) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                let (lo, hi) = (a.y + rise * if rise > 0.0 { f } else { g }, a.y + rise * if rise > 0.0 { g } else { f });
                let uv = |f: f32, x: f32| [a.s + (b.s - a.s) * f, x + 1.0];
                quad1(m, [at(f, w, hi), at(g, w, hi), at(g, -w, hi), at(f, -w, hi)], [uv(f, w), uv(g, w), uv(g, -w), uv(f, -w)], conc(1.0));
                // 앞턱과 그 끝의 미끄럼막이
                let e = if rise > 0.0 { f } else { g };
                let q = [at(e, -w, lo - 0.02), at(e, w, lo - 0.02), at(e, w, hi), at(e, -w, hi)];
                let u = [[-w, 0.0], [w, 0.0], [w, 0.16], [-w, 0.16]];
                if rise > 0.0 { quad1(m, q, u, conc(1.0)) } else { quad1(m, [q[1], q[0], q[3], q[2]], u, conc(1.0)) }
                let t = 0.045 / (b.s - a.s) * if rise > 0.0 { 1.0 } else { -1.0 };
                let (c, d) = if rise > 0.0 { (e, e + t) } else { (e + t, e) };
                quad1(m, [at(c, w, hi + 0.004), at(d, w, hi + 0.004), at(d, -w, hi + 0.004), at(c, -w, hi + 0.004)], u, conc(9.0));
            }
        }
        if let Some(sp) = river.as_ref().filter(|_| bridge && (a.y - g(a.p)).min(b.y - g(b.p)) > 3.6) {
            sp.deck(m, a, b, half, lod, |k, p, y| if lod == 0 { rails[i][k] != 1 } else { overlapped(t, ribs, me, p, y) });
            if a.s >= next_pier {
                // 뭍에서는 아래 길의 차로를 피해 조금 뒤에 세운다
                let stem = (half * 0.36).clamp(1.5, 3.4);
                let clear = g(a.p) < 1.0 || [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|f| lanes.kerb(add(a.p, mul(a.n, stem * f))) > 0.5);
                if clear && sp.piers {
                    sp.pier(m, a, half, g(a.p), t, lod);
                }
                if clear || a.s > next_pier + 24.0 {
                    next_pier = a.s + 50.0;
                }
            }
            continue;
        }
        for side in [-1.0f32, 1.0] {
            let (pa, pb) = (add(a.p, mul(a.n, side * a.half)), add(b.p, mul(b.n, side * b.half)));
            let (ga, gb) = (g(pa), g(pb));
            // 가장자리의 노면 높이
            let k = (side > 0.0) as usize;
            let (ya, yb) = (a.side[k], b.side[k]);
            let clear = (ya - ga).min(yb - gb);
            let deep = if wood { 0.24 } else if walk { 0.5 } else { 1.5 };
            let conc = |l: f32| conc(if wood { 12.0 } else { l });
            let (la, lb) = if bridge && clear > deep + if wood { 0.05 } else { 0.4 } { (ya - deep, yb - deep) } else { (ga.min(ya) - 0.5, gb.min(yb) - 0.5) };
            let mut q = [[pa[0], la, pa[1]], [pb[0], lb, pb[1]], [pb[0], yb, pb[1]], [pa[0], ya, pa[1]]];
            if side < 0.0 {
                q = [q[1], q[0], q[3], q[2]];
            }
            let uv = [[a.s, 0.0], [b.s, 0.0], [b.s, 2.0], [a.s, 2.0]];
            quad1(m, q, uv, conc(1.0));
            if side > 0.0 && bridge && clear > deep + if wood { 0.05 } else { 0.4 } {
                let (qa, qb) = (add(a.p, mul(a.n, -a.half)), add(b.p, mul(b.n, -b.half)));
                let (za, zb) = (a.side[0] - deep, b.side[0] - deep);
                quad1(m, [[qa[0], za, qa[1]], [qb[0], zb, qb[1]], [pb[0], lb, pb[1]], [pa[0], la, pa[1]]], uv, conc(2.0));
            }
            // 난간: 다른 길과 합쳐지는 곳은 비운다
            if rails[i][k] == 1 {
                if walk {
                    let x = side * (half - 0.07);
                    let at = |r: &Rib, y: f32| [r.p[0] + r.n[0] * x, r.y + y, r.p[1] + r.n[1] * x];
                    let c = conc(9.0);
                    for (h, r) in if wood { [(0.42, 0.030), (0.74, 0.030), (1.08, 0.055)] } else { [(0.30, 0.022), (0.72, 0.022), (1.15, 0.040)] } {
                        m.tube(at(&a, h), at(&b, h), r, r, 4, c, false);
                    }
                    let n = ((b.s - a.s) / if wood { 1.8 } else { 1.2 }).round().max(1.0);
                    for k in 0..n as u32 {
                        let f = k as f32 / n;
                        let q = [lerp(a.p[0], b.p[0], f) + a.n[0] * x, lerp(a.y, b.y, f), lerp(a.p[1], b.p[1], f) + a.n[1] * x];
                        let r = if wood { 0.060 } else { 0.028 };
                        m.tube([q[0], q[1] - 0.2, q[2]], [q[0], q[1] + if wood { 1.12 } else { 1.14 }, q[2]], r, r, 4, c, false);
                        // 데크를 받치는 다리
                        if wood && k % 2 == 0 {
                            let y = g([q[0], q[2]]);
                            if q[1] - y > 0.5 {
                                m.tube([q[0], y - 0.4, q[2]], [q[0], q[1] - 0.2, q[2]], 0.075, 0.075, 4, c, false);
                            }
                        }
                    }
                    sync(m);
                    continue;
                }
                // 두 길이 갈라지는 코에서는 벽이 뭉툭하게 끊기지 않고 땅으로 비스듬히 내려앉는다
                let nose = |j: Option<usize>| if j.and_then(|j| rails.get(j)).is_some_and(|v| v[k] == 2) { 0.16 } else { 1.0 };
                let (ha, hb) = (nose(i.checked_sub(1)), nose(Some(i + 1)));
                let at = |r: &Rib, y: f32, v: V2| { let p = add(r.p, mul(r.n, side * (r.half - v[0]))); [p[0], y + v[1] * if v[1] <= 0.0 { 1.0 } else if r.s == a.s { ha } else { hb }, p[1]] };
                for w2 in RAIL.windows(2) {
                    let q = [at(&a, ya, w2[0]), at(&b, yb, w2[0]), at(&b, yb, w2[1]), at(&a, ya, w2[1])];
                    let uv = [[a.s, w2[0][1]], [b.s, w2[0][1]], [b.s, w2[1][1]], [a.s, w2[1][1]]];
                    if side > 0.0 { quad1(m, [q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]], conc(3.0)) } else { quad1(m, q, uv, conc(3.0)) }
                }
                let v = [at(&a, ya, [0.0, 0.87]), at(&b, yb, [0.0, 0.87]), at(&b, yb, [0.0, -0.05]), at(&a, ya, [0.0, -0.05])];
                if side > 0.0 { quad1(m, [v[1], v[0], v[3], v[2]], uv, conc(3.0)) } else { quad1(m, v, uv, conc(3.0)) }
            }
        }
        // 교각
        if bridge && a.s >= next_pier {
            let gy = g(a.p);
            // 한강 위의 보행로는 큰 다리에 붙어 있어 기둥이 따로 없다
            let mut done = true;
            if !wood && a.y - gy > 4.0 && !(e.k == 9 && gy < 1.0) {
                let big = half > 6.0;
                let r = if e.k == 9 { 0.3 } else if big { 1.25 } else if half < 1.0 { 0.45 } else { 0.8 };
                let n = norm(a.n);
                let cy = a.y - 1.5 - 1.3;
                // 아래 길의 차로를 피해 선다: 가운데 하나나 둘, 안 되면 길 양옆에 세운 기둥에 들보를 걸친다
                let free = |x: f32| lanes.kerb(add(a.p, mul(n, x))) > r + 0.25;
                let late = a.s > next_pier + 12.0;
                let mut try_: Vec<Vec<f32>> = if big { vec![vec![-0.55 * half, 0.55 * half], vec![-0.8 * half, 0.8 * half], vec![0.0], vec![-0.3 * half, 0.3 * half]] } else { vec![vec![0.0], vec![-0.6 * half, 0.6 * half]] };
                if late && half > 1.5 {
                    let find = |s: f32| (0..16).map(|k| s * (half * 0.5 + k as f32)).find(|x| free(*x));
                    if let (Some(l), Some(r)) = (find(-1.0), find(1.0)) { try_.push(vec![l, r]) }
                }
                if let Some(off) = try_.into_iter().find(|v| v.iter().all(|x| free(*x))) {
                    let wide = off.iter().fold((half * 0.92).max(r), |m, x| m.max(x.abs() + r * 1.05));
                    for x in &off {
                        let c = add(a.p, mul(n, *x));
                        let gy = g(c);
                        m.tube([c[0], gy - 2.0, c[1]], [c[0], cy + 0.1, c[1]], r, r, if lod == 0 { 12 } else { 6 }, conc(4.0), false);
                    }
                    m.block2([a.p[0], cy, a.p[1]], n, wide, r * 1.1, 1.35, conc(4.0), conc(4.0), true);
                    sync(m);
                } else {
                    done = a.s > next_pier + 24.0;
                }
            }
            if done {
                next_pier = a.s + if half > 6.0 && g(a.p) < 1.0 { 50.0 } else { 34.0 };
            }
        }
    }
}
/// 난간을 세울 토막을 정한다. 길마다 [왼쪽, 오른쪽]: 1 세운다, 2 옆 노면과 이어져 비운다, 0 땅과 나란하다. 둘째는 뜬 교차로 모퉁이의 변마다 세울지다.
/// 앞뒤로 이어지는 벽이 없는 짧은 토막은 차도 옆에 덩그러니 놓인 덩어리로 보이므로 걷는다
fn fences(w: &World, t: &TileData, ribs: &[Option<Vec<Rib>>], lod: u8) -> (Vec<Vec<[u8; 2]>>, Vec<Vec<Vec<bool>>>) {
    let o = t.origin();
    let g = |p: V2| w.height(o[0] + p[0], o[1] + p[1]);
    let mut rails: Vec<Vec<[u8; 2]>> = t.edges.iter().zip(ribs).enumerate().map(|(me, (e, rb))| {
        let Some(rb) = rb.as_ref().filter(|r| r.len() > 1) else { return vec![] };
        let mut v: Vec<[u8; 2]> = (0..rb.len() - 1).map(|i| {
            let (a, b) = (&rb[i], &rb[i + 1]);
            if lod != 0 || (a.half + b.half) * 0.5 <= 1.0 || a.vf & b.vf & 2 != 0 || a.on_ground && b.on_ground { return [0; 2] }
            [0usize, 1].map(|k| {
                let sd = [-1.0f32, 1.0][k];
                let (pa, pb) = (add(a.p, mul(a.n, sd * a.half)), add(b.p, mul(b.n, sd * b.half)));
                let (ya, yb) = (a.side[k], b.side[k]);
                if (ya - g(pa)).min(yb - g(pb)) <= 0.7 { return 0 }
                1 + [(pa, ya), (mul(add(pa, pb), 0.5), (ya + yb) * 0.5), (pb, yb)].iter().any(|(p, y)| overlapped(t, ribs, me, *p, *y) && !brink(t, ribs, me, *p, *y, mul(norm(a.n), sd))) as u8
            })
        }).collect();
        if e.k != 9 { trim_rails(&mut v, rb) }
        v
    }).collect();
    // 모퉁이 조각의 테두리: 토막마다, 바깥으로 다른 노면이나 다른 조각이 이어지면 난간을 세우지 않는다. 겹친 두 조각의 난간이 X자로 꼬이지 않게 한다
    let mut rims: Vec<Vec<Vec<bool>>> = t.fills.iter().enumerate().map(|(q, f)| {
        let high = f.rims.iter().flatten().map(|p| p[1] - g([p[0], p[2]])).fold(f32::MAX, f32::min);
        let on = lod == 0 && high < 1e6 && high > 0.7;
        f.rims.iter().map(|r| {
            let mut v: Vec<bool> = r.windows(2).map(|s| on && {
                let (a, b) = ([s[0][0], s[0][2]], [s[1][0], s[1][2]]);
                let (p, y, n) = (mul(add(a, b), 0.5), (s[0][1] + s[1][1]) * 0.5, right(norm(sub(b, a))));
                let out = if f.at(add(p, mul(n, 0.12)), 0.0).is_some() { -1.0 } else { 1.0 };
                let far = add(p, mul(n, out * 0.5));
                let level = |d: f32| d > -0.6 && d < 1.5;
                !t.fills.iter().enumerate().any(|(j, f)| (j != q && f.at(p, -0.02).is_some_and(|v| level(v.0 - y))) || f.at(far, 0.0).is_some_and(|v| level(v.0 - y)))
                    && !t.edges.iter().zip(ribs).any(|(e, r)| e.k < 8 && r.as_ref().is_some_and(|r| crossed(r, far, y)))
            }).collect();
            // 앞뒤가 비었는데 혼자 남은 짧은 토막은 걷는다
            let l: Vec<f32> = r.windows(2).map(|s| len(sub([s[1][0], s[1][2]], [s[0][0], s[0][2]]))).collect();
            let mut i = 0;
            while i < v.len() {
                let j = (i..v.len()).find(|j| v[*j] != v[i]).unwrap_or(v.len());
                if v[i] && (i > 0 || j < v.len()) && l[i..j].iter().sum::<f32>() < 2.5 { v[i..j].fill(false) }
                i = j;
            }
            v
        }).collect()
    }).collect();
    if lod != 0 { return (rails, rims) }
    // 벽 한 줄: 두 끝과 길이, 어디의 것인지 (길, 쪽, 처음, 끝) 또는 (모퉁이, 변)
    let mut runs: Vec<([(V2, f32); 2], f32, bool, [usize; 4])> = vec![];
    for (q, rb) in ribs.iter().enumerate() {
        let Some(rb) = rb.as_ref().filter(|r| r.len() > 1 && t.edges[q].k != 9) else { continue };
        for k in 0..2 {
            let mut i = 0;
            while i + 1 < rb.len() {
                let j = (i..rb.len() - 1).find(|j| rails[q][*j][k] != 1).unwrap_or(rb.len() - 1);
                if j > i {
                    let at = |r: &Rib| (add(r.p, mul(r.n, [-1.0, 1.0][k] * r.half)), r.side[k]);
                    runs.push(([at(&rb[i]), at(&rb[j])], rb[j].s - rb[i].s, true, [q, k, i, j]));
                }
                i = j.max(i + 1);
            }
        }
    }
    for (q, f) in t.fills.iter().enumerate() {
        for (k, r) in f.rims.iter().enumerate() {
            let at = |p: V3| ([p[0], p[2]], p[1]);
            let v = &rims[q][k];
            let mut i = 0;
            while i < v.len() {
                let j = (i..v.len()).find(|j| !v[*j]).unwrap_or(v.len());
                if j > i { runs.push(([at(r[i]), at(r[j])], r[i..=j].windows(2).map(|s| len(sub([s[1][0], s[1][2]], [s[0][0], s[0][2]]))).sum(), false, [q * 256 + k, i, i, j])) }
                i = j.max(i + 1);
            }
        }
    }
    // 이웃 타일로 이어지는 벽은 길이를 모르므로 둔다
    let out = |p: V2| p.iter().any(|v| *v < 1.5 || *v > TILE - 1.5) || t.beside.iter().any(|b| { let n = mul(right(norm(sub(b.1, b.0))), b.2); [(b.0, b.1), (b.1, b.0)].iter().any(|(q, far)| [n, mul(n, -1.0)].iter().any(|n| len(sub(add(*q, *n), p)) < 1.6 && b.3 - g(add(*far, *n)) > 0.7)) });
    let mut up: Vec<usize> = (0..runs.len()).collect();
    fn root(up: &mut [usize], mut a: usize) -> usize {
        while up[a] != a { up[a] = up[up[a]]; a = up[a] }
        a
    }
    for i in 0..runs.len() {
        for j in 0..i {
            if runs[i].0.iter().any(|a| runs[j].0.iter().any(|b| len(sub(a.0, b.0)) < 1.6 && (a.1 - b.1).abs() < 1.2)) {
                let (a, b) = (root(&mut up, i), root(&mut up, j));
                up[a] = b;
            }
        }
    }
    let mut sum = vec![0.0f32; runs.len()];
    for (i, r) in runs.iter().enumerate() {
        let a = root(&mut up, i);
        sum[a] += if r.0.iter().any(|p| out(p.0)) { 1e3 } else { r.1 };
    }
    for (i, r) in runs.iter().enumerate() {
        if sum[root(&mut up, i)] >= 15.0 { continue }
        let [q, k, a, b] = r.3;
        if r.2 { rails[q][a..b].iter_mut().for_each(|v| v[k] = 2) } else { rims[q / 256][q % 256][a..b].fill(false) }
    }
    (rails, rims)
}
/// 합쳐지는 두 길 사이에 혼자 남은 짧은 난간 토막을 걷는다. 두면 차로 한가운데에 콘크리트 덩어리가 놓인 것처럼 보인다
fn trim_rails(rails: &mut [[u8; 2]], rb: &[Rib]) {
    for k in 0..2 {
        let mut i = 0;
        while i < rails.len() {
            let j = (i..rails.len()).find(|j| rails[*j][k] != 1).unwrap_or(rails.len());
            if j > i {
                let (l, r) = (i.checked_sub(1).map(|q| rails[q][k]), rails.get(j).map(|q| q[k]));
                let long = rb[j].s - rb[i].s;
                let inner = l.is_some() && r.is_some();
                if (l == Some(2) || r == Some(2)) && long < if inner { 16.0 } else { 10.0 } || inner && long < 12.0 {
                    rails[i..j].iter_mut().for_each(|q| q[k] = 2);
                }
            }
            i = j.max(i + 1);
        }
    }
}
/// 잠실수중보: 강을 가로지르는 낮은 콘크리트 둑과 그 위로 넘쳐 하얗게 부서지는 물. 자리는 지도(OSM weir)에서 왔다.
fn weir(w: &World, t: &TileData, o: V2, r: &mut RoadMesh, lod: u8) {
    const A: V2 = [14645.0, -30.0];
    const D: V2 = [0.5261, 0.8504];
    let up = [D[1], -D[0]];
    let (hi, lo) = (t.waters.iter().filter(|q| !q.sloped && q.level > 3.0 && q.level < 4.0).map(|q| q.level).fold(3.55, f32::max), 1.5);
    let step = if lod == 0 { 4.0 } else { 16.0 };
    let n = (1300.0 / step) as i32;
    for i in 0..n {
        let (s0, s1) = (-330.0 + i as f32 * step, -330.0 + (i + 1) as f32 * step);
        let at = |s: f32, u: f32, y: f32| [A[0] + D[0] * s + up[0] * u - o[0], y, A[1] + D[1] * s + up[1] * u - o[1]];
        let c = at((s0 + s1) * 0.5, 0.0, 0.0);
        if !(0.0..TILE).contains(&c[0]) || !(0.0..TILE).contains(&c[2]) || w.height(c[0] + o[0], c[2] + o[1]) > hi + 0.6 {
            continue;
        }
        let m = &mut r.road;
        let col = mat(M_CONC, 0, 10.0, 0);
        // 둑의 옆모습 (상류 쪽 거리, 높이): 물마루, 내리막, 물받이, 도드라진 끝턱
        let side = [(2.6, -1.0), (1.6, hi - 0.10), (0.2, hi - 0.06), (-1.2, hi - 0.55), (-5.4, lo - 0.10), (-13.0, lo - 0.22), (-13.2, lo + 0.16), (-14.2, lo + 0.16), (-14.6, -3.0)];
        for p in side.windows(2) {
            let q = [at(s0, p[1].0, p[1].1), at(s1, p[1].0, p[1].1), at(s1, p[0].0, p[0].1), at(s0, p[0].0, p[0].1)];
            quad1(m, q, [[s0, p[1].1 - lo], [s1, p[1].1 - lo], [s1, p[0].1 - lo], [s0, p[0].1 - lo]], col);
        }
        // 넘치는 물: 파란 몫이 물보라의 양이다 (water.wesl)
        let fall = [(3.0, hi + 0.004, 0.0), (0.3, hi - 0.01, 0.06), (-1.2, hi - 0.44, 0.45), (-5.2, lo + 0.10, 1.0), (-9.0, lo + 0.07, 0.95), (-24.0, lo + 0.03, 0.42), (-46.0, lo + 0.006, 0.0)];
        for p in fall.windows(2) {
            let v = [at(s0, p[1].0, p[1].1), at(s1, p[1].0, p[1].1), at(s1, p[0].0, p[0].1), at(s0, p[0].0, p[0].1)];
            let from = r.water.pos.len();
            r.water.quad(v, [[0.0; 2]; 4], [1.0; 4]);
            for (k, f) in [p[1].2, p[1].2, p[0].2, p[0].2].iter().enumerate() {
                r.water.col[from + k][2] = 1.0 - f;
            }
        }
    }
}
/// 잠실철교 가운데
pub const JAMSIL_RAIL: V2 = [15398.0, -400.0];
/// 한강 다리의 상판과 교각: 콘크리트 바닥판, 칠한 강철 옆판, 쇠 난간, 어깨가 벌어진 굵은 교각.
struct Span {
    paint: u32,
    piers: bool,
}
/// 강바닥 위를 지나는 넓은 다리인지 본다. 칠 색은 가까운 이름난 다리를 따른다.
fn span(w: &World, o: V2, e: &Edge, rb: &[Rib]) -> Option<Span> {
    let mid = add(o, [e.pts[e.pts.len() / 2][0], e.pts[e.pts.len() / 2][2]]);
    let jamsil = len(sub(mid, JAMSIL_RAIL)) < 620.0 && e.k < 8;
    if e.k == 8 || e.k > 9 || e.width < 7.0 && !jamsil || !rb.iter().any(|r| r.vf & 1 != 0 && w.height(o[0] + r.p[0], o[1] + r.p[1]) < 1.0) {
        return None;
    }
    let p = add(o, rb[rb.len() / 2].p);
    let near = |q: V2, d: f32| len(sub(p, q)) < d;
    let banpo = near([6356.9, 1189.6], 640.0);
    // 잠실대교의 연두색 옆판은 사진(insp/g_잠실_28)에서 옮긴 색
    let paint = if jamsil {
        3
    } else if near([14905.0, 320.0], 760.0) {
        1
    } else {
        w.bridges.iter().filter(|b| b.pts.iter().any(|q| near([q[0], q[2]], 60.0))).map(|b| if b.color[0] > b.color[2] * 1.6 { 2 } else if b.color[2] > b.color[0] * 1.5 { 3 } else { 0 }).next().unwrap_or(0)
    };
    Some(Span { paint, piers: !banpo })
}
impl Span {
    fn deck(&self, m: &mut MeshBuf, a: Rib, b: Rib, half: f32, lod: u8, joined: impl Fn(usize, V2, f32) -> bool) {
        let c = |id: f32| mat(M_CONC, self.paint, id, 0);
        let at = |r: &Rib, x: f32, y: f32| { let x = x * r.half / half; [r.p[0] + r.n[0] * x, r.y + y, r.p[1] + r.n[1] * x] };
        let uv = |y0: f32, y1: f32| [[a.s, y0], [b.s, y0], [b.s, y1], [a.s, y1]];
        let web = half - 1.25;
        for side in [-1.0f32, 1.0] {
            let mut face = |x0: f32, y0: f32, x1: f32, y1: f32, id: f32, v: [V2; 4]| {
                let mut q = [at(&a, side * x0, y0), at(&b, side * x0, y0), at(&b, side * x1, y1), at(&a, side * x1, y1)];
                let mut v = v;
                if side < 0.0 {
                    q = [q[1], q[0], q[3], q[2]];
                    v = [v[1], v[0], v[3], v[2]];
                }
                quad1(m, q, v, c(id));
            };
            face(half, -0.42, half, 0.0, 1.0, uv(0.0, 0.42));
            face(web, -0.60, half, -0.42, 2.0, uv(0.0, 1.2));
            face(web, -2.75, web, -0.60, 8.0, uv(0.0, 2.15));
            face(web - 0.55, -2.80, web, -2.75, 8.0, uv(0.0, 0.5));
            if joined((side > 0.0) as usize, add(mul(add(a.p, b.p), 0.5), mul(a.n, side * half)), (a.y + b.y) * 0.5) {
                continue;
            }
            // 난간: 낮은 콘크리트 턱 위에 기둥과 가로 관 셋
            face(half, 0.0, half, 0.32, 3.0, uv(0.0, 0.32));
            face(half, 0.32, half - 0.30, 0.32, 3.0, uv(0.0, 0.3));
            face(half - 0.30, 0.32, half - 0.32, 0.0, 3.0, uv(0.0, 0.32));
            if lod > 0 {
                continue;
            }
            let x = side * (half - 0.15);
            for (h, r) in [(0.56, 0.028), (0.80, 0.028), (1.08, 0.048)] {
                m.tube(at(&a, x, h), at(&b, x, h), r, r, 4, c(9.0), false);
            }
            let n = ((b.s - a.s) / 2.0).round().max(1.0);
            for k in 0..n as u32 {
                let f = k as f32 / n;
                let x = x * lerp(a.half, b.half, f) / half;
                let q = [lerp(a.p[0], b.p[0], f) + a.n[0] * x, lerp(a.y, b.y, f), lerp(a.p[1], b.p[1], f) + a.n[1] * x];
                m.tube([q[0], q[1] + 0.30, q[2]], [q[0], q[1] + 1.08, q[2]], 0.045, 0.040, 4, c(9.0), false);
            }
        }
        quad1(m, [at(&a, -web + 0.55, -2.4), at(&b, -web + 0.55, -2.4), at(&b, web - 0.55, -2.4), at(&a, web - 0.55, -2.4)], uv(0.0, 2.0), c(2.0));
        sync(m);
    }
    /// 물 위의 둥근 받침, 굵은 기둥, 위로 벌어지는 어깨.
    fn pier(&self, m: &mut MeshBuf, a: Rib, half: f32, bed: f32, t: &TileData, lod: u8) {
        let water = t.waters.iter().filter(|q| !q.sloped).map(|q| q.level).fold(bed + 1.0, f32::max);
        let top = a.y - 2.80;
        if top - water < 1.5 {
            return;
        }
        let n = norm(a.n);
        let d = [-n[1], n[0]];
        let wide = half * 0.88;
        let stem = (half * 0.36).clamp(1.5, 3.4);
        let flare = ((top - water) * 0.42).min(4.6);
        let wet = bed < 1.0;
        let mut rings: Vec<(f32, f32, f32, f32)> = vec![];
        if wet {
            rings.extend([(bed - 1.0, stem * 1.55, 2.5, 0.8), (water + 1.25, stem * 1.55, 2.5, 0.8), (water + 1.45, stem * 1.48, 2.4, 0.8), (water + 1.46, stem, 1.35, 0.8)]);
        } else {
            rings.push((bed - 1.0, stem, 1.35, 0.8));
        }
        rings.extend([(top - 0.9 - flare, stem, 1.35, 0.8), (top - 0.9 - flare * 0.45, lerp(stem, wide, 0.42), 1.35, 0.6), (top - 0.9, wide, 1.35, 0.35), (top, wide, 1.35, 0.35), (top, 0.01, 0.01, 0.35)]);
        let k = if lod == 0 { 20 } else { 8 };
        let col = mat(M_CONC, 0, 10.0, 0);
        let pt = |r: &(f32, f32, f32, f32), i: usize| {
            let (s, c) = (i as f32 / k as f32 * std::f32::consts::TAU).sin_cos();
            let (x, z) = (r.1 * c.signum() * c.abs().powf(r.3), r.2 * s.signum() * s.abs().powf(r.3));
            [a.p[0] + n[0] * x + d[0] * z, r.0, a.p[1] + n[1] * x + d[1] * z]
        };
        for q in rings.windows(2) {
            for i in 0..k {
                let u = |j: usize| j as f32 / k as f32 * (q[0].1 + q[0].2) * 4.0;
                quad1(m, [pt(&q[0], i + 1), pt(&q[0], i), pt(&q[1], i), pt(&q[1], i + 1)], [[u(i + 1), q[0].0 - water], [u(i), q[0].0 - water], [u(i), q[1].0 - water], [u(i + 1), q[1].0 - water]], col);
            }
        }
    }
}
/// 땅에서 뜬 교차로의 모퉁이: 노면과 옆면, 다리 아랫면, 방호벽
fn corner(w: &World, o: V2, f: &Fill, extra: f32, fence: &[Vec<bool>], m: &mut MeshBuf) {
    let (col, up) = (mat(f.k, 0, 1.0, 0), extra + (10 - f.k.min(10)) as f32 * 0.004 - 0.003);
    let conc = |l: f32| mat(M_CONC, 0, l, 0);
    let g = |p: V3| w.height(o[0] + p[0], o[1] + p[2]);
    let high = f.rims.iter().flatten().map(|p| p[1] - g(*p)).fold(f32::MAX, f32::min);
    let slab = f.bridge && high < 1e6 && high > 1.9;
    for t in &f.tris {
        // 위에서 보이는 쪽으로 감는다
        let t = if cross3(sub3(t[1], t[0]), sub3(t[2], t[0]))[1] < 0.0 { [t[0], t[2], t[1]] } else { *t };
        let n = norm3(cross3(sub3(t[1], t[0]), sub3(t[2], t[0])));
        let b = m.pos.len() as u32;
        for p in t { push(m, [p[0], p[1] + up, p[2]], n, [p[0], p[2]], [0.0; 2], col); }
        m.idx.extend([b, b + 1, b + 2]);
        if slab {
            let b = m.pos.len() as u32;
            for p in [t[0], t[2], t[1]] { push(m, [p[0], p[1] - 1.5, p[2]], [0.0, -1.0, 0.0], [p[0], p[2]], [0.0; 2], conc(2.0)); }
            m.idx.extend([b, b + 1, b + 2]);
        }
    }
    for (r, fence) in f.rims.iter().zip(fence) {
        if r.len() < 2 { continue }
        let c = |i: usize| [r[i][0], r[i][2]];
        // 바깥쪽을 보는 방향: 가장 가까운 세모의 가운데에서 멀어지는 쪽
        let mid = mul(add(c(r.len() / 2), c(r.len() / 2 - 1)), 0.5);
        let d = right(norm(sub(c(r.len() / 2), c(r.len() / 2 - 1))));
        let out = if f.at(add(mid, mul(d, 0.12)), 0.0).is_some() { -1.0 } else { 1.0 };
        let nr: Vec<V2> = (0..r.len()).map(|i| {
            let a = if i > 0 { norm(sub(c(i), c(i - 1))) } else { [0.0; 2] };
            let b = if i + 1 < r.len() { norm(sub(c(i + 1), c(i))) } else { [0.0; 2] };
            mul(right(norm(add(a, b))), out)
        }).collect();
        let mut s = 0.0;
        for i in 0..r.len() - 1 {
            let l = len(sub(c(i + 1), c(i)));
            let low = |p: V3| if slab { p[1] - 1.5 } else { g(p).min(p[1]) - 0.5 };
            let mut face = |a: V3, b: V3, u: V3, v: V3, uv: [V2; 4], c: [f32; 4]| if out > 0.0 { quad1(m, [b, a, v, u], [uv[1], uv[0], uv[3], uv[2]], c) } else { quad1(m, [a, b, u, v], uv, c) };
            let (a, b) = (r[i], r[i + 1]);
            face([a[0], low(a), a[2]], [b[0], low(b), b[2]], b, a, [[s, 0.0], [s + l, 0.0], [s + l, 2.0], [s, 2.0]], conc(1.0));
            if fence.get(i) == Some(&true) {
                // 바깥으로 노면이 이어져 난간이 끊기는 끝은 서서히 낮아진다
                let low = |i: usize| if i > 0 && i < fence.len() && fence[i - 1] != fence[i] { 0.2 } else { 1.0 };
                let at = |i: usize, v: V2| [r[i][0] - nr[i][0] * v[0], r[i][1] + if v[1] > 0.1 { v[1] * low(i) } else { v[1] }, r[i][2] - nr[i][1] * v[0]];
                for v in RAIL.windows(2) {
                    face(at(i, v[1]), at(i + 1, v[1]), at(i + 1, v[0]), at(i, v[0]), [[s, v[1][1]], [s + l, v[1][1]], [s + l, v[0][1]], [s, v[0][1]]], conc(3.0));
                }
                face(at(i, [0.0, -0.05]), at(i + 1, [0.0, -0.05]), at(i + 1, [0.0, 0.87]), at(i, [0.0, 0.87]), [[s, 0.0], [s + l, 0.0], [s + l, 0.9], [s, 0.9]], conc(3.0));
            }
            s += l;
        }
    }
}
/// 콘크리트 방호벽의 옆모습: 아래가 넓고 위로 갈수록 좁아지며 모서리가 둥글다 (바깥 끝에서 안쪽으로 잰 거리, 높이)
const RAIL: [V2; 9] = [[0.40, -0.35], [0.40, 0.07], [0.27, 0.30], [0.225, 0.86], [0.205, 0.925], [0.16, 0.95], [0.05, 0.95], [0.012, 0.925], [0.0, 0.86]];
/// 숲속 오솔길은 위에서 보면 나무에 가려 보이지 않는다.
fn shaded(t: &TileData, e: &Edge) -> bool {
    let wood = |x: f32, z: f32| (t.cover_at(x, z) & 31 == 2) as usize;
    e.width < 6.0 && e.pts.iter().map(|p| wood(p[0] - 7.0, p[2]) + wood(p[0] + 7.0, p[2]) + wood(p[0], p[2] - 7.0) + wood(p[0], p[2] + 7.0)).sum::<usize>() * 2 > e.pts.len() * 4
}
/// 합쳐진 두 노면의 가장자리가 거의 한 줄로 겹친 벼랑 끝인지. 서로 상대에게 이어진다고 보면 둘 다 난간을 비우므로 위에 놓인 길이 맡는다. out: 바깥쪽
fn brink(t: &TileData, ribs: &[Option<Vec<Rib>>], me: usize, p: V2, y: f32, out: V2) -> bool {
    !overlapped(t, ribs, me, add(p, mul(out, 0.7)), y) && {
        let mine = (top(&t.edges[me], me), me);
        !t.edges.iter().enumerate().any(|(j, e)| (top(e, j), j) > mine && e.k < 8 && ribs[j].is_some() && crossed(ribs[j].as_ref().unwrap(), p, y))
    }
}
/// 이 자리가 비슷한 높이의 다른 노면에 이어지는지. 옆 노면이 60 cm 넘게 낮으면 이어진 것이 아니라 난간이 있어야 하는 턱이다
fn overlapped(t: &TileData, ribs: &[Option<Vec<Rib>>], me: usize, p: V2, y: f32) -> bool {
    let level = |d: f32| d > -0.6 && d < 1.5;
    t.edges.iter().zip(ribs).enumerate().any(|(j, (e, r))| j != me && e.k < 8 && r.as_ref().is_some_and(|r| crossed(r, p, y))) || t.beside.iter().any(|q| len(sub(closest(q.0, q.1, p).0, p)) < q.2 + 0.1 && level(q.3 - y))
        || t.fills.iter().any(|f| f.at(p, 0.15).is_some_and(|q| level(q.0 - y)))
}

fn crossed(r: &[Rib], p: V2, y: f32) -> bool {
    r.windows(2).any(|s| {
        let h = (s[0].half + s[1].half) * 0.5 + 0.2;
        (s[0].p[0] - p[0]).abs() < h + 20.0 && (s[0].p[1] - p[1]).abs() < h + 20.0 && {
            let (c, tt) = closest(s[0].p, s[1].p, p);
            let d = lerp(s[0].y, s[1].y, tt) - y;
            len(sub(c, p)) < h && d > -0.6 && d < 1.5
        }
    })
}
/// 점마다 적힌 표시 (04_tiles.py): 지하차도의 한 점, 그 점에서 시작하는 토막의 하늘이 트였는지, 왼쪽·오른쪽이 맞은편 지하차도와 벽 없이 붙었는지
pub const OPEN: u8 = 4;
pub const PIT: u8 = 8;
pub const JOIN: [u8; 2] = [16, 32];
/// 옆 노면과 같은 높이로 겹쳐 있어 벽을 세우지 않는 쪽
pub const BARE: [u8; 2] = [64, 128];
/// 지하차도 상자의 천장 높이, 옹벽의 두께, 맞붙은 쪽에서 가운데 턱의 반너비
pub const PIT_H: f32 = 4.9;
pub const WALL: f32 = 0.4;
pub const MID: f32 = 1.25;
/// 트인 토막 a→b의 한쪽 k(0 왼쪽, 1 오른쪽)에서 노면 가장자리 밖으로 비워 둘 너비
pub fn verge(a: &Rib, k: usize) -> f32 {
    if a.vf & BARE[k] != 0 { 0.02 } else if a.vf & JOIN[k] != 0 { MID } else { WALL * 0.6 }
}
/// 덮인 토막의 천장 높이 (노면에서). d: 땅까지의 높이
fn vault(d: f32) -> f32 {
    PIT_H.min(d - 0.5).max(2.2)
}
/// 덮인 토막의 한쪽 땅이 천장보다 낮은지. 그대로 두면 흙이 상자 안으로 들어오고 이마벽이 뒤집히므로, 드러난 콘크리트 상자로 그린다
fn bald(r: &Rib, g: &dyn Fn(V2) -> f32) -> bool {
    let d = g(r.p) - r.y;
    d > 2.7 && [-1.0f32, 1.0].iter().any(|s| g(add(r.p, mul(r.n, s * (r.half + WALL)))) - r.y < (vault(d) - 0.2).min(SLANT))
}
/// 옆 땅이 이만큼(m)은 높으면 천장을 그쪽으로 비스듬히 낮춘다. 더 낮으면 상자를 밖으로 드러낸다
const SLANT: f32 = 3.2;
/// 덮인 토막의 천장 높이. x: 가운데에서 옆으로. 위로 지나는 길이 기울었으면 천장도 따라 기운다
fn crown(r: &Rib, x: f32, g: &dyn Fn(V2) -> f32) -> f32 {
    let mid = r.y + vault((g(r.p) - r.y).max(0.0));
    let e = g(add(r.p, mul(r.n, x.signum() * (r.half + WALL)))) - r.y;
    let side = if e >= SLANT { mid.min(r.y + e - 0.5) } else { mid };
    lerp(mid, side, (x.abs() / r.half.max(0.5)).min(1.0))
}
/// 지하차도의 트인 토막이 땅에서 차지하는 네모. 그만큼 땅을 도려낸다
pub fn pits(w: &World, o: V2, e: &Edge) -> Vec<[V2; 4]> {
    if !e.vflags.iter().any(|v| v & (OPEN | PIT) != 0) { return vec![] }
    let rb = ribbon(w, o, e, 4.0);
    let g = |p: V2| w.height(o[0] + p[0], o[1] + p[1]);
    let bare: Vec<bool> = rb.iter().map(|r| r.vf & (PIT | OPEN) == PIT && bald(r, &g)).collect();
    let deep = |r: &Rib| w.height(o[0] + r.p[0], o[1] + r.p[1]) - r.y > 0.5;
    (1..rb.len()).filter(|i| rb[*i].vf & 2 != 0 && (rb[i - 1].vf & OPEN != 0 || rb[i - 1].vf & PIT != 0 && (bare[i - 1] || bare[*i] && rb[i - 1].vf & 2 != 0))).map(|i| {
        let (a, b) = (&rb[i - 1], &rb[i]);
        let at = |r: &Rib, k: usize| add(r.p, mul(r.n, [-1.0, 1.0][k] * (r.half + verge(a, k))));
        // 토막끼리는 머리카락만큼 겹치고, 땅 밑에서 끝나는 끝은 조금 더 나가 다음 길과의 쐐기 틈을 없앤다
        let u = norm(sub(b.p, a.p));
        let (s, t) = (mul(u, if i == 1 && deep(a) { 0.7 } else { 0.004 }), mul(u, if i + 1 == rb.len() && deep(b) { 0.7 } else { 0.004 }));
        [sub(at(a, 0), s), add(at(b, 0), t), add(at(b, 1), t), sub(at(a, 1), s)]
    }).collect()
}
/// 옹벽 꼭대기 높이: 땅에서 0.9 m 난간벽. 얕은 어귀에서는 땅과 나란히 시작한다. y 노면 가장자리, t 벽 바깥의 땅
fn brim(y: f32, t: f32) -> f32 {
    t.max(y) + lerp(0.015, 0.9, smoothstep(0.35, 1.2, t - y))
}
/// 부딪히는 옹벽과 이마벽: 바닥 모양, 아래와 위 높이
pub fn walls(w: &World, o: V2, rb: &[Rib]) -> Vec<([V2; 4], f32, f32)> {
    let g = |p: V2| w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT;
    let mut out = vec![];
    for i in 1..rb.len() {
        let (a, b) = (&rb[i - 1], &rb[i]);
        if a.vf & 2 == 0 || b.vf & 2 == 0 { continue }
        let open = a.vf & OPEN != 0;
        for k in 0..2 {
            if !open || a.vf & (JOIN[k] | BARE[k]) != 0 { continue }
            let sd = [-1.0f32, 1.0][k];
            let at = |r: &Rib, x: f32| add(r.p, mul(r.n, sd * (r.half + x)));
            let top = |r: &Rib| brim(r.side[k], g(at(r, WALL + 0.1)));
            out.push(([at(a, 0.0), at(b, 0.0), at(b, WALL), at(a, WALL)], a.side[k].min(b.side[k]) - 0.3, (top(a) + top(b)) * 0.5));
        }
        // 이마벽: 트인 곳과 덮인 곳이 바뀌는 자리
        if i >= 2 && rb[i - 2].vf & 2 != 0 && (rb[i - 2].vf & OPEN != 0) != open {
            let u = mul(norm(right(a.n)), if open { 1.0 } else { -1.0 });
            let (p, q) = (add(a.p, mul(a.n, -a.half - WALL)), add(a.p, mul(a.n, a.half + WALL)));
            let d = (g(a.p) - a.y).max(0.0);
            out.push(([p, q, add(q, mul(u, WALL)), add(p, mul(u, WALL))], a.y + PIT_H.min(d - 0.5).max(2.2), g(p).max(g(q)).max(g(a.p)) + 0.9));
        }
    }
    out
}
/// 지하차도: 트인 곳은 옹벽과 난간벽, 덮인 곳은 네모난 상자와 천장등, 그 어귀에는 이마벽을 세운다. g: 땅 높이
fn pit(m: &mut MeshBuf, rb: &[Rib], g: &dyn Fn(V2) -> f32, lod: u8) {
    let conc = |l: f32| mat(M_CONC, 0, l, 0);
    // 가운데에서 x(m), 노면에서 y(m) 위인 자리
    let at = |r: &Rib, x: f32, y: f32| { let p = add(r.p, mul(r.n, x)); [p[0], y, p[1]] };
    let edge = |r: &Rib, k: usize| if r.on_ground { r.y } else { r.side[k] };
    let roof = |r: &Rib, x: f32| crown(r, x, g);
    // 옹벽 꼭대기: 땅에서 0.9 m 난간벽. 얕은 어귀에서는 낮은 턱에서 시작한다
    let top = |r: &Rib, k: usize| brim(edge(r, k), g(add(r.p, mul(r.n, [-1.0f32, 1.0][k] * (r.half + WALL + 0.1)))) + ROAD_LIFT);
    // 겉이 길 안쪽을 보게 감는다
    let mut quad = |a: V3, b: V3, u: V3, v: V3, uv: [V2; 4], c: [f32; 4], flip: bool| if flip { quad1(m, [a, b, u, v], uv, c) } else { quad1(m, [b, a, v, u], [uv[1], uv[0], uv[3], uv[2]], c) };
    let on = |i: usize| i + 1 < rb.len() && rb[i].vf & 2 != 0 && rb[i + 1].vf & 2 != 0;
    let open = |i: usize| rb[i].vf & OPEN != 0;
    for i in (0..rb.len() - 1).filter(|i| on(*i)) {
        let (a, b) = (&rb[i], &rb[i + 1]);
        let (s, l) = (a.s, b.s - a.s);
        for k in 0..2 {
            let (sd, flip) = ([-1.0f32, 1.0][k], k == 0);
            let (ya, yb) = (edge(a, k), edge(b, k));
            let (xa, xb) = (sd * a.half, sd * b.half);
            if open(i) && a.vf & BARE[k] != 0 {
                // 옆 노면과 이어지는 쪽
            } else if open(i) && a.vf & JOIN[k] != 0 {
                // 맞은편과 나눠 쓰는 가운데 방호벽
                let v = |r: &Rib, y: f32, v: V2| at(r, sd * (r.half - v[0]), y + v[1]);
                for q in RAIL.windows(2) {
                    quad(v(a, ya, q[1]), v(b, yb, q[1]), v(b, yb, q[0]), v(a, ya, q[0]), [[s, q[1][1]], [s + l, q[1][1]], [s + l, q[0][1]], [s, q[0][1]]], conc(3.0), !flip);
                }
                quad(at(a, xa, ya + 0.86), at(b, xb, yb + 0.86), at(b, xb + sd * MID, yb + 0.86), at(a, xa + sd * MID, ya + 0.86), [[s, 0.0], [s + l, 0.0], [s + l, MID], [s, MID]], conc(1.0), flip);
            } else if open(i) {
                let (ta, tb) = (top(a, k), top(b, k));
                quad(at(a, xa, ya - 0.3), at(b, xb, yb - 0.3), at(b, xb, tb), at(a, xa, ta), [[s, -0.3], [s + l, -0.3], [s + l, tb - yb], [s, ta - ya]], conc(13.0), flip);
                let (oa, ob) = (xa + sd * WALL, xb + sd * WALL);
                quad(at(a, xa, ta), at(b, xb, tb), at(b, ob, tb), at(a, oa, ta), [[s, 0.0], [s + l, 0.0], [s + l, WALL], [s, WALL]], conc(1.0), flip);
                quad(at(a, oa, ta - 1.4), at(b, ob, tb - 1.4), at(b, ob, tb), at(a, oa, ta), [[s, 0.0], [s + l, 0.0], [s + l, 1.4], [s, 1.4]], conc(1.0), !flip);
            } else {
                let (xa, xb) = (xa + sd * 0.3, xb + sd * 0.3);
                let (ma, mb, ha, hb) = (roof(a, 0.0), roof(b, 0.0), roof(a, xa), roof(b, xb));
                quad(at(a, xa, ya - 0.3), at(b, xb, yb - 0.3), at(b, xb, hb), at(a, xa, ha), [[s, -0.3], [s + l, -0.3], [s + l, hb - yb], [s, ha - ya]], conc(5.0), flip);
                // 벽과 노면 사이의 좁은 턱
                quad(at(a, xa, ya + 0.02), at(b, xb, yb + 0.02), at(b, sd * b.half, yb + 0.02), at(a, sd * a.half, ya + 0.02), [[s, 0.0], [s + l, 0.0], [s + l, 0.3], [s, 0.3]], conc(7.0), !flip);
                quad(at(a, 0.0, ma), at(b, 0.0, mb), at(b, xb, hb), at(a, xa, ha), [[s, 0.0], [s + l, 0.0], [s + l, b.half], [s, a.half]], conc(6.0), !flip);
                if lod == 0 && i % 2 == 0 {
                    let (x0, x1) = (sd * (a.half * 0.55), sd * (a.half * 0.55 + 0.35));
                    quad(at(a, x0, roof(a, x0) - 0.05), at(b, x0, roof(b, x0) - 0.05), at(b, x1, roof(b, x1) - 0.05), at(a, x1, roof(a, x1) - 0.05), [[0.0; 2]; 4], mat(M_LAMP, 0, 1.0, 0), !flip);
                }
            }
        }
    }
    // 옆 땅이 낮아 드러난 상자: 윗면과 바깥 벽을 두른다
    let shown: Vec<bool> = (0..rb.len()).map(|i| on(i) && !open(i) && (bald(&rb[i], g) || bald(&rb[i + 1], g))).collect();
    let soil = |r: &Rib, x: f32| g(add(r.p, mul(r.n, x)));
    let lid = |r: &Rib, x: f32| soil(r, x).max(roof(r, x) + 0.35);
    for i in (0..rb.len()).filter(|i| shown[*i]) {
        let (a, b) = (&rb[i], &rb[i + 1]);
        let (s, l) = (a.s, b.s - a.s);
        for k in 0..2 {
            let (sd, flip) = ([-1.0f32, 1.0][k], k == 0);
            let (xa, xb) = (sd * (a.half + WALL), sd * (b.half + WALL));
            quad(at(a, 0.0, lid(a, 0.0)), at(b, 0.0, lid(b, 0.0)), at(b, xb, lid(b, xb)), at(a, xa, lid(a, xa)), [[s, 0.0], [s + l, 0.0], [s + l, b.half], [s, a.half]], conc(1.0), flip);
            let (ta, tb, ga, gb) = (lid(a, xa), lid(b, xb), soil(a, xa) - 0.5, soil(b, xb) - 0.5);
            quad(at(a, xa, ga), at(b, xb, gb), at(b, xb, tb), at(a, xa, ta), [[s, ga - ta], [s + l, gb - tb], [s + l, 0.0], [s, 0.0]], conc(13.0), !flip);
            for (r, end) in [(a, (i == 0 || !shown[i - 1] && !(on(i - 1) && open(i - 1)))), (b, !shown[i + 1] && !(on(i + 1) && open(i + 1)))] {
                if end {
                    let x = sd * (r.half + WALL);
                    let (t0, t1) = (lid(r, 0.0), lid(r, x));
                    quad(at(r, 0.0, soil(r, 0.0) - 0.3), at(r, x, soil(r, x) - 0.3), at(r, x, t1), at(r, 0.0, t0), [[0.0, 0.0], [x, 0.0], [x, 1.0], [0.0, 1.0]], conc(1.0), std::ptr::eq(r, a) == (k == 1));
                }
            }
        }
    }
    // 덮인 곳의 어귀: 천장 위의 이마벽과 그 위 난간벽. 벽이 시작하고 끝나는 자리는 마구리로 막는다
    for i in 0..rb.len() {
        let (p, q) = ((i > 0 && on(i - 1)).then(|| open(i - 1)), on(i).then(|| open(i)));
        let r = &rb[i];
        // 옹벽이 시작하고 끝나는 자리의 마구리
        let wall = |i: usize, k: usize| on(i) && open(i) && rb[i].vf & (JOIN[k] | BARE[k]) == 0;
        for k in 0..2 {
            let (pw, qw) = (i > 0 && wall(i - 1, k), wall(i, k));
            if pw != qw && !(p.is_some() && q.is_some() && p != q) {
                let (sd, fwd) = ([-1.0f32, 1.0][k], qw);
                let (x0, x1, t) = (sd * r.half, sd * (r.half + WALL), top(r, k));
                quad(at(r, x0, t - 1.4), at(r, x1, t - 1.4), at(r, x1, t), at(r, x0, t), [[0.0, 0.0], [WALL, 0.0], [WALL, 1.4], [0.0, 1.4]], conc(1.0), (k == 0) != fwd);
            }
        }
        let back = match (p, q) { (Some(true), Some(false)) => true, (Some(false), Some(true)) => false, _ => continue };
        // back: 앞(진행 방향)이 덮였다. 이마벽은 트인 쪽을 본다
        let seg = if back { &rb[i - 1] } else { r };
        let wide = |k: usize| r.half + if seg.vf & JOIN[k] != 0 { MID } else { WALL };
        let (l, h) = (-wide(0), wide(1));
        let dir = mul(norm(right(r.n)), if back { -1.0 } else { 1.0 });
        let set = |v: V3, d: f32| [v[0] + dir[0] * d, v[1], v[2] + dir[1] * d];
        let yt = |x: f32| (g(add(r.p, mul(r.n, x))) + ROAD_LIFT + 0.9).max(roof(r, x) + 0.75);
        let (tl, th) = (yt(l), yt(h));
        let n = ((h - l) / 3.0).ceil().max(1.0) as i32;
        for j in 0..n {
            let (x0, x1) = (lerp(l, h, j as f32 / n as f32), lerp(l, h, (j + 1) as f32 / n as f32));
            let (t0, t1) = if n == 1 { (tl, th) } else { (yt(x0), yt(x1)) };
            // 트인 쪽 얼굴, 윗면, 덮인 쪽 뒷면
            let (b0, b1) = (roof(r, x0), roof(r, x1));
            quad(at(r, x0, b0), at(r, x1, b1), at(r, x1, t1), at(r, x0, t0), [[x0, 0.0], [x1, 0.0], [x1, t1 - b1], [x0, t0 - b0]], conc(1.0), back);
            quad(at(r, x0, t0), at(r, x1, t1), set(at(r, x1, t1), WALL), set(at(r, x0, t0), WALL), [[x0, 0.0], [x1, 0.0], [x1, WALL], [x0, WALL]], conc(1.0), back);
            quad(set(at(r, x0, t0 - 1.3), WALL), set(at(r, x1, t1 - 1.3), WALL), set(at(r, x1, t1), WALL), set(at(r, x0, t0), WALL), [[x0, 0.0], [x1, 0.0], [x1, 1.3], [x0, 1.3]], conc(1.0), !back);
        }
        // 상자 벽과 옹벽 사이의 좁은 틈
        for k in 0..2 {
            let sd = [-1.0f32, 1.0][k];
            let (x0, x1) = (sd * r.half, sd * (r.half + WALL));
            let bot = roof(r, x0);
            quad(at(r, x0, r.side[k] - 0.3), at(r, x1, r.side[k] - 0.3), at(r, x1, bot), at(r, x0, bot), [[0.0, 0.0], [WALL, 0.0], [WALL, 4.0], [0.0, 4.0]], conc(13.0), (k == 0) != back);
        }
    }
}
pub const TUNNEL_H: f32 = 6.2;
fn tunnel(m: &mut MeshBuf, a: Rib, b: Rib, half: f32, i: usize) {
    let hw = half + 0.9;
    let prof = |k: usize| -> V2 {
        // 벽 + 아치
        let v = [[-1.0, 0.0], [-1.0, 0.55], [-0.72, 0.86], [0.0, 1.0], [0.72, 0.86], [1.0, 0.55], [1.0, 0.0]];
        [v[k][0] * hw, v[k][1] * TUNNEL_H]
    };
    let at = |r: &Rib, q: V2| { let x = q[0] * (r.half + 0.9) / hw; [r.p[0] + r.n[0] * x, r.y - 0.1 + q[1], r.p[1] + r.n[1] * x] };
    for k in 0..6 {
        let (p, q) = (prof(k), prof(k + 1));
        let c = mat(M_CONC, 0, if k == 0 || k == 5 { 5.0 } else { 6.0 }, 0);
        quad1(m, [at(&a, p), at(&b, p), at(&b, q), at(&a, q)], [[a.s, p[1]], [b.s, p[1]], [b.s, q[1]], [a.s, q[1]]], c);
        // 바깥면 (입구 주변이 뚫려 보이지 않게)
        let (p2, q2) = ([p[0] * 1.06, p[1] * 1.06 + 0.2], [q[0] * 1.06, q[1] * 1.06 + 0.2]);
        quad1(m, [at(&b, p2), at(&a, p2), at(&a, q2), at(&b, q2)], [[b.s, 0.0], [a.s, 0.0], [a.s, 1.0], [b.s, 1.0]], mat(M_CONC, 0, 1.0, 0));
    }
    if i % 3 == 0 {
        for s in [-1.0f32, 1.0] {
            let (x0, x1, y) = (s * hw * 0.6, s * hw * 0.6 + s * 0.35, TUNNEL_H * 0.84);
            let (x0, x1) = (x0.min(x1), x0.max(x1));
            let e = |r: &Rib, x: f32| [r.p[0] + r.n[0] * x, r.y + y, r.p[1] + r.n[1] * x];
            quad1(m, [e(&a, x0), e(&b, x0), e(&b, x1), e(&a, x1)], [[0.0; 2]; 4], mat(M_LAMP, 0, 1.0, 0));
        }
    }
}

/// 횡단보도 그림. 겹친 길과 기울어진 교차로에서도 묻히지 않게, 이미 그려진 노면(tris)에 맞춰 잘게 나눠 붙인다
fn crossing(w: &World, o: V2, p: &Point, tris: &[[V3; 3]], m: &mut MeshBuf) {
    let d = [p.ang.cos(), p.ang.sin()];
    let n = right(d);
    let half = p.par as f32 * 0.5;
    let c = [p.x, p.z];
    let r = half.hypot(2.2) + 0.1;
    let near: Vec<&[V3; 3]> = tris.iter().filter(|t| [0usize, 2].iter().zip(c).all(|(k, v)| t.iter().map(|q| q[*k]).fold(f32::MAX, f32::min) < v + r && t.iter().map(|q| q[*k]).fold(f32::MIN, f32::max) > v - r)).collect();
    let height = |v: V2| {
        let g = w.height(o[0] + v[0], o[1] + v[1]) + ROAD_LIFT;
        let side = |a: V3, b: V3| (b[0] - a[0]) * (v[1] - a[2]) - (b[2] - a[2]) * (v[0] - a[0]);
        near.iter().filter_map(|t| {
            let (x, y, z) = (side(t[1], t[2]), side(t[2], t[0]), side(t[0], t[1]));
            let a = x + y + z;
            (a.abs() > 1e-6 && x * a >= -1e-4 && y * a >= -1e-4 && z * a >= -1e-4).then(|| (t[0][1] * x + t[1][1] * y + t[2][1] * z) / a)
        }).filter(|y| (y - g).abs() < 0.9).fold(f32::MIN, f32::max)
    };
    let (a, b) = ((half / 0.35).ceil().max(1.0) as i32 * 2, 7);
    let at = |i: i32, k: i32| [(i as f32 / a as f32 * 2.0 - 1.0) * half, 2.2 - 4.4 * k as f32 / b as f32];
    let mut y: Vec<f32> = (0..(a + 1) * (b + 1)).map(|q| { let v = at(q % (a + 1), q / (a + 1)); height(add(c, add(mul(n, v[0]), mul(d, v[1])))) }).collect();
    // 노면이 없는 가장자리는 이웃한 자리의 높이를 잇는다
    for _ in 0..3 {
        let old = y.clone();
        for q in 0..y.len() as i32 {
            if old[q as usize] > f32::MIN { continue }
            let (i, k) = (q % (a + 1), q / (a + 1));
            y[q as usize] = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().filter(|v| (0..=a).contains(&(i + v.0)) && (0..=b).contains(&(k + v.1))).map(|v| old[((k + v.1) * (a + 1) + i + v.0) as usize]).fold(f32::MIN, f32::max);
        }
    }
    let col = mat(M_CROSS, 0, half, 0);
    for k in 0..b {
        for i in 0..a {
            let q = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)];
            let l = q.map(|v| at(v.0, v.1));
            let h = q.map(|v| y[(v.1 * (a + 1) + v.0) as usize]);
            if h.iter().any(|v| *v == f32::MIN) { continue }
            let p = std::array::from_fn(|j| { let v = add(c, add(mul(n, l[j][0]), mul(d, l[j][1]))); [v[0], h[j] + 0.02, v[1]] });
            quad1(m, p, l, col);
        }
    }
}

fn sidewalk(w: &World, t: &TileData, o: V2, p: &Poly, m: &mut MeshBuf) {
    // 높이가 적힌 차도 안으로 들어온 자리는 노면 밑으로 내려 차로 위로 비치지 않게 한다
    let (lo, hi) = crate::collide::bounds(&p.rings[0]);
    let decks: Vec<(V2, V2, V2, V2)> = t.edges.iter().filter(|e| e.k <= 7 && !e.low()).flat_map(|e| (1..e.pts.len()).map(move |i| (e, i))).filter_map(|(e, i)| {
        let (a, b, r) = (e.pts[i - 1], e.pts[i], e.wide[i - 1].max(e.wide[i]) * 0.5);
        let on = !a[1].is_nan() && !b[1].is_nan() && !dug(e.vflags[i - 1], e.vflags[i]) && a[0].min(b[0]) - r < hi[0] && a[0].max(b[0]) + r > lo[0] && a[2].min(b[2]) - r < hi[1] && a[2].max(b[2]) + r > lo[1];
        on.then(|| ([a[0], a[2]], [b[0], b[2]], [a[1], b[1]], [e.wide[i - 1] * 0.5, e.wide[i] * 0.5]))
    }).collect();
    let y = |q: V2| {
        let y = w.height(o[0] + q[0], o[1] + q[1]) + WALK_LIFT;
        decks.iter().fold(y, |v, d| {
            let (c, f) = closest(d.0, d.1, q);
            let (h, r) = (lerp(d.2[0], d.2[1], f), lerp(d.3[0], d.3[1], f) - 0.3);
            if len(sub(q, c)) < r && (h - y).abs() < 1.6 { v.min(h - 0.10) } else { v }
        })
    };
    let rings: Vec<Vec<V2>> = p.rings.iter().enumerate().map(|(i, r)| {
        let mut r = densify(r, 4.0);
        if (area(&r) > 0.0) != (i == 0) {
            r.reverse();
        }
        r
    }).collect();
    m.settle(&rings, 0.02, y, mat(M_WALK, 0, 1.0, 0));
    sync(m);
    for r in &rings {
        edging(r, t, &y, m);
    }
    for r in &rings {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            let l = len(sub(b, a));
            quad1(m, [[b[0], y(b) - 0.32, b[1]], [a[0], y(a) - 0.32, a[1]], [a[0], y(a), a[1]], [b[0], y(b), b[1]]], [[0.0, 0.0], [l, 0.0], [l, 0.3], [0.0, 0.3]], mat(M_CONC, 0, 7.0, 0));
        }
    }
}
/// 찻길 쪽 가장자리의 화강석 경계석과 노란 점자블록 띠.
fn edging(r: &[V2], t: &TileData, y: &dyn Fn(V2) -> f32, m: &mut MeshBuf) {
    let n = r.len();
    let dir = |i: usize| norm(sub(r[(i + 1) % n], r[i % n]));
    // 안쪽을 보는 꼭짓점 법선
    let inn: Vec<V2> = (0..n).map(|i| {
        let (a, b) = (dir(i + n - 1), dir(i));
        let h = norm(add(a, b));
        let k = dot(h, b).max(0.6);
        mul([-h[1], h[0]], 1.0 / k)
    }).collect();
    let cover = |p: V2| if p[0] > 0.0 && p[1] > 0.0 && p[0] < TILE && p[1] < TILE { t.cover_at(p[0], p[1]) } else { 128 };
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (r[i], r[(i + 1) % n]);
        let l = len(sub(b, a));
        let d = dir(i);
        let side = [-d[1], d[0]];
        let mid = mul(add(a, b), 0.5);
        // 지표 칸은 2 m라서 한 점만 보면 경계석이 토막토막 끊긴다: 세 자리에서 세 거리를 본다
        let road = [0.2f32, 0.5, 0.8].iter().filter(|f| [0.9f32, 1.6, 2.6].iter().any(|o| cover(sub(add(a, mul(sub(b, a), **f)), mul(side, *o))) & 160 == 32)).count() >= 2;
        let deep = cover(add(mid, mul(side, 2.2))) & 32 == 0 && l > 1.3 && !t.exits.iter().any(|e| len(sub(e.p, mid)) < 9.5 && dot(dir(i + n - 1), d).min(dot(d, dir(i + 1))) < 0.97);
        for (x0, x1, kind, on) in [(0.0, 0.24, 2, road), (0.50, 1.10, 1, road && deep)] {
            if !on {
                continue;
            }
            let q = |j: usize, x: f32| {
                let p = add(r[j % n], mul(inn[j % n], x));
                [p[0], y(p) + 0.012, p[1]]
            };
            quad1(m, [q(i, x0), q(i + 1, x0), q(i + 1, x1), q(i, x1)], [[0.0, s], [0.0, s + l], [x1 - x0, s + l], [x1 - x0, s]], mat(M_WALK, kind, 1.0, 0));
        }
        s += l;
    }
}
fn densify(r: &[V2], step: f32) -> Vec<V2> {
    let mut o = Vec::with_capacity(r.len() * 2);
    for i in 0..r.len() {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        let k = (len(sub(b, a)) / step).ceil().max(1.0) as i32;
        for j in 0..k {
            o.push(add(a, mul(sub(b, a), j as f32 / k as f32)));
        }
    }
    o
}

/// 활주로는 중심이 이 타일에 드는 조각만 그린다.
fn runway(w: &World, o: V2, r: &Runway, m: &mut MeshBuf, extra: f32) {
    let l = len(sub(r.b, r.a));
    let d = norm(sub(r.b, r.a));
    let n = right(d);
    let k = (l / 32.0).round() as i32;
    let half = r.w * 0.5;
    let col = mat(M_RUNWAY, 0, half, 0);
    let ext = 45.0;
    for i in -2..k + 2 {
        let (s0, s1) = (i as f32 / k as f32 * l, (i + 1) as f32 / k as f32 * l);
        let (s0, s1) = (s0.max(-ext), s1.min(l + ext));
        if s1 <= s0 {
            continue;
        }
        let c = sub(add(r.a, mul(d, (s0 + s1) * 0.5)), o);
        if c[0] < 0.0 || c[1] < 0.0 || c[0] >= TILE || c[1] >= TILE {
            continue;
        }
        for (x0, x1) in [(-half, 0.0), (0.0, half)] {
            let q = |s: f32, x: f32| {
                let v = add(r.a, add(mul(d, s), mul(n, x)));
                [v[0] - o[0], w.height(v[0], v[1]) + ROAD_LIFT + 0.05 + extra, v[1] - o[1]]
            };
            let b = m.pos.len() as u32;
            for (s, x) in [(s0, x0), (s0, x1), (s1, x1), (s1, x0)] {
                push(m, q(s, x), [0.0, 1.0, 0.0], [x, s], [s, l - s], col);
            }
            m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
}

/// 길에서 그림자를 드리우는 부분만: 고가의 상판과 교각, 옹벽, 방음벽. 땅에 붙은 노면과 연석은 뺀다.
pub fn tall(w: &World, o: V2, m: &MeshBuf) -> MeshBuf {
    let up: Vec<bool> = m.pos.iter().map(|p| (p[1] - w.height(o[0] + p[0], o[1] + p[2])).abs() > 0.5).collect();
    m.pick(|t| t.iter().any(|i| up[*i as usize]))
}
