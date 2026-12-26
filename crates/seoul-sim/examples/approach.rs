//! 활주로 양쪽 진입로에서 필요한 활강 기울기를 건물 자료로 잰다.
use seoul_world::{World, collide::Colliders};
use std::{path::Path, sync::Arc};
fn main() {
    let w = Arc::new(World::load(Path::new("assets/world")).unwrap());
    let mut col = Colliders::new(w.clone());
    for r in &w.meta.runways {
        for (a, b) in [(r.a, r.b), (r.b, r.a)] {
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let (aim, mut worst) = (if l < 2000.0 { 90.0 } else { 300.0 }, vec![]);
            for i in 0..150 {
                let s = 20.0 + i as f32 * 20.0;
                for o in [-20.0, 0.0, 20.0] {
                    let p = [a[0] - d[0] * s - d[1] * o, a[1] - d[1] * s + d[0] * o];
                    col.ensure(p[0], p[1]);
                    let top = col.roof_near(p[0], p[1], 6.0).max(w.height(p[0], p[1])) + 8.0;
                    worst.push(((top - r.y) / (s + aim), s, top - r.y));
                }
            }
            worst.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{} {} 시작 ({:.0},{:.0}) 폭 {}: {:?}", r.airport, r.name, a[0], a[1], r.w, &worst[..4]);
        }
    }
}
