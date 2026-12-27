//! 건물 메시. 창문과 재질은 셰이더가 그리고, 여기서는 형태와 속성만 만든다.
//!
//! 정점 색: r=(종류*8+부위)/255, g=난수, b=높이/2/255, a=벽 길이*2/255. uv=(벽 중심에서 옆으로 m, 바닥에서 위로 m)
use crate::{data::*, mesh::*, signs::{self, Face, Ink}, util::*};

pub const WALL: u8 = 0;
pub const SHOP: u8 = 1;
pub const BLANK: u8 = 2;
pub const ROOF: u8 = 3;
pub const PLANT: u8 = 4;
pub const METAL: u8 = 5;
pub const TANK_Y: u8 = 6;
pub const TANK_B: u8 = 7;

/// 재질 번호 (종류) — 셰이더와 맞춘다.
pub const K_TILE: u8 = 9;
pub const K_NEON: u8 = 13;
/// 에어컨 실외기
pub const K_AC: u8 = 21;

pub fn code(kind: u8, part: u8, seed: u8, h: f32, l: f32) -> [f32; 4] {
    [(kind * 8 + part) as f32 / 255.0, seed as f32 / 255.0, (h / 2.0).clamp(0.0, 255.0) / 255.0, (l * 2.0).clamp(0.0, 255.0) / 255.0]
}

#[derive(Default)]
pub struct CityMesh {
    pub walls: MeshBuf,
    /// 바탕이 있는 간판
    pub signs: MeshBuf,
    /// 벽에 바로 붙은 글자
    pub letters: MeshBuf,
}

/// 외벽 양식표에서 간판 자리를 정할 때 쓰는 값. 셰이더(facade.wesl)의 층 나누기와 같은 식.
struct Layout {
    /// 1층 높이, 층 높이, 층 수
    gf: f32,
    fh: f32,
    floors: f32,
    gtype: u8,
    y0: f32,
    y1: f32,
}
fn layout(w: &World, style: u8, h: f32, shop: bool) -> Layout {
    let r = &w.looks.rows[style as usize];
    // 주택 양식이어도 가게가 든 앞면은 1층을 유리 가게로 쓴다
    let swap = shop && r[36] < 0.5;
    let (fh, gf, top) = (r[0], if swap { 3.4 } else { r[1] }.min(h - 0.25), r[34].min(h * 0.2));
    let up = h - top - gf;
    let mut n = (up / fh + 0.5).floor();
    if gf <= 0.0 {
        n = n.max(1.0);
    }
    Layout { gf, fh: (up / n.max(1.0)).max(1.8), floors: n, gtype: if swap { 1 } else { r[36] as u8 }, y0: r[5], y1: r[6] }
}

struct Wall {
    /// 바깥에서 볼 때 왼쪽/오른쪽 끝.
    l: V2,
    r: V2,
    out: V2,
    len: f32,
    /// 벽 메시에서 이 벽의 첫 꼭짓점. 가게 앞면만 쓴다
    at: usize,
}
fn walls(p: &[V2]) -> impl Iterator<Item = Wall> + '_ {
    (0..p.len()).filter_map(move |i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let d = sub(b, a);
        let l = len(d);
        if l < 0.08 {
            return None;
        }
        Some(Wall { l: b, r: a, out: [d[1] / l, -d[0] / l], len: l, at: 0 })
    })
}

pub fn build(w: &World, t: &TileData, detail: bool) -> CityMesh {
    let mut m = CityMesh { walls: MeshBuf { exact: true, ..Default::default() }, ..Default::default() };
    for b in &t.buildings {
        building(w, t, b, detail, &mut m);
        m.walls.uv1.resize(m.walls.pos.len(), [0.0; 2]);
    }
    crate::walls::build(w, t, detail, &mut m.walls);
    crate::hero::build(t, &mut m);
    crate::brook::stone(w, t, detail, &mut m.walls);
    m.walls.uv1.resize(m.walls.pos.len(), [0.0; 2]);
    m
}

/// 아주 먼 타일: 눈에 띄는 건물만 네 면짜리 상자로.
pub fn build_far(t: &TileData, min_h: f32) -> MeshBuf {
    let mut m = MeshBuf { exact: true, ..Default::default() };
    for b in &t.buildings {
        if b.height < min_h || b.kind == 12 {
            continue;
        }
        let (c, d, hx, hz) = obb(&b.pts);
        let col = code(b.kind, WALL, b.seed, b.height, hx * 2.0);
        m.block2([c[0], b.base, c[1]], d, hx, hz, b.height, col, code(b.kind, ROOF, b.seed, b.height, 0.0), false);
        let n = m.pos.len();
        m.uv1.resize(n - 12, [pack(b.style, hx * 2.0), b.height]);
        m.uv1.resize(n - 4, [pack(b.style, hz * 2.0), b.height]);
        m.uv1.resize(n, [0.0; 2]);
    }
    m
}

