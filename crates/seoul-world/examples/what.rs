//! 한 자리 둘레에 선 것들: what x,z,r …  (물건 이름, 자리, 높이, 차도 가장자리까지의 거리)
use seoul_world::{World, data::*, props::*, util::*};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let c = [v[0], v[1]];
        println!("== {a} 땅 {:.2}", w.height(c[0], c[1]));
        let (tx, tz) = ((c[0] / TILE).floor() as i32, (c[1] / TILE).floor() as i32);
        for i in -1..=1 { for j in -1..=1 {
            let Some(t) = w.tile(tx + i, tz + j) else { continue };
            let o = t.origin();
            let x = Ctx::new(&w, &t, true);
            let say = |n: &str, at: V3| { let p = [at[0], at[2]]; if len(sub(add(o, p), c)) < v[2] { println!("  타일 {},{} {n} ({:.1},{:.1}) y {:.2} 땅 {:.2} 차도까지 {:.2} 같은 노면 {}", t.tx, t.tz, o[0] + p[0], o[1] + p[1], at[1], x.y(p), x.kerb(p), x.on_deck(p, at[1], 0.0)) } };
            let m = build(&w, &t, true);
            for q in &m.masts { say("기둥", *q) }
            for q in &m.cars { say("세운 차", q.at) }
            for q in &m.inst { say((q.id as usize).checked_sub(TREES as usize).map_or("나무", |k| THINGS[k].0), q.at) }
            for f in &t.fills { let q = sub(c, o); let d = f.tris.iter().flatten().map(|p| len(sub([p[0], p[2]], q))).fold(99.0f32, f32::min); if d < v[2] || f.at(q, 0.0).is_some() { println!("  메움 다리 {} {:?}", f.bridge, f.tris.iter().flatten().map(|p| [(p[0] + o[0]).round(), (p[1] * 10.0).round() / 10.0, (p[2] + o[1]).round()]).collect::<Vec<_>>()) } }
            for h in &t.homes { let q = add(o, h.at); if len(sub(q, c)) < v[2] + 14.0 { println!("  집 {:?} 문 ({:.1},{:.1}) 반폭 {:.2} 높이 {:.1} 문에서 차도까지 {:.2}", h.front, q[0], q[1], h.half, t.buildings[h.b].height, x.kerb(h.at)); if matches!(h.front, seoul_world::yard::Front::Piloti) { for p in &h.posts { let p = h.p(p[0], p[1]); println!("      기둥 ({:.1},{:.1}) 차도까지 {:.2} 표 {}", o[0] + p[0], o[1] + p[1], x.kerb(p), x.cover(p)) } } } }
            for (i, b) in t.buildings.iter().enumerate() { let q = sub(c, o); let d = (0..b.pts.len()).map(|k| len(sub(closest(b.pts[k], b.pts[(k + 1) % b.pts.len()], q).0, q))).fold(99.0f32, f32::min); let d = if inside(&b.pts, q) { -d } else { d }; if d < 1.4 { println!("  건물 {i} {:.2} m: 종류 {} 바닥 {:.1}~{:.1} 높이 {:.1} 들림 {:.1} 트임 {:.1} 넓이 {:.0} {:?}", d, b.kind, b.low, b.base, b.height, b.lift, b.open, area(&b.pts).abs(), b.pts.iter().map(|p| [(p[0] + o[0]).round(), (p[1] + o[1]).round()]).take(6).collect::<Vec<_>>()) } }
            for e in t.edges.iter().filter(|e| e.k <= 7) { for q in e.pts.windows(2) { let d = len(sub(closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], sub(c, o)).0, sub(c, o))); if d < v[2] + e.width * 0.5 { println!("  길 k{} {} 폭 {:.1} 거리 {:.1} y {:.2} {:.2} 다리 {} 굴 {} 낮음 {}", e.k, w.name(e.name), e.width, d, q[0][1], q[1][1], e.bridge(), e.tunnel(), e.low()); } } }
        } }
    }
}
