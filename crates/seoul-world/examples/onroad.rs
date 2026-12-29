//! 차도 안에 선 물건을 온 도시에서 찾는다: onroad [tx0 tx1 tz0 tz1]. 부딪히는 물건만, 깊이는 차도 가장자리에서 안쪽으로 잰 거리
use seoul_world::{World, collide::stout, props::*, util::*};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let b = if a.len() > 3 { [a[0], a[1], a[2], a[3]] } else { [-92, 54, -40, 25] };
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let list: Vec<(i32, i32)> = (b[2]..b[3]).flat_map(|z| (b[0]..b[1]).map(move |x| (x, z))).filter(|q| w.has_tile(q.0, q.1)).collect();
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::<(String, f32, V3, u8, String)>::new()));
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let Some(&(tx, tz)) = list.get(next.fetch_add(1, Relaxed)) else { return };
        let Some(t) = w.tile(tx, tz) else { continue };
        let o = t.origin();
        let x = Ctx::new(&w, &t, true);
        let m = build(&w, &t, true);
        let hold = |n: &str, at: V3, r: f32| {
            let p = [at[0], at[2]];
            let d = if (at[1] - x.y(p)).abs() < 0.8 { x.kerb(p) } else if x.on_deck(p, at[1], 0.0) { -1.0 } else { 9.0 };
            if d >= r { return }
            // 가장 가까운 길
            let e = t.edges.iter().filter(|e| e.k <= 7).flat_map(|e| e.pts.windows(2).map(move |q| (len(sub(closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], p).0, p)) - e.width * 0.5, e))).min_by(|a, b| a.0.total_cmp(&b.0));
            out.lock().unwrap().push((n.into(), d, add3([o[0], 0.0, o[1]], at), e.map_or(99, |e| e.1.k), e.map_or("", |e| w.meta.names.get(e.1.name as usize).map_or("", |s| s.as_str())).into()));
        };
        for q in &m.masts { hold("기둥", *q, 0.0) }
        for i in &m.inst { match (i.id as usize).checked_sub(TREES as usize) {
            None => hold("나무", i.at, 0.0),
            Some(k) => if let Some((r, _)) = stout(THINGS[k].0) { hold(THINGS[k].0, i.at, r.min(0.0)) }
        } }
    }); });
    let mut v = out.into_inner().unwrap();
    v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut n = std::collections::BTreeMap::<String, [usize; 3]>::new();
    for q in &v { let c = n.entry(q.0.clone()).or_default(); c[(q.1 < -0.3) as usize + (q.1 < -1.0) as usize] += 1 }
    println!("이름: 0~0.3 m, 0.3~1 m, 1 m 넘게 안쪽"); for (k, c) in &n { println!("{k}\t{c:?}") }
    if let Ok(p) = std::env::var("OUT") { std::fs::write(p, v.iter().map(|q| format!("{}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\tk{}\t{}\n", q.0, q.1, q.2[0], q.2[1], q.2[2], q.3, q.4)).collect::<String>()).unwrap() }
}
