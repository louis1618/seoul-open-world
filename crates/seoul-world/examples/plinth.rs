//! 길에 면한 건물 벽 밑의 땅이 1층 바닥보다 얼마나 낮은지 센다: plinth [x,z,r]
use seoul_world::{World, util::*};
fn within(p: &[V2], v: V2) -> bool {
    let mut c = false;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a[1] > v[1]) != (b[1] > v[1]) && v[0] < (b[0] - a[0]) * (v[1] - a[1]) / (b[1] - a[1]) + a[0] { c = !c }
    }
    c
}
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let at: Option<Vec<f32>> = std::env::args().nth(1).map(|a| a.split(',').map(|v| v.parse().unwrap()).collect());
    let (mut h, mut n, mut far) = ([0usize; 8], 0, vec![]);
    for tz in -22..12 { for tx in -14..36 {
        let Some(t) = w.tile(tx, tz) else { continue };
        let o = t.origin();
        if let Some(a) = &at { if (o[0] + 256.0 - a[0]).abs() > 300.0 || (o[1] + 256.0 - a[1]).abs() > 300.0 { continue } }
        for b in t.buildings.iter().filter(|b| matches!(b.kind, 0 | 4 | 5 | 10)) {
            let m = b.pts.len();
            let ccw = area(&b.pts) > 0.0;
            for i in 0..m {
                let (p, q) = (b.pts[i], b.pts[(i + 1) % m]);
                let l = len(sub(q, p));
                if l < 6.0 { continue }
                let r = right(norm(sub(q, p)));
                let out = if ccw { mul(r, -1.0) } else { r };
                let mid = mul(add(p, q), 0.5);
                let out = if within(&b.pts, add(mid, mul(out, 0.3))) { mul(out, -1.0) } else { out };
                let f = add(mid, mul(out, 1.0));
                let v = t.cover_at(add(mid, mul(out, 4.0))[0], add(mid, mul(out, 4.0))[1]);
                if v & 128 != 0 || !(v & 32 != 0 || v & 31 == 9) { continue }
                let y = w.height(f[0] + o[0], f[1] + o[1]) - b.base;
                n += 1;
                h[((-y + 0.5).max(0.0) as usize).min(7)] += 1;
                if let Some(a) = &at { let g = add(f, o); if len(sub(g, [a[0], a[1]])) < a[2] { println!("({:.0},{:.0}) 종류 {} 바닥 {:.2} 앞땅 {:.2} 벽 {:.0} m 높이 {:.0} 낮은 {:.2} 양식 {}", g[0], g[1], b.kind, b.base, y + b.base, l, b.height, b.low, b.style) } }
                if y < -2.0 { far.push((y, f[0] + o[0], f[1] + o[1])) }
            }
        }
    } }
    println!("벽 {n}: 앞땅이 바닥보다 낮은 정도 [0.5 안, 1.5, 2.5, …] {h:?}");
    far.sort_by(|a, b| a.0.total_cmp(&b.0));
    if at.is_none() { for q in far.iter().step_by((far.len() / 14).max(1)) { println!("{:.1} ({:.0},{:.0})", q.0, q.1, q.2) } }
}
