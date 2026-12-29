//! 횡단보도 그림이 노면 밑에 묻히거나 떠 있는 자리를 센다: dip [tx0 tx1 tz0 tz1]
use seoul_world::{World, util::*, roads::{build, M_CROSS}, data::TILE};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let b = if a.len() > 3 { [a[0], a[1], a[2], a[3]] } else { [-18, 40, -30, 16] };
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let list: Vec<(i32, i32)> = (b[2]..b[3]).flat_map(|z| (b[0]..b[1]).map(move |x| (x, z))).filter(|q| w.has_tile(q.0, q.1)).collect();
    let (next, sum) = (AtomicUsize::new(0), Mutex::new((0usize, 0usize, 0usize, 0usize, Vec::<(f32, V2, usize)>::new())));
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let Some(&(tx, tz)) = list.get(next.fetch_add(1, Relaxed)) else { return };
        let Some(t) = w.tile(tx, tz) else { continue };
        let ps: Vec<V2> = t.points.iter().filter(|p| p.t == 3).map(|p| [p.x, p.z]).collect();
        if ps.is_empty() { continue }
        let m = build(&w, &t, 0).road;
        let o = t.origin();
        let kind = |i: u32| (m.col[i as usize][0] * 16.0).round() as u8;
        let (mut road, mut mark) = (std::collections::HashMap::<(i32, i32), Vec<[[f32; 3]; 3]>>::new(), vec![]);
        for k in m.idx.chunks_exact(3) {
            let q = [0, 1, 2].map(|j| m.pos[k[j] as usize]);
            if kind(k[0]) == M_CROSS { mark.push(q) } else if m.nor[k[0] as usize][1] > 0.7 && kind(k[0]) <= 7 {
                let f = |j: usize, g: fn(f32, f32) -> f32| q.iter().map(|v| v[j]).reduce(g).unwrap();
                for x in (f(0, f32::min) / 4.0).floor() as i32..=(f(0, f32::max) / 4.0).floor() as i32 { for z in (f(2, f32::min) / 4.0).floor() as i32..=(f(2, f32::max) / 4.0).floor() as i32 { road.entry((x, z)).or_default().push(q) } }
            }
        }
        let (mut n, mut low, mut high, mut bad) = (0, 0, 0, vec![0usize; ps.len()]);
        for q in &mark {
            for f in [[0.33, 0.33, 0.34], [0.8, 0.1, 0.1], [0.1, 0.8, 0.1], [0.1, 0.1, 0.8]] {
                let p: [f32; 3] = [0, 1, 2].map(|j| q[0][j] * f[0] + q[1][j] * f[1] + q[2][j] * f[2]);
                let c = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[2] - a[2]) - (b[2] - a[2]) * (p[0] - a[0]);
                let top = road.get(&((p[0] / 4.0).floor() as i32, (p[2] / 4.0).floor() as i32)).into_iter().flatten().filter_map(|r| {
                    let (u, v, x) = (c(r[1], r[2]), c(r[2], r[0]), c(r[0], r[1]));
                    let d = u + v + x;
                    (d.abs() > 1e-6 && u * d >= 0.0 && v * d >= 0.0 && x * d >= 0.0).then(|| (r[0][1] * u + r[1][1] * v + r[2][1] * x) / d)
                }).filter(|y| (y - p[1]).abs() < 1.5).fold(f32::MIN, f32::max);
                n += 1;
                if top > p[1] - 0.002 { low += 1; let i = (0..ps.len()).min_by(|a, b| len(sub(ps[*a], [p[0], p[2]])).total_cmp(&len(sub(ps[*b], [p[0], p[2]])))).unwrap(); bad[i] += 1 }
                if top < p[1] - 0.09 { high += 1 }
            }
        }
        let mut s = sum.lock().unwrap();
        s.0 += n; s.1 += low; s.2 += high; s.3 += ps.len();
        for (i, b) in bad.iter().enumerate().filter(|q| *q.1 > 0) { s.4.push((*b as f32, add(o, ps[i]), *b)) }
        if ps[0][0] > TILE * 2.0 { println!("?") }
    }); });
    let mut s = sum.into_inner().unwrap();
    s.4.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("횡단보도 {}곳, 견본 {} 묻힘 {} ({:.2}%) 뜸 {} ({:.2}%), 묻힌 곳이 있는 횡단보도 {}", s.3, s.0, s.1, s.1 as f32 / s.0 as f32 * 100.0, s.2, s.2 as f32 / s.0 as f32 * 100.0, s.4.len());
    for (_, p, n) in s.4.iter().take(12) { println!("  ({:.0},{:.0}) {n}", p[0], p[1]) }
}
