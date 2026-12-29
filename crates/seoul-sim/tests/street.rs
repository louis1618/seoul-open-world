//! 교통과 시민: 몇 분 동안 돌려 보며 신호를 지키는지, 겹치거나 멈춰 서지 않는지 본다.
use glam::{Vec2, Vec3};
use seoul_sim::{crowd::*, traffic::*};
use seoul_world::{World, collide::Colliders, data::TILE, net::*, props::{signal_left, signal_state}};
use std::{collections::HashMap, path::Path, sync::Arc};

fn world() -> Arc<World> {
    Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap())
}
fn setup(w: &Arc<World>, lat: f64, lon: f64) -> (Net, Colliders, Vec3) {
    let [x, z] = w.from_latlon(lat, lon);
    let mut net = Net::default();
    let mut col = Colliders::new(w.clone());
    let (cx, cz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    for tz in cz - 1..=cz + 1 {
        for tx in cx - 1..=cx + 1 {
            if let Some(t) = w.tile(tx, tz) {
                net.insert((tx, tz), tile_edges(w, &t));
                col.insert((tx, tz), Arc::new(seoul_world::collide::TileCollider::new(w, &t).plant(&seoul_world::props::build(w, &t, true))));
            }
        }
    }
    (net, col, Vec3::new(x, w.height(x, z) + 1.7, z))
}
fn run(name: &str, lat: f64, lon: f64) {
    let w = world();
    let (net, col, eye) = setup(&w, lat, lon);
    let (mut tr, mut cr) = (Traffic::default(), Crowd::default());
    (tr.want, cr.want) = (320, 220);
    tr.reset();
    cr.reset();
    let dt = 1.0 / 30.0;
    let (mut red, mut overlap, mut stuck, mut speed, mut n, mut road, mut jump, mut pn, mut crossed) = (0, 0, 0, 0.0f32, 0, 0, 0, 0, 0);
    let mut last: HashMap<u32, (Vec3, EdgeId, bool)> = HashMap::new();
    let mut lastp: HashMap<u32, Vec3> = HashMap::new();
    let t0 = std::time::Instant::now();
    let steps = 30 * 150;
    for i in 0..steps {
        let time = i as f64 * dt as f64;
        let blockers: Vec<Blocker> = cr.list.iter().filter(|p| p.doing == Doing::Cross || p.doing == Doing::Dodge).map(|p| Blocker { pos: p.pos, vel: p.vel(), radius: 0.35 }).collect();
        let look = Vec3::new((i as f32 * 0.002).cos(), 0.0, (i as f32 * 0.002).sin());
        let sc = Scene { time, eye, look, grip: 1.0, hour: 18.0, blockers: &blockers };
        tr.step(dt, &net, &sc);
        let cars: Vec<Blocker> = tr.list.iter().map(|c| Blocker { pos: c.pos, vel: c.vel(), radius: 1.0 }).collect();
        let dan: Vec<Danger> = tr.list.iter().map(|c| Danger { pos: c.pos, vel: c.vel(), half_len: c.kind.size().0, half_wid: c.kind.size().1, yaw: c.yaw }).collect();
        cr.step(dt, &net, &col, &Scene { blockers: &cars, ..sc }, &dan, &[], 1.0);
        for c in &tr.list {
            if let Some((p, e, x)) = last.get(&c.id) {
                if (c.pos - *p).length() > 2.2 {
                    jump += 1;
                    println!("  차 {} {:?} {:.1} m", c.id, c.kind, (c.pos - *p).length());
                }
                if c.crossing() && !*x && let Some(o) = net.edges.get(e) {
                    // 교차로에 들어서는 순간의 신호
                    let d = |q: usize| (Vec3::from([o.pts[q][0], o.pts[q][1], o.pts[q][2]]) - c.pos).length();
                    let q = if d(0) < d(o.pts.len() - 1) { 0 } else { 1 };
                    if o.sig[q] && o.len > 40.0 {
                        crossed += 1;
                        if c.ran && (0..4).all(|k| signal_state(o.node[q], o.axis[q], time - k as f64) == 0 && !signal_left(o.node[q], o.axis[q], time - k as f64)) {
                            red += 1;
                        }
                    }
                }
            }
            last.insert(c.id, (c.pos, c.on(), c.crossing()));
            assert!(c.pos.is_finite() && c.yaw.is_finite());
        }
        for p in &cr.list {
            if let Some(o) = lastp.get(&p.id) && (p.pos - *o).length() > 0.6 {
                jump += 1;
            }
            lastp.insert(p.id, p.pos);
        }
        if i % 30 == 0 && i > 300 {
            for (a, c) in tr.list.iter().enumerate() {
                n += 1;
                speed += c.v;
                stuck += (c.v < 0.1) as usize;
                for d in &tr.list[a + 1..] {
                    if (c.pos - d.pos).length() < 8.0 && c.circles().iter().any(|(p, r)| d.circles().iter().any(|(q, s)| (*p - *q).length() < (r + s) * 0.8)) {
                        overlap += 1;
                    }
                }
            }
            for p in &cr.list {
                pn += 1;
                // 차도 위에 서 있거나 걷는데 건너는 중이 아닌 경우
                let v = col.cover(p.pos.x, p.pos.z);
                let on = net.edges.values().any(|e| e.k <= 4 && !e.bridge && !e.tunnel && e.pts.windows(2).any(|q| {
                    let (c, _) = seoul_world::util::closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], [p.pos.x, p.pos.z]);
                    (Vec2::from(c) - Vec2::new(p.pos.x, p.pos.z)).length() < e.half - 0.8
                }));
                if on && p.doing != Doing::Cross && p.doing != Doing::Dodge && i % 900 == 0 { println!("  길 위 {:?} {:.0} {:.0} 덮개 {} 갈래 {:?}", p.doing, p.pos.x, p.pos.z, v, p.path()); }
                road += (on && p.doing != Doing::Cross && p.doing != Doing::Dodge) as usize;
            }
        }
    }
    let ms = t0.elapsed().as_secs_f32() * 1000.0 / steps as f32;
    println!("{name}: 차 {} 평균 {:.1} m/s, 멈춤 {:.0}%, 겹침 {:.2}%, 신호 통과 {crossed} 중 위반 {red}, 순간이동 {jump}, 사람 {} 차도 위 {:.2}%, 한 단계 {ms:.2} ms", tr.list.len(), speed / n.max(1) as f32, stuck as f32 * 100.0 / n.max(1) as f32, overlap as f32 * 100.0 / n.max(1) as f32, cr.list.len(), road as f32 * 100.0 / pn.max(1) as f32);
    println!("   횡단보도 {}곳, 버스 {} 이륜차 {}", cr.ways().len(), tr.list.iter().filter(|c| c.kind == Kind::Bus).count(), tr.list.iter().filter(|c| c.kind == Kind::Bike).count());
    let kinds: Vec<_> = [Doing::Walk, Doing::Wait, Doing::Cross, Doing::Dodge, Doing::Stand].iter().map(|k| cr.list.iter().filter(|p| p.doing == *k).count()).collect();
    println!("   걷기·기다림·건너기·비키기·서 있기 {kinds:?}");
    assert!(tr.list.len() > 25 && cr.list.len() > 15, "너무 한산함");
    assert!(speed / n as f32 > 2.5, "막혀서 움직이지 않음");
    assert!((overlap as f32) < 0.03 * n as f32, "차가 겹침");
    assert!(red * 25 <= crossed + 25, "신호 위반이 많음");
    assert!((road as f32) < 0.05 * pn as f32, "사람이 차도로 다님");
    assert!(jump < 12, "순간이동");
}
#[test]
fn yeouido() {
    run("여의도", 37.5250, 126.9255);
}
#[test]
fn gangnam() {
    run("강남역", 37.4979, 127.0276);
}
#[test]
fn hongdae() {
    run("홍대입구", 37.5563, 126.9235);
}
#[test]
fn jongno() {
    run("종로3가", 37.5704, 126.9920);
}
/// 이순신 동상 앞: 갈라진 세종대로를 건너는 횡단보도에도 사람이 있어야 한다
#[test]
fn gwanghwamun() {
    run("광화문", 37.5702, 126.9769);
}
#[test]
fn routes() {
    let w = world();
    let t = std::time::Instant::now();
    let g = Graph::build(&w);
    println!("도로 {}개, {:.1}초", g.len(), t.elapsed().as_secs_f32());
    for (n, a, b, km) in [("여의도→잠실", (37.5250, 126.9255), (37.5130, 127.1028), 17.0), ("광화문→인천공항", (37.5725, 126.9769), (37.4490, 126.4510), 58.0), ("홍대→성수", (37.5563, 126.9235), (37.5446, 127.0559), 14.0), ("도봉→관악", (37.6688, 127.0471), (37.4784, 126.9516), 32.0)] {
        let (p, q) = (w.from_latlon(a.0, a.1), w.from_latlon(b.0, b.1));
        let (s, e) = (nearest(&w, p[0], p[1], 5, |_| true).unwrap(), nearest(&w, q[0], q[1], 5, |_| true).unwrap());
        let t = std::time::Instant::now();
        let r = g.route(s.edge, true, e.edge).unwrap_or_else(|| panic!("{n}: 길이 없음"));
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        let l = Route::make(&w, &r, p, q);
        let gap = l.line.windows(2).map(|v| v[1][3] - v[0][3]).fold(0.0, f32::max);
        println!("{n}: {:.1} km, 도로 {}개, 꺾는 곳 {}, 찾기 {ms:.0} ms, 가장 긴 간격 {gap:.0} m", l.length() / 1000.0, r.len(), l.turns.len());
        assert!(l.length() / 1000.0 > km * 0.55 && l.length() / 1000.0 < km * 1.7);
        assert!(gap < 60.0, "길이 끊어짐");
    }
}
