//! 어느 자리의 큰길에 차가 얼마나 있는지 잰다: -- x z 대수 [초]
use glam::Vec3;
use seoul_sim::traffic::*;
use seoul_world::{World, data::TILE, net::*};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let (x, z) = (a[0], a[1]);
    let mut net = Net::default();
    let (cx, cz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    for tz in cz - 1..=cz + 1 { for tx in cx - 1..=cx + 1 { if let Some(q) = w.tile(tx, tz) { net.insert((tx, tz), tile_edges(&w, &q)); } } }
    let eye = Vec3::new(x, net.edges.values().map(|e| e.at(e.len * 0.5).0).min_by(|p, q| (p[0] - x).hypot(p[2] - z).total_cmp(&(q[0] - x).hypot(q[2] - z))).unwrap()[1], z);
    let lanes: f32 = net.edges.values().filter(|e| e.k <= 3).map(|e| {
        let n = (e.len / 5.0) as i32;
        (0..n).filter(|i| { let (p, _) = e.at(*i as f32 * 5.0); (p[0] - x).hypot(p[2] - z) < 200.0 }).count() as f32 * 5.0 * e.lanes.max(1) as f32
    }).sum::<f32>() / 1000.0;
    let mut tr = Traffic::default();
    tr.want = a[2] as usize;
    tr.reset();
    let secs = a.get(3).copied().unwrap_or(120.0);
    let mut t = 0.0f64;
    let mut n = 0;
    while t < secs as f64 {
        tr.step(1.0 / 30.0, &net, &Scene { time: t, eye, look: Vec3::NEG_Z, grip: 1.0, hour: 18.0, blockers: &[] });
        if n % 600 == 0 {
            let near: Vec<_> = tr.list.iter().filter(|c| (c.pos - eye).length() < 200.0).collect();
            let big = near.iter().filter(|c| net.edges.get(&c.on()).is_some_and(|e| e.k <= 3)).count();
            println!("{t:4.0}초 모두 {} 200 m 안 {} 큰길 {big} → 차로 1 km에 {:.0}대, 평균 속도 {:.0} km/h", tr.list.len(), near.len(), big as f32 / lanes, near.iter().map(|c| c.v).sum::<f32>() / near.len().max(1) as f32 * 3.6);
        }
        t += 1.0 / 30.0;
        n += 1;
    }
}
