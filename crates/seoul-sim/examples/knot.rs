// 한 자리 둘레의 길과 이음: knot x z r
use seoul_world::{World, net::*};
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let mut ids = vec![];
    let (tx, tz) = ((a[0] / 512.0).floor() as i32, (a[1] / 512.0).floor() as i32);
    for i in -1..=1 { for j in -1..=1 { if let Some(t) = w.tile(tx + i, tz + j) { ids.extend(tile_edges(&w, &t)); } } }
    for (id, e) in &ids {
        let near = e.pts.iter().map(|p| ((p[0] as f64 - a[0]).powi(2) + (p[2] as f64 - a[1]).powi(2)).sqrt()).fold(1e9, f64::min);
        if near < a[2] && e.k <= 7 {
            let (p, q) = (e.pts[0], e.pts[e.pts.len() - 1]);
            println!("{id} k{} 차로 {} 한쪽 {} 링크 {} 버스 {} 길이 {:.0} 반폭 {:.1} 마디 {}.{}→{}.{} 다듬 {:.1} {:.1} 신호 {:?} 축 {:?} ({:.0},{:.0})→({:.0},{:.0})", e.k, e.lanes, e.oneway, e.link, e.bus, e.len, e.half, e.node[0] >> 6, e.node[0] & 63, e.node[1] >> 6, e.node[1] & 63, e.trim[0], e.trim[1], e.sig, e.axis, p[0] as f64 - a[0], p[2] as f64 - a[1], q[0] as f64 - a[0], q[2] as f64 - a[1]);
        }
    }
}
