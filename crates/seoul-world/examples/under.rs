//! 지하차도를 끝에서 끝까지 짚어 본다: under [tx0 tx1 tz0 tz1]. 바닥이 이어지는지, 막는 것이 있는지, 머리 위가 낮은지.
use seoul_world::{World, collide::Colliders, data::TILE, roads::*, util::*};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let b = if a.len() > 3 { [a[0], a[1], a[2], a[3]] } else { [-92, 53, -40, 24] };
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let list: Vec<(i32, i32)> = (b[2]..b[3]).flat_map(|z| (b[0]..b[1]).map(move |x| (x, z))).filter(|q| w.has_tile(q.0, q.1)).collect();
    let next = AtomicUsize::new(0);
    // 문제 이름, 크기, 자리, 길 이름, 급
    let out = Mutex::new((Vec::<(&str, f32, V2, String, u8)>::new(), [0f64; 3], 0usize));
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let Some(&(tx, tz)) = list.get(next.fetch_add(1, Relaxed)) else { return };
        let Some(t) = w.tile(tx, tz) else { continue };
        if !t.edges.iter().any(|e| e.vflags.iter().any(|v| v & PIT != 0)) { continue }
        let o = t.origin();
        let mut col = Colliders::new(w.clone());
        for (i, j) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (1, -1), (-1, 1)] { col.ensure(o[0] + TILE * (0.5 + i as f32), o[1] + TILE * (0.5 + j as f32)) }
        let (mut bad, mut km, mut n) = (vec![], [0f64; 3], 0);
        for e in t.edges.iter().filter(|e| e.vflags.iter().any(|v| v & PIT != 0)) {
            n += 1;
            let rb = ribbon(&w, o, e, 2.0);
            let mut prev: Option<[f32; 3]> = None;
            for q in rb.windows(2) {
                if q[0].vf & q[1].vf & PIT == 0 { prev = None; continue }
                let open = q[0].vf & OPEN != 0;
                km[open as usize] += (q[1].s - q[0].s) as f64;
                let mut now = [0.0; 3];
                // 덮인 토막의 옆 땅이 천장보다 낮으면 상자 안으로 흙이 들어오고 이마벽이 뒤집힌다
                if !open {
                    let r = &q[0];
                    let top = |x: f32| { let v = add(r.p, mul(r.n, x)); w.height(o[0] + v[0], o[1] + v[1]) - r.y };
                    let roof = 4.9f32.min(top(0.0) - 0.5).max(2.2);
                    let low = top(-r.half - 0.4).min(top(r.half + 0.4));
                    if low < roof - 0.2 && top(0.0) > 2.7 { bad.push(("옆 땅이 천장보다 낮음", roof - low, [o[0] + r.p[0], o[1] + r.p[1]], w.name(e.name).to_string(), e.k)) }
                }
                for (k, f) in [-0.6f32, 0.0, 0.6].into_iter().enumerate() {
                    let r = &q[0];
                    let v = add(r.p, mul(r.n, f * r.half));
                    let (x, z) = (o[0] + v[0], o[1] + v[1]);
                    let y = r.level(f * r.half, || r.y);
                    let g = col.road(x, z, y + 0.5);
                    now[k] = g.y;
                    let mut say = |what, d: f32| bad.push((what, d, [x, z], w.name(e.name).to_string(), e.k));
                    if (g.y - y).abs() > 0.25 { say("바닥이 다름", g.y - y) }
                    if let Some(p) = prev && (g.y - p[k]).abs() > 0.45 { say("턱", g.y - p[k]) }
                    if let Some(v) = col.push_out(x, z, g.y + 0.1, 1.5, 0.75) { say(col.blocker(x, z, g.y + 0.1, 1.5, 0.75), len(v)) }
                    // 머리 위: 땅에서 내려다보아 처음 닿는 노면
                    let top = w.height(x, z);
                    for h in [2.2f32, 3.0, 3.3] {
                        let u = col.road(x, z, g.y + h + 0.6);
                        if u.y > g.y + 1.2 && u.y < g.y + h + 0.6 { say("머리 위가 낮음", u.y - g.y); break }
                    }
                    if !open && top - g.y < 3.6 && k == 1 { say("덮개가 낮음", top - g.y) }
                    if open && k == 1 {
                        // 위에서 떨어지면 바닥에 닿아야 한다
                        let u = col.road(x, z, top + 0.5);
                        if u.surface != seoul_world::collide::Surface::Roof && !u.deck && u.y > g.y + 0.6 { say("뚫린 자리에 땅", u.y - g.y) }
                    }
                }
                prev = Some(now);
            }
        }
        let mut s = out.lock().unwrap();
        s.0.extend(bad); s.2 += n;
        for i in 0..3 { s.1[i] += km[i] }
    }); });
    let (mut v, km, n) = out.into_inner().unwrap();
    println!("지하차도 토막 {n}, 덮인 {:.1} km, 트인 {:.1} km", km[0] / 1000.0, km[1] / 1000.0);
    v.sort_by(|a, b| a.0.cmp(b.0).then(b.1.abs().total_cmp(&a.1.abs())));
    let mut i = 0;
    while i < v.len() {
        let j = (i..v.len()).find(|j| v[*j].0 != v[i].0).unwrap_or(v.len());
        println!("{}: {} 점", v[i].0, j - i);
        let mut seen: Vec<V2> = vec![];
        for q in &v[i..j] {
            if seen.len() >= 14 { break }
            if seen.iter().any(|s| len(sub(*s, q.2)) < 60.0) { continue }
            seen.push(q.2);
            println!("   {:.2} ({:.1}, {:.1}) {} 급 {}", q.1, q.2[0], q.2[1], q.3, q.4);
        }
        i = j;
    }
}
