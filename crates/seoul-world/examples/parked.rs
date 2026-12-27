//! 세워 둔 차 검사: 동네마다 몇 대인지, 차도·건물·서로 겹친 차가 없는지. 자리를 주면 가까운 차를 적는다.
use seoul_world::{data::*, props, util::*};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let a: Vec<f32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    let spots: Vec<(&str, f64, f64)> = vec![("연남동", 37.5621, 126.9253), ("잠실 아파트", 37.5090, 127.0850), ("강남역", 37.4985, 127.0272), ("신림 빌라", 37.4825, 126.9300), ("북촌", 37.5826, 126.9836), ("이태원", 37.5345, 126.9940), ("성수", 37.5445, 127.0560), ("종로", 37.5700, 126.9830), ("목동", 37.5300, 126.8750), ("상계동", 37.6500, 127.0720), ("여의도", 37.5230, 126.9255), ("반포", 37.5060, 126.9950)];
    let list: Vec<(String, f32, f32)> = if a.is_empty() { spots.iter().map(|s| { let p = w.from_latlon(s.1, s.2); (s.0.to_string(), p[0], p[1]) }).collect() } else { a.chunks(2).map(|c| (format!("{c:?}"), c[0], c[1])).collect() };
    for (n, x, z) in list {
        let (tx, tz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        let Some(t) = w.tile(tx, tz) else { continue };
        let at = std::time::Instant::now();
        let m = props::build(&w, &t, true);
        let ms = at.elapsed().as_millis();
        let c = props::Ctx::new(&w, &t, true);
        let (mut road, mut near) = (0, 0);
        let mut by = [0; 9];
        for (i, v) in m.cars.iter().enumerate() {
            by[v.kind as usize] += 1;
            let [hl, hw] = seoul_world::parked::size(v.kind);
            let p = [v.at[0], v.at[2]];
            if [-1.0f32, 1.0].iter().any(|a| [-1.0f32, 1.0].iter().any(|b| c.kerb(add(p, add(mul(v.dir, a * hl), mul(right(v.dir), b * hw)))) < -0.05)) {
                road += 1;
            }
            near += m.cars[..i].iter().filter(|o| len(sub([o.at[0], o.at[2]], p)) < 2.1).count();
        }
        println!("{n}: {} 대, 차도에 걸침 {road}, 서로 겹침 {near}, 종류 {by:?}, {ms} ms", m.cars.len());
        if !a.is_empty() {
            let o = t.origin();
            for v in m.cars.iter().filter(|v| len(sub(add(o, [v.at[0], v.at[2]]), [x, z])) < 60.0).take(12) {
                println!("   ({:.0},{:.0}) 방향 {:?}", o[0] + v.at[0], o[1] + v.at[2], v.dir);
            }
        }
    }
}
