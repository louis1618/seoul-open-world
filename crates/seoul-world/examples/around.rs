//! 어느 자리 둘레에 놓인 것들을 적는다: -- x z r
use seoul_world::{props, util::*};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = seoul_world::data::World::load(std::path::Path::new("assets/world")).unwrap();
    for i in 0..a.len() / 3 {
        let (x, z, r) = (a[i * 3], a[i * 3 + 1], a[i * 3 + 2]);
        println!("== ({x}, {z}) 땅 {:.2}", w.height(x, z));
        let (tx, tz) = ((x / 512.0).floor() as i32, (z / 512.0).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        let o = t.origin();
        let m = props::build(&w, &t, true);
        let near = |p: V2| len(sub(add(p, o), [x, z]));
        for q in m.inst.iter().filter(|q| near([q.at[0], q.at[2]]) < r) {
            let n = (q.id as usize).checked_sub(props::TREES as usize).map_or("나무".into(), |k| props::THINGS[k].0.to_string());
            println!("  {n} {:.1} m ({:.1}, {:.1}) 높이 {:.1}", near([q.at[0], q.at[2]]), q.at[0] + o[0], q.at[2] + o[1], q.at[1]);
        }
        for q in m.masts.iter().filter(|q| near([q[0], q[2]]) < r) { println!("  기둥 {:.1} m ({:.1}, {:.1})", near([q[0], q[2]]), q[0] + o[0], q[2] + o[1]); }
        for q in m.cars.iter().filter(|q| near([q.at[0], q.at[2]]) < r + 2.0) { println!("  세운 차 {:.1} m ({:.1}, {:.1})", near([q.at[0], q.at[2]]), q.at[0] + o[0], q.at[2] + o[1]); }
        for e in &t.edges {
            for s in e.pts.windows(2) {
                let (c, k) = closest([s[0][0], s[0][2]], [s[1][0], s[1][2]], sub([x, z], o));
                if len(sub(c, sub([x, z], o))) < e.width * 0.5 + 2.0 { println!("  길 k{} 너비 {:.1} 가운데에서 {:.1} 높이 {:.1} 표시 {} {}", e.k, e.width, len(sub(c, sub([x, z], o))), lerp(s[0][1], s[1][1], k), e.flags, w.name(e.name)); }
            }
        }
        for b in &t.buildings { let d = b.pts.windows(2).map(|s| len(sub(closest(s[0], s[1], sub([x, z], o)).0, sub([x, z], o)))).fold(1e9, f32::min); let hit = inside(&b.pts, sub([x, z], o)); if d < r || hit { println!("  건물 kind {} 높이 {:.0} 들림 {:.1} 거리 {d:.1}{}", b.kind, b.height, b.lift, if hit { " (안)" } else { "" }); } }
    }
}
