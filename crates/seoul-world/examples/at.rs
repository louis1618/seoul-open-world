//! 한 자리의 땅 높이와 둘레 길을 적는다: cargo run --example at -- x z 반지름
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = seoul_world::data::World::load(std::path::Path::new("assets/world")).unwrap();
    println!("땅 {:.2}", w.height(a[0], a[1]));
    let (tx, tz) = ((a[0] / 512.0).floor() as i32, (a[1] / 512.0).floor() as i32);
    for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (tx + i, tz + j))) {
        let Some(t) = w.tile(i, j) else { continue };
        let o = [i as f32 * 512.0, j as f32 * 512.0];
        for e in &t.edges {
            for p in &e.pts {
                let q = [p[0] + o[0], p[2] + o[1]];
                if (q[0] - a[0]).hypot(q[1] - a[1]) < a[2] {
                    println!("길 {} 종류 {} 폭 {:.1} 다리 {} ({:.1}, {:.2}, {:.1})", w.name(e.name), e.k, e.width, e.bridge(), q[0], p[1], q[1]);
                    break;
                }
            }
        }
        for b in &t.buildings {
            let n = b.pts.len() as f32;
            let m = b.pts.iter().fold([0.0f32; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
            let q = [m[0] + o[0], m[1] + o[1]];
            if (q[0] - a[0]).hypot(q[1] - a[1]) < a[2] {
                println!("건물 {} 종류 {} 높이 {:.1} 바닥 {:.2} 뜬 높이 {:.1} ({:.1}, {:.1}) 양식 {}", w.name(b.label), b.kind, b.height, b.base, b.lift, q[0], q[1], b.style);
            }
        }
    }
}
