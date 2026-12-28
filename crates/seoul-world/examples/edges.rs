//! 네모 안을 지나는 길의 종류와 너비, 꺾은 점을 적는다: -- x0 z0 x1 z1
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = seoul_world::data::World::load(std::path::Path::new("assets/world")).unwrap();
    for tx in (a[0] / 512.0).floor() as i32..=(a[2] / 512.0).floor() as i32 {
        for tz in (a[1] / 512.0).floor() as i32..=(a[3] / 512.0).floor() as i32 {
            let t = w.tile(tx, tz).unwrap();
            let o = [tx as f32 * 512.0, tz as f32 * 512.0];
            for e in &t.edges {
                let p: Vec<[f32; 2]> = e.pts.iter().map(|p| [p[0] + o[0], p[2] + o[1]]).collect();
                if p.iter().any(|p| p[0] > a[0] && p[0] < a[2] && p[1] > a[1] && p[1] < a[3]) {
                    println!("k{} w{:.1} lanes{} {} {}", e.k, e.width, e.lane_count(), w.name(e.name), p.iter().map(|p| format!("({:.0},{:.0})", p[0], p[1])).collect::<Vec<_>>().join(" "));
                }
            }
        }
    }
}
