//! 가로수, 숲, 가로등, 전봇대, 신호등, 버스 정류장 같은 거리 시설.
use crate::{data::*, mesh::*, roads::*, util::*};

#[derive(Default)]
pub struct PropMesh {
    /// 정점 색으로 칠하는 단단한 물체 (a=금속성).
    pub solid: MeshBuf,
    /// 잎 (uv=잎 판, 색 rgb=색조, a=난수).
    pub leaf: MeshBuf,
    /// 밤에 빛나는 등: 색 r=종류(0 가로등 0.25 빨강 0.5 노랑 0.75 초록 1 간판형) g=신호 위상 b=방향 묶음.
    pub glow: MeshBuf,
    /// 가로등 위치 (실제 조명용).
    pub lamps: Vec<V3>,
    /// 같은 모양을 되풀이해 세우는 것들
    pub inst: Vec<Inst>,
}
/// 되풀이해 세우는 물건 하나. 나무는 id=수종*VARIANTS+모양, 거리 시설은 TREES부터.
#[derive(Clone, Copy, Debug)]
pub struct Inst {
    pub id: u16,
    pub at: V3,
    /// 모델의 +x가 향하는 방향
    pub dir: V2,
    pub scale: f32,
    pub tag: u32,
}
pub const TREES: u16 = (crate::trees::KINDS * crate::trees::VARIANTS) as u16;
/// 거리 시설 모형의 이름 (models/street.bin). 차례가 곧 번호다.
pub const THINGS: [&str; 0] = [];
thread_local! {
    /// 숲에 빽빽이 심는 나무는 타일 메시에 합친다
    static WILD: Vec<MeshBuf> = (0..crate::trees::KINDS).flat_map(|k| (0..crate::trees::VARIANTS as u32).map(move |v| crate::trees::grow(k, v, 2))).collect();
}

const GREY: [f32; 4] = [0.42, 0.44, 0.45, 0.6];
const DARK: [f32; 4] = [0.07, 0.08, 0.09, 0.3];
const POLE: [f32; 4] = [0.50, 0.49, 0.46, 0.0];
const GREEN: [f32; 4] = [0.05, 0.30, 0.16, 0.2];

/// 신호 주기(초)와 교차로별 시작 시각. 교통 계산과 화면이 함께 쓴다.
pub const CYCLE: f32 = 64.0;
pub fn signal_phase(node: u32) -> f32 {
    // 위쪽 자리가 교차로 묶음 번호다: 한 교차로의 여러 점은 같은 신호로 움직인다
    ((node >> 6).wrapping_mul(2_654_435_761) >> 24) as f32 / 256.0
}
/// 0 빨강 1 노랑 2 초록
pub fn signal_state(node: u32, axis: u32, time: f64) -> u8 {
    let t = (time as f32 / CYCLE + signal_phase(node) + 0.5 * axis as f32).rem_euclid(1.0) * CYCLE;
    if t < 26.0 { 2 } else if t < 29.5 { 1 } else { 0 }
}

struct Ctx<'a> {
    w: &'a World,
    t: &'a TileData,
    o: V2,
}
impl Ctx<'_> {
    fn y(&self, p: V2) -> f32 {
        self.w.height(self.o[0] + p[0], self.o[1] + p[1])
    }
    fn inside(&self, p: V2) -> bool {
        p[0] >= 0.0 && p[1] >= 0.0 && p[0] < TILE && p[1] < TILE
    }
    fn cover(&self, p: V2) -> u8 {
        if self.inside(p) { self.t.cover_at(p[0], p[1]) } else { 255 }
    }
}

