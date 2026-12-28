//! near x z r: 그 자리 둘레를 지나는 길과 선로를 적는다
use seoul_world::{data::*, util::*};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let q = [a[0], a[1]];
    let (tx, tz) = ((q[0] / TILE).floor() as i32, (q[1] / TILE).floor() as i32);
    println!("땅 {:.2}", w.height(q[0], q[1]));
    for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))) {
        let Some(t) = w.tile(tx + i, tz + j) else { continue };
        let o = [(tx + i) as f32 * TILE, (tz + j) as f32 * TILE];
        for e in &t.edges {
            let mut b = (a[2], 0.0f32);
            for s in e.pts.windows(2) {
                let (c, k) = closest(add(o, [s[0][0], s[0][2]]), add(o, [s[1][0], s[1][2]]), q);
                if len(sub(c, q)) < b.0 {
                    b = (len(sub(c, q)), lerp(s[0][1], s[1][1], k));
                }
            }
            if b.0 < a[2] {
                println!("길 k{} 너비 {:.1} 차로 {} 거리 {:.1} 높이 {:.2} 점 {} {}", e.k, e.width, e.lanes, b.0, b.1, e.pts.len(), w.name(e.name));
            }
        }
    }
    for l in &w.metro.lines {
        for (i, t) in l.tracks.iter().enumerate() {
            let mut b = (a[2], [0.0; 3], 0);
            for (k, s) in t.p.windows(2).enumerate() {
                let (c, f) = closest([s[0][0] as f32, s[0][2] as f32], [s[1][0] as f32, s[1][2] as f32], q);
                if len(sub(c, q)) < b.0 {
                    b = (len(sub(c, q)), [c[0], lerp(s[0][1] as f32, s[1][1] as f32, f), c[1]], t.kind[k]);
                }
            }
            if b.0 < a[2] {
                println!("선로 {} {} 거리 {:.1} 자리 {:?} 종류 {}", l.id, i, b.0, b.1, b.2);
            }
        }
    }
}
