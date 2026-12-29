//! 혼자 떨어진 짧은 방호벽 토막을 찾는다: stub [가장 긴 길이] [tx0 tx1 tz0 tz1]
use seoul_world::{World, data::TILE};
use std::{collections::HashMap, sync::{Mutex, atomic::{AtomicUsize, Ordering::Relaxed}}};
type Cell = (i32, i32, i32);
fn root(up: &mut [u32], mut a: u32) -> u32 {
    while up[a as usize] != a { up[a as usize] = up[up[a as usize] as usize]; a = up[a as usize] }
    a
}
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let most = a.first().copied().unwrap_or(14) as f32;
    let b = if a.len() > 4 { [a[1], a[2], a[3], a[4]] } else { [-18, 40, -30, 16] };
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let list: Vec<(i32, i32)> = (b[2]..b[3]).flat_map(|z| (b[0]..b[1]).map(move |x| (x, z))).filter(|q| w.has_tile(q.0, q.1)).collect();
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::<[Cell; 3]>::new()));
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let Some(&(tx, tz)) = list.get(next.fetch_add(1, Relaxed)) else { return };
        let Some(t) = w.tile(tx, tz) else { continue };
        let o = t.origin();
        let m = seoul_world::roads::build(&w, &t, 0).road;
        let mut v = vec![];
        for k in m.idx.chunks_exact(3) {
            let c = m.col[k[0] as usize];
            if (c[0] * 16.0).round() != 14.0 || (c[2] * 32.0).round() != 3.0 { continue }
            v.push([0, 1, 2].map(|j| { let p = m.pos[k[j] as usize]; (((p[0] + o[0]) * 2.0).round() as i32, (p[1] / 3.0).round() as i32, ((p[2] + o[1]) * 2.0).round() as i32) }));
        }
        v.sort_unstable();
        v.dedup();
        all.lock().unwrap().extend(v);
    }); });
    let tri = all.into_inner().unwrap();
    let mut id: HashMap<Cell, u32> = HashMap::new();
    let mut up: Vec<u32> = vec![];
    for q in &tri {
        let i = q.map(|c| *id.entry(c).or_insert_with(|| { up.push(up.len() as u32); up.len() as u32 - 1 }));
        for j in 1..3 { let (a, b) = (root(&mut up, i[0]), root(&mut up, i[j])); up[a as usize] = b }
    }
    let cells: Vec<(Cell, u32)> = id.iter().map(|(c, i)| (*c, *i)).collect();
    for (c, i) in &cells {
        for x in -1..=1 { for y in -1..=1 { for z in -1..=1 {
            if let Some(j) = id.get(&(c.0 + x, c.1 + y, c.2 + z)) { let (a, b) = (root(&mut up, *i), root(&mut up, *j)); up[a as usize] = b }
        } } }
    }
    let mut boxs: HashMap<u32, [i32; 5]> = HashMap::new();
    for (c, i) in &cells {
        let e = boxs.entry(root(&mut up, *i)).or_insert([i32::MAX, i32::MIN, i32::MAX, i32::MIN, c.1]);
        *e = [e[0].min(c.0), e[1].max(c.0), e[2].min(c.2), e[3].max(c.2), c.1];
    }
    let size = |e: &[i32; 5]| ((e[1] - e[0]) as f32).hypot((e[3] - e[2]) as f32) * 0.5;
    let near = |v: f32| (v / TILE - (v / TILE).round()).abs() * TILE < 1.5;
    let mut s: Vec<(f32, f32, f32, i32)> = boxs.values().filter(|e| size(e) < most).map(|e| (size(e), (e[0] + e[1]) as f32 * 0.25, (e[2] + e[3]) as f32 * 0.25, e[4] * 3)).filter(|q| !near(q.1) && !near(q.2)).collect();
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("방호벽 덩어리 {} 가운데 {most} m보다 짧은 것 {}", boxs.len(), s.len());
    for q in &s { println!("{:.1} m ({:.1},{:.1}) 높이 약 {}", q.0, q.1, q.2, q.3) }
}
