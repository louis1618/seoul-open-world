//! 한 자리 둘레의 노면을 글자로 그린다: plan x,z,y[,간격] …  (높이 차 cm, d 노면 · 땅 #막힘)
use seoul_world::{World, collide::Colliders};
use std::{path::Path, sync::Arc};
fn main() {
    let w = Arc::new(World::load(Path::new("assets/world")).unwrap());
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let s = v.get(3).copied().unwrap_or(1.0);
        let mut c = Colliders::new(w.clone());
        c.ensure(v[0], v[1]);
        println!("== {a}  (오른쪽 동쪽, 아래 남쪽, {s} m 간격)");
        if std::env::var("WHO").is_ok() {
            let g = c.road(v[0], v[1], v[2] + 0.6);
            println!("  노면 {:.2} 땅 {:.2} 밀림 {:?}", g.y, w.height(v[0], v[1]), c.push_out(v[0], v[1], g.y + 0.1, 1.3, 1.0));
            for d in c.decks_near(v[0], v[1]) { println!("  {d}") }
        }
        for j in -9..=9 {
            println!("{}", (-12..=12).map(|i| {
                let (x, z) = (v[0] + i as f32 * s, v[1] + j as f32 * s);
                let g = c.road(x, z, v[2] + 0.6);
                let h = c.push_out(x, z, g.y + 0.3, 1.1, 0.2).is_some();
                format!("{:>5}{}", ((g.y - v[2]) * 100.0).round().clamp(-999.0, 999.0), if h { '#' } else if g.deck { 'd' } else { '.' })
            }).collect::<String>());
        }
    }
}