/// 양식 번호와 벽 길이를 수 하나에 싣는다.
pub fn pack(style: u8, len: f32) -> f32 {
    style as f32 + (len / 1024.0).min(0.99)
}

fn building(world: &World, t: &TileData, b: &Building, detail: bool, m: &mut CityMesh) {
    let mut rng = Rng::new((b.pts[0][0] * 32.0) as u64 ^ ((b.pts[0][1] * 32.0) as u64) << 20 ^ (b.seed as u64) << 40 ^ ((t.tx + 500) as u64) << 48);
    let w = &mut m.walls;
    let (c, d, hx, hz) = obb(&b.pts);
    let fill = area(&b.pts).abs() / (4.0 * hx * hz).max(1.0);
    let top = b.base + b.height;
    let y0 = if b.lift > 0.1 { b.base + b.lift } else { b.low - 1.2 };
    let canopy = b.kind == 12;
    if b.kind == 9 {
        if b.hero {
            return; // hero.rs가 따로 세운다
        }
        for q in walls(&b.pts) {
            wall_quad(w, &q, y0, top + 0.06, b.base, code(crate::hanok::K_HAN, 0, b.seed, b.height * 20.0, q.len));
        }
        return crate::hanok::build(w, b, detail);
    }
    // 경사 지붕 주택
    let pitched = (b.kind == 2 && fill > 0.8 && hx < 9.0 && b.seed % 5 < 2) || (b.kind == 11 && fill > 0.7);
    let eave = if pitched { (hz * 0.5).clamp(0.8, 5.0) } else { 0.0 };
    let wall_top = if pitched { (top - eave * 0.5).max(b.base + 2.2) } else { top };
    let parapet = if detail && !pitched && !canopy && b.lift < 0.1 && b.height > 3.5 { if b.kind == 3 || b.kind == 10 { 1.2 } else { 0.9 } } else { 0.0 };
    let slab = (b.kind == 3 || b.kind == 10) && hx > hz * 1.55;
    if canopy {
        for q in walls(&b.pts) {
            let col = code(12, METAL, b.seed, b.height, q.len);
            wall_quad(w, &q, top - 0.5, top, b.base, col);
        }
        w.polygon(std::slice::from_ref(&b.pts), |_| top, code(12, ROOF, b.seed, b.height, 0.0));
        for p in b.pts.iter().step_by((b.pts.len() / 8).max(1)) {
            let q = [lerp(p[0], c[0], 0.06), lerp(p[1], c[1], 0.06)];
            w.block([q[0], b.base - 0.5, q[1]], d, 0.18, 0.18, b.height, code(12, METAL, b.seed, 3.0, 0.3));
        }
        return;
    }
    // 낮고 넓은 유리 건물은 전시장이나 터미널이라 가게 간판을 달지 않는다
    let hall = b.kind == 4 && b.floors <= 5 && hx * hz * 4.0 > 1300.0 && !b.hero;
    let lay = layout(world, b.style, b.height, false);
    let front = layout(world, b.style, b.height, true);
    // 교보생명은 좁은 끝면만 푸른 유리다
    let kyobo = ["kyobo", "kyobo_end"].map(|n| world.looks.names.get(n).copied().unwrap_or(0));
    let mut fronts: Vec<Wall> = vec![];
    let mut backs: Vec<Wall> = vec![];
    let mut ends: Vec<Wall> = vec![];
    let shop_kind = matches!(b.kind, 0 | 4 | 5 | 10) && !hall || b.hero || !b.shops.is_empty() && !matches!(b.kind, 3 | 9);
    for mut q in walls(&b.pts) {
        let along = dot(norm(sub(q.r, q.l)), d).abs();
        let part = if slab && along < 0.5 && q.len > 4.0 {
            BLANK
        } else if shop_kind && detail && q.len > 3.0 && b.lift < 0.1 && {
            let mid = mul(add(q.l, q.r), 0.5);
            [2.0f32, 4.0, 7.0].iter().any(|k| {
                let p = add(mid, mul(q.out, *k));
                let v = t.cover_at(p[0], p[1]);
                v & 128 == 0 && (v & 32 != 0 || v & 31 == 9 || v & 31 == 6)
            })
        } {
            SHOP
        } else {
            WALL
        };
        let style = if b.hero && b.style == kyobo[0] && q.len < 42.0 { kyobo[1] } else { b.style };
        let mut col = code(b.kind, part, b.seed, b.height, q.len);
        if part == SHOP && style > 0 {
            (col[2], col[3]) = (0.0, 0.0);
        }
        w.uv1.resize(w.pos.len(), [0.0; 2]);
        q.at = w.pos.len();
        let bays = if part == SHOP { bays(q.len) } else { 1 };
        for i in (0..bays).step_by(4) {
            // 가게 앞면은 네 칸씩 나눈다: 칸마다 어떤 가게인지 색 두 바이트에 싣기 위해서다
            let (a, z) = (i as f32 / bays as f32, (i + 4).min(bays) as f32 / bays as f32);
            wall_part(w, &q, y0, wall_top + parapet, b.base, col, a, z);
        }
        w.uv1.resize(w.pos.len(), [pack(style, q.len), wall_top - b.base]);
        if parapet > 0.0 {
            // 난간 안쪽 면
            let i = mul(q.out, -0.02);
            let (l, r) = (add(q.l, i), add(q.r, i));
            let c4 = code(b.kind, PLANT, b.seed, b.height, q.len);
            w.quad([[r[0], top, r[1]], [l[0], top, l[1]], [l[0], top + parapet, l[1]], [r[0], top + parapet, r[1]]], [[0.0, 0.0], [q.len, 0.0], [q.len, parapet], [0.0, parapet]], c4);
        }
        if detail && part == BLANK && b.label > 0 && b.height > 15.0 && q.len > 6.0 {
            number(&mut m.letters, world, b, &q, top);
        }
        if part == SHOP {
            fronts.push(q);
        } else if b.hero && q.len > 12.0 {
            ends.push(q);
        } else if part == WALL && q.len > 2.6 && b.lift < 0.1 {
            backs.push(q);
        }
    }
    fronts.sort_by(|a, b| b.len.total_cmp(&a.len));
    if detail {
        for (at, bay, trade) in shop_signs(&mut m.signs, world, b, &front, &fronts, &mut rng) {
            let v = at + bay / 4 * 4;
            if w.uv1[v][0] >= 1.0 {
                for c in &mut w.col[v..v + 4] {
                    let k = 2 + bay % 4 / 2;
                    c[k] += (trade as u32 * [1, 16][bay % 2]) as f32 / 255.0;
                }
            }
        }
        if matches!(b.kind, 0 | 1 | 2) && !b.hero {
            clutter(w, b, &lay, &backs, &mut rng);
        }
    }
    marks(&mut m.letters, world, b, &lay, &fronts, &ends, top, detail);
    if pitched {
        roof_pitched(w, b, c, d, hx, hz, wall_top, eave);
    } else {
        w.polygon(std::slice::from_ref(&b.pts), |_| top, code(b.kind, ROOF, b.seed, b.height, 0.0));
        if detail && b.lift < 0.1 {
            roof_props(w, b, c, d, hx, hz, top, slab, fill, &mut rng);
        }
    }
    if b.kind == 8 && detail {
        steeple(w, b, c, d, hx, hz, top);
    }
}

