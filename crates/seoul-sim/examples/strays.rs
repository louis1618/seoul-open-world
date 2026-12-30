//! 횡단보도 밖의 큰길 위에 있는 사람을 센다: -- x z [x z ...]
use glam::{Vec2, Vec3};
use seoul_sim::{crowd::*, traffic::*};
use seoul_world::{World, data::TILE, net::*};
use std::collections::HashMap;
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = std::sync::Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    for q in a.chunks_exact(2) {
        let (x, z) = (q[0], q[1]);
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
        let eye = Vec3::new(x, w.height(x, z) + 1.7, z);
        let (mut n, mut bad) = (0, HashMap::<String, usize>::new());
        let mut show = vec![];
        for run in 0..3 {
            let mut cr = Crowd::default();
            cr.want = 330;
            cr.reset();
            let dt = 1.0 / 30.0;
            for i in 0..30 * 60 {
                let time = run as f64 * 40.0 + i as f64 * dt as f64;
                cr.step(dt, &net, &col, &Scene { time, eye, look: Vec3::X, grip: 1.0, hour: 14.0, blockers: &[] }, &[], &[], 1.0);
                if i % 30 != 1 { continue }
                for p in &cr.list {
                    n += 1;
                    let c = Vec2::new(p.pos.x, p.pos.z);
                    let on = net.edges.values().filter(|e| e.k <= 4 && !e.bridge && !e.tunnel).any(|e| e.pts.windows(2).any(|q| {
                        let (k, _) = seoul_world::util::closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], [c.x, c.y]);
                        Vec2::new(k[0] - c.x, k[1] - c.y).length() < e.half - 1.0 && (q[0][1].is_nan() || (q[0][1] - p.pos.y).abs() < 2.0)
                    }));
                    if on && !zeb.iter().any(|(z, t, h)| (c - *z).perp_dot(*t).abs() < h + 2.0 && (c - *z).dot(*t).abs() < 4.5) {
                        *bad.entry(format!("{:?} 처음 {}", p.doing, i == 1)).or_default() += 1;
                        if show.len() < 14 && i % 300 == 1 { show.push(format!("{:?} {:.1} {:.1} t{:.0}", p.doing, c.x, c.y, time)) }
                    }
                }
            }
        }
        println!("({x}, {z}) 사람·초 {n}, 횡단보도 밖 차도 위 {bad:?}\n   {}", show.join(" | "));
    }
}
