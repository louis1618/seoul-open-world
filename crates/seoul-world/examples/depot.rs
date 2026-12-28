//! 역과 선로 메시의 크기와 어긋남을 센다: cargo run --release --example depot [역]
use seoul_world::{depot, metro::Metro, World};
fn main() {
    let dir = std::path::Path::new("assets/world");
    let net = Metro::load(dir).unwrap();
    let w = World::load(dir).unwrap();
    let only = std::env::args().nth(1);
    let (mut big, mut sum, t0) = ((0, String::new()), 0, std::time::Instant::now());
    for s in &net.stations {
        if only.as_ref().is_some_and(|o| *o != s.name) { continue; }
        let p = depot::station(&net, s);
        for m in [&p.solid, &p.floor, &p.glass] {
            if let Err(e) = m.check() { println!("{} {e}", s.name); }
            assert_eq!(m.uv1.len(), m.pos.len(), "{}", s.name);
        }
        let n = (p.solid.idx.len() + p.floor.idx.len() + p.glass.idx.len()) / 3;
        if n > big.0 { big = (n, s.name.clone()); }
        sum += n;
        if only.is_some() { println!("{} 단단한 {} 바닥 {} 유리 {} 글 {}", s.name, p.solid.idx.len() / 3, p.floor.idx.len() / 3, p.glass.idx.len() / 3, p.words.len()); }
    }
    println!("역 {} 평균 {} 가장 큰 {:?} {:?}", net.stations.len(), sum / net.stations.len(), big, t0.elapsed());
    let t0 = std::time::Instant::now();
    let mut n = 0;
    for (li, l) in net.lines.iter().enumerate() {
        if l.id != "2" { continue; }
        for (ti, t) in l.tracks.iter().enumerate() {
            let k = (t.total / 240.0).ceil() as i32;
            for i in 0..k {
                let (a, b) = (t.total * i as f64 / k as f64, t.total * (i + 1) as f64 / k as f64);
                if let Some(p) = depot::way(&net, li, ti, a, b, &|x, z| w.height(x, z), false) {
                    p.solid.check().unwrap();
                    n += p.solid.idx.len() / 3;
                }
            }
        }
    }
    println!("2호선 선로 {n} 삼각형 {:?}", t0.elapsed());
}
