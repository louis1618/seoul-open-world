//! 중앙버스정류장이 몇 곳이나 세워지는지 센다.
use seoul_world::{World, street::Form};
fn main() {
    let w = World::load(&std::path::PathBuf::from("assets/world")).unwrap();
    let (mut want, mut got, mut lanes) = (0, 0, std::collections::BTreeMap::new());
    for (k, v) in w.places.iter() {
        let c: Vec<_> = v.iter().filter(|p| !p.exit && p.no == "c").collect();
        if c.is_empty() { continue; }
        want += c.len();
        let t = w.tile(k.0, k.1).unwrap();
        got += t.stops.iter().filter(|s| s.form == Form::Median).count();
        for p in c {
            let q = [p.at[0] - t.origin()[0], p.at[1] - t.origin()[1]];
            let e = t.edges.iter().filter(|e| (1..=6).contains(&e.k)).map(|e| (e, (0..e.pts.len() - 1).map(|i| { let (c, _) = seoul_world::util::closest([e.pts[i][0], e.pts[i][2]], [e.pts[i + 1][0], e.pts[i + 1][2]], q); (c[0] - q[0]).hypot(c[1] - q[1]) }).fold(1e9f32, f32::min))).min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((e, d)) = e { *lanes.entry((e.lane_count(), e.oneway(), e.busway(), d as i32 / 4 * 4)).or_insert(0) += 1; }
        }
    }
    println!("{want} 곳 가운데 {got} 곳");
    for (k, n) in lanes { println!("차로 {} 일방 {} 버스 {} 거리 {}~ : {n}", k.0, k.1, k.2, k.3); }
}
