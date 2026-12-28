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
    pub on_ground: bool,
    pub n: V2,
    pub s: f32,
    pub vf: u8,
}
pub fn ribbon(w: &World, o: V2, e: &Edge, step: f32) -> Vec<Rib> {
    let mut out: Vec<Rib> = Vec::new();
    let n = e.pts.len();
    let gy = |p: V2| w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT;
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
                let ym = if ground { gy(m) } else { lerp(a, b, t).max(if e.vflags[i] & 2 != 0 { f32::MIN } else { gy(m) - 0.4 }) };
                out.push(Rib { p: m, y: ym, on_ground: ground || (j == k && y.is_nan()), n: [0.0; 2], s: s + l * t, vf: e.vflags[i] | if j < k { e.vflags[i - 1] } else { 0 } });
            }
            s += l;
        } else {
            out.push(Rib { p, y: if y.is_nan() { gy(p) } else { y }, on_ground: y.is_nan(), n: [0.0; 2], s: 0.0, vf: e.vflags[0] });
        }
    }
    let m = out.len();
    for i in 0..m {
        let a = if i > 0 { norm(sub(out[i].p, out[i - 1].p)) } else { norm(sub(out[(i + 1).min(m - 1)].p, out[i].p)) };
        let b = if i + 1 < m { norm(sub(out[i + 1].p, out[i].p)) } else { a };
        let h = norm(add(a, b));
        let c = dot(h, a).max(0.55);
        out[i].n = mul(right(h), 1.0 / c);
    }
    out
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
    for (i, e) in t.edges.iter().enumerate() {
        let Some(rb) = &ribs[i] else { continue };
        if rb.len() < 2 {
            continue;
        }
        surface(w, o, e, rb, &mut r.road, lod, extra);
        if lod < 2 {
            structure(w, o, e, rb, t, &ribs, i, &mut r.road, lod);
        }
    }
    if lod == 0 {
        for p in &t.points {
            if p.t == 3 {
                crossing(w, o, p, &mut r.road);
            }
        }
        let mut s = MeshBuf::default();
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
        let y = |p: V2| if q.sloped { w.height(o[0] + p[0], o[1] + p[1]) + 0.12 } else { q.level };
        r.water.polygon(&q.poly.rings, y, [1.0; 4]);
    }
    weir(w, t, o, &mut r, lod);
    crate::brook::floor(w, t, &mut r, if t.tx > 17 { 3 } else { lod });
    for (p, uv) in r.water.pos.iter().zip(r.water.uv.iter_mut()) {
        *uv = [p[0] + o[0], p[2] + o[1]];
    }
    r
}

