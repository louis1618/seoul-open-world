use seoul_world::{collide::*, *};
use std::{path::Path, sync::Arc};
fn world() -> Arc<World> {
    Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap())
}
/// 모든 타일을 읽고 여러 상세도의 메시를 만들어 깨진 값이 없는지 본다.
#[test]
fn every_tile_builds() {
    let w = world();
    let jobs: Vec<_> = (w.meta.tz0..w.meta.tz1).flat_map(|z| (w.meta.tx0..w.meta.tx1).map(move |x| (x, z))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let tot = std::sync::Mutex::new([0usize; 6]);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&(x, z)) = jobs.get(i) else { break };
                let t = w.tile(x, z).unwrap_or_else(|| panic!("타일 {x},{z} 손상"));
                let full = i % 8 == 0;
                let c = city::build(&w, &t, full);
                let r = roads::build(&w, &t, if full { 0 } else { 1 });
                c.walls.check().and(c.signs.check()).and(r.road.check()).and(r.water.check()).unwrap_or_else(|e| panic!("타일 {x},{z}: {e}"));
                if full {
                    let p = props::build(&w, &t, true);
                    p.solid.check().and(p.leaf.check()).and(p.glow.check()).unwrap_or_else(|e| panic!("타일 {x},{z} 시설물: {e}"));
                }
                let mut g = tot.lock().unwrap();
                g[0] += t.buildings.len();
                g[1] += t.edges.len();
                g[2] += c.walls.pos.len();
                g[3] += r.road.pos.len();
                g[4] += t.points.len();
            });
        }
    });
    let g = tot.into_inner().unwrap();
    println!("건물 {} 도로 {} 벽정점 {} 도로정점 {} 시설 {}", g[0], g[1], g[2], g[3], g[4]);
    assert!(g[0] > 600_000 && g[1] > 300_000);
}
#[test]
fn landmarks_and_ground() {
    let w = world();
    let mut c = Colliders::new(w.clone());
    // 남산은 여의도보다 훨씬 높고, 한강 한가운데는 물이다.
    assert!(w.height(5630.0, -2862.0) > 200.0);
    let p = w.from_latlon(37.5330, 126.9365);
    c.ensure(p[0], p[1]);
    let g = c.ground(p[0], p[1], 10.0);
    assert_eq!(g.surface, Surface::Water, "{g:?}");
    // 활주로는 평평하다.
    for r in &w.meta.runways {
        let ys: Vec<f32> = (0..=100).map(|i| { let t = i as f32 / 100.0; w.height(r.a[0] + (r.b[0] - r.a[0]) * t, r.a[1] + (r.b[1] - r.a[1]) * t) }).collect();
        let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |a, b| (a.0.min(*b), a.1.max(*b)));
        assert!(hi - lo < 1.5, "{} {} 높이차 {}", r.airport, r.name, hi - lo);
    }
}
#[test]
fn orientation() {
    // 위를 보는 면은 법선이 +y 이고 삼각형 감김도 위쪽이어야 한다.
    let w = world();
    let t = w.tile(0, 0).unwrap();
    for m in [roads::build(&w, &t, 0).road, city::build(&w, &t, true).walls] {
        let mut bad = 0;
        for k in m.idx.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| m.pos[k[i] as usize]);
            let n = util::cross3(util::sub3(p[1], p[0]), util::sub3(p[2], p[0]));
            let a = m.nor[k[0] as usize];
            if n[0] * a[0] + n[1] * a[1] + n[2] * a[2] < -1e-3 {
                bad += 1;
            }
        }
        assert!(bad * 200 < m.idx.len() / 3, "뒤집힌 면 {bad} / {}", m.idx.len() / 3);
    }
}
