//! 서울 곳곳을 잇는 길을 따라가며 바닥에 구멍이나 턱이 없는지 본다.
use seoul_world::{World, collide::*, net::*, util::Rng};
use std::{path::Path, sync::Arc};
#[test]
fn no_holes() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let g = Graph::build(&w);
    let list = std::sync::Mutex::new(vec![]);
    let walls = std::sync::Mutex::new(vec![]);
    let total = std::sync::Mutex::new((0usize, 0.0f32, 0usize));
    std::thread::scope(|s| {
        for k in 0..4 {
            let (w, g, list, total, walls) = (&w, &g, &list, &total, &walls);
            s.spawn(move || {
                let mut rng = Rng::new(100 + k);
                for _ in 0..7 {
                    let p = [rng.range(-16_000.0, 17_000.0), rng.range(-17_000.0, 9000.0)];
                    let q = [rng.range(-16_000.0, 17_000.0), rng.range(-17_000.0, 9000.0)];
                    let (Some(a), Some(b)) = (nearest(w, p[0], p[1], 4, |_| true), nearest(w, q[0], q[1], 4, |_| true)) else { continue };
                    let Some(path) = g.route(a.edge, true, b.edge) else { continue };
                    let r = Route::make(w, &path, p, q);
                    let mut col = Colliders::new(w.clone());
                    let (mut n, mut bad, mut last, mut i) = (0, 0, r.line[0][1], 0);
                    let mut from = 0.0;
                    for v in r.lane.windows(2) {
                        let l = (v[1][0] - v[0][0]).hypot(v[1][1] - v[0][1]);
                        col.ensure(v[0][0], v[0][1]);
                        while i + 1 < r.line.len() && r.line[i][3] < v[0][3] {
                            i += 1;
                        }
                        for m in 0..(l / 1.0).ceil() as i32 {
                            let t = m as f32 / l.max(0.1);
                            let (x, z) = (v[0][0] + (v[1][0] - v[0][0]) * t, v[0][1] + (v[1][1] - v[0][1]) * t);
                            let gr = col.road(x, z, last);
                            n += 1;
                            if m % 2 == 0 && gr.surface != Surface::Roof && col.push_out(x, z, gr.y + 0.3, 1.1, 0.9).is_some() {
                                walls.lock().unwrap().push((x, z, v[0][3]));
                            }
                            if (gr.y - last).abs() > 0.45 {
                                bad += 1;
                                let road = r.point(v[0][3] + (v[1][3] - v[0][3]) * t);
                                list.lock().unwrap().push((x, z, last, gr.y, road[1], gr.deck, v[0][3], l));
                                from = v[0][3];
                            }
                            last = gr.y;
                        }
                    }
                    let _ = from;
                    let mut t = total.lock().unwrap();
                    *t = (t.0 + n, t.1 + r.length(), t.2 + bad);
                }
            });
        }
    });
    let l = list.into_inner().unwrap();
    let t = total.into_inner().unwrap();
    println!("{:.0} km, 표본 {}, 턱이나 구멍 {}", t.1 / 1000.0, t.0, t.2);
    let hist = |f: &dyn Fn(&(f32, f32, f32, f32, f32, bool, f32, f32)) -> bool| l.iter().filter(|q| f(q)).count();
    println!("  다리끼리 {} 땅→다리 {} 땅 위 {}", hist(&|q| q.5 && (q.2 - q.4).abs() < 0.4), hist(&|q| q.5 && (q.2 - q.4).abs() >= 0.4), hist(&|q| !q.5));
    let ws = walls.into_inner().unwrap();
    println!("  차로를 막는 건물 표본 {}", ws.len());
    for q in ws.iter().step_by((ws.len() / 14).max(1)) {
        println!("    벽 ({:.0}, {:.0})", q.0, q.1);
    }
    for q in l.iter().step_by((l.len() / 12).max(1)) {
        println!("  ({:.0}, {:.0}) 앞 {:.1} → {:.1}, 도로 {:.1} 다리 {} s {:.0} 간격 {:.1}", q.0, q.1, q.2, q.3, q.4, q.5, q.6, q.7);
    }
    assert!(t.2 * 3000 < t.0, "턱이나 구멍이 많음");
    assert!(ws.len() * 5000 < t.0, "건물이 차로를 막음");
}