/// detail: 거리 시설까지, 아니면 나무만 성글게.
pub fn build(w: &World, t: &TileData, detail: bool) -> PropMesh {
    let mut m = PropMesh::default();
    let c = Ctx { w, t, o: t.origin() };
    let mut rng = Rng::new((t.tx as i64 * 7919 + t.tz as i64 * 104_729) as u64);
    greens(&c, &mut m, &mut rng, detail);
    streets(&c, &mut m, &mut rng, detail);
    for p in &t.points {
        let q = [p.x, p.z];
        if !c.inside(q) {
            continue;
        }
        match p.t {
            5 if c.cover(q) & (128 | 32) == 0 => tree(&c, &mut m, q, rng.range(6.0, 10.0), [0, 0, 1, 2, 0, 3][rng.below(6) as usize], &mut rng, detail),
            6 => pylon(&c, &mut m, q, p.ang),
            1 if detail => bus_stop(&c, &mut m, p, &mut rng),
            4 if detail && c.cover(q) & 160 == 0 => bikes(&c, &mut m, p),
            7 if detail && c.cover(q) & 160 == 0 => {
                let d = [p.ang.cos(), p.ang.sin()];
                let y = c.y(q) + 0.15;
                m.solid.block([q[0], y + 0.34, q[1]], d, 0.8, 0.22, 0.07, [0.36, 0.22, 0.12, 0.0]);
                for s in [-0.6, 0.6] {
                    m.solid.block([q[0] + d[0] * s, y - 0.2, q[1] + d[1] * s], d, 0.05, 0.2, 0.56, DARK);
                }
            }
            _ => {}
        }
    }
    m
}

fn greens(c: &Ctx, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    // 8 m 격자마다 지표 종류에 맞는 확률로 심는다
    let n = 64;
    for j in 0..n {
        for i in 0..n {
            let p = [(i as f32 + rng.f()) * 8.0, (j as f32 + rng.f()) * 8.0];
            let v = c.cover(p);
            let (a, h, r) = (rng.f(), rng.f(), rng.f());
            if v & (128 | 32) != 0 {
                continue;
            }
            let (prob, h0, h1, kind) = match v & 31 {
                2 => (0.62, 7.0, 13.0, if r < 0.45 { 3 } else { 0 }),
                1 => (0.13, 5.0, 10.0, if r < 0.25 { 3 } else if r < 0.5 { 1 } else { 0 }),
                7 => (0.15, 4.5, 9.0, if r < 0.4 { 3 } else { 0 }),
                17 => (0.03, 5.0, 8.0, 0),
                0 => (0.012, 4.0, 7.0, 0),
                _ => (0.0, 1.0, 1.0, 0),
            };
            if a < prob && clear(c, p, 2.5) && c.w.runway_at(c.o[0] + p[0], c.o[1] + p[1]).is_none() && !near_runway(c, p) {
                tree(c, m, p, lerp(h0, h1, h), kind, rng, detail);
            }
        }
    }
}
fn near_runway(c: &Ctx, p: V2) -> bool {
    let q = add(c.o, p);
    c.w.meta.runways.iter().any(|r| {
        let d = norm(sub(r.b, r.a));
        let (k, _) = closest(sub(r.a, mul(d, 220.0)), add(r.b, mul(d, 220.0)), q);
        len(sub(k, q)) < if r.w < 40.0 { 38.0 } else { 160.0 }
    })
}
fn clear(c: &Ctx, p: V2, r: f32) -> bool {
    [[r, 0.0], [-r, 0.0], [0.0, r], [0.0, -r]].iter().all(|d| {
        let q = add(p, *d);
        !c.inside(q) || c.cover(q) & (128 | 32) == 0
    })
}

