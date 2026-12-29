//! 겹친 노면끼리 높이가 어긋나 조각처럼 솟은 자리를 센다: ledge [tx0 tx1 tz0 tz1]. 게임이 그리는 노면 그물을 그대로 잰다.
use seoul_world::{World, data::TILE, util::*};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let b = if a.len() > 3 { [a[0], a[1], a[2], a[3]] } else { [-18, 40, -30, 16] };
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let list: Vec<(i32, i32)> = (b[2]..b[3]).flat_map(|z| (b[0]..b[1]).map(move |x| (x, z))).filter(|q| w.has_tile(q.0, q.1)).collect();
    let (next, sum) = (AtomicUsize::new(0), Mutex::new((0usize, [0usize; 4], Vec::<(f32, V2, u8, u8)>::new())));
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let Some(&(tx, tz)) = list.get(next.fetch_add(1, Relaxed)) else { return };
        let Some(t) = w.tile(tx, tz) else { continue };
        let o = t.origin();
        let m = seoul_world::roads::build(&w, &t, 0).road;
        let mut cell: std::collections::HashMap<(i32, i32), Vec<u32>> = Default::default();
        let at = |i: usize| [0, 1, 2].map(|j| m.pos[m.idx[i * 3 + j] as usize]);
        // 모퉁이를 메운 면은 급에 100을, 노면 밖으로 내민 갓길 띠는 150을 더해 적는다. 띠는 다른 노면 밑에 깔리는 것이 맞으니 솟았을 때만 센다
        let kind = |i: usize| { let c = m.col[m.idx[i * 3] as usize]; (c[0] * 16.0).round() as u8 + if (c[2] * 32.0 - 1.0).abs() < 1e-3 && c[1] == 0.0 { 100 } else { 0 } + if m.uv1[m.idx[i * 3] as usize][0] < -8.0 && m.uv[m.idx[i * 3] as usize][1] > 0.0 && c[0] * 16.0 < 7.5 && (0..3).all(|j| m.uv1[m.idx[i * 3 + j] as usize][0] < -8.0) && m.uv[m.idx[i * 3] as usize][1] + m.uv[m.idx[i * 3 + 1] as usize][1] > 0.0 { 150 } else { 0 } };
        for i in 0..m.idx.len() / 3 {
            if kind(i) % 50 > 7 { continue }
            let q = at(i);
            let n = cross(sub([q[1][0], q[1][2]], [q[0][0], q[0][2]]), sub([q[2][0], q[2][2]], [q[0][0], q[0][2]]));
            if n.abs() < 1e-3 { continue }
            let f = |j: usize, g: fn(f32, f32) -> f32| q.iter().map(|v| v[j]).reduce(g).unwrap();
            for x in (f(0, f32::min) / 4.0).floor() as i32..=(f(0, f32::max) / 4.0).floor() as i32 { for z in (f(2, f32::min) / 4.0).floor() as i32..=(f(2, f32::max) / 4.0).floor() as i32 { cell.entry((x, z)).or_default().push(i as u32) } }
        }
        let (mut all, mut n, mut out) = (0, [0usize; 4], vec![]);
        let mut hit: Vec<(f32, u8)> = vec![];
        for (c, l) in &cell {
            for s in 0..16 {
                let p = [c.0 as f32 * 4.0 + (s % 4) as f32 + 0.5, c.1 as f32 * 4.0 + (s / 4) as f32 + 0.5];
                if p[0] < 0.0 || p[1] < 0.0 || p[0] > TILE || p[1] > TILE { continue }
                hit.clear();
                for i in l {
                    let q = at(*i as usize);
                    let c = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0]);
                    let (u, v, x) = (c(q[1], q[2]), c(q[2], q[0]), c(q[0], q[1]));
                    let d = u + v + x;
                    if d.abs() > 1e-6 && u * d >= 0.0 && v * d >= 0.0 && x * d >= 0.0 { hit.push(((q[0][1] * u + q[1][1] * v + q[2][1] * x) / d, kind(*i as usize))) }
                }
                if hit.is_empty() { continue }
                all += 1;
                // 가장 큰 길의 노면 위로 다른 노면이 얼마나 솟았나 (1.2 m 넘으면 위로 지나는 길이다)
                let Some(big) = hit.iter().filter(|h| h.1 < 150).min_by_key(|h| (h.1 % 100, h.1)).copied() else { continue };
                let low = hit.iter().filter(|h| h.1 == big.1 && (h.0 - big.0).abs() < 1.2).map(|h| h.0).fold(f32::MAX, f32::min);
                let Some(top) = hit.iter().filter(|h| h.0 - low < 1.2).max_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
                let up = top.0 - low;
                if up > 0.06 { n[(up > 0.12) as usize + (up > 0.25) as usize + (up > 0.5) as usize] += 1; out.push((up, add(o, p), big.1, top.1)) }
            }
        }
        let mut s = sum.lock().unwrap();
        s.0 += all;
        for i in 0..4 { s.1[i] += n[i] }
        s.2.extend(out);
    }); });
    let mut s = sum.into_inner().unwrap();
    println!("노면 {} m² 가운데 어긋난 자리: 6~12 cm {} · 12~25 cm {} · 25~50 cm {} · 50 cm 넘게 {}", s.0, s.1[0], s.1[1], s.1[2], s.1[3]);
    let mut by = std::collections::BTreeMap::<(u8, u8), usize>::new();
    for q in s.2.iter().filter(|q| q.0 > 0.12) { *by.entry((q.2, q.3)).or_default() += 1 }
    println!("12 cm 넘게 (밑의 급, 솟은 급): {by:?}");
    s.2.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Ok(p) = std::env::var("OUT") { std::fs::write(p, s.2.iter().map(|q| format!("{:.2}\t{:.1}\t{:.1}\tk{}\tk{}\n", q.0, q.1[0], q.1[1], q.2, q.3)).collect::<String>()).unwrap() }
    let mut seen: Vec<V2> = vec![];
    for (u, p, k, k2) in &s.2 {
        if seen.iter().any(|q| len(sub(*q, *p)) < 40.0) { continue }
        seen.push(*p);
        println!("  {u:.2} m ({:.1}, {:.1}) k{k} 위로 k{k2}", p[0], p[1]);
        if seen.len() >= std::env::var("TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(30) { break }
    }
}
