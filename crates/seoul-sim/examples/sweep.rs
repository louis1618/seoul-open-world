//! 온 도시의 차로를 실제 바닥과 부딪힘으로 훑는다: 모든 길의 모든 차로와 모든 교차로의 돌아가는 길을 0.5 m마다 짚어
//! 턱, 꺼진 곳, 막는 물체를 센다. sweep [tx0 tx1 tz0 tz1] (없으면 서울 안쪽). OUT=자세한 목록, PROPS=0이면 거리의 물건 없이
use seoul_world::{World, collide::*, net::*, util::*};
use std::{collections::HashMap, path::Path, sync::{Arc, Mutex, atomic::{AtomicI32, Ordering::Relaxed}}};

#[derive(Clone)]
struct Hit { what: &'static str, at: V3, v: f32, k: u8, name: String }
struct Run<'a> { col: &'a Colliders, w: &'a World, out: Vec<Hit> }
impl Run<'_> {
    /// 점들을 이어 달리며 바닥 높이와 막힘을 본다
    fn go(&mut self, pts: &[V2], y0: f32, k: u8, name: u16, r: f32, tag: [&'static str; 3]) {
        let mut y = y0;
        let mut h: Vec<(V2, f32, char)> = vec![];
        let mut stuck = 0;
        for q in pts.windows(2) {
            let l = len(sub(q[1], q[0]));
            let n = (l / 0.5).ceil().max(1.0) as i32;
            for i in 0..n {
                let p = add(q[0], mul(sub(q[1], q[0]), i as f32 / n as f32));
                let g = self.col.road(p[0], p[1], y);
                h.push((p, g.y, match g.surface { Surface::Road if g.deck => 'd', Surface::Road => '.', Surface::Walk => 'w', Surface::Grass => 'g', Surface::Roof => 'r', Surface::Water => '~', _ => 'x' }));
                y = g.y;
                if self.col.push_out(p[0], p[1], y + 0.1, 1.3, r).is_some_and(|v| len([v[0], v[1]]) > 0.03) {
                    stuck += 1;
                    if stuck % 8 == 1 {
                        // 무엇이 막는지: 가장 가까운 물건, 없으면 벽
let near = self.col.blocker(p[0], p[1], y + 0.1, 1.3, r);
                        self.out.push(Hit { what: tag[2], at: [p[0], y, p[1]], v: 1.0, k, name: format!("{near}\t{}", self.w.name(name)) })
                    }
                }
            }
        }
        for q in h.windows(3) {
            let (a, b) = (len(sub(q[1].0, q[0].0)).max(0.1), len(sub(q[2].0, q[1].0)).max(0.1));
            let bend = (q[2].1 - q[1].1) - (q[1].1 - q[0].1) * b / a;
            if bend.abs() > 0.05 { self.out.push(Hit { what: if bend.abs() > 0.3 { tag[1] } else { tag[0] }, at: [q[1].0[0], q[1].1, q[1].0[1]], v: bend, k, name: format!("{}{}{}\t{}", q[0].2, q[1].2, q[2].2, self.w.name(name)) }) }
        }
    }
}
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = Arc::new(World::load(Path::new("assets/world")).unwrap());
    let r = if a.len() == 4 { [a[0], a[1], a[2], a[3]] } else { [-36, 36, -38, 22] };
    let things = std::env::var("PROPS").map_or(true, |v| v != "0");
    let th = std::env::var("TH").map_or(4, |v| v.parse().unwrap());
    let next = AtomicI32::new(r[2]);
    let all = Mutex::new((Vec::<Hit>::new(), 0.0f64, 0u64));
    std::thread::scope(|s| {
        for _ in 0..th {
            s.spawn(|| loop {
                let tz = next.fetch_add(1, Relaxed);
                if tz >= r[3] { break }
                let mut have: HashMap<(i32, i32), (Arc<TileCollider>, Arc<Vec<(EdgeId, NetEdge)>>, Arc<Vec<(V2, &'static str)>>)> = HashMap::new();
                for tx in r[0]..r[1] {
                    have.retain(|k, _| k.0 >= tx - 1);
                    if !w.has_tile(tx, tz) { continue }
                    let mut col = Colliders::new(w.clone());
                    let mut net = Net::default();
                    for i in -1..=1 { for j in -1..=1 {
                        let k = (tx + i, tz + j);
                        if !have.contains_key(&k) && let Some(t) = w.tile(k.0, k.1) {
                            let mut c = TileCollider::new(&w, &t);
                            let mut l = vec![];
                            if things {
                                let m = seoul_world::props::build(&w, &t, true);
                                let o = t.origin();
                                l.extend(m.inst.iter().map(|i| (add(o, [i.at[0], i.at[2]]), (i.id as usize).checked_sub(seoul_world::props::TREES as usize).map_or("나무", |k| seoul_world::props::THINGS[k].0))));
                                l.extend(m.masts.iter().map(|p| (add(o, [p[0], p[2]]), "기둥")));
                                l.extend(m.cars.iter().map(|p| (add(o, [p.at[0], p.at[2]]), "세운 차")));
                                c = c.plant(&m);
                            }
                            have.insert(k, (Arc::new(c), Arc::new(tile_edges(&w, &t)), Arc::new(l)));
                        }
                        if let Some(v) = have.get(&k) { col.insert(k, v.0.clone()); net.insert(k, v.1.to_vec()) }
                    } }
                    let mut run = Run { col: &col, w: &w, out: vec![] };
                    let (mut km, mut turns) = (0.0f64, 0u64);
                    let Some(mine) = have.get(&(tx, tz)) else { continue };
                    let spot = |e: &NetEdge, fwd: bool, s: f32, lane: u32| { let (p, d) = e.along(fwd, s); let x = e.shift(fwd, s, e.lane_x(lane) * if e.lanes < 2 && !e.oneway && e.half < 2.8 { 0.35 } else { 1.0 }); ([p[0] - d[1] * x, p[2] + d[0] * x], d, p[1]) };
                    for (id, e) in mine.1.iter().filter(|e| e.1.k <= 7) {
                        for fwd in [true, false] {
                            if !fwd && e.oneway { continue }
                            for lane in 0..e.lanes_dir() {
                                let n = (e.len / 1.5).ceil() as i32;
                                // 승강장 섬이 있는 차로는 다니지 않고, 건물 앞에서 끝나는 진입로는 끝까지 가지 않는다
                                if lane == 1 && e.isle.is_some() { continue }
                                let dead = |i: usize| e.k >= 6 && net.nodes.get(&e.node[i]).is_none_or(|v| v.len() < 2);
                                let (u0, u1) = (if dead(!fwd as usize) { 3.0f32.min(e.len * 0.5) } else { 0.0 }, e.len - if dead(fwd as usize) { 3.0f32.min(e.len * 0.5) } else { 0.0 });
                                let pts: Vec<V2> = (0..=n).map(|i| spot(e, fwd, u0 + (u1 - u0) * i as f32 / n as f32, lane).0).collect();
                                // 폭 1.86 m인 승용차가 지나간다. 좁은 골목은 가운데로
                                let y0 = { let q = spot(e, fwd, u0, lane); q.2 + e.tilt(fwd, u0, e.shift(fwd, u0, e.lane_x(lane))).0 };
                                run.go(&pts, y0, e.k, e.name, 0.93, ["차로: 낮은 턱", "차로: 큰 턱", "차로: 막는 물체"]);
                                km += e.len as f64 / 1e3;
                            }
                            // 이 끝에서 이어지는 모든 길로 돌아가 본다
                            let end = fwd as usize;
                            for (jd, q) in net.nodes.get(&e.node[end]).into_iter().flatten() {
                                let Some(f) = net.edges.get(jd) else { continue };
                                let go = *q == 0;
                                if f.k > 7 || jd == id || !go && f.oneway { continue }
                                let cut = |e: &NetEdge, t: f32| t.min(e.len * 0.45).min(if e.link { 7.0 } else { 40.0 });
                                let (s0, s1) = (e.len - cut(e, e.trim[end] + 3.0), cut(f, f.trim[!go as usize] + 3.0));
                                let (_, d0, _) = spot(e, fwd, s0, 0);
                                let (_, d1, _) = spot(f, go, s1, 0);
                                let ang = (d0[0] * d1[1] - d0[1] * d1[0]).atan2(dot(d0, d1));
                                if ang.abs() > 2.2 { continue }
                                let (na, nb) = (e.lanes_dir(), f.lanes_dir());
                                let (la, lb) = if ang > 0.5 { (na - 1, nb - 1) } else if ang < -0.5 { (0, 0) } else { ((na - 1) / 2, (nb - 1) / 2) };
                                let (p0, _, y) = spot(e, fwd, s0, la);
                                let (p3, _, _) = spot(f, go, s1, lb);
                                let l = seoul_world::net::swing(p0, d0, p3, d1);
                                let (p1, p2) = (add(p0, mul(d0, l[0])), sub(p3, mul(d1, l[1])));
                                let n = (len(sub(p3, p0)) / 1.0).ceil().max(4.0) as i32;
                                let pts: Vec<V2> = (0..=n).map(|i| { let t = i as f32 / n as f32; let u = 1.0 - t; add(add(mul(p0, u * u * u), mul(p1, 3.0 * u * u * t)), add(mul(p2, 3.0 * u * t * t), mul(p3, t * t * t))) }).collect();
                                let y = y + e.tilt(fwd, s0, e.shift(fwd, s0, e.lane_x(la))).0;
                                run.go(&pts, y, e.k.min(f.k), e.name, 0.93, ["교차로: 낮은 턱", "교차로: 큰 턱", "교차로: 막는 물체"]);
                                turns += 1;
                            }
                        }
                    }
                    let mut g = all.lock().unwrap();
                    let mut seen = std::collections::HashSet::new();
                    run.out.retain(|h| seen.insert((h.what, (h.at[0] / 12.0) as i32, (h.at[2] / 12.0) as i32)));
                    g.0.append(&mut run.out);
                    g.1 += km;
                    g.2 += turns;
                }
            });
        }
    });
    let (hits, km, turns) = all.into_inner().unwrap();
    println!("훑은 차로 {km:.0} km, 돌아 본 갈림길 {turns}");
    let mut by: std::collections::BTreeMap<&str, Vec<&Hit>> = Default::default();
    for h in &hits { by.entry(h.what).or_default().push(h) }
    let mut file = String::new();
    for (k, v) in &mut by {
        v.sort_by(|a, b| (a.k, -a.v.abs()).partial_cmp(&(b.k, -b.v.abs())).unwrap());
        println!("{k}: {} 곳 (큰길 {}, 길 {}, 골목 {})", v.len(), v.iter().filter(|h| h.k <= 3).count(), v.iter().filter(|h| h.k == 4 || h.k == 5).count(), v.iter().filter(|h| h.k > 5).count());
        let mut c: HashMap<&str, usize> = HashMap::new();
        for h in v.iter() { if let Some((a, _)) = h.name.split_once('\t') { *c.entry(a).or_default() += 1 } }
        let mut c: Vec<_> = c.into_iter().collect();
        c.sort_by_key(|q| std::cmp::Reverse(q.1));
        if !c.is_empty() { println!("    {}", c.iter().take(14).map(|q| format!("{} {}", q.0, q.1)).collect::<Vec<_>>().join(" · ")) }
        for h in v { file += &format!("{k}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\tk{}\t{}\n", h.at[0], h.at[1], h.at[2], h.v, h.k, h.name) }
    }
    if let Ok(p) = std::env::var("OUT") { std::fs::write(p, file).unwrap() }
}
