//! 한옥과 궁궐 건물. ㄱ자·ㄷ자 집은 채마다 팔작지붕을 얹는다.
//!
//! 부위: 0 벽 2 합각 3 기와 4 막새 5 서까래 6 마루 7 나무. 높이는 0.1 m 단위로 넘긴다
use crate::{city::code, data::Building, mesh::*, util::*};

pub const K_HAN: u8 = 20;
/// 채 하나: 중심, 긴 쪽 방향, 반길이, 반너비
struct Wing {
    c: V2,
    d: V2,
    a: f32,
    b: f32,
}

/// 평면을 겹쳐도 되는 네모 몇 개로 나눈다.
fn wings(b: &Building) -> Vec<Wing> {
    let (c, d, hx, hz) = obb(&b.pts);
    let n = right(d);
    let cut = |axis: V2, h: f32| {
        let mut v: Vec<f32> = b.pts.iter().map(|p| dot(sub(*p, c), axis)).chain([-h, h]).collect();
        v.sort_by(f32::total_cmp);
        let mut o: Vec<f32> = vec![];
        for x in v {
            if o.last().is_none_or(|l| x - l > 0.7) {
                o.push(x);
            }
        }
        while o.len() > 9 {
            let i = (1..o.len() - 1).min_by(|i, j| (o[i + 1] - o[i - 1]).total_cmp(&(o[j + 1] - o[j - 1]))).unwrap();
            o.remove(i);
        }
        o
    };
    let (us, vs) = (cut(d, hx), cut(n, hz));
    let (nu, nv) = (us.len() - 1, vs.len() - 1);
    let at = |u: f32, v: f32| add(c, add(mul(d, u), mul(n, v)));
    let full: Vec<bool> = (0..nu * nv)
        .map(|k| {
            let (i, j) = (k % nu, k / nu);
            (0..9).filter(|q| inside(&b.pts, at(lerp(us[i], us[i + 1], (q % 3) as f32 * 0.35 + 0.15), lerp(vs[j], vs[j + 1], (q / 3) as f32 * 0.35 + 0.15)))).count() >= 6
        })
        .collect();
    let size = |k: usize| (us[k % nu + 1] - us[k % nu]) * (vs[k / nu + 1] - vs[k / nu]);
    let total: f32 = (0..nu * nv).filter(|k| full[*k]).map(size).sum();
    let mut left = full.clone();
    let mut out = vec![];
    for _ in 0..4 {
        let mut best: Option<(f32, [usize; 4])> = None;
        for i0 in 0..nu {
            for i1 in i0..nu {
                for j0 in 0..nv {
                    for j1 in j0..nv {
                        let cells = || (j0..=j1).flat_map(move |j| (i0..=i1).map(move |i| j * nu + i));
                        if (us[i1 + 1] - us[i0]).min(vs[j1 + 1] - vs[j0]) < 1.7 || !cells().all(|k| full[k]) {
                            continue;
                        }
                        let gain: f32 = cells().filter(|k| left[*k]).map(size).sum();
                        if best.is_none_or(|b| gain > b.0 + 0.01) {
                            best = Some((gain, [i0, i1, j0, j1]));
                        }
                    }
                }
            }
        }
        let Some((gain, [i0, i1, j0, j1])) = best else { break };
        if gain < (total * 0.05).max(2.5) {
            break;
        }
        for j in j0..=j1 {
            for i in i0..=i1 {
                left[j * nu + i] = false;
            }
        }
        let (u0, u1, v0, v1) = (us[i0], us[i1 + 1], vs[j0], vs[j1 + 1]);
        let q = at((u0 + u1) * 0.5, (v0 + v1) * 0.5);
        let (a, w) = ((u1 - u0) * 0.5, (v1 - v0) * 0.5);
        out.push(if a >= w { Wing { c: q, d, a, b: w } } else { Wing { c: q, d: n, a: w, b: a } });
    }
    if out.is_empty() {
        out.push(Wing { c, d, a: hx, b: hz });
    }
    out
}

pub fn build(w: &mut MeshBuf, b: &Building, detail: bool) {
    let palace = b.height > 3.7;
    let top = b.base + b.height;
    for r in wings(b) {
        roof(w, b, &r, top, palace, detail);
    }
}

