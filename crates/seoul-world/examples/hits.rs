//! 이 자리 둘레에서 차가 부딪히는 것: hits -- x z
use seoul_world::{collide::*, data::*, props};
use std::sync::Arc;
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    for q in a.chunks_exact(2) {
        let mut c = Colliders::new(w.clone());
        let k = ((q[0] / TILE).floor() as i32, (q[1] / TILE).floor() as i32);
        for i in -1..=1 {
            for j in -1..=1 {
                if let Some(t) = w.tile(k.0 + i, k.1 + j) {
                    let bare = std::env::var("BARE").is_ok();
                    let t0 = TileCollider::new(&w, &t);
                    c.insert((k.0 + i, k.1 + j), Arc::new(if bare { t0 } else { t0.plant(&props::build(&w, &t, true)) }));
                }
            }
        }
        println!("== {} {}", q[0], q[1]);
        for j in -8..=8 {
            let l: String = (-16..=16).map(|i| {
                let (x, z) = (q[0] + i as f32 * 0.5, q[1] + j as f32 * 1.0);
                let y = c.ground(x, z, w.height(x, z)).y;
                if c.push_out(x, z, y + 0.1, 1.1, 0.25).is_some() { '#' } else if c.cover(x, z) & 32 != 0 { '.' } else { ' ' }
            }).collect();
            println!("{l}");
        }
    }
}
