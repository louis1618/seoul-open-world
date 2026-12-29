//! 땅 그물이 노면 위로 비치는 자리를 센다: veil [n] [tx0 tx1 tz0 tz1]. 게임이 그리는 것과 같은 격자점을 쓴다.
use seoul_world::{World, collide::{Colliders, in_poly}, data::TILE, util::*};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let n = a.first().copied().unwrap_or(128) as usize;
    let b = if a.len() > 4 { [a[1], a[2], a[3], a[4]] } else { [-18, 40, -30, 16] };
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let list: Vec<(i32, i32)> = (b[2]..b[3]).flat_map(|z| (b[0]..b[1]).map(move |x| (x, z))).filter(|q| w.has_tile(q.0, q.1)).collect();
    let (next, sum) = (AtomicUsize::new(0), Mutex::new((0usize, 0usize, 0usize, [0usize; 8], Vec::<(f32, V2, u8, usize)>::new(), 0usize, 0usize)));
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let Some(&(tx, tz)) = list.get(next.fetch_add(1, Relaxed)) else { return };
        let Some(t) = w.tile(tx, tz) else { continue };
        let mut col = Colliders::new(w.clone());
        let o = t.origin();
        col.ensure(o[0] + TILE * 0.5, o[1] + TILE * 0.5);
        let (s, k) = (TILE / n as f32, n + 1);
        let h = w.graded(&t, n);
        // 삼각형 두 장으로 나눈 칸의 높이 (stream.rs의 ground_mesh와 같은 대각선)
        let soil = |p: V2| {
            let (u, v) = ((p[0] / s).clamp(0.0, n as f32 - 0.001), (p[1] / s).clamp(0.0, n as f32 - 0.001));
            let (i, j) = (u as usize, v as usize);
            let (x, y) = (u - i as f32, v - j as f32);
            let q = |a: usize, b: usize| h[(j + b) * k + i + a];
            if x + y < 1.0 { q(0, 0) + (q(1, 0) - q(0, 0)) * x + (q(0, 1) - q(0, 0)) * y } else { q(1, 1) + (q(0, 1) - q(1, 1)) * (1.0 - x) + (q(1, 0) - q(1, 1)) * (1.0 - y) }
        };
        let walks: Vec<(seoul_world::data::Poly, V2)> = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)].iter().filter_map(|q| Some((w.tile(tx + q.0, tz + q.1)?, [q.0 as f32 * TILE, q.1 as f32 * TILE]))).flat_map(|(t, d)| t.sidewalks.into_iter().map(move |p| (p, d))).collect();
        // 물이 노면을 덮은 자리: 물 그물의 삼각형을 4 m 칸에 담아 둔다
        let wm = seoul_world::roads::build(&w, &t, 0).water;
        let mut cell: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
        for (i, k) in wm.idx.chunks_exact(3).enumerate() {
            let q = [0, 1, 2].map(|j| wm.pos[k[j] as usize]);
            let f = |j: usize, g: fn(f32, f32) -> f32| q.iter().map(|v| v[j]).reduce(g).unwrap();
            for x in (f(0, f32::min) / 4.0).floor() as i32..=(f(0, f32::max) / 4.0).floor() as i32 { for z in (f(2, f32::min) / 4.0).floor() as i32..=(f(2, f32::max) / 4.0).floor() as i32 { cell.entry((x, z)).or_default().push(i) } }
        }
        let wet = |p: V2| cell.get(&((p[0] / 4.0).floor() as i32, (p[1] / 4.0).floor() as i32)).into_iter().flatten().filter_map(|i| {
            let q = [0, 1, 2].map(|j| wm.pos[wm.idx[i * 3 + j] as usize]);
            let c = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0]);
            let (u, v, x) = (c(q[1], q[2]), c(q[2], q[0]), c(q[0], q[1]));
            let d = u + v + x;
            (d.abs() > 1e-6 && u * d >= 0.0 && v * d >= 0.0 && x * d >= 0.0).then(|| (q[0][1] * u + q[1][1] * v + q[2][1] * x) / d)
        }).fold(f32::MIN, f32::max);
        let mut flood = 0;
        let mut over = 0;
        let (mut all, mut low, mut deep, mut by, mut worst) = (0, 0, 0, [0usize; 8], vec![]);
        for e in t.edges.iter().filter(|e| e.k <= 7 && !e.low()) {
            for i in 1..e.pts.len() {
                let (a, b) = (e.pts[i - 1], e.pts[i]);
                if a[1].is_nan() && b[1].is_nan() || seoul_world::roads::dug(e.vflags[i - 1], e.vflags[i]) { continue }
                let (p, q) = ([a[0], a[2]], [b[0], b[2]]);
                let l = len(sub(q, p));
                let r = right(norm(sub(q, p)));
                for m in 0..(l / 3.0).ceil().max(1.0) as i32 {
                    let f = (m as f32 + 0.5) / (l / 3.0).ceil().max(1.0);
                    let half = lerp(e.wide[i - 1], e.wide[i], f) * 0.5;
                    let g = |p: V2, y: f32| if y.is_nan() { w.height(o[0] + p[0], o[1] + p[1]) } else { y };
                    let y = lerp(g(p, a[1]), g(q, b[1]), f);
                    for c in [-0.9f32, -0.45, 0.0, 0.45, 0.9] {
                        let v = add(add(p, mul(sub(q, p), f)), mul(r, c * half));
                        if v[0] < 0.0 || v[1] < 0.0 || v[0] > TILE || v[1] > TILE { continue }
                        let d = col.road(o[0] + v[0], o[1] + v[1], y + 0.6);
                        if !d.deck { continue }
                        all += 1;
                        // 보도 판이 차도를 덮은 자리
                        let walk = w.height(o[0] + v[0], o[1] + v[1]) + seoul_world::roads::WALK_LIFT - d.y;
                        if walk > 0.02 && c.abs() < 0.6 && walks.iter().any(|(q, d)| in_poly(q, sub(v, *d))) { over += 1; worst.push((walk, add(o, v), e.k, 1)) }
                        let up = wet(v) - d.y;
                        if up > 0.0 { flood += 1; worst.push((up, add(o, v), e.k, 2)) }
                        let up = soil(v) - d.y;
                        if up > 0.02 { low += 1; by[e.k as usize] += 1; if up > 0.12 { deep += 1 } worst.push((up, add(o, v), e.k, 0)) }
                    }
                }
            }
        }
        let mut s = sum.lock().unwrap();
        s.5 += over;
        s.6 += flood;
        s.0 += all; s.1 += low; s.2 += deep;
        for i in 0..8 { s.3[i] += by[i] }
        s.4.extend(worst);
    }); });
    let mut s = sum.into_inner().unwrap();
    println!("칸 {n}: 높이가 적힌 노면 점 {} 땅이 덮은 점 {} ({:.2}%) 12 cm 넘게 {} 급마다 {:?}", s.0, s.1, 100.0 * s.1 as f32 / s.0.max(1) as f32, s.2, s.3);
    println!("보도 판이 덮은 점 {} 물이 덮은 점 {}", s.5, s.6);
    s.4.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut seen: Vec<V2> = vec![];
    for (u, p, k, what) in &s.4 {
        if seen.iter().any(|q| len(sub(*q, *p)) < 60.0) { continue }
        seen.push(*p);
        println!("  {} {u:.2} m  ({:.1}, {:.1}) k{k}", ["땅", "보도", "물"][*what], p[0], p[1]);
        if seen.len() >= std::env::var("TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(30) { break }
    }
}
