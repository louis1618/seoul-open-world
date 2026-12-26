//! 건물 메시. 창문과 재질은 셰이더가 그리고, 여기서는 형태와 속성만 만든다.
//!
//! 정점 색: r=(종류*8+부위)/255, g=난수, b=높이/2/255, a=벽 길이*2/255. uv=(벽 중심에서 옆으로 m, 바닥에서 위로 m)
use crate::{data::*, mesh::*, util::*};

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

pub fn code(kind: u8, part: u8, seed: u8, h: f32, l: f32) -> [f32; 4] {
    [(kind * 8 + part) as f32 / 255.0, seed as f32 / 255.0, (h / 2.0).clamp(0.0, 255.0) / 255.0, (l * 2.0).clamp(0.0, 255.0) / 255.0]
}

#[derive(Default)]
pub struct CityMesh {
    pub walls: MeshBuf,
    /// 간판과 동 번호. uv=글자판 좌표, a=발광 여부.
    pub signs: MeshBuf,
}

/// 간판 글자판: 가로형 8×24칸(256×64), 세로형 32×2칸(64×256), 전체 2048².
fn sign_uv(i: u32) -> [V2; 4] {
    let (c, r) = (i % 8, i / 8 % 23);
    let (u, v) = (c as f32 / 8.0, r as f32 / 32.0);
    let (e, f) = (0.0015, 0.0015);
    [[u + e, v + 1.0 / 32.0 - f], [u + 0.125 - e, v + 1.0 / 32.0 - f], [u + 0.125 - e, v + f], [u + e, v + f]]
}
fn vsign_uv(i: u32) -> [V2; 4] {
    let (c, r) = (i % 32, i / 32 % 2);
    let (u, v) = (c as f32 / 32.0, 0.75 + r as f32 / 8.0);
    let e = 0.001;
    [[u + e, v + 0.125 - e], [u + 1.0 / 32.0 - e, v + 0.125 - e], [u + 1.0 / 32.0 - e, v + e], [u + e, v + e]]
}
/// 24번째 줄(23)은 숫자 0–9와 '동' (칸 폭 64).
fn digit_uv(d: u32) -> [V2; 4] {
    let u = d as f32 / 32.0;
    let v = 23.0 / 32.0;
    let e = 0.001;
    [[u + e, v + 1.0 / 32.0 - e], [u + 1.0 / 32.0 - e, v + 1.0 / 32.0 - e], [u + 1.0 / 32.0 - e, v + e], [u + e, v + e]]
}

struct Wall {
    /// 바깥에서 볼 때 왼쪽/오른쪽 끝.
    l: V2,
    r: V2,
    out: V2,
    len: f32,
}
fn walls(p: &[V2]) -> impl Iterator<Item = Wall> + '_ {
    (0..p.len()).filter_map(move |i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let d = sub(b, a);
        let l = len(d);
        if l < 0.08 {
            return None;
        }
        Some(Wall { l: b, r: a, out: [d[1] / l, -d[0] / l], len: l })
    })
}

pub fn build(t: &TileData, detail: bool) -> CityMesh {
    let mut m = CityMesh::default();
    for b in &t.buildings {
        building(t, b, detail, &mut m);
    }
    m
}

/// 아주 먼 타일: 눈에 띄는 건물만 네 면짜리 상자로.
pub fn build_far(t: &TileData, min_h: f32) -> MeshBuf {
    let mut m = MeshBuf::default();
    for b in &t.buildings {
        if b.height < min_h || b.kind == 12 {
            continue;
        }
        let (c, d, hx, hz) = obb(&b.pts);
        let col = code(b.kind, WALL, b.seed, b.height, hx * 2.0);
        m.block2([c[0], b.base, c[1]], d, hx, hz, b.height, col, code(b.kind, ROOF, b.seed, b.height, 0.0), false);
    }
    m
}

