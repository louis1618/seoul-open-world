//! 담장과 성곽. 지도에 있는 실제 자리를 땅의 높낮이를 따라 세운다.
use crate::{city::{code, pack, WALL}, data::*, hanok::K_HAN, mesh::*, util::*};

const STONE: u8 = 18;
/// 담 두께의 절반
pub fn half(k: u8) -> f32 {
    [0.42, 0.75, 0.22, 0.10, 0.24, 0.10, 0.10, 0.09, 0.11][(k as usize).min(8)]
}

pub fn build(w: &World, t: &TileData, detail: bool, m: &mut MeshBuf) {
    let o = t.origin();
    let n = |s: &str| w.looks.names.get(s).copied().unwrap_or(0);
    let styles = [n("fence_brick"), n("fence_block"), n("fence_noise")];
    let y0 = w.height(o[0] + 256.0, o[1] + 256.0).floor();
    for f in t.walls.iter().filter(|f| detail || f.k < 6) {
        let l = len(sub(f.b, f.a));
        if l < 0.05 {
            continue;
        }
        let d = norm(sub(f.b, f.a));
        let r = right(d);
        let h = half(f.k);
        let g = |p: V2| w.height(o[0] + p[0], o[1] + p[1]) + 0.1;
        let (ga, gb) = (g(f.a), g(f.b));
        // 숭례문 양옆에 2013년에 되살린 성벽: 갓 다듬은 밝은 화강석이고, 문에서 멀어지며 조금 낮아진다
        let gate = |p: V2| len([o[0] + p[0] - 4493.7, o[1] + p[1] + 3829.0]);
        let by_gate = f.k == 1 && gate(f.a) < 90.0;
        let fall = |p: V2| if by_gate { (f.h - 4.7) * ((gate(p) - 18.0) / 30.0).clamp(0.0, 1.0) } else { 0.0 };
        let (da, db) = (fall(f.a), fall(f.b));
        // 토막마다 색이 튀지 않게 담 하나에서는 같은 씨앗을 쓴다
        let seed = (((f.h * 10.0) as u32 * 37 + (f.k as u32) * 11) % 40) as u8;
        let p = |e: bool, s: f32, y: f32| { let (q, g, d) = if e { (f.b, gb, db) } else { (f.a, ga, da) }; [q[0] + r[0] * s, g + y - if y > 0.0 { d } else { 0.0 }, q[1] + r[1] * s] };
        let u = [f.s, f.s + l];
        let (c, style) = match f.k {
            0 => (code(STONE, 0, 215, f.h, l), None),
            1 => (code(STONE, 0, if by_gate { 252 } else if f.h > 6.8 { 150 } else { 72 }, f.h, l), None),
            2 => (code(STONE, 0, 110 + seed, f.h, l), None),
            4 => (code(STONE, 0, 150, f.h, l), None),
            3 => (code(5, WALL, 90, f.h, 60.0), Some(styles[2])),
            6..=8 => (code(5, WALL, 70 + seed * 3, f.h, 60.0), Some([styles[0], styles[1], n("fence_plain")][f.k as usize - 6])),
            _ => (code(5, WALL, 90 + seed, f.h, 60.0), Some(styles[((f.s - f.s % 60.0 + f.h * 10.0) as usize / 7 + f.a[0] as usize / 64) % 2])),
        };
        let from = m.pos.len();
        m.uv1.resize(from, [0.0; 2]);
        let side = |m: &mut MeshBuf, s: f32, lo: f32, hi: f32, c: [f32; 4]| {
            let q = [p(false, s, lo), p(true, s, lo), p(true, s, hi), p(false, s, hi)];
            let uv = |i: usize, e: usize| [u[e] * s.signum(), if style.is_some() { [lo, hi][i] } else { q[[0, 3][i]][1] - y0 }];
            let uv = [uv(0, 0), [u[1] * s.signum(), if style.is_some() { lo } else { q[1][1] - y0 }], [u[1] * s.signum(), if style.is_some() { hi } else { q[2][1] - y0 }], uv(1, 0)];
            if s > 0.0 { m.quad(q, uv, c) } else { m.quad([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]], c) }
        };
        for s in [h, -h] {
            side(m, s, -1.2, f.h, c);
        }
        // 양 끝 마구리
        for (e, k) in [(false, -1.0f32), (true, 1.0)] {
            let q = [p(e, -h * k, -1.2), p(e, h * k, -1.2), p(e, h * k, f.h), p(e, -h * k, f.h)];
            m.quad([q[1], q[0], q[3], q[2]], [[h, 0.0], [-h, 0.0], [-h, f.h], [h, f.h]], c);
        }
        if let Some(st) = style {
            m.uv1.resize(m.pos.len(), [pack(st, 60.0), f.h]);
        }
        if matches!(f.k, 0 | 4) {
            // 기와를 얹은 맞배 지붕
            let (over, rise) = if f.k == 0 { (0.42, 0.62) } else { (0.24, 0.36) };
            let e = h + over;
            let tile = code(K_HAN, 3, 120, 120.0, 1.0);
            for s in [1.0f32, -1.0] {
                let q = [p(false, s * e, f.h - 0.08), p(true, s * e, f.h - 0.08), p(true, 0.0, f.h + rise), p(false, 0.0, f.h + rise)];
                let w = (e * e + rise * rise).sqrt();
                let uv = [[u[0] * s, w], [u[1] * s, w], [u[1] * s, 0.0], [u[0] * s, 0.0]];
                if s > 0.0 { m.quad(q, uv, tile) } else { m.quad([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]], tile) }
                if detail {
                    let c4 = code(K_HAN, 4, 120, 120.0, 1.0);
                    let q = [p(false, s * e, f.h - 0.25), p(true, s * e, f.h - 0.25), p(true, s * e, f.h - 0.08), p(false, s * e, f.h - 0.08)];
                    let uv = [[u[0], 0.0], [u[1], 0.0], [u[1], 0.17], [u[0], 0.17]];
                    if s > 0.0 { m.quad(q, uv, c4) } else { m.quad([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]], c4) }
                    let q = [p(false, s * h, f.h - 0.25), p(true, s * h, f.h - 0.25), p(true, s * e, f.h - 0.25), p(false, s * e, f.h - 0.25)];
                    let c5 = code(K_HAN, 6, 120, 120.0, 1.0);
                    if s > 0.0 { m.quad(q, uv, c5) } else { m.quad([q[1], q[0], q[3], q[2]], uv, c5) }
                }
            }
            if detail {
                m.tube(p(false, 0.0, f.h + rise + 0.02), p(true, 0.0, f.h + rise + 0.02), 0.13, 0.13, 6, code(K_HAN, 6, 120, 120.0, 1.0), true);
            }
        } else {
            let hw = h + if f.k == 3 { 0.0 } else { 0.05 };
            let cc = if f.k == 3 { c } else { code(STONE, 0, 130, 0.2, l) };
            let q = [p(false, hw, f.h), p(true, hw, f.h), p(true, -hw, f.h), p(false, -hw, f.h)];
            m.quad(q, [[u[0], hw], [u[1], hw], [u[1], -hw], [u[0], -hw]], cc);
            if let (Some(st), true) = (style, f.k == 3) {
                m.uv1.resize(m.pos.len(), [pack(st, 60.0), f.h]);
            }
            // 성곽 위의 여장: 토막마다 타구 하나
            if f.k == 1 {
                let q = add(f.a, mul(sub(f.b, f.a), 0.5));
                m.block([q[0] + r[0] * (h - 0.25), (ga + gb - da - db) * 0.5 + f.h - 0.2, q[1] + r[1] * (h - 0.25)], d, l * 0.5 - 0.14, 0.25, 1.25, code(STONE, 0, if by_gate { 252 } else if f.h > 6.8 { 165 } else { 70 }, 1.2, l));
            }
        }
        m.uv1.resize(m.pos.len(), [0.0; 2]);
    }
}
