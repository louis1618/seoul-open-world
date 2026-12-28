//! 촬영 자리 찾기: spots 역 이름
use seoul_world::{metro::*, util::*};
fn main() {
    let m = Metro::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/world")).unwrap();
    for n in std::env::args().skip(1) {
        let s = m.stations.iter().find(|s| s.name == n).unwrap();
        println!("{n} kind {} 대합실 y {:.2} h {:.2} at {:?}", s.kind, s.y, s.h, s.at);
        for g in &s.gates { println!("  개찰구 {:?} 나가는 쪽 {:?} yaw {:.0} 칸 {}", g.0, g.1, g.1[0].atan2(-g.1[1]).to_degrees(), g.2); }
        for q in &s.sites {
            println!("  {}호선 {} 레일 {:.2} 반폭 {:.2} 길이 {} 역번호 {}", m.lines[q.line].id, if q.island { "섬식" } else { "상대식" }, q.y, q.h, q.lp, q.code);
            for u in [-60.0f32, 0.0, 60.0] { let d = q.d(u); for (a, b) in q.decks() { let v = (a + b) * 0.5; let p = q.p(u, v); println!("    u {u} v {v:.1} ({:.1}, {:.1}) y {:.2} 축 {:.0}도", p[0], p[1], q.rail(u) + PLAT, d[0].atan2(-d[1]).to_degrees()); } }
            for b in &q.bays { println!("    계단칸 {b:?}"); }
        }
        for f in &s.flights { let p = sub(f.r.a, mul(f.r.d, 7.2)); println!("  출구 {} 어귀 ({:.1}, {:.1}) 내려가는 쪽 {:.0}도, 안쪽 {:.2} → {:.2} 길이 {:.1}", f.no, p[0], p[1], f.r.d[0].atan2(-f.r.d[1]).to_degrees(), f.r.y0, f.r.y1, f.r.run); }
        for r in s.stairs.iter().take(12) { println!("  계단 {:?} d {:?} run {:.1} hw {:.1} {:.2}→{:.2} 접힘 {}", r.a, r.d, r.run, r.hw, r.y0, r.y1, r.fold); }
    }
}