/// 1층 점포 칸 수. facade.wesl과 같은 식.
fn bays(len: f32) -> usize {
    (len / 4.6).round().max(1.0) as usize
}
fn wall_quad(w: &mut MeshBuf, q: &Wall, y0: f32, y1: f32, base: f32, col: [f32; 4]) {
    wall_part(w, q, y0, y1, base, col, 0.0, 1.0);
}
/// 벽의 왼쪽에서 a~z(0~1) 토막.
#[allow(clippy::too_many_arguments)]
fn wall_part(w: &mut MeshBuf, q: &Wall, y0: f32, y1: f32, base: f32, col: [f32; 4], a: f32, z: f32) {
    let (l, r) = (add(q.l, mul(sub(q.r, q.l), a)), if z >= 1.0 { q.r } else { add(q.l, mul(sub(q.r, q.l), z)) });
    let (a, z) = ((a - 0.5) * q.len, (z - 0.5) * q.len);
    w.quad_n(
        [[l[0], y0, l[1]], [r[0], y0, r[1]], [r[0], y1, r[1]], [l[0], y1, l[1]]],
        [[q.out[0], 0.0, q.out[1]]; 4],
        [[a, y0 - base], [z, y0 - base], [z, y1 - base], [a, y1 - base]],
        col,
    );
}

