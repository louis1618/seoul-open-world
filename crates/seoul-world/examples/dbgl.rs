//! 한 자리에 겹쳐 그려진 노면들: dbgl x,z …
use seoul_world::{World, data::TILE, util::*};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        let o = t.origin();
        let p = sub([v[0], v[1]], o);
        println!("== {a} 땅 {:.2} 언덕 {:.2}", w.height(v[0], v[1]), w.hills(v[0], v[1]));
        let m = seoul_world::roads::build(&w, &t, 0).road;
        if let Some(r) = std::env::var("RAIL").ok().and_then(|v| v.parse::<f32>().ok()) {
            // 둘레의 난간 토막 (콘크리트 3번)
            let mut seen = std::collections::BTreeMap::<(i32, i32), (f32, f32, f32)>::new();
            for k in m.idx.chunks_exact(3) {
                let c = m.col[k[0] as usize];
                if (c[0] * 16.0).round() != 14.0 || (c[2] * 32.0).round() != 3.0 { continue }
                let q = [0, 1, 2].map(|j| m.pos[k[j] as usize]);
                let g = [0, 1, 2].map(|a| (q[0][a] + q[1][a] + q[2][a]) / 3.0);
                if len(sub([g[0], g[2]], p)) > r { continue }
                let l = [0, 1, 2].map(|j| len(sub([q[j][0], q[j][2]], [q[(j + 1) % 3][0], q[(j + 1) % 3][2]]))).into_iter().fold(0.0, f32::max);
                let e = seen.entry(((g[0] + o[0]).round() as i32, (g[2] + o[1]).round() as i32)).or_insert((g[1], g[1], 0.0));
                *e = (e.0.min(g[1]), e.1.max(g[1]), e.2.max(l));
            }
            for (k, v) in seen { println!("  난간 {k:?} y {:.2}~{:.2} 길이 {:.1}", v.0, v.1, v.2) }
        }
        for k in m.idx.chunks_exact(3) {
            let q = [0, 1, 2].map(|j| m.pos[k[j] as usize]);
            let c = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0]);
            let (u, v, x) = (c(q[1], q[2]), c(q[2], q[0]), c(q[0], q[1]));
            let d = u + v + x;
            if d.abs() < 1e-6 || u * d < 0.0 || v * d < 0.0 || x * d < 0.0 { continue }
            let c = m.col[k[0] as usize];
            println!("  y {:.2} 급 {:.0} 반폭 {:.1} 둥근끝 {} 삼각형 {:?}", (q[0][1] * u + q[1][1] * v + q[2][1] * x) / d, c[0] * 16.0, c[2] * 32.0, m.uv1[k[0] as usize][0] == -9.0, q.map(|v| [v[0] + o[0], v[1], v[2] + o[1]].map(|v| (v * 100.0).round() / 100.0)));
        }
        for (i, e) in t.edges.iter().enumerate().filter(|e| e.1.k <= 7) {
            let d = e.pts.windows(2).map(|q| len(sub(closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], p).0, p))).fold(f32::MAX, f32::min);
            if d > e.width * 0.5 + 1.5 { continue }
            for r in seoul_world::roads::ribbon(&w, o, e, 4.0) { if len(sub(r.p, p)) < 12.0 { println!("  길 {i} 급 {} s {:.1} 떨어짐 {:.1} y {:.2} 옆 {:.2} {:.2} 맨땅 {} 판 {:?} 끝 {:?} 다리 {}", e.k, r.s, len(sub(r.p, p)), r.y, r.side[0], r.side[1], r.bare, r.plane, r.end, r.vf) } }
        }
    }
}
