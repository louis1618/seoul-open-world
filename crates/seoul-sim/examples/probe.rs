//! 한 자리 둘레의 바닥을 짚어 본다: probe x,z,y …  (0.5 m마다 동서·남북으로 높이와 바닥 종류)
use seoul_world::{World, collide::*, data::*};
use std::{path::Path, sync::Arc};
fn main() {
    let w = Arc::new(World::load(Path::new("assets/world")).unwrap());
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
        let mut col = Colliders::new(w.clone());
        for i in -1..=1 { for j in -1..=1 { if let Some(t) = w.tile(tx + i, tz + j) { col.insert((tx + i, tz + j), Arc::new(TileCollider::new(&w, &t))) } } }
        println!("== {a} 땅 {:.2}", w.height(v[0], v[1]));
        for (n, d) in [("동서", [1.0f32, 0.0f32]), ("남북", [0.0, 1.0])] {
            let l: Vec<String> = (-6..=6).map(|i| { let q = [v[0] + d[0] * i as f32 * 0.5, v[1] + d[1] * i as f32 * 0.5]; let g = col.road(q[0], q[1], v[2]); format!("{:.2}{}{}", g.y, if g.deck { "d" } else { "" }, match g.surface { Surface::Road => "", Surface::Walk => "w", Surface::Roof => "r", Surface::Grass => "g", _ => "?" }) }).collect();
            println!("{n} {}", l.join(" "));
        }
    }
}
