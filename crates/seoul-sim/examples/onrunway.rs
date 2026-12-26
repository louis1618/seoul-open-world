use seoul_world::{World, collide::Colliders};
use std::{path::Path, sync::Arc};
fn main() {
    let w = Arc::new(World::load(Path::new("assets/world")).unwrap());
    let mut col = Colliders::new(w.clone());
    for r in &w.meta.runways {
        let l = (r.b[0] - r.a[0]).hypot(r.b[1] - r.a[1]);
        let d = [(r.b[0] - r.a[0]) / l, (r.b[1] - r.a[1]) / l];
        let mut hits = vec![];
        for i in -20..(l as i32 / 5 + 20) {
            for o in -5..=5 {
                let (s, o) = (i as f32 * 5.0, o as f32 * (r.w * 0.5 + 8.0) / 5.0);
                let p = [r.a[0] + d[0] * s - d[1] * o, r.a[1] + d[1] * s + d[0] * o];
                col.ensure(p[0], p[1]);
                let y = w.height(p[0], p[1]);
                if let Some(v) = col.push_out(p[0], p[1], y + 0.5, 2.0, 0.7) { hits.push(format!("({s:.0},{o:.0}) 건물 {:.1} 꼭대기 {:.1}", v[0].hypot(v[1]), col.roof_near(p[0], p[1], 1.0) - y)); }
                let g = col.ground(p[0], p[1], y + 0.5);
                if (g.y - y).abs() > 0.3 || g.deck { hits.push(format!("({s:.0},{o:.0}) 바닥 {:?} {:.1}", g.surface, g.y - y)); }
            }
        }
        println!("{} {}: {} {:?}", r.airport, r.name, hits.len(), &hits[..hits.len().min(8)]);
    }
}