fn roof_pitched(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32, rise: f32) {
    let over = if b.kind == 11 { 0.05 } else { 0.4 };
    let (hx, hz) = (hx + over, hz + over);
    let n = right(d);
    let col = code(if b.kind == 11 { 11 } else { K_TILE }, ROOF, b.seed, b.height, 40.0);
    let p = |a: f32, s: f32, y: f32| [c[0] + d[0] * a + n[0] * s, y, c[1] + d[1] * a + n[1] * s];
    let ridge = hx - 0.3;
    for side in [1.0f32, -1.0] {
        let (y0, y1, s1) = (y - over * 0.25 + rise, y - over * 0.25, hz * side);
        let q = if side > 0.0 { [p(-hx, s1, y1), p(hx, s1, y1), p(ridge, 0.0, y0), p(-ridge, 0.0, y0)] } else { [p(hx, s1, y1), p(-hx, s1, y1), p(-ridge, 0.0, y0), p(ridge, 0.0, y0)] };
        w.quad(q, [[-hx, hz], [hx, hz], [ridge, 0.0], [-ridge, 0.0]], col);
    }
    // 박공벽
    let g = code(b.kind, BLANK, b.seed, b.height, hz * 2.0);
    for e in [1.0f32, -1.0] {
        let a = (hx - over) * e;
        let base = w.pos.len() as u32;
        let nn = [d[0] * e, 0.0, d[1] * e];
        let (l, r) = (p(a, -(hz - over) * e, y), p(a, (hz - over) * e, y));
        let tp = p(a, 0.0, y + rise * 0.96);
        for (q, u) in [(r, hz - over), (l, over - hz), (tp, 0.0)] {
            w.v(q, nn, [u, q[1] - b.base], g);
        }
        w.idx.extend([base, base + 1, base + 2]);
    }
}

