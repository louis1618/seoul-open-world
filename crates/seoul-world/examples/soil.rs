//! 한 자리 둘레에서 게임이 그리는 땅의 높이 - 노면 높이(cm): soil x,z,y[,간격[,n]]
use seoul_world::{World, collide::Colliders, data::TILE, util::*};
use std::sync::Arc;
fn main() {
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let (g, n) = (v.get(3).copied().unwrap_or(1.0), v.get(4).copied().unwrap_or(128.0) as usize);
        let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        let h = w.graded(&t, n);
        let mut c = Colliders::new(w.clone());
        c.ensure(v[0], v[1]);
        let (s, k) = (TILE / n as f32, n + 1);
        println!("== {a}  위: 땅 - 노면, 다리(d)인 자리만. 땅만 있으면 .");
        for j in -12..=12 {
            println!("{}", (-14..=14).map(|i| {
                let p = [v[0] + i as f32 * g, v[1] + j as f32 * g];
                let r = c.road(p[0], p[1], v[2] + 0.6);
                let q = sub(p, t.origin());
                let (a, b) = ((q[0] / s).clamp(0.0, n as f32 - 0.001), (q[1] / s).clamp(0.0, n as f32 - 0.001));
                let (i, j, x, y) = (a as usize, b as usize, a.fract(), b.fract());
                let f = |a: usize, b: usize| h[(j + b) * k + i + a];
                let y = if x + y < 1.0 { f(0, 0) + (f(1, 0) - f(0, 0)) * x + (f(0, 1) - f(0, 0)) * y } else { f(1, 1) + (f(0, 1) - f(1, 1)) * (1.0 - x) + (f(1, 0) - f(1, 1)) * (1.0 - y) };
                if r.deck { format!("{:>5}{}", ((y - r.y) * 100.0).round(), t.cover_at(q[0].clamp(0.0, 511.0), q[1].clamp(0.0, 511.0)) & 63) } else { format!("    .{:<2}", t.cover_at(q[0].clamp(0.0, 511.0), q[1].clamp(0.0, 511.0)) & 63) }
            }).collect::<String>());
        }
    }
}
