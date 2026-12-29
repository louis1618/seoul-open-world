//! 한 자리 둘레의 모퉁이 면(Fill)과 노면 띠의 높이: patch x,z[,r]
use seoul_world::{World, data::TILE, roads::*, util::*};
use std::sync::Arc;
fn main() {
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let r = v.get(2).copied().unwrap_or(1.0);
        let t = w.tile((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32).unwrap();
        let o = t.origin();
        let p = sub([v[0], v[1]], o);
        println!("== {a} 땅 {:.2} 옮김 {:.2}", w.height(v[0], v[1]), w.verge(v[0], v[1]));
        for (i, f) in t.fills.iter().enumerate() {
            if let Some((y, n)) = f.at(p, r) {
                println!("면 {i} 급 {} 다리 {} 세모 {} 높이 {y:.2} 법선 {:.2?}", f.k, f.bridge, f.tris.len(), n);
                for q in &f.tris {
                    if let Some((h, _)) = (seoul_world::data::Fill { k: f.k, bridge: f.bridge, tris: vec![*q], rims: vec![] }).at(p, r) { print!("   [{h:.2}]"); println!("   {}", q.iter().map(|v| format!("({:.2},{:.2}) y{:.2}", v[0] + o[0], v[2] + o[1], v[1])).collect::<Vec<_>>().join("  ")) }
                }
            }
        }
        for (i, e) in t.edges.iter().enumerate() {
            if e.pts.len() < 2 || e.k > 9 { continue }
            let rb = ribbon(&w, o, e, 4.0);
            for q in rb.windows(2) {
                let Some((s, x)) = foot(q[0].p, q[1].p, q[0].n, q[1].n, p) else { continue };
                if !(-0.05..=1.05).contains(&s) || x.abs() > lerp(q[0].half, q[1].half, s) + r { continue }
                println!("길 {i} 급 {} {} t {s:.2} x {x:.2} 반폭 {:.2} y {:.2}→{:.2} 옆 {:.2?} {:.2?} 끝 {:.1?} vf {}", e.k, w.name(e.name), q[0].half, q[0].y, q[1].y, q[0].side, q[1].side, q[0].end, q[0].vf);
            }
        }
    }
}
