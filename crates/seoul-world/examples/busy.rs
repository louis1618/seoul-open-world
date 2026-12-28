//! busy x z r: 그 둘레 건물의 종류, 층, 상호 수를 적는다
use seoul_world::{data::*, util::*};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let q = [a[0], a[1]];
    let (tx, tz) = ((q[0] / TILE).floor() as i32, (q[1] / TILE).floor() as i32);
    let mut by = std::collections::BTreeMap::<(u8, u8), (u32, u32, f32)>::new();
    for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))) {
        let Some(t) = w.tile(tx + i, tz + j) else { continue };
        let o = [(tx + i) as f32 * TILE, (tz + j) as f32 * TILE];
        for b in &t.buildings {
            let c = add(o, obb(&b.pts).0);
            if len(sub(c, q)) < a[2] {
                let e = by.entry((b.kind, b.floors.min(20) / 3 * 3)).or_default();
                (e.0, e.1, e.2) = (e.0 + 1, e.1 + b.shops.len() as u32, e.2 + area(&b.pts).abs());
            }
        }
    }
    for (k, v) in by {
        println!("종류 {} 층 {}~ : {}채 상호 {} 넓이 {:.0}", k.0, k.1, v.0, v.1, v.2);
    }
}