/// 공원의 정자: 낮은 마루 위에 기둥만 세우고 기와지붕을 얹는다.
pub fn arbor(m: &mut MeshBuf, b: &Building, detail: bool) {
    let (c, d, hx, hz) = obb(&b.pts);
    let r = Wing { c, d, a: (hx * 0.86).max(1.2), b: (hz * 0.86).max(1.2) };
    let n = right(d);
    let part = |p: u8| code(K_HAN, p, b.seed, 40.0, 1.0);
    let p = |u: f32, s: f32, y: f32| [c[0] + d[0] * u + n[0] * s, y, c[1] + d[1] * u + n[1] * s];
    let top = b.base + b.height;
    let deck = b.base + 0.46;
    let span = |h: f32| ((h * 2.0 / 2.7).round() as i32).max(1);
    let (nx, nz) = (span(r.a), span(r.b));
    let posts = (0..=nx).flat_map(|i| (0..=nz).map(move |j| (i, j))).filter(|(i, j)| *i == 0 || *i == nx || *j == 0 || *j == nz);
    for (i, j) in posts {
        let (u, s) = (lerp(-r.a, r.a, i as f32 / nx as f32), lerp(-r.b, r.b, j as f32 / nz as f32));
        m.tube(p(u, s, b.low - 0.3), p(u, s, top), 0.10, 0.10, if detail { 10 } else { 4 }, part(7), false);
    }
    m.block(p(0.0, 0.0, deck - 0.14), d, r.a + 0.12, r.b + 0.12, 0.14, part(7));
    // 창방과 난간. 난간은 들어가는 한쪽을 비운다
    for k in [-1.0f32, 1.0] {
        m.block(p(0.0, k * r.b, top - 0.26), d, r.a, 0.07, 0.24, part(7));
        m.block(p(k * r.a, 0.0, top - 0.26), d, 0.07, r.b, 0.24, part(7));
        if detail {
            for y in [0.16f32, 0.42] {
                if k < 0.0 {
                    m.block(p(0.0, -r.b, deck + y), d, r.a, 0.035, 0.05, part(7));
                }
                m.block(p(k * r.a, 0.0, deck + y), d, 0.035, r.b, 0.05, part(7));
            }
        }
    }
    let q = |u: f32, s: f32| p(u, s, top - 0.02);
    m.quad([q(-r.a, r.b), q(-r.a, -r.b), q(r.a, -r.b), q(r.a, r.b)], [[-r.a, r.b], [-r.a, -r.b], [r.a, -r.b], [r.a, r.b]], part(7));
    roof(m, b, &r, top, false, detail);
}

