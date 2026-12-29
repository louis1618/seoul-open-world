//! 사람이 건너는 줄이 그려진 횡단보도와 맞는지 잰다: -- [x z] (없으면 서울을 훑는다)
use glam::{Vec2, Vec3};
use seoul_sim::crowd::*;
use seoul_world::{World, data::TILE, net::*};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = std::sync::Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let mut at: Vec<(f32, f32)> = vec![];
    if a.len() == 2 { at.push((a[0], a[1])) } else { for z in (-24..16).step_by(5) { for x in (-16..38).step_by(5) { at.push(((x as f32 + 0.5) * TILE, (z as f32 + 0.5) * TILE)) } } }
    let (mut n, mut far, mut big) = (0, [0usize; 8], vec![]);
    for (x, z) in at {
        let mut net = Net::default();
        let mut col = seoul_world::collide::Colliders::new(w.clone());
        let mut zeb = vec![];
        let (cx, cz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        for tz in cz - 1..=cz + 1 { for tx in cx - 1..=cx + 1 { if let Some(q) = w.tile(tx, tz) {
            let o = q.origin();
            zeb.extend(seoul_world::street::zebras(&w, &q).iter().map(|p| (Vec2::new(p.x + o[0], p.z + o[1]), Vec2::new(p.ang.cos(), p.ang.sin()), p.par as f32 * 0.5)));
            net.insert((tx, tz), tile_edges(&w, &q));
            col.insert((tx, tz), std::sync::Arc::new(seoul_world::collide::TileCollider::new(&w, &q).plant(&seoul_world::props::build(&w, &q, true))));
        } } }
        let y = w.height(x, z);
        for v in ways(&net, &col, Vec2::new(x, z)) {
            // 건너는 줄 위의 두 자리(가장자리에서 2 m)마다 가장 가까운 횡단보도 줄에서 벗어난 거리
            let (p, q) = (Vec2::new(v.a.x, v.a.z), Vec2::new(v.b.x, v.b.z));
            let d = (q - p).normalize_or_zero();
            let off = [p + d * 4.0, q - d * 4.0].map(|c| zeb.iter().filter(|(z, t, h)| (c - *z).perp_dot(*t).abs() < h + 1.0).map(|(z, t, _)| (c - *z).dot(*t).abs()).fold(99.0f32, f32::min));
            n += 1;
            for o in off { far[(o as usize).min(7)] += 1; }
            if off[0].max(off[1]) > 1.5 { big.push((off, v.a, v.b)) }
        }
        let _ = (y, Vec3::ZERO);
    }
    println!("건너는 줄 {n}, 횡단보도 가운데에서 벗어난 거리(m)마다 {far:?}, 1.5 m 넘게 벗어난 줄 {}", big.len());
    for (o, a, b) in big.iter().take(25) { println!("{:.1} {:.1}  ({:.1}, {:.1}) → ({:.1}, {:.1})", o[0], o[1], a.x, a.z, b.x, b.z); }
}
