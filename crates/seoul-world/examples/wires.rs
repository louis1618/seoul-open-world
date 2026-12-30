//! 전차선 기둥이 섰는지: 노선 차례, x, z 둘레의 선로 칸마다 레일보다 3 m 넘게 높은 점의 수
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = seoul_world::World::load(std::path::Path::new("assets/world")).unwrap();
    let net = &w.metro;
    let li = a[0] as usize;
    for (ti, t) in net.lines[li].tracks.iter().enumerate() {
        let n = (t.total / 240.0).ceil();
        let seg = t.total / n;
        for k in 0..n as i32 {
            let m = (k as f64 + 0.5) * seg;
            let p = t.at(m);
            if (p[0] - a[1]).hypot(p[2] - a[2]) > 400.0 { continue }
            for far in [false, true] {
                let Some(q) = seoul_world::depot::way(net, li, ti, k as f64 * seg, (k + 1) as f64 * seg, &|x, z| w.height(x, z), far) else { println!("없음"); continue };
                let ys: Vec<f32> = q.solid.pos.iter().map(|v| v[1]).collect();
                println!("{} {ti} 칸 {k} 급 {} 노면 {:.1} 점 {} 높은 점 {} 최고 {:.1}", net.lines[li].name, t.kind_at(m), p[1], ys.len(), ys.iter().filter(|y| **y > p[1] as f32 + 3.0).count(), ys.iter().cloned().fold(-99.0, f32::max));
            }
        }
    }
}