fn building(t: &TileData, b: &Building, detail: bool, m: &mut CityMesh) {
    let mut rng = Rng::new((b.pts[0][0] * 32.0) as u64 ^ ((b.pts[0][1] * 32.0) as u64) << 20 ^ (b.seed as u64) << 40 ^ ((t.tx + 500) as u64) << 48);
    let w = &mut m.walls;
    let (c, d, hx, hz) = obb(&b.pts);
    let fill = area(&b.pts).abs() / (4.0 * hx * hz).max(1.0);
    let top = b.base + b.height;
    let y0 = if b.lift > 0.1 { b.base + b.lift } else { b.base - 1.2 };
    let canopy = b.kind == 12;
    // 한옥과 경사 지붕 주택
    let pitched = b.kind == 9 || (b.kind == 2 && fill > 0.8 && hx < 9.0 && b.seed % 5 < 2) || (b.kind == 11 && fill > 0.7);
    let eave = if pitched { (hz * if b.kind == 9 { 0.75 } else { 0.5 }).clamp(0.8, 5.0) } else { 0.0 };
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
    let shop_kind = matches!(b.kind, 0 | 4 | 5) || (b.kind == 1 && b.seed % 6 == 0);
    for q in walls(&b.pts) {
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
        let col = code(b.kind, part, b.seed, b.height, q.len);
        wall_quad(w, &q, y0, wall_top + parapet, b.base, col);
        if parapet > 0.0 {
            // 난간 안쪽 면
            let i = mul(q.out, -0.02);
            let (l, r) = (add(q.l, i), add(q.r, i));
            let c4 = code(b.kind, PLANT, b.seed, b.height, q.len);
            w.quad([[r[0], top, r[1]], [l[0], top, l[1]], [l[0], top + parapet, l[1]], [r[0], top + parapet, r[1]]], [[0.0, 0.0], [q.len, 0.0], [q.len, parapet], [0.0, parapet]], c4);
        }
        if detail && part == SHOP {
            shop_signs(&mut m.signs, b, &q, &mut rng);
        }
        if detail && part == BLANK && b.label > 0 && b.height > 15.0 && q.len > 6.0 {
            number(&mut m.signs, b, &q, top);
        }
    }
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

fn wall_quad(w: &mut MeshBuf, q: &Wall, y0: f32, y1: f32, base: f32, col: [f32; 4]) {
    let h = q.len * 0.5;
    w.quad_n(
        [[q.l[0], y0, q.l[1]], [q.r[0], y0, q.r[1]], [q.r[0], y1, q.r[1]], [q.l[0], y1, q.l[1]]],
        [[q.out[0], 0.0, q.out[1]]; 4],
        [[-h, y0 - base], [h, y0 - base], [h, y1 - base], [-h, y1 - base]],
        col,
    );
}

fn roof_pitched(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32, rise: f32) {
    let hanok = b.kind == 9;
    let over = if hanok { 0.9 } else if b.kind == 11 { 0.05 } else { 0.4 };
    let (hx, hz) = (hx + over, hz + over);
    let n = right(d);
    let col = code(if b.kind == 11 { 11 } else { K_TILE }, ROOF, b.seed, b.height, if hanok { 1.0 } else { 40.0 });
    let steps = if hanok { 4 } else { 1 };
    let p = |a: f32, s: f32, y: f32| [c[0] + d[0] * a + n[0] * s, y, c[1] + d[1] * a + n[1] * s];
    let ridge = if hanok { hx * 0.94 } else { hx - 0.3 };
    for side in [1.0f32, -1.0] {
        for k in 0..steps {
            let f = |t: f32| {
                // 처마로 갈수록 완만해지는 기와 곡선
                let h = if hanok { (1.0 - t).powf(1.45) } else { 1.0 - t };
                (t * hz * side, y - over * 0.25 + rise * h, lerp(ridge, hx, t))
            };
            let (s0, y0, a0) = f(k as f32 / steps as f32);
            let (s1, y1, a1) = f((k + 1) as f32 / steps as f32);
            let q = if side > 0.0 { [p(-a1, s1, y1), p(a1, s1, y1), p(a0, s0, y0), p(-a0, s0, y0)] } else { [p(a1, s1, y1), p(-a1, s1, y1), p(-a0, s0, y0), p(a0, s0, y0)] };
            w.quad(q, [[-a1, s1.abs()], [a1, s1.abs()], [a0, s0.abs()], [-a0, s0.abs()]], col);
        }
    }
    // 박공벽
    let g = code(b.kind, BLANK, b.seed, b.height, hz * 2.0);
    for e in [1.0f32, -1.0] {
        let a = (hx - over) * e;
        let base = w.pos.len() as u32;
        let nn = [d[0] * e, 0.0, d[1] * e];
        let (l, r) = (p(a, -(hz - over) * e, y), p(a, (hz - over) * e, y));
        let tp = p(a, 0.0, y + rise * 0.96);
        for q in [r, l, tp] {
            w.v(q, nn, [0.0, q[1] - b.base], g);
        }
        w.idx.extend([base, base + 1, base + 2]);
    }
    if hanok {
        w.block(p(0.0, 0.0, y - over * 0.25 + rise - 0.1), d, ridge, 0.16, 0.38, code(K_TILE, PLANT, b.seed, 1.0, 1.0));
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

fn panel(s: &mut MeshBuf, q: &Wall, u: f32, v: f32, hw: f32, hh: f32, off: f32, uv: [V2; 4], y: f32, col: [f32; 4]) {
    let dir = norm(sub(q.r, q.l));
    let mid = mul(add(q.l, q.r), 0.5);
    let p = |a: f32, h: f32, o: f32| [mid[0] + dir[0] * a + q.out[0] * o, y + v + h, mid[1] + dir[1] * a + q.out[1] * o];
    s.quad([p(u - hw, -hh, off), p(u + hw, -hh, off), p(u + hw, hh, off), p(u - hw, hh, off)], uv, col);
    if off > 0.1 {
        let e = [uv[0]; 4];
        let k = [col[0] * 0.5, col[1] * 0.5, col[2] * 0.5, 0.0];
        s.quad([p(u - hw, -hh, 0.0), p(u - hw, -hh, off), p(u - hw, hh, off), p(u - hw, hh, 0.0)], e, k);
        s.quad([p(u + hw, -hh, off), p(u + hw, -hh, 0.0), p(u + hw, hh, 0.0), p(u + hw, hh, off)], e, k);
        s.quad([p(u - hw, -hh, 0.0), p(u + hw, -hh, 0.0), p(u + hw, -hh, off), p(u - hw, -hh, off)], e, k);
    }
}

fn shop_signs(s: &mut MeshBuf, b: &Building, q: &Wall, rng: &mut Rng) {
    if b.kind == 4 && b.floors > 11 || b.height < 3.2 {
        return;
    }
    let lit = [1.0, 1.0, 1.0, 1.0];
    let n = (q.len / rng.range(4.2, 6.2)).floor().max(1.0);
    let w = q.len / n;
    let fh = 3.4;
    for i in 0..n as i32 {
        let u = (i as f32 + 0.5) * w - q.len * 0.5;
        if rng.chance(0.9) {
            panel(s, q, u, fh - 0.05, (w * 0.46).min(2.9), 0.42, 0.16, sign_uv(rng.below(184)), b.base, lit);
        }
        let upper = ((b.height / 3.3) as i32 - 1).clamp(0, if b.kind == 0 { 3 } else { 1 });
        for f in 0..upper {
            if rng.chance(if b.kind == 0 { 0.5 } else { 0.2 }) {
                panel(s, q, u, fh * (f + 2) as f32 - 0.25, (w * 0.42).min(2.4), 0.36, 0.1, sign_uv(rng.below(184)), b.base, lit);
            }
        }
    }
    // 돌출 간판
    if b.height > 7.0 && q.len > 5.0 && rng.chance(0.7) {
        let dir = norm(sub(q.r, q.l));
        let e = if rng.chance(0.5) { q.len * 0.5 - 0.5 } else { -q.len * 0.5 + 0.5 };
        let mid = add(mul(add(q.l, q.r), 0.5), mul(dir, e));
        let k = ((b.height - 4.5) / 3.2).floor().clamp(1.0, 4.0) as i32;
        for f in 0..k {
            if !rng.chance(0.75) {
                continue;
            }
            let uv = vsign_uv(rng.below(64));
            let (y0, y1) = (b.base + 4.4 + f as f32 * 3.0, b.base + 7.0 + f as f32 * 3.0);
            let p = |o: f32, t: f32, y: f32| [mid[0] + q.out[0] * o + dir[0] * t, y, mid[1] + q.out[1] * o + dir[1] * t];
            s.quad([p(0.25, -0.12, y0), p(0.95, -0.12, y0), p(0.95, -0.12, y1), p(0.25, -0.12, y1)], uv, lit);
            s.quad([p(0.95, 0.12, y0), p(0.25, 0.12, y0), p(0.25, 0.12, y1), p(0.95, 0.12, y1)], uv, lit);
            s.quad([p(0.95, -0.12, y0), p(0.95, 0.12, y0), p(0.95, 0.12, y1), p(0.95, -0.12, y1)], [uv[0]; 4], [0.5, 0.5, 0.5, 0.0]);
        }
    }
}

/// 아파트 측벽의 동 번호.
fn number(s: &mut MeshBuf, b: &Building, q: &Wall, top: f32) {
    let txt = b.label.to_string();
    let n = txt.len() as f32;
    let hw = (q.len * 0.36 / n).min(1.25);
    let y = top - b.base - 5.5;
    for (i, ch) in txt.bytes().enumerate() {
        let u = (i as f32 + 0.5 - n * 0.5) * hw * 2.0;
        panel(s, q, u, y, hw, hw * 1.0, 0.03, digit_uv((ch - b'0') as u32), b.base, [0.16, 0.2, 0.3, 0.0]);
    }
}
