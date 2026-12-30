use seoul_world::*;
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let (tx, tz) = ((v[0] / 512.0).floor() as i32, (v[1] / 512.0).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        let c = city::build(&w, &t, true); let r = roads::build(&w, &t, 0); let p = props::build(&w, &t, true);
        println!("== {a}");
        for (n, m) in [("벽", &c.walls), ("간판", &c.signs), ("글자", &c.letters), ("길", &r.road), ("물건", &p.solid), ("잎", &p.leaf), ("표지", &p.signs), ("돌", &p.mono)] {
            print!("{n}: {:.1}만/{:.1}", m.idx.len() as f32 / 30000.0, m.pos.len() as f32 / 1e4);
            for s in [0.03, 0.06, 0.1, 0.15, 0.25, 0.4] { let q = m.sieve(s); print!("  {s}:{:.2}/{:.2}", q.idx.len() as f32 / 30000.0, q.pos.len() as f32 / 1e4); }
            println!();
        }
    }
}