/// 돌을 깐 걷고 싶은 거리들.
const PAVED: [&str; 12] = ["종로12길", "종로10길", "명동길", "명동8길", "명동6길", "명동4길", "인사동길", "정동길", "덕수궁길", "어울마당로", "홍익로6길", "익선동길"];
fn surface(w: &World, o: V2, e: &Edge, rb: &[Rib], m: &mut MeshBuf, lod: u8, extra: f32) {
    let half = e.width * 0.5;
    let total = rb.last().unwrap().s;
    let flags = (e.flags & 3) | (e.signal(0) as u8) << 2 | (e.signal(1) as u8) << 3 | (e.bridge() as u8) << 4 | (e.busway() as u8) << 5 | (e.k >= 3 && PAVED.contains(&w.name(e.name))) as u8 * 64;
    let col = mat(e.k, e.lane_count(), half, flags);
    // 큰길 노면이 작은 길 위에 오도록 아주 조금씩 높이를 달리한다
    let pr = extra + (10 - e.k.min(10)) as f32 * 0.004;
    let cols: &[f32] = if lod == 0 && half > 2.0 { &[-1.0, 0.0, 1.0] } else { &[-1.0, 1.0] };
    let nc = cols.len() as u32;
    let base = m.pos.len() as u32;
    // 경의선숲길 산책로는 양 끝이 땅속으로 묻힌다
    let sink = |s: f32| if e.k == 9 && e.lane_count() == 14 && (s < 0.1 || s > total - 0.1) { 0.22 } else { 0.0 };
    for r in rb {
        for c in cols {
            let p = add(r.p, mul(r.n, c * half));
            let y = if r.on_ground { w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT - sink(r.s) } else { r.y };
            push(m, [p[0], y + pr, p[1]], [0.0, 1.0, 0.0], [c * half, r.s], [r.s - e.trim[0], total - r.s - e.trim[1]], col);
        }
    }
    for i in 0..rb.len() as u32 - 1 {
        for c in 0..nc - 1 {
            let a = base + i * nc + c;
            let (b, d) = (a + 1, a + nc);
            m.idx.extend([a, b, d + 1, a, d + 1, d]);
        }
    }
    // 둥근 끝: 교차로와 꺾인 곳의 틈을 메운다
    if e.k <= 7 && lod < 2 {
        for end in [0usize, 1] {
            let r = if end == 0 { rb[0] } else { rb[rb.len() - 1] };
            let nn = norm(r.n);
            let f = if end == 0 { [-nn[1], nn[0]] } else { [nn[1], -nn[0]] };
            let gy = |p: V2| if r.on_ground { w.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT } else { r.y } + extra - 0.004;
            let c0 = push(m, [r.p[0], gy(r.p), r.p[1]], [0.0, 1.0, 0.0], [0.0, 0.0], [-9.0; 2], col);
            let k = if lod == 0 { 8 } else { 4 };
            for i in 0..=k {
                let (s, c) = (i as f32 / k as f32 * std::f32::consts::PI).sin_cos();
                let p = add(r.p, add(mul(nn, c * half), mul(f, s * half)));
                push(m, [p[0], gy(p), p[1]], [0.0, 1.0, 0.0], [c * half, 0.0], [-9.0; 2], col);
            }
            for i in 0..k {
                if end == 1 { m.idx.extend([c0, c0 + 1 + i, c0 + 2 + i]) } else { m.idx.extend([c0, c0 + 2 + i, c0 + 1 + i]) }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn structure(w: &World, o: V2, e: &Edge, rb: &[Rib], t: &TileData, ribs: &[Option<Vec<Rib>>], me: usize, m: &mut MeshBuf, lod: u8) {
    let half = e.width * 0.5;
    let conc = |l: f32| mat(M_CONC, 0, l, 0);
    let g = |p: V2| w.height(o[0] + p[0], o[1] + p[1]);
    let mut next_pier = 14.0;
    let river = span(w, o, e, rb);
    // 사람만 다니는 다리: 땅에서 낮게 뜬 숲길은 나무 데크, 길 위로 높이 건너는 육교는 쇠 난간이다
    let walk = e.k == 9;
    let wood = walk && !rb.iter().any(|r| r.vf & 1 != 0 && r.y - g(r.p) > 4.4);
    for i in 0..rb.len() - 1 {
        let (a, b) = (rb[i], rb[i + 1]);
        if a.vf & 2 != 0 && b.vf & 2 != 0 {
            tunnel(m, a, b, half, i);
            continue;
        }
        if a.on_ground && b.on_ground {
            continue;
        }
        let bridge = (a.vf | b.vf) & 1 != 0;
        if let Some(sp) = river.as_ref().filter(|_| bridge && (a.y - g(a.p)).min(b.y - g(b.p)) > 3.6) {
            sp.deck(m, a, b, half, lod, |p, y| overlapped(t, ribs, me, p, y));
            if a.s >= next_pier {
                if sp.piers && !covered(t, a.p, e) {
                    sp.pier(m, a, half, g(a.p), t, lod);
                }
                next_pier = a.s + 50.0;
            }
            continue;
        }
        for side in [-1.0f32, 1.0] {
            let (pa, pb) = (add(a.p, mul(a.n, side * half)), add(b.p, mul(b.n, side * half)));
            let (ga, gb) = (g(pa), g(pb));
            let clear = (a.y - ga).min(b.y - gb);
            let deep = if wood { 0.24 } else if walk { 0.5 } else { 1.5 };
            let conc = |l: f32| conc(if wood { 12.0 } else { l });
            let (la, lb) = if bridge && clear > deep + if wood { 0.05 } else { 0.4 } { (a.y - deep, b.y - deep) } else { (ga.min(a.y) - 0.5, gb.min(b.y) - 0.5) };
            let mut q = [[pa[0], la, pa[1]], [pb[0], lb, pb[1]], [pb[0], b.y, pb[1]], [pa[0], a.y, pa[1]]];
            if side < 0.0 {
                q = [q[1], q[0], q[3], q[2]];
            }
            let uv = [[a.s, 0.0], [b.s, 0.0], [b.s, 2.0], [a.s, 2.0]];
            quad1(m, q, uv, conc(1.0));
            if side > 0.0 && bridge && clear > deep + if wood { 0.05 } else { 0.4 } {
                let (qa, qb) = (add(a.p, mul(a.n, -half)), add(b.p, mul(b.n, -half)));
                quad1(m, [[qa[0], la, qa[1]], [qb[0], lb, qb[1]], [pb[0], lb, pb[1]], [pa[0], la, pa[1]]], uv, conc(2.0));
            }
            // 난간: 다른 길과 합쳐지는 곳은 비운다
            if clear > 0.7 && lod == 0 && half > 1.0 && !overlapped(t, ribs, me, mul(add(pa, pb), 0.5), (a.y + b.y) * 0.5) {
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
                let h = 0.95;
                let th = 0.28;
                let (ia, ib) = (add(a.p, mul(a.n, side * (half - th))), add(b.p, mul(b.n, side * (half - th))));
                let up = |p: V2, y: f32| [p[0], y, p[1]];
                let mut f = [up(ia, a.y), up(ib, b.y), up(ib, b.y + h), up(ia, a.y + h)];
                let mut k = [up(pa, a.y - 0.05), up(pb, b.y - 0.05), up(pb, b.y + h), up(pa, a.y + h)];
                let mut tp = [up(ia, a.y + h), up(ib, b.y + h), up(pb, b.y + h), up(pa, a.y + h)];
                if side < 0.0 { k = [k[1], k[0], k[3], k[2]] } else { f = [f[1], f[0], f[3], f[2]]; tp = [tp[1], tp[0], tp[3], tp[2]] }
                quad1(m, f, uv, conc(3.0));
                quad1(m, k, uv, conc(3.0));
                quad1(m, tp, uv, conc(3.0));
            }
        }
        // 교각
        if bridge && a.s >= next_pier {
            let gy = g(a.p);
            // 한강 위의 보행로는 큰 다리에 붙어 있어 기둥이 따로 없다
            if !wood && a.y - gy > 4.0 && !(e.k == 9 && gy < 1.0) && !covered(t, a.p, e) {
                let big = half > 6.0;
                let r = if e.k == 9 { 0.3 } else if big { 1.25 } else if half < 1.0 { 0.45 } else { 0.8 };
                let n = norm(a.n);
                let cy = a.y - 1.5 - 1.3;
                let off: &[f32] = if big { &[-0.55, 0.55] } else { &[0.0] };
                for f in off {
                    let c = add(a.p, mul(n, half * f));
                    m.tube([c[0], gy - 2.0, c[1]], [c[0], cy + 0.1, c[1]], r, r, if lod == 0 { 12 } else { 6 }, conc(4.0), false);
                }
                m.block2([a.p[0], cy, a.p[1]], n, (half * 0.92).max(r), r * 1.1, 1.35, conc(4.0), conc(4.0), true);
                sync(m);
            }
            next_pier = a.s + if half > 6.0 && g(a.p) < 1.0 { 50.0 } else { 34.0 };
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
    fn deck(&self, m: &mut MeshBuf, a: Rib, b: Rib, half: f32, lod: u8, joined: impl Fn(V2, f32) -> bool) {
        let c = |id: f32| mat(M_CONC, self.paint, id, 0);
        let at = |r: &Rib, x: f32, y: f32| [r.p[0] + r.n[0] * x, r.y + y, r.p[1] + r.n[1] * x];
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
            if joined(add(mul(add(a.p, b.p), 0.5), mul(a.n, side * half)), (a.y + b.y) * 0.5) {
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
/// 아래로 다른 땅 위 도로가 지나가면 교각을 세우지 않는다.
/// 숲속 오솔길은 위에서 보면 나무에 가려 보이지 않는다.
fn shaded(t: &TileData, e: &Edge) -> bool {
    let wood = |x: f32, z: f32| (t.cover_at(x, z) & 31 == 2) as usize;
    e.width < 6.0 && e.pts.iter().map(|p| wood(p[0] - 7.0, p[2]) + wood(p[0] + 7.0, p[2]) + wood(p[0], p[2] - 7.0) + wood(p[0], p[2] + 7.0)).sum::<usize>() * 2 > e.pts.len() * 4
}
fn covered(t: &TileData, p: V2, me: &Edge) -> bool {
    p[0] > 0.0 && p[1] > 0.0 && p[0] < TILE && p[1] < TILE && {
        let v = t.cover_at(p[0], p[1]);
        me.k != 9 && (v & 32 != 0 || v & 128 != 0)
    }
}
fn overlapped(t: &TileData, ribs: &[Option<Vec<Rib>>], me: usize, p: V2, y: f32) -> bool {
    t.edges.iter().zip(ribs).enumerate().any(|(j, (e, r))| {
        j != me && e.k < 8 && r.as_ref().is_some_and(|r| {
            let h = e.width * 0.5 + 0.2;
            r.windows(2).any(|s| {
                (s[0].p[0] - p[0]).abs() < h + 20.0 && (s[0].p[1] - p[1]).abs() < h + 20.0 && {
                    let (c, tt) = closest(s[0].p, s[1].p, p);
                    len(sub(c, p)) < h && (lerp(s[0].y, s[1].y, tt) - y).abs() < 1.5
                }
            })
        })
    })
}

pub const TUNNEL_H: f32 = 6.2;
fn tunnel(m: &mut MeshBuf, a: Rib, b: Rib, half: f32, i: usize) {
    let hw = half + 0.9;
    let prof = |k: usize| -> V2 {
        // 벽 + 아치
        let v = [[-1.0, 0.0], [-1.0, 0.55], [-0.72, 0.86], [0.0, 1.0], [0.72, 0.86], [1.0, 0.55], [1.0, 0.0]];
        [v[k][0] * hw, v[k][1] * TUNNEL_H]
    };
    let at = |r: &Rib, q: V2| [r.p[0] + r.n[0] * q[0], r.y - 0.1 + q[1], r.p[1] + r.n[1] * q[0]];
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

fn crossing(w: &World, o: V2, p: &Point, m: &mut MeshBuf) {
    let d = [p.ang.cos(), p.ang.sin()];
    let n = right(d);
    let half = p.par as f32 * 0.5;
    let c = [p.x, p.z];
    let k = (half / 2.0).ceil().max(1.0) as i32;
    let col = mat(M_CROSS, 0, half, 0);
    for i in 0..k * 2 {
        let (a, b) = ((i - k) as f32 / k as f32 * half, (i + 1 - k) as f32 / k as f32 * half);
        let q = |s: f32, l: f32| {
            let v = add(c, add(mul(n, s), mul(d, l)));
            [v[0], w.height(o[0] + v[0], o[1] + v[1]) + ROAD_LIFT + 0.055, v[1]]
        };
        quad1(m, [q(a, 2.2), q(a, -2.2), q(b, -2.2), q(b, 2.2)], [[a, 2.2], [a, -2.2], [b, -2.2], [b, 2.2]], col);
    }
}

fn sidewalk(w: &World, t: &TileData, o: V2, p: &Poly, m: &mut MeshBuf) {
    let y = |q: V2| w.height(o[0] + q[0], o[1] + q[1]) + WALK_LIFT;
    let rings: Vec<Vec<V2>> = p.rings.iter().enumerate().map(|(i, r)| {
        let mut r = densify(r, 7.0);
        if (area(&r) > 0.0) != (i == 0) {
            r.reverse();
        }
        r
    }).collect();
    m.polygon(&rings, y, mat(M_WALK, 0, 1.0, 0));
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
