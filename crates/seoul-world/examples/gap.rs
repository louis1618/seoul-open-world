use seoul_world::metro::*;
fn main() {
    let m = Metro::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/world")).unwrap();
    let mut all = vec![];
    for s in &m.stations {
        for (j, q) in s.sites.iter().enumerate() {
            for (k, t) in m.lines[q.line].tracks.iter().enumerate() {
                let Some(p) = t.stops.iter().filter(|p| p.name == s.name).min_by(|a, b| { let f = |p: &Stop| { let v = t.at(p.s); q.uv([v[0] as f32, v[2] as f32])[0].abs() }; f(a).total_cmp(&f(b)) }) else { continue };
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                let mut dy = 0.0f32;
                for i in -20..=20 {
                    let v = t.at(p.s + i as f64 * q.lp as f64 * 0.5 / 20.0);
                    let uv = q.uv([v[0] as f32, v[2] as f32]);
                    if uv[1].abs() > q.h + 9.0 { continue }
                    let e = uv[1].abs() - q.h;
                    lo = lo.min(e); hi = hi.max(e); dy = dy.max((v[1] as f32 - q.rail(uv[0])).abs());
                }
                all.push((lo.abs().max(hi.abs()), lo, hi, dy, s.name.clone(), m.lines[q.line].id.clone(), j, k, q.island, q.h));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = all.len();
    for f in [0.25, 0.5, 0.75, 0.9, 0.95, 0.99] { print!("{f}: {:.2}  ", all[(n as f32 * f) as usize].0); }
    println!("\n{n}");
    for a in all.iter().rev().take(24) { println!("{:?}", a); }
    for a in all.iter().filter(|a| ["잠실", "잠실나루", "강변"].contains(&&*a.4)) { println!("{:?}", a); }
}
