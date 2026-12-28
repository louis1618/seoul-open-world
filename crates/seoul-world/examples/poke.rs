//! 길로 튀어나온 건물을 센다.
use seoul_world::util::*;
fn main() {
    let w = seoul_world::data::World::load(std::path::Path::new("assets/world")).unwrap();
    let (mut all, mut hit, mut deep) = (0, [0usize; 11], [0usize; 11]);
    let mut ex = vec![];
    for tz in -14..4 { for tx in -6..12 {
        let Some(t) = w.tile(tx, tz) else { continue };
        let o = t.origin();
        for b in &t.buildings {
            if b.lift > 0.1 || b.open > 0.0 || b.height < 2.5 { continue }
            all += 1;
            let (mut worst, mut at, mut k) = (0.0f32, [0.0; 2], 0);
            for e in t.edges.iter().filter(|e| e.k <= 7 && e.flags & 6 == 0) {
                for s in e.pts.windows(2) {
                    let (p, q) = ([s[0][0], s[0][2]], [s[1][0], s[1][2]]);
                    let l = len(sub(q, p));
                    for i in 0..=(l / 1.5) as i32 {
                        let c = add(p, mul(sub(q, p), (i as f32 * 1.5 / l.max(0.1)).min(1.0)));
                        let d = if inside(&b.pts, c) { 0.0 } else { (0..b.pts.len()).map(|i| len(sub(closest(b.pts[i], b.pts[(i + 1) % b.pts.len()], c).0, c))).fold(1e9, f32::min) };
                        let v = e.width * 0.5 - d;
                        if v > worst { worst = v; at = add(c, o); k = e.k as usize; }
                    }
                }
            }
            if worst > 0.25 { hit[k] += 1; if worst > 1.0 { deep[k] += 1; if ex.len() < 12 && k < 6 { ex.push((k, worst, at, b.kind)); } } }
        }
    } }
    println!("건물 {all} 0.25 m 넘게 {hit:?} 1 m 넘게 {deep:?}\n{ex:?}");
}