#[allow(clippy::too_many_arguments)]
fn roof_props(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32, slab: bool, fill: f32, rng: &mut Rng) {
    if hx * hz < 9.0 || fill < 0.35 || b.height < 5.5 {
        return;
    }
    let n = right(d);
    let at = |a: f32, s: f32| [c[0] + d[0] * a + n[0] * s, y - 0.02, c[1] + d[1] * a + n[1] * s];
    let ok = |a: f32, s: f32| inside(&b.pts, [c[0] + d[0] * a + n[0] * s, c[1] + d[1] * a + n[1] * s]);
    let plant = |k: f32| code(b.kind, PLANT, b.seed, 3.0, k);
    let metal = |k: f32| code(b.kind, METAL, b.seed, 1.0, k);
    if matches!(b.kind, 4 | 5 | 7 | 0) && b.height > 24.0 && hx > 8.0 && hz > 6.5 {
        // 두 단으로 물러난 기계실과 냉각탑
        let (px, pz) = (hx * rng.range(0.36, 0.52), hz * rng.range(0.34, 0.46));
        if [(px, pz), (-px, pz), (px, -pz), (-px, -pz)].iter().all(|q| ok(q.0, q.1)) {
            w.block2(at(0.0, 0.0), d, px, pz, 4.6, plant(px * 2.0), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            let u = [at(0.0, 0.0)[0], y + 4.5, at(0.0, 0.0)[2]];
            w.block2(u, d, px * 0.5, pz * 0.6, 2.6, plant(px), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            w.tube([u[0], y + 7.0, u[2]], [u[0], y + 14.0, u[2]], 0.09, 0.03, 5, metal(0.1), false);
        }
        let n_ = ((hx * 1.4 / 4.2) as i32).clamp(2, 7);
        for i in 0..n_ {
            let (a, s) = (((i as f32 + 0.5) / n_ as f32 * 2.0 - 1.0) * hx * 0.72, hz * 0.74);
            if ok(a, s + 1.5) && ok(a, s - 1.5) {
                w.block2(at(a, s), d, 1.55, 1.35, 2.3, metal(1.0), metal(1.0), false);
                let p = at(a, s);
                w.tube([p[0], y + 2.3, p[2]], [p[0], y + 2.9, p[2]], 1.05, 1.15, 14, metal(1.0), false);
                w.tube([p[0], y + 2.45, p[2]], [p[0], y + 2.5, p[2]], 1.02, 1.02, 14, code(b.kind, METAL, b.seed, 1.0, 0.0), true);
            }
        }
        // 굵은 배관과 창 닦는 곤돌라
        for k in [0.0f32, 0.55] {
            let (p, q) = (at(-hx * 0.7, hz * 0.55 - k), at(hx * 0.7, hz * 0.55 - k));
            if ok(-hx * 0.7, hz * 0.55 - k) && ok(hx * 0.7, hz * 0.55 - k) {
                w.tube([p[0], y + 0.5, p[2]], [q[0], y + 0.5, q[2]], 0.2, 0.2, 8, metal(1.0), true);
            }
        }
        if b.height > 60.0 && ok(hx * 0.62, -hz * 0.72) {
            w.block2(at(hx * 0.62, -hz * 0.72), d, 1.6, 0.9, 2.2, metal(1.0), metal(1.0), false);
            let (p, q) = (at(hx * 0.62, -hz * 0.72), at(hx * 0.62, -hz * 0.72 - 4.0));
            w.tube([p[0], y + 2.6, p[2]], [q[0], y + 5.2, q[2]], 0.22, 0.14, 6, metal(1.0), true);
        }
        return;
    }
    match b.kind {
        3 | 10 => {
            // 계단실·승강기 옥탑
            let cores = if slab { ((hx * 2.0 / 26.0).round() as i32).max(1) } else { 1 };
            for i in 0..cores {
                let a = ((i as f32 + 0.5) / cores as f32 * 2.0 - 1.0) * hx;
                if ok(a, 0.0) {
                    w.block2(at(a, hz * 0.05), d, 3.4, (hz * 0.55).min(3.6), if b.kind == 10 { 6.5 } else { 4.6 }, plant(6.8), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
                    w.tube([at(a, 0.0)[0], y + 4.0, at(a, 0.0)[2]], [at(a, 0.0)[0], y + 9.5, at(a, 0.0)[2]], 0.06, 0.03, 4, code(b.kind, METAL, b.seed, 1.0, 0.1), false);
                }
            }
        }
        0 | 1 | 2 | 5 | 7 => {
            let a = rng.range(-0.45, 0.45) * hx;
            let s = rng.range(-0.3, 0.3) * hz;
            if ok(a, s) && hx > 3.2 && hz > 2.6 {
                w.block2(at(a, s), d, 2.1f32.min(hx * 0.45), 1.7f32.min(hz * 0.5), 2.7, plant(4.0), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            }
            // 물탱크
            if b.kind != 7 && rng.chance(0.6) {
                let (a2, s2) = (rng.range(-0.6, 0.6) * hx, rng.range(-0.55, 0.55) * hz);
                if ok(a2, s2) && (a2 - a).abs() > 3.0 {
                    let p = at(a2, s2);
                    let k = if rng.chance(0.62) { TANK_Y } else { TANK_B };
                    w.tube(p, [p[0], p[1] + 1.7, p[2]], 0.8, 0.72, 9, code(b.kind, k, b.seed, 1.0, 1.0), true);
                }
            }
            for _ in 0..rng.below(4) {
                let (a3, s3) = (rng.range(-0.8, 0.8) * hx, rng.range(-0.8, 0.8) * hz);
                if ok(a3, s3) {
                    w.block(at(a3, s3), d, 0.45, 0.2, 0.8, code(b.kind, METAL, b.seed, 1.0, 1.0));
                }
            }
        }
        4 => {
            if ok(0.0, 0.0) {
                w.block2(at(0.0, 0.0), d, hx * 0.5, hz * 0.45, 4.5, plant(hx), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            }
            for i in 0..4 {
                let (a, s) = ((i as f32 - 1.5) * hx * 0.4, hz * 0.68);
                if ok(a, s) {
                    w.tube(at(a, s), [at(a, s)[0], y + 2.2, at(a, s)[2]], 1.3, 1.3, 12, code(b.kind, METAL, b.seed, 1.0, 1.0), true);
                }
            }
        }
        6 => {
            for i in 0..3 {
                let a = (i as f32 - 1.0) * hx * 0.6;
                if ok(a, 0.0) {
                    w.block(at(a, 0.0), d, 0.9, 0.9, 1.2, code(b.kind, METAL, b.seed, 1.0, 1.0));
                }
            }
        }
        _ => {}
    }
}

/// 교회 첨탑과 붉은 십자가.
fn steeple(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32) {
    let r = (hx.min(hz) * 0.28).clamp(1.0, 2.6);
    let p = [c[0] + d[0] * (hx - r * 1.4), y - 1.0, c[1] + d[1] * (hx - r * 1.4)];
    let h = (b.height * 0.55).clamp(5.0, 14.0);
    w.block(p, d, r, r, h, code(8, PLANT, b.seed, h, r * 2.0));
    let q = [p[0], p[1] + h, p[2]];
    w.tube(q, [q[0], q[1] + h * 0.55, q[2]], r * 1.25, 0.05, 4, code(8, METAL, b.seed, h, 1.0), false);
    let k = code(K_NEON, METAL, 0, 1.0, 1.0);
    let q = [q[0], q[1] + h * 0.5, q[2]];
    w.block(q, d, 0.12, 0.12, 2.6, k);
    w.block([q[0], q[1] + 1.55, q[2]], right(d), 0.78, 0.12, 0.24, k);
}

impl Wall {
    /// 벽 위의 자리: 가운데에서 오른쪽으로 u, 높이 y, 벽에서 띄운 거리 o.
    fn face(&self, u: f32, y: f32, o: f32) -> Face {
        let d = norm(sub(self.r, self.l));
        let p = add(add(mul(add(self.l, self.r), 0.5), mul(d, u)), mul(self.out, o));
        Face { at: [p[0], y, p[1]], right: d, out: self.out }
    }
}

/// 가게마다 1층 간판, 위층 간판, 돌출 간판을 단다. 상호는 그 건물에 실제로 든 곳들이다.
const TRADES: [&str; 36] = ["커피", "카페", "김밥", "약국", "안경", "편의점", "꽃집", "식당", "분식", "네일", "부동산", "임대문의", "치킨", "호프", "노래방", "당구장", "미용실", "세탁소", "포차", "국수", "만두", "인쇄", "사진관", "학원", "족발 보쌈", "순대국", "해장국", "칼국수", "냉면", "돈까스", "떡볶이", "문구", "철물점", "고기집", "횟집", "헤어"];
/// 위 업종마다 가게 안 모습 (data.rs의 Shop::trade).
const ROOMS: [u8; 36] = [2, 2, 4, 6, 6, 1, 11, 4, 4, 9, 7, 12, 8, 8, 7, 7, 9, 5, 8, 4, 4, 11, 7, 7, 4, 4, 4, 4, 4, 4, 4, 11, 11, 4, 4, 9];
fn shop_signs(s: &mut MeshBuf, w: &World, b: &Building, lay: &Layout, fronts: &[Wall], rng: &mut Rng) -> Vec<(usize, usize, u8)> {
    let mut inside = vec![];
    if fronts.is_empty() || b.height < 2.8 || (b.hero && lay.gtype != 1) || (lay.gtype != 1 && b.shops.is_empty()) {
        return inside;
    }
    let g = &w.glyphs;
    let gf = if lay.gf > 1.0 { lay.gf } else { 3.0f32.min(b.height) };
    let mut ground: Vec<&Shop> = b.shops.iter().filter(|s| s.level == 0).collect();
    let mut upper: Vec<&Shop> = vec![];
    for x in b.shops.iter().filter(|s| s.level > 0) {
        if x.level == 1 && ground.len() < fronts.len() * 2 || lay.floors < 1.0 { ground.push(x) } else { upper.push(x) }
    }
    // 1층: 점포 칸마다 하나. 이름이 모자라면 같은 가게가 이어 쓰거나 무늬 없는 띠로 둔다
    let y = b.base + (2.86 + gf.min(4.2)) * 0.5 - 0.02;
    let hh = (gf.min(4.2) - 2.9).clamp(0.5, 0.95);
    let mut gi = 0;
    for q in fronts {
        let n = bays(q.len) as f32;
        let sw = q.len / n;
        let mut i = 0;
        while i < n as i32 {
            let one = ground.get(gi);
            gi += 1;
            let Some(x) = one else {
                // 남는 칸
                if q.len > 2.4 && rng.chance(0.62) {
                    // 상호를 모르는 칸은 지어내지 않고 업종 이름만 적는다
                    let up = b.kind < 3;
                    let pick = rng.below(if up { TRADES.len() as u32 } else { 12 }) as usize;
                    let word = TRADES[pick];
                    inside.push((q.at, i as usize, ROOMS[pick]));
                    let (bg, ink) = [([236, 236, 230], 1), ([24, 58, 130], 0), ([180, 30, 34], 0), ([16, 104, 66], 0), ([240, 196, 40], 1), ([46, 47, 50], 0), ([92, 60, 40], 8), ([232, 232, 226], 2)][rng.below(8) as usize];
                    let k = Ink { bg, ink, font: rng.below(3) as u8, glow: signs::scheme(w, &Shop { name: word.into(), brand: None, level: 0, trade: 0 }).glow, seed: rng.f() };
                    signs::plate(s, g, q.face((i as f32 + 0.5) * sw - q.len * 0.5, y, 0.0), sw * 0.97, hh, 0.15, hh * 0.6, word, k);
                } else if rng.chance(0.35) {
                    let k = Ink { bg: [[46, 47, 50], [210, 208, 200], [92, 70, 52], [70, 82, 92]][rng.below(4) as usize], ink: 0, font: 0, glow: signs::DARK, seed: 0.0 };
                    signs::plate(s, g, q.face((i as f32 + 0.5) * sw - q.len * 0.5, y, 0.0), sw * 0.97, hh, 0.14, 0.1, "", k);
                }
                i += 1;
                continue;
            };
            // 가게가 적고 앞이 넓으면 두세 칸을 함께 쓴다
            let spare = (n as i32 - i) - (ground.len() as i32 - gi as i32);
            let span = if spare > 2 && rng.chance(0.5) { 2 } else { 1 };
            let c = (i as f32 + span as f32 * 0.5) * sw - q.len * 0.5;
            let k = signs::scheme(w, x);
            signs::plate(s, g, q.face(c, y, 0.0), sw * span as f32 * 0.97, hh, 0.17, hh * 0.62, &x.name, k);
            inside.extend((i..i + span).map(|i| (q.at, i as usize, x.trade)));
            i += span;
        }
    }
    // 위층: 층마다 창 아래 벽에
    let zone = (lay.y0 + 1.0 - lay.y1) * lay.fh;
    let h = (zone * 0.62).clamp(0.42, 0.9);
    let floors = (lay.floors as i32).min(7);
    let mut slot = 0;
    for x in &upper {
        let q = &fronts[(slot / floors.max(1)) as usize % fronts.len()];
        if floors < 1 {
            break;
        }
        let f = slot % floors;
        let col = slot / floors / fronts.len() as i32;
        slot += 1;
        let k = signs::scheme(w, x);
        let tw = g.width(&x.name, k.font as usize) * h * 0.66;
        let wide = (tw + h * 0.9).clamp(1.6, q.len * 0.94);
        let cols = (q.len / 6.0).floor().max(1.0);
        if col as f32 >= cols {
            break;
        }
        let u = if cols < 2.0 { 0.0 } else { ((col as f32 + 0.5) / cols - 0.5) * q.len };
        let u = u.clamp(-(q.len - wide) * 0.5, (q.len - wide) * 0.5);
        let yy = b.base + lay.gf + f as f32 * lay.fh + (lay.y0 - (1.0 - lay.y1)) * 0.5 * lay.fh;
        signs::plate(s, g, q.face(u, if f == 0 { yy.max(y + hh * 0.5 + h * 0.5 + 0.06) } else { yy }, 0.0), wide, h, 0.13, h * 0.66, &x.name, k);
    }
    // 돌출 간판: 앞면의 한쪽 끝에 층마다
    if b.height > 6.5 && !b.shops.is_empty() {
        for (j, q) in fronts.iter().enumerate().filter(|(_, q)| q.len > 4.5) {
            let e = if rng.chance(0.5) { 1.0 } else { -1.0 } * (q.len * 0.5 - 0.35);
            let list: Vec<&&Shop> = upper.iter().chain(ground.iter()).skip(j * 3).take(((b.height - 4.0) / 1.9) as usize).take(5).collect();
            let mut yb = b.base + gf.max(3.3) + 0.35;
            for x in list {
                let n = x.name.chars().filter(|c| *c != ' ').count() as f32;
                let latin = x.name.chars().any(|c| c.is_ascii_alphabetic());
                let (bw, bh) = if latin && n > 5.0 { (1.05, 0.8) } else { (0.72, (n * 0.52 + 0.3).clamp(1.0, 3.2)) };
                if yb + bh > b.base + b.height - 0.3 {
                    break;
                }
                signs::blade(s, g, q.face(e, yb + bh * 0.5, 0.0), bw, bh, 0.22, &x.name, signs::scheme(w, x));
                yb += bh + 0.18;
            }
        }
    }
    inside
}

/// 이름난 건물의 큰 글자. 꼭대기 글자는 길 쪽으로 넓은 두 면에 붙인다.
fn marks(s: &mut MeshBuf, w: &World, b: &Building, lay: &Layout, fronts: &[Wall], ends: &[Wall], top: f32, detail: bool) {
    for m in &b.marks {
        let tw = w.glyphs.width(&m.text, m.font as usize);
        // 꼭대기 글자는 창 없는 옆면에도 붙는다
        for q in fronts.iter().filter(|q| q.len > 7.0).take(if m.top { 3 } else { 2 }).chain(ends.iter().filter(|_| m.top)) {
            let em = m.size.min(q.len * 0.8 / tw);
            let band = (b.height - lay.gf - lay.floors * lay.fh).max(0.8);
            let y = if m.top { top - (band * 0.5).max(em * 0.62) } else { b.base + lay.gf - 0.55f32.max(em * 0.5) };
            let k = Ink { bg: [0, 0, 0], ink: m.ink, font: m.font, glow: signs::LETTERS, seed: 0.5 };
            signs::letters(s, &w.glyphs, q.face(0.0, y, 0.0), em, &m.text, k, em * 0.09, if detail { 4 } else { 1 });
        }
    }
}

/// 낮은 건물 옆과 뒤의 실외기, 가스관, 빗물 홈통.
fn clutter(w: &mut MeshBuf, b: &Building, lay: &Layout, backs: &[Wall], rng: &mut Rng) {
    let pipe = |w: &mut MeshBuf, f: Face, y0: f32, y1: f32, r: f32, c: [f32; 4]| {
        let p = [f.at[0] + f.out[0] * (r + 0.03), y0, f.at[2] + f.out[1] * (r + 0.03)];
        w.tube(p, [p[0], y1, p[2]], r, r, 4, c, false);
    };
    for q in backs.iter().take(6) {
        let d = norm(sub(q.r, q.l));
        // 홈통은 모서리에, 노란 가스관은 창 옆에
        if rng.chance(0.55) {
            pipe(w, q.face(q.len * 0.5 - 0.25, 0.0, 0.0), b.base, b.base + b.height - 0.1, 0.05, code(b.kind, METAL, b.seed, 1.0, 1.0));
        }
        if b.kind != 0 && rng.chance(0.6) {
            let u = rng.range(-0.4, 0.4) * q.len;
            pipe(w, q.face(u, 0.0, 0.0), b.low - 0.2, b.base + b.height - 1.6, 0.022, code(b.kind, TANK_Y, b.seed, 1.0, 1.0));
        }
        let n = (q.len / 3.4).floor() as i32;
        for f in 0..(lay.floors as i32).min(6) {
            for i in 0..n {
                if !rng.chance(if b.kind == 0 { 0.42 } else { 0.24 }) {
                    continue;
                }
                let u = ((i as f32 + rng.range(0.25, 0.75)) / n as f32 - 0.5) * (q.len - 1.0);
                let y = b.base + lay.gf + f as f32 * lay.fh + (lay.y0 * lay.fh - 0.75).max(0.05);
                let p = q.face(u, y, 0.30);
                let g = rng.below(256) as u8;
                let (cs, cf) = (code(K_AC, 1, g, 1.0, 1.0), code(K_AC, 0, g, 1.0, 1.0));
                w.block2(p.at, d, 0.41, 0.15, 0.60, cs, cs, true);
                // 앞면만 팬 무늬로
                let m = q.face(u, y, 0.455);
                let at = |x: f32, h: f32| [m.at[0] + d[0] * x, y + h, m.at[2] + d[1] * x];
                w.quad([at(-0.41, 0.0), at(0.41, 0.0), at(0.41, 0.6), at(-0.41, 0.6)], [[-0.41, 0.0], [0.41, 0.0], [0.41, 0.6], [-0.41, 0.6]], cf);
                // 받침대
                for x in [-0.3f32, 0.3] {
                    let a = q.face(u + x, y - 0.04, 0.0).at;
                    w.block([a[0] + q.out[0] * 0.22, a[1], a[2] + q.out[1] * 0.22], q.out, 0.24, 0.02, 0.04, code(b.kind, METAL, b.seed, 1.0, 1.0));
                }
            }
        }
    }
}

/// 아파트 측벽의 동 번호.
fn number(s: &mut MeshBuf, w: &World, b: &Building, q: &Wall, top: f32) {
    let txt = b.label.to_string();
    let em = (q.len * 0.72 / w.glyphs.width(&txt, 0)).min(2.9);
    signs::letters(s, &w.glyphs, q.face(0.0, top - 5.5, 0.0), em, &txt, Ink { bg: [0, 0, 0], ink: 11, font: 0, glow: signs::DARK, seed: 0.0 }, 0.02, 1);
}