/// kind 0 느티나무 1 벚나무 2 은행나무 3 소나무
fn tree(c: &Ctx, m: &mut PropMesh, p: V2, h: f32, kind: u8, rng: &mut Rng, detail: bool) {
    let wood = c.cover(p) & 31 == 2;
    let y = c.y(p);
    let scale = h / crate::trees::HEIGHT;
    let v = rng.below(crate::trees::VARIANTS as u32) as usize;
    let (yaw, seed) = (rng.f() * std::f32::consts::TAU, rng.f());
    let (sn, cs) = yaw.sin_cos();
    let id = kind as usize * crate::trees::VARIANTS + v;
    if detail && !wood {
        m.inst.push(Inst { id: id as u16, at: [p[0], y, p[1]], dir: [cs, sn], scale, tag: 1 + (seed * 254.0) as u32 });
    } else if detail {
        WILD.with(|w| {
            let (t, b) = (&w[id], m.leaf.pos.len() as u32);
            for i in 0..t.pos.len() {
                let (q, n, mut k) = (t.pos[i], t.nor[i], t.col[i]);
                // 숲 속 나무는 가로등 빛을 받지 않는다
                (k[0], k[3]) = (k[0] + 0.075, seed);
                m.leaf.v([p[0] + (q[0] * cs - q[2] * sn) * scale, y + q[1] * scale, p[1] + (q[0] * sn + q[2] * cs) * scale], [n[0] * cs - n[2] * sn, n[1], n[0] * sn + n[2] * cs], t.uv[i], k);
            }
            m.leaf.idx.extend(t.idx.iter().map(|i| i + b));
        });
    } else {
        let (u, r) = match kind { 3 => (0.5, 0.30), 2 => (0.25, 0.38), _ => (0.75, 0.42) };
        for k in 0..2 {
            let a = yaw + k as f32 * 1.57;
            let d = [a.cos(), a.sin()];
            let w = h * r * 1.15;
            let b = m.leaf.pos.len() as u32;
            for (s, yy, uu, vv, up) in [(-1.0, y - 0.1, u, 1.0, 0.1), (1.0, y - 0.1, u + 0.25, 1.0, 0.1), (1.0, y + h, u + 0.25, 0.5, 1.0), (-1.0, y + h, u, 0.5, 1.0)] {
                let nr = norm3([d[0] * s * 0.6, 0.35 + up * 0.8, d[1] * s * 0.6]);
                m.leaf.v([p[0] + d[0] * w * s, yy, p[1] + d[1] * w * s], nr, [uu, vv], [(kind as f32 + if wood { 0.65 } else { 0.35 }) / 4.0, 1.0, up, seed]);
            }
            m.leaf.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
}

fn streets(c: &Ctx, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    for e in &c.t.edges {
        if e.k > 7 || e.k == 0 {
            continue;
        }
        let rb = ribbon(c.w, c.o, e, 6.0);
        if rb.len() < 2 {
            continue;
        }
        let total = rb[rb.len() - 1].s;
        let at = |s: f32| -> (V2, V2, f32, bool, u8) {
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            let t = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            (add(a.p, mul(sub(b.p, a.p), t)), norm(sub(b.p, a.p)), lerp(a.y, b.y, t), a.on_ground && b.on_ground, a.vf | b.vf)
        };
        let half = e.width * 0.5;
        let kind = crate::trees::street_kind(c.w.name(e.name));
        let major = (1..=5).contains(&e.k) && half > 2.6;
        if major {
            let step = 8.0;
            let mut s = e.trim[0] + 6.0;
            while s < total - e.trim[1] - 5.0 {
                let (p, d, _, ground, _) = at(s);
                if ground && e.k > 1 {
                    for side in [-1.0f32, 1.0] {
                        if side < 0.0 && e.oneway() {
                            continue;
                        }
                        let q = add(p, mul(right(d), side * (half + 1.0)));
                        if c.inside(q) && c.cover(q) & 128 == 0 && c.cover(q) & 31 == 9 {
                            tree(c, m, q, if kind == 2 { rng.range(9.0, 13.0) } else { rng.range(7.0, 10.0) }, kind, rng, detail);
                        }
                    }
                }
                s += step;
            }
        }
        if !detail {
            continue;
        }
        if major {
            let step = 32.0;
            let mut s = step * 0.35;
            let mut alt = 1.0f32;
            while s < total {
                let (p, d, y, ground, vf) = at(s);
                let side = if e.oneway() { 1.0 } else { alt };
                let q = add(p, mul(right(d), side * (half + if ground { 0.7 } else { -0.15 })));
                let v = c.cover(q);
                if c.inside(q) && vf & 2 == 0 && (!ground || (v & (128 | 32) == 0) || half > 5.0 && v & 128 == 0) {
                    lamp(m, [q[0], if ground { c.y(q) } else { y }, q[1]], mul(right(d), -side), if e.k <= 3 { 9.5 } else { 7.0 });
                }
                alt = -alt;
                s += step;
            }
            for end in [0usize, 1] {
                if e.signal(end) && (!e.oneway() || end == 1) && total > 14.0 {
                    signal_post(c, m, e, end, &at, total);
                }
            }
        } else if e.k == 6 && total > 24.0 && !e.bridge() && !e.tunnel() {
            poles(c, m, e, &at, total, rng);
        }
    }
}

/// 멀리서 점으로만 보일 가로등 자리. 등급이 높을수록 성글게 고른다.
pub fn lamp_points(w: &World, t: &TileData, lod: u8) -> Vec<V3> {
    let step = if lod < 2 { 32.0 } else { 64.0 };
    let top = if lod < 2 { 5 } else { 4 };
    along(w, t, step, step * 0.35, |e| (1..=top).contains(&e.k) && e.width > 5.2, |e, i| {
        let side = if e.oneway() || i % 2 == 0 { 1.0 } else { -1.0 };
        (side * (e.width * 0.5 - 1.3), if e.k <= 3 { 9.7 } else { 7.2 })
    })
}
/// 유도로 양옆의 푸른 등.
pub fn taxi_points(w: &World, t: &TileData, step: f32) -> Vec<V3> {
    let mut v = along(w, t, step, 0.0, |e| e.k == 10, |e, _| (e.width * 0.5 + 0.6, 0.35));
    v.extend(along(w, t, step, 0.0, |e| e.k == 10, |e, _| (-e.width * 0.5 - 0.6, 0.35)));
    // 활주로나 다른 유도로 위에는 두지 않는다
    v.retain(|p| w.runway_at(t.origin()[0] + p[0], t.origin()[1] + p[2]).is_none() && [(0.0, 3.0), (3.0, 0.0), (0.0, -3.0), (-3.0, 0.0)].iter().filter(|q| t.cover_at((p[0] + q.0).clamp(0.0, 511.9), (p[2] + q.1).clamp(0.0, 511.9)) & 32 != 0).count() < 3);
    v
}
fn along(w: &World, t: &TileData, step: f32, first: f32, pick: impl Fn(&Edge) -> bool, side: impl Fn(&Edge, usize) -> (f32, f32)) -> Vec<V3> {
    let c = Ctx { w, t, o: t.origin() };
    let mut out = vec![];
    for e in t.edges.iter().filter(|e| pick(e)) {
        let rb = ribbon(w, c.o, e, 12.0);
        let (mut s, mut i, mut k) = (first, 1, 0);
        while i < rb.len() {
            let (a, b) = (rb[i - 1], rb[i]);
            if s > b.s {
                i += 1;
                continue;
            }
            let u = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            let (off, up) = side(e, k);
            let q = add(add(a.p, mul(sub(b.p, a.p), u)), mul(right(norm(sub(b.p, a.p))), off));
            if c.inside(q) && (a.vf | b.vf) & 2 == 0 {
                out.push([q[0], lerp(a.y, b.y, u) + up, q[1]]);
            }
            s += step;
            k += 1;
        }
    }
    out
}
fn lamp(m: &mut PropMesh, p: V3, inward: V2, h: f32) {
    let t = [p[0], p[1] + h, p[2]];
    m.solid.tube([p[0], p[1] - 0.4, p[2]], t, 0.09, 0.055, 6, GREY, false);
    let e = [t[0] + inward[0] * 2.0, t[1] + 0.35, t[2] + inward[1] * 2.0];
    m.solid.tube(t, e, 0.05, 0.04, 5, GREY, false);
    let d = inward;
    m.solid.block([e[0], e[1] + 0.03, e[2]], d, 0.42, 0.14, 0.09, GREY);
    let r = right(d);
    let q = |a: f32, b: f32| [e[0] + d[0] * a + r[0] * b, e[1] + 0.02, e[2] + d[1] * a + r[1] * b];
    m.glow.quad([q(-0.36, -0.1), q(0.36, -0.1), q(0.36, 0.1), q(-0.36, 0.1)], [[0.0; 2]; 4], [0.0, 0.0, 0.0, 1.0]);
    m.lamps.push([e[0], e[1] - 0.1, e[2]]);
}

type At<'a> = dyn Fn(f32) -> (V2, V2, f32, bool, u8) + 'a;

fn signal_post(c: &Ctx, m: &mut PropMesh, e: &Edge, end: usize, at: &At, total: f32) {
    // 정지선 옆에 기둥을 세우고 차로 위로 팔을 뻗는다 (진행 방향 오른쪽)
    let s = if end == 1 { total - e.trim[1] + 0.5 } else { e.trim[0] - 0.5 };
    let (p, d, y, ground, vf) = at(s.clamp(0.5, total - 0.5));
    if vf & 2 != 0 {
        return;
    }
    let d = if end == 1 { d } else { mul(d, -1.0) };
    let half = e.width * 0.5;
    let r = right(d);
    let q = add(p, mul(r, half + 0.6));
    if !c.inside(q) || c.cover(q) & 128 != 0 {
        return;
    }
    let y = if ground { c.y(q) } else { y };
    let top = [q[0], y + 6.0, q[1]];
    m.solid.tube([q[0], y - 0.4, q[1]], top, 0.13, 0.1, 7, GREY, false);
    let reach = (if e.oneway() { half * 1.1 } else { half * 0.62 }).clamp(2.0, 8.5);
    let tip = [q[0] - r[0] * reach, y + 6.25, q[1] - r[1] * reach];
    m.solid.tube(top, tip, 0.08, 0.05, 6, GREY, false);
    let node = if end == 1 { e.b } else { e.a };
    let ph = signal_phase(node);
    let ax = e.axis(end) as f32;
    let hx = 0.62;
    let hc = [tip[0], tip[1] - 0.2, tip[2]];
    m.solid.block2(hc, r, hx, 0.12, 0.42, DARK, DARK, true);
    // 운전자를 마주 보는 면: 왼쪽부터 빨강, 노랑, 초록
    for (i, u) in [(0, -0.4), (1, 0.0), (2, 0.4)] {
        let k = [hc[0] + r[0] * u - d[0] * 0.13, hc[1] + 0.21, hc[2] + r[1] * u - d[1] * 0.13];
        disc(&mut m.glow, k, r, 0.145, [0.25 + 0.25 * i as f32, ph, ax, 1.0]);
    }
}
fn disc(m: &mut MeshBuf, c: V3, r: V2, rad: f32, col: [f32; 4]) {
    // r=보는 사람의 오른쪽
    let n = [-r[1], 0.0, r[0]];
    let b = m.v(c, n, [0.0; 2], col);
    for i in 0..=10 {
        let (s, k) = (i as f32 / 10.0 * std::f32::consts::TAU).sin_cos();
        m.v([c[0] + r[0] * k * rad, c[1] + s * rad, c[2] + r[1] * k * rad], n, [k, s], col);
    }
    for i in 0..10 {
        m.idx.extend([b, b + 1 + i, b + 2 + i]);
    }
}

/// 골목 전봇대와 늘어진 전선.
fn poles(c: &Ctx, m: &mut PropMesh, e: &Edge, at: &At, total: f32, rng: &mut Rng) {
    let side = if e.a % 2 == 0 { 1.0 } else { -1.0 };
    let n = (total / 34.0).floor().max(1.0) as i32;
    let mut prev: Option<(V3, V2)> = None;
    for i in 0..=n {
        let s = (total / n as f32 * i as f32).clamp(4.0, total - 4.0);
        let (p, d, _, ground, _) = at(s);
        let r = right(d);
        let mut q = add(p, mul(r, side * (e.width * 0.5 - 0.25)));
        if !ground || !c.inside(q) || c.cover(q) & 128 != 0 {
            q = add(p, mul(r, side * (e.width * 0.5 - 0.9)));
            if !ground || !c.inside(q) || c.cover(q) & 128 != 0 {
                prev = None;
                continue;
            }
        }
        let y = c.y(q);
        let top = [q[0], y + 10.5, q[1]];
        m.solid.tube([q[0], y - 0.4, q[1]], top, 0.17, 0.11, 7, POLE, true);
        for (h, w) in [(9.9, 0.85), (9.1, 0.65)] {
            m.solid.block([q[0], y + h, q[1]], r, w, 0.05, 0.09, GREY);
        }
        if rng.chance(0.4) {
            m.solid.tube([q[0] + r[0] * 0.38, y + 7.6, q[1] + r[1] * 0.38], [q[0] + r[0] * 0.38, y + 8.6, q[1] + r[1] * 0.38], 0.24, 0.24, 9, [0.55, 0.56, 0.55, 0.3], true);
        }
        if i % 2 == 0 {
            let inw = mul(r, -side);
            let h = [q[0] + inw[0] * 0.9, y + 5.6, q[1] + inw[1] * 0.9];
            m.solid.tube([q[0], y + 5.4, q[1]], h, 0.03, 0.03, 4, GREY, false);
            m.solid.block([h[0], h[1], h[2]], inw, 0.2, 0.1, 0.08, GREY);
            let k = right(inw);
            let g = |a: f32, b: f32| [h[0] + inw[0] * a + k[0] * b, h[1] - 0.01, h[2] + inw[1] * a + k[1] * b];
            m.glow.quad([g(-0.18, -0.08), g(0.18, -0.08), g(0.18, 0.08), g(-0.18, 0.08)], [[0.0; 2]; 4], [0.0, 0.0, 0.0, 1.0]);
            m.lamps.push([h[0], h[1] - 0.1, h[2]]);
        }
        if let Some((pt, pr)) = prev {
            for (off, h, sag) in [(-0.75, -0.5, 0.7), (0.0, -0.5, 0.8), (0.75, -0.5, 0.75), (-0.5, -1.3, 0.9), (0.4, -1.35, 1.1), (0.1, -3.2, 0.9)] {
                let a = [pt[0] + pr[0] * off, pt[1] + h, pt[2] + pr[1] * off];
                let b = [top[0] + r[0] * off, top[1] + h, top[2] + r[1] * off];
                wire(&mut m.solid, a, b, sag, if h < -3.0 { 0.035 } else { 0.014 });
            }
        }
        prev = Some((top, r));
    }
}
fn wire(m: &mut MeshBuf, a: V3, b: V3, sag: f32, r: f32) {
    let k = 5;
    let at = |t: f32| [lerp(a[0], b[0], t), lerp(a[1], b[1], t) - sag * 4.0 * t * (1.0 - t), lerp(a[2], b[2], t)];
    for i in 0..k {
        m.tube(at(i as f32 / k as f32), at((i + 1) as f32 / k as f32), r, r, 3, [0.03, 0.03, 0.03, 0.0], false);
    }
}

fn pylon(c: &Ctx, m: &mut PropMesh, p: V2, ang: f32) {
    let y = c.y(p);
    let d = [ang.cos(), ang.sin()];
    let r = right(d);
    let h = 42.0;
    let q = |a: f32, b: f32, y1: f32| [p[0] + d[0] * a + r[0] * b, y + y1, p[1] + d[1] * a + r[1] * b];
    for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
        m.solid.tube(q(a * 3.2, b * 3.2, -1.0), q(a * 0.7, b * 0.7, h * 0.72), 0.14, 0.1, 4, GREY, false);
        m.solid.tube(q(a * 0.7, b * 0.7, h * 0.72), q(0.0, 0.0, h), 0.1, 0.06, 4, GREY, false);
        for k in 0..5 {
            let (t0, t1) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            let w = |t: f32| lerp(3.2, 0.7, t);
            let (a2, b2) = (-b, a);
            m.solid.tube(q(a * w(t0), b * w(t0), t0 * h * 0.72), q(a2 * w(t1), b2 * w(t1), t1 * h * 0.72), 0.05, 0.05, 3, GREY, false);
        }
    }
    for k in 0..3 {
        let hh = h * (0.7 + 0.1 * k as f32);
        m.solid.tube(q(0.0, -5.5 + k as f32, hh), q(0.0, 5.5 - k as f32, hh), 0.12, 0.12, 4, GREY, false);
    }
}

fn bus_stop(c: &Ctx, m: &mut PropMesh, p: &Point, rng: &mut Rng) {
    let d = [p.ang.cos(), p.ang.sin()];
    // 도로 바깥쪽을 찾는다
    let mut q = [p.x, p.z];
    let r = right(d);
    let mut out = r;
    for s in [1.0f32, -1.0] {
        if c.cover(add(q, mul(r, s * 5.0))) & 32 != 0 {
            out = mul(r, -s);
        }
    }
    for _ in 0..6 {
        if c.cover(q) & 32 != 0 {
            q = add(q, mul(out, 1.0));
        }
    }
    if !c.inside(q) || c.cover(q) & 160 != 0 {
        return;
    }
    let y = c.y(q) + 0.15;
    let a = add(q, mul(d, -2.2));
    m.solid.tube([a[0], y - 0.3, a[1]], [a[0], y + 2.7, a[1]], 0.04, 0.04, 6, GREY, true);
    m.solid.block2([a[0], y + 2.1, a[1]], d, 0.28, 0.03, 0.55, [0.02, 0.16, 0.5, 0.0], GREY, true);
    if rng.chance(0.75) {
        for s in [-1.6f32, 1.6] {
            let b = add(add(q, mul(d, s)), mul(out, 0.7));
            m.solid.tube([b[0], y - 0.3, b[1]], [b[0], y + 2.5, b[1]], 0.05, 0.05, 6, GREY, false);
        }
        let b = add(q, mul(out, 0.25));
        m.solid.block2([b[0], y + 2.5, b[1]], d, 2.0, 0.75, 0.09, GREY, [0.2, 0.22, 0.25, 0.3], true);
        let k = add(q, mul(out, 0.78));
        m.solid.block([k[0], y + 0.5, k[1]], d, 1.6, 0.015, 1.6, [0.30, 0.38, 0.42, 0.9]);
        let s = add(q, mul(out, 0.45));
        m.solid.block([s[0], y + 0.38, s[1]], d, 1.2, 0.18, 0.06, [0.42, 0.28, 0.16, 0.0]);
    }
}

/// 공공자전거 거치대 (가상 브랜드, 흰색·초록).
fn bikes(c: &Ctx, m: &mut PropMesh, p: &Point) {
    let d = [p.ang.cos(), p.ang.sin()];
    let r = right(d);
    for i in 0..6 {
        let q = add([p.x, p.z], mul(d, (i as f32 - 2.5) * 0.75));
        if !c.inside(q) || c.cover(q) & 160 != 0 {
            continue;
        }
        let y = c.y(q) + 0.16;
        let at = |a: f32, h: f32| [q[0] + r[0] * a, y + h, q[1] + r[1] * a];
        for a in [-0.52, 0.52] {
            for k in 0..10 {
                let f = |k: i32| (k as f32 / 10.0 * std::f32::consts::TAU).sin_cos();
                let (s0, c0) = f(k);
                let (s1, c1) = f(k + 1);
                m.solid.tube(at(a + c0 * 0.31, 0.33 + s0 * 0.31), at(a + c1 * 0.31, 0.33 + s1 * 0.31), 0.022, 0.022, 3, DARK, false);
            }
        }
        let w = [0.8, 0.82, 0.8, 0.1];
        m.solid.tube(at(-0.52, 0.33), at(-0.12, 0.35), 0.022, 0.022, 4, w, false);
        m.solid.tube(at(-0.12, 0.35), at(0.4, 0.75), 0.03, 0.03, 4, GREEN, false);
        m.solid.tube(at(-0.12, 0.35), at(-0.25, 0.92), 0.022, 0.022, 4, w, false);
        m.solid.tube(at(0.52, 0.33), at(0.38, 1.02), 0.022, 0.022, 4, w, false);
        m.solid.block(at(-0.26, 0.92), r, 0.13, 0.07, 0.05, DARK);
        m.solid.block(at(0.5, 0.78), r, 0.14, 0.14, 0.2, GREEN);
        m.solid.block(at(0.95, 0.0), r, 0.06, 0.12, 0.75, GREEN);
    }
}
