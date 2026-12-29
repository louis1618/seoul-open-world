//! 어느 자리의 큰길에 차가 얼마나 있는지 잰다: -- x z 대수 [초]
use glam::Vec3;
use std::collections::{HashMap, VecDeque};
use seoul_sim::traffic::*;
use seoul_world::{World, data::TILE, net::*};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let (x, z) = (a[0], a[1]);
    let mut net = Net::default();
    let (cx, cz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    for tz in cz - 1..=cz + 1 { for tx in cx - 1..=cx + 1 { if let Some(q) = w.tile(tx, tz) { net.insert((tx, tz), tile_edges(&w, &q)); } } }
    let eye = Vec3::new(x, net.edges.values().map(|e| e.at(e.len * 0.5).0).min_by(|p, q| (p[0] - x).hypot(p[2] - z).total_cmp(&(q[0] - x).hypot(q[2] - z))).unwrap()[1], z);
    let lanes: f32 = net.edges.values().filter(|e| e.k <= 3).map(|e| {
        let n = (e.len / 5.0) as i32;
        (0..n).filter(|i| { let (p, _) = e.at(*i as f32 * 5.0); (p[0] - x).hypot(p[2] - z) < 200.0 }).count() as f32 * 5.0 * e.lanes.max(1) as f32
    }).sum::<f32>() / 1000.0;
    let mut tr = Traffic::default();
    tr.want = a[2] as usize;
    tr.reset();
    let secs = a.get(3).copied().unwrap_or(120.0);
    let mut t = 0.0f64;
    let mut n = 0;
    let mut hist = VecDeque::new();
    let (mut pairs, mut pt, mut ct) = (std::collections::BTreeMap::<(u32, u32), (f32, Vec3, String)>::new(), 0.0f32, 0.0f32);
    while t < secs as f64 {
        tr.step(1.0 / 30.0, &net, &Scene { time: t, eye, look: Vec3::NEG_Z, grip: 1.0, hour: 18.0, blockers: &[] });
        if n % 600 == 0 {
            let near: Vec<_> = tr.list.iter().filter(|c| (c.pos - eye).length() < 200.0).collect();
            let big = near.iter().filter(|c| net.edges.get(&c.on()).is_some_and(|e| e.k <= 3)).count();
            println!("{t:4.0}초 모두 {} 200 m 안 {} 큰길 {big} → 차로 1 km에 {:.0}대, 평균 속도 {:.0} km/h", tr.list.len(), near.len(), big as f32 / lanes, near.iter().map(|c| c.v).sum::<f32>() / near.len().max(1) as f32 * 3.6);
        }
        // 서로 파고든 차: 네모 둘을 한 뼘씩 줄여서 겹치는지 본다
        if n % 6 == 0 && t > 2.0 {
            let l: Vec<_> = tr.list.iter().filter(|c| (c.pos - eye).length() < 110.0).collect();
            ct += l.len() as f32;
            hist.push_back(l.iter().map(|c| (c.id, format!("t{t:.1} ({:.1},{:.1}) 향 {:.0} v {:.1} {}", c.pos.x - x, c.pos.z - z, c.yaw.to_degrees(), c.v, c.tell()))).collect::<HashMap<u32, String>>());
            if hist.len() > 16 {
                hist.pop_front();
            }
            for (i, a) in l.iter().enumerate() {
                for b in &l[i + 1..] {
                    if (a.pos - b.pos).length() < 14.0 && (a.pos.y - b.pos.y).abs() < 2.5 && over(a, b) {
                        pt += 2.0;
                        let e = pairs.entry((a.id.min(b.id), a.id.max(b.id))).or_insert_with(|| (0.0, a.pos, format!("t {t:.0} {:?} {:?} {}/{} {}", a.kind, b.kind, a.id, b.id, hist.iter().step_by(3).flat_map(|h| [a.id, b.id].map(|i| format!("\n      {i} {}", h.get(&i).map_or("-", |v| v)))).collect::<String>())));
                        e.0 += 0.2;
                    }
                }
            }
        }
        t += 1.0 / 30.0;
        n += 1;
    }
    let least = a.get(6).copied().unwrap_or(15.0) as f32;
    let mut st: Vec<_> = tr.list.iter().filter(|c| c.wait > least && (c.pos - eye).length() < 200.0).collect();
    st.sort_by(|a, b| b.wait.total_cmp(&a.wait));
    let mut by = std::collections::BTreeMap::new();
    st.iter().for_each(|c| *by.entry(c.why).or_insert(0) += 1);
    println!("15초 넘게 선 차 {} 까닭 {by:?}", st.len());
    for c in st.iter().filter(|c| c.why != 2 || least < 0.0).take(a.get(5).copied().unwrap_or(0.0) as usize) {
        println!("  {} {:?} ({:.1},{:.1}) 향 {:.0} {}", c.id, c.kind, c.pos.x - x, c.pos.z - z, c.yaw.to_degrees(), c.tell());
    }
    println!("겹친 짝 {} · 겹쳐 있는 몫 {:.2}% (차·시간)", pairs.len(), pt / ct.max(1.0) * 100.0);
    let mut v: Vec<_> = pairs.into_iter().collect();
    v.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    for (_, (s, p, m)) in v.iter().take(a.get(4).copied().unwrap_or(8.0) as usize) {
        println!("  {s:.1}초 ({:.0}, {:.0}) {m}", p.x, p.z);
    }
}

fn over(a: &Vehicle, b: &Vehicle) -> bool {
    let ax = |y: f32| [Vec3::new(y.sin(), 0.0, -y.cos()), Vec3::new(y.cos(), 0.0, y.sin())];
    let (p, q) = (ax(a.yaw), ax(b.yaw));
    let (h, k) = (a.kind.size(), b.kind.size());
    let (h, k) = ([h.0 - 0.12, h.1 - 0.12], [k.0 - 0.12, k.1 - 0.12]);
    let d = (b.pos - a.pos).with_y(0.0);
    p.iter().chain(&q).all(|n| d.dot(*n).abs() < (0..2).map(|i| p[i].dot(*n).abs() * h[i] + q[i].dot(*n).abs() * k[i]).sum())
}