fn roof(m: &mut MeshBuf, b: &Building, r: &Wing, top: f32, palace: bool, detail: bool) {
    let part = |p: u8| code(K_HAN, p, b.seed, if palace { 120.0 } else { 40.0 }, 1.0);
    let n = right(r.d);
    let over = if palace { 1.5 } else { 0.95f32.min(r.b * 0.5) };
    let (a, bb) = (r.a + over, r.b + over);
    let rise = (bb * if palace { 0.72 } else { 0.60 }).clamp(0.9, 7.0);
    let lift = if palace { 0.55 } else { 0.30 };
    let drop = |t: f32| (1.0 - t).powf(1.4);
    let eave = top + 0.14 - rise * drop(r.b / bb);
    // 합각이 끝나고 옆 지붕이 시작되는 곳
    const TG: f32 = 0.46;
    let k = 0.95f32.min((a - 0.5).max(0.1) / ((1.0 - TG) * bb));
    let half = |t: f32| a - (1.0 - t.max(TG)) * bb * k;
    let y = |t: f32, f: f32| eave + rise * drop(t) + lift * t * t * f.abs().powi(4);
    let p = |u: f32, s: f32, y: f32| [r.c[0] + r.d[0] * u + n[0] * s, y, r.c[1] + r.d[1] * u + n[1] * s];
    let (rows, cols): (&[f32], &[f32]) = if detail { (&[0.0, 0.22, TG, 0.72, 1.0], &[-1.0, -0.82, -0.5, 0.5, 0.82, 1.0]) } else { (&[0.0, TG, 1.0], &[-1.0, 1.0]) };
    for side in [1.0f32, -1.0] {
        // 긴 쪽 지붕면과 옆 지붕면. 바깥에서 볼 때 왼쪽에서 오른쪽으로 간다
        for end in [false, true] {
            let pt = |t: f32, f: f32| if end { p(side * half(t), -side * f * t * bb, y(t, f)) } else { p(side * f * half(t), side * t * bb, y(t, f)) };
            let wide = |t: f32| if end { t * bb } else { half(t) };
            for q in rows.windows(2).filter(|q| !end || q[0] >= TG) {
                for g in cols.windows(2) {
                    let uv = |t: f32, f: f32| [f * wide(t), t * bb * 1.12];
                    m.quad([pt(q[1], g[0]), pt(q[1], g[1]), pt(q[0], g[1]), pt(q[0], g[0])], [uv(q[1], g[0]), uv(q[1], g[1]), uv(q[0], g[1]), uv(q[0], g[0])], part(3));
                }
            }
            if !detail {
                continue;
            }
            let e = 0.17;
            let wall = |f: f32| if end { p(side * r.a, -side * f * r.b, top) } else { p(side * f * r.a, side * r.b, top) };
            let dn = |q: V3| [q[0], q[1] - e, q[2]];
            for g in cols.windows(2) {
                let (l, z) = (pt(1.0, g[0]), pt(1.0, g[1]));
                let (u0, u1) = (g[0] * wide(1.0), g[1] * wide(1.0));
                m.quad([dn(l), dn(z), z, l], [[u0, 0.0], [u1, 0.0], [u1, e], [u0, e]], part(4));
                m.quad([wall(g[0]), wall(g[1]), dn(z), dn(l)], [[u0, over], [u1, over], [u1, 0.0], [u0, 0.0]], part(5));
            }
        }
        // 합각벽과 박공널
        let g = side * (half(0.0) - if detail { 0.28 } else { 0.0 });
        let nn = [r.d[0] * side, 0.0, r.d[1] * side];
        let base = m.pos.len() as u32;
        let tip = p(g, 0.0, y(0.0, 0.0));
        for (s, h) in [(side, y(TG, 0.0) - 0.05), (-side, y(TG, 0.0) - 0.05)] {
            m.v(p(g, s * TG * bb, h), nn, [-s * side * TG * bb, 0.0], part(2));
        }
        m.v(tip, nn, [0.0, tip[1] - y(TG, 0.0)], part(2));
        m.idx.extend([base, base + 1, base + 2]);
        if detail {
            let e = side * half(0.0);
            for z in [side, -side] {
                for q in rows.windows(2).filter(|q| q[1] <= TG + 1e-3) {
                    let (hi, lo) = (p(e, z * q[0] * bb, y(q[0], 0.0)), p(e, z * q[1] * bb, y(q[1], 0.0)));
                    let d = |q: V3| [q[0], q[1] - 0.34, q[2]];
                    m.quad(if z == side { [d(lo), d(hi), hi, lo] } else { [d(hi), d(lo), lo, hi] }, [[0.0, 0.0], [1.0, 0.0], [1.0, 0.34], [0.0, 0.34]], part(7));
                }
                // 내림마루와 추녀마루
                let up = |q: V3| [q[0], q[1] + 0.06, q[2]];
                let e = e - side * 0.12;
                let (q0, q1, q2) = (up(p(e, 0.0, y(0.0, 0.0))), up(p(e, z * TG * bb, y(TG, 0.0))), up(p(side * half(0.97), z * 0.97 * bb, y(0.97, 1.0))));
                let qm = up(p(side * half(0.72), z * 0.72 * bb, y(0.72, 1.0)));
                let w = if palace { 0.20 } else { 0.13 };
                for (s, t) in [(q0, q1), (q1, qm), (qm, q2)] {
                    m.tube(s, t, w, w, 5, part(6), false);
                }
            }
        }
    }
    let (w, h) = if palace { (0.24, 0.75) } else { (0.17, 0.42) };
    m.block(p(0.0, 0.0, eave + rise - 0.10), r.d, half(0.0) + 0.05, w, h, part(6));
}
