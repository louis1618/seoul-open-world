//! 간접광의 점을 짚어 본다: glow x,z  (둘레 11×11 점의 하늘 몫과 튕긴 빛)
use seoul_world::{World, bounce::*, data::*, util::*};
use std::{collections::HashMap, path::Path, sync::Arc};
fn main() {
    let w = World::load(Path::new("assets/world")).unwrap();
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
        let mut s: HashMap<(i32, i32), Arc<Slab>> = HashMap::new();
        for i in -1..=1 { for j in -1..=1 { if let Some(t) = w.tile(tx + i, tz + j) { s.insert((tx + i, tz + j), Arc::new(slab(&w, &t))); } } }
        let step = 2.0;
        let at = [v[0], v[1]].map(|v| ((v / step).round() - N as f32 * 0.5) * step);
        let cell = TILE / CELLS as f32;
        let rim = (96.0 / cell) as usize + 16;
        let m = (N as f32 * step / cell) as usize + rim * 2;
        let o = at.map(|v| ((v / cell).floor() - rim as f32) * cell);
        let f = Field::new(|i, j| s.get(&(i, j)).cloned(), o, m, 1, norm3([-0.5, 0.6, 0.4]));
        let mut p = solve(&f, at, step, None, [0.8; 3], [0.2; 3]);
        for _ in 0..2 { p = solve(&f, at, step, Some(&p), [0.8; 3], [0.2; 3]) }
        for l in 0..3 {
            println!("층 {l}: 하늘 / 튕긴 빛(%) — 옆 벽 N=+x");
            for j in -6..=6 { println!("{}", (-9..=9).map(|i| { let q = &p[(l * N + (N as i32 / 2 + j) as usize) * N + (N as i32 / 2 + i) as usize]; format!("{:3.0}/{:<3.0}", q.open([1.0, 0.0, 0.0]) * 100.0, q.sunny([1.0, 0.0, 0.0])[1] * 100.0) }).collect::<Vec<_>>().join(" ")) }
        }
    }
}
