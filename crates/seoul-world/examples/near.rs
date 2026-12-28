//! 이 자리 둘레의 건물, 길, 담, 대문을 적는다: near -- x z 반지름
use seoul_world::data::*;
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new(&std::env::var("W").unwrap_or("assets/world".into()))).unwrap();
    let (tx, tz) = ((a[0] / TILE).floor() as i32, (a[1] / TILE).floor() as i32);
    for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (tx + i, tz + j))) {
        let Some(t) = w.tile(i, j) else { continue };
        let p = [a[0] - i as f32 * TILE, a[1] - j as f32 * TILE];
        let near = |q: &[f32; 2]| (q[0] - p[0]).hypot(q[1] - p[1]) < a[2];
        for (n, b) in t.buildings.iter().enumerate() {
            if b.pts.iter().any(near) {
                let l: Vec<_> = b.pts.iter().map(|q| format!("{:.1},{:.1}", q[0] + i as f32 * TILE, q[1] + j as f32 * TILE)).collect();
                println!("건물 {n} {} 종류 {} 층 {} 높이 {:.1} 바닥 {:.1} 낮은 땅 {:.1} 뜸 {:.1} 트임 {:.1} {}", w.name(b.label), b.kind, b.floors, b.height, b.base, b.low, b.lift, b.open, l.join(" "));
            }
        }
        for e in &t.edges {
            if e.pts.iter().any(|q| near(&[q[0], q[2]])) {
                let l: Vec<_> = e.pts.iter().map(|q| format!("{:.1},{:.1}", q[0] + i as f32 * TILE, q[2] + j as f32 * TILE)).collect();
                println!("길 k{} 폭 {:.1} 굴 {:?} {}", e.k, e.width, e.flags, l.join(" "));
            }
        }
        for f in &t.walls {
            if near(&f.a) || near(&f.b) {
                println!("담 {:?} ({:.1},{:.1})-({:.1},{:.1})", f.k, f.a[0] + i as f32 * TILE, f.a[1] + j as f32 * TILE, f.b[0] + i as f32 * TILE, f.b[1] + j as f32 * TILE);
            }
        }
        for h in &t.homes {
            if near(&h.at) {
                println!("집 건물 {} 문 ({:.1},{:.1}) 반폭 {:.1}", h.b, h.at[0] + i as f32 * TILE, h.at[1] + j as f32 * TILE, h.half);
            }
        }
    }
}
