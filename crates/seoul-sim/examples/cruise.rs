//! 실제 물리로 서울 곳곳을 달려 보며 노면이 매끄러운지 잰다: 울컥거림, 뜸, 부딪힘, 막힘.
//! cruise [몇 길] [씨앗] — 환경 변수 OUT=자리를 적을 파일. 다른 차 없이 달린다 (길만 본다)
//! DIVE=1이면 지하차도마다 그 앞에서 들어가 지나서 나온다
use glam::Vec3;
use seoul_sim::{CityEnv, car::*, driver::*};
use seoul_world::{World, collide::{Colliders, TileCollider}, data::TILE, net::*};
use std::{path::Path, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering::Relaxed}}};

/// 차 앞뒤 12 m의 노면 높이 (2 m마다, cm)
fn shape(col: &Colliders, car: &Car) -> String {
    let (p, f) = (car.pos.as_vec3(), car.forward());
    let y = p.y - car.spec.cg;
    (-6..=6).map(|i| { let q = p + f * (i as f32 * 2.0); let g = col.road(q.x, q.z, y + f.y * i as f32 * 2.0); format!("{:.0}{}", (g.y - y) * 100.0, if g.deck { "d" } else { "" }) }).collect::<Vec<_>>().join(" ")
}
/// 무엇에 부딪혔는지
fn cause(col: &Colliders, car: &Car, things: &[([f32; 3], &'static str)]) -> String {
    let (p, f, s) = (car.pos.as_vec3(), car.forward(), car.right());
    for k in [-1.0f32, 0.0, 1.0] {
        let q = p + f * (car.spec.half_len - car.spec.half_wid) * k;
        if col.push_out(q.x, q.z, q.y - 0.2, 1.1, car.spec.half_wid + 0.12).is_some() {
            let near = things.iter().map(|t| ((t.0[0] - q.x).hypot(t.0[2] - q.z), t.1)).filter(|t| t.0 < car.spec.half_wid + 0.6).min_by(|a, b| a.0.total_cmp(&b.0));
            return near.map_or_else(|| col.blocker(q.x, q.z, q.y - 0.2, 1.1, car.spec.half_wid + 0.12), |t| t.1).to_string();
        }
    }
    let y = p.y - car.spec.cg;
    for a in [-1.0f32, 1.0] { for b in [-1.0f32, 1.0] {
        let q = p + f * a * 2.4 + s * b * 1.1;
        if y - col.road(q.x, q.z, y).y > 1.0 { return "꺼진 가장자리".into() }
    } }
    "바닥".into()
}

fn main() {
    let arg = |i: usize, d: u64| std::env::args().nth(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (n, seed) = (arg(1, 80), arg(2, 7));
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let g = Graph::build(&w);
    // 지하차도: 토막 번호, 가운데, 방향
    let mut pits: Vec<(EdgeId, [f32; 2], [f32; 2])> = vec![];
    if std::env::var("DIVE").is_ok() {
        for tz in -30..16 { for tx in -18..40 {
            let Some(t) = w.tile(tx, tz) else { continue };
            let o = t.origin();
            for (i, e) in t.edges.iter().enumerate().filter(|(_, e)| e.k <= 5 && e.vflags.iter().any(|v| v & seoul_world::roads::OPEN != 0)) {
                let (a, b, m) = (e.pts[0], e.pts[e.pts.len() - 1], e.pts[e.pts.len() / 2]);
                let l = (b[0] - a[0]).hypot(b[2] - a[2]).max(1.0);
                pits.push((edge_id(&w.meta, tx, tz, i), [o[0] + m[0], o[1] + m[2]], [(b[0] - a[0]) / l, (b[2] - a[2]) / l]));
            }
        } }
        println!("지하차도 토막 {}", pits.len());
    }
    let pits = &pits;
    let (next, out, sum) = (AtomicU64::new(0), Mutex::new(Vec::<(f32, &str, Vec3, f32, String, u64)>::new()), Mutex::new([0.0f64; 8]));
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Relaxed);
                if i >= n { return }
                let mut r = (seed * 1_000_003 + i * 7919) ^ 0x9E37_79B9;
                let mut rnd = || { r ^= r << 13; r ^= r >> 7; r ^= r << 17; (r % 1_000_000) as f32 / 1e6 };
                // 서울 안의 아무 곳에서 2~6 km 떨어진 곳까지
                let Some((path, s, e)) = (0..60).find_map(|_| {
                    if !pits.is_empty() {
                        let (u, m, d) = pits[(rnd() * pits.len() as f32) as usize % pits.len()];
                        let s = nearest(&w, m[0] - d[0] * 500.0, m[1] - d[1] * 500.0, 4, |e| !e.tunnel)?;
                        let e = nearest(&w, m[0] + d[0] * 600.0, m[1] + d[1] * 600.0, 4, |e| !e.tunnel)?;
                        let mut path = g.route(s.edge, true, u)?;
                        if path.len() > 24 { return None }
                        let (_, fwd) = path.pop()?;
                        path.extend(g.route(u, fwd, e.edge)?);
                        return Some((path, s, e));
                    }
                    let (x, z) = (-9000.0 + rnd() * 30000.0, -14000.0 + rnd() * 21000.0);
                    let (a, d) = (rnd() * std::f32::consts::TAU, 2000.0 + rnd() * 4000.0);
                    let s = nearest(&w, x, z, 4, |e| !e.tunnel)?;
                    let e = nearest(&w, x + a.cos() * d, z + a.sin() * d, 4, |e| !e.tunnel)?;
                    Some((g.route(s.edge, true, e.edge)?, s, e))
                }) else { continue };
                let r = Route::make(&w, &path, [s.pos[0], s.pos[2]], [e.pos[0], e.pos[2]]);
                if r.lane.len() < 6 { continue }
                let mut col = Colliders::new(w.clone());
                let mut car = Car::new(CarSpec::sedan(), Default::default(), 0.0);
                col.ensure(r.lane[1][0], r.lane[1][1]);
                car.place(&CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO }, r.lane[1][0] as f64, r.lane[1][1] as f64, r.line[0][1] + 1.0, lane_yaw(&r, 1));
                let mut d = Driver::start(&r, car.pos.as_vec3());
                let mut things: Vec<([f32; 3], &'static str)> = vec![];
                let mut have = std::collections::HashSet::new();
                let dt = 1.0 / 60.0;
                let (mut t, mut k, mut vy, mut soft, mut last) = (0.0f32, 0u32, car.vel.y, 0.0f32, [-9.0f32; 3]);
                let (mut km, mut hits) = (0.0f64, vec![]);
                let mut note = |what: usize, name: &'static str, p: Vec3, v: f32, t: f32, way: String| if t - last[what] > 1.2 { last[what] = t; hits.push((v.abs(), name, p, t, way, i)) };
                while t < 420.0 && !d.done {
                    let pos = car.pos.as_vec3();
                    if k % 30 == 0 {
                        let (cx, cz) = ((pos.x / TILE).floor() as i32, (pos.z / TILE).floor() as i32);
                        for tz in cz - 1..=cz + 1 { for tx in cx - 1..=cx + 1 {
                            if have.insert((tx, tz)) && let Some(q) = w.tile(tx, tz) { let pr = seoul_world::props::build(&w, &q, true);
                                let o = q.origin();
                                let mut add = |p: [f32; 3], n: &'static str| things.push(([p[0] + o[0], p[1], p[2] + o[1]], n));
                                for i in &pr.inst { add([i.at[0], i.at[1], i.at[2]], (i.id as usize).checked_sub(seoul_world::props::TREES as usize).map_or("나무", |k| seoul_world::props::THINGS[k].0)) }
                                for p in &pr.masts { add([p[0], p[1], p[2]], "기둥") }
                                for p in &pr.cars { add([p.at[0], p.at[1], p.at[2]], "세운 차") }
                                col.insert((tx, tz), Arc::new(TileCollider::new(&w, &q).plant(&pr))); }
                        } }
                    }
                    let inp = d.control(dt, &car, &r, &[], t as f64, 1.0);
                    if let Some(q) = d.rescue {
                        note(2, "막힘", pos, 1.0, t, format!("{} {:.1}", d.why.0, d.why.1));
                        car.place(&CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO }, q[0] as f64, q[1] as f64, pos.y + 1.0, q[2]);
                        vy = car.vel.y;
                    }
                    car.step(dt, &inp, &CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO }, &[]);
                    let a = (car.vel.y - vy) / dt;
                    vy = car.vel.y;
                    soft += (a - soft) * 0.35;
                    if t > 3.0 && soft.abs() > 3.0 { note(0, if soft.abs() > 6.0 { "쿵" } else { "덜컹" }, pos, soft, t, format!("{:.0} km/h {}", car.speed() * 3.6, shape(&col, &car))) }
                    if car.events.impact > 1.5 { note(1, "부딪힘", pos, car.events.impact, t, format!("{} {:.1} {:.0} km/h {}", cause(&col, &car, &things), d.off(&car, &r), car.speed() * 3.6, shape(&col, &car))) }
                    km += car.speed() as f64 * dt as f64 / 1000.0;
                    t += dt;
                    k += 1;
                }
                let mut s = sum.lock().unwrap();
                s[0] += km; s[1] += t as f64; s[2] += d.done as u32 as f64; s[3] += 1.0;
                for h in &hits { s[match h.1 { "덜컹" => 4, "쿵" => 5, "부딪힘" => 6, _ => 7 }] += 1.0 }
                out.lock().unwrap().extend(hits);
            });
        }
    });
    let s = sum.into_inner().unwrap();
    println!("{:.0}번 달림, {:.0} km, 평균 {:.0} km/h, 도착 {:.0} | 덜컹 {:.0} · 쿵 {:.0} · 부딪힘 {:.0} · 막힘 {:.0} (100 km마다 {:.1})", s[3], s[0], s[0] / s[1] * 3600.0, s[2], s[4], s[5], s[6], s[7], (s[4] + s[5] + s[6] + s[7]) / s[0] * 100.0);
    let mut o = out.into_inner().unwrap();
    o.sort_by(|a, b| b.0.total_cmp(&a.0));
    for h in o.iter().take(24) { println!("  {} {:.1}  ({:.1}, {:.1}, {:.1})  {}", h.1, h.0, h.2.x, h.2.y, h.2.z, h.4) }
    if let Ok(f) = std::env::var("OUT") { std::fs::write(f, o.iter().map(|h| format!("{}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{}\t#{} {:.0}s\n", h.1, h.2.x, h.2.y, h.2.z, h.0, h.4, h.5, h.3)).collect::<String>()).unwrap() }
}
