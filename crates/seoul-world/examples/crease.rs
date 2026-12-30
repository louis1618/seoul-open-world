//! 보도 면이 갑자기 솟거나 꺼진 자리를 센다: crease [x z yaw] 를 주면 그 자리를 가로질러 높이를 적는다.
use seoul_world::{World, data::TILE};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    if a.len() > 2 {
        let (tx, tz) = ((a[0] / TILE).floor() as i32, (a[1] / TILE).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        let m = seoul_world::roads::build(&w, &t, 0).road;
        let o = t.origin();
        let r = a[2].to_radians();
        for i in -30..=30 {
            let s = i as f32 * 0.15;
            let p = [a[0] - o[0] + r.sin() * s, a[1] - o[1] - r.cos() * s];
            let mut out = String::new();
            for q in m.idx.chunks_exact(3) {
                let v = [0, 1, 2].map(|j| m.pos[q[j] as usize]);
                let c = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0]);
                let (e, f, g) = (c(v[1], v[2]), c(v[2], v[0]), c(v[0], v[1]));
                let d = e + f + g;
                if d.abs() > 1e-6 && e * d >= 0.0 && f * d >= 0.0 && g * d >= 0.0 {
                    let k = m.col[q[0] as usize];
                    out += &format!(" [{}|{:.0} {:.3}]", (k[0] * 16.0).round(), k[1] * 255.0, (v[0][1] * e + v[1][1] * f + v[2][1] * g) / d);
                }
            }
            println!("{s:6.2} 땅 {:.3}{out}", w.height(o[0] + p[0], o[1] + p[1]));
        }
        return;
    }
    // 보도 세모 가운데 기울기가 12%를 넘는 것의 넓이
    let (mut all, mut bad, mut n12, mut nall) = (0.0f64, 0.0f64, 0usize, 0usize);
    let mut list = vec![];
    let mut secs = 0.0;
    for tz in -12..8 { for tx in -8..30 {
        if !w.has_tile(tx, tz) || (tx + tz) % 4 != 0 { continue }
        let Some(t) = w.tile(tx, tz) else { continue };
        let t0 = std::time::Instant::now();
        let m = seoul_world::roads::build(&w, &t, 0).road;
        secs += t0.elapsed().as_secs_f64();
        let o = t.origin();
        for q in m.idx.chunks_exact(3) {
            nall += 1;
            if (m.col[q[0] as usize][0] * 16.0).round() != 12.0 { continue }
            n12 += 1;
            let v = [0, 1, 2].map(|j| m.pos[q[j] as usize]);
            let (a, b) = ([0, 1, 2].map(|k| v[1][k] - v[0][k]), [0, 1, 2].map(|k| v[2][k] - v[0][k]));
            let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let s = (n[1].abs() * 0.5) as f64;
            all += s;
            if (n[0] * n[0] + n[2] * n[2]).sqrt() > n[1].abs() * 0.12 { bad += s; list.push((s, [o[0] + v[0][0], o[1] + v[0][2]])) }
        }
    } }
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("보도 {all:.0} m2 가운데 12% 넘게 기운 곳 {bad:.0} m2 ({:.2}%), 보도 세모 {n12} / 노면 세모 {nall}, 짓는 시간 {secs:.1}초", bad / all * 100.0);
    for l in list.iter().take(12) { println!("{:.1} m2 {:?}", l.0, l.1) }
}
