//! 자동 운전으로 실제 길을 달려 본다: 물리, 길 안내, 신호, 교통이 함께 돈다.
use glam::Vec3;
use seoul_sim::{CityEnv, Obstacle, car::*, driver::*, traffic::*};
use seoul_world::{World, collide::{Colliders, TileCollider}, data::TILE, net::*};
use std::{path::Path, sync::Arc};

fn trip(name: &str, a: (f64, f64), b: (f64, f64), spec: CarSpec, grip: f32, cars: usize, secs: f32, least: f32) {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let g = Graph::build(&w);
    let (p, q) = (w.from_latlon(a.0, a.1), w.from_latlon(b.0, b.1));
    let (s, e) = (nearest(&w, p[0], p[1], 4, |e| !e.tunnel).unwrap(), nearest(&w, q[0], q[1], 4, |_| true).unwrap());
    let path = g.route(s.edge, true, e.edge).unwrap();
    let r = Route::make(&w, &path, [s.pos[0], s.pos[2]], [e.pos[0], e.pos[2]]);
    if let Ok(v) = std::env::var("LANE") {
        let v: Vec<f32> = v.split(',').map(|v| v.parse().unwrap()).collect();
        for q in r.lane.iter().filter(|q| q[3] > v[0] && q[3] < v[1]) {
            println!("차로 {:.0}: {:.1} {:.1} 제한 {:.0}", q[3], q[0], q[1], q[2]);
        }
        let mut s = 0.0;
        for (id, f) in &path {
            let (tx, tz, _) = edge_tile(&w.meta, *id);
            let e = tile_edges(&w, &w.tile(tx, tz).unwrap()).into_iter().find(|e| e.0 == *id).unwrap().1;
            if s > v[0] - 60.0 && s < v[1] + 200.0 {
                println!("길 {id} {f} s≈{s:.0} k{} 길이 {:.0} 차로 {} 반폭 {:.1} trim {:?} 다리 {} 이름 {}", e.k, e.len, e.lanes_dir(), e.half, e.trim, e.bridge, w.name(e.name));
            }
            s += e.len;
        }
    }
    let mut col = Colliders::new(w.clone());
    let mut net = Net::default();
    let mut car = Car::new(spec, Default::default(), 0.0);
    let i0 = 1;
    col.ensure(r.lane[i0][0], r.lane[i0][1]);
    car.place(&CityEnv { col: &col, grip, wind: Vec3::ZERO }, r.lane[i0][0] as f64, r.lane[i0][1] as f64, r.line[0][1] + 1.0, lane_yaw(&r, i0));
    let mut d = Driver::start(&r, car.pos.as_vec3());
    let mut tr = Traffic::default();
    tr.want = std::env::var("CARS").map_or(cars, |v| v.parse().unwrap());
    tr.reset();
    let dt = 1.0 / 60.0;
    let (mut off, mut bump, mut t, mut top, mut far, mut slow) = (0.0f32, 0, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut worst = Vec3::ZERO;
    let mut n = 0;
    let mut saved = 0;
    while t < secs && !d.done {
        let pos = car.pos.as_vec3();
        if n % 30 == 0 {
            col.ensure(pos.x, pos.z);
            let (cx, cz) = ((pos.x / TILE).floor() as i32, (pos.z / TILE).floor() as i32);
            for k in net.keys() {
                if (k.0 - cx).abs() > 2 || (k.1 - cz).abs() > 2 {
                    net.remove(k);
                }
            }
            for tz in cz - 1..=cz + 1 {
                for tx in cx - 1..=cx + 1 {
                    if !net.has(&(tx, tz)) && let Some(q) = w.tile(tx, tz) {
                        net.insert((tx, tz), tile_edges(&w, &q));
                        col.insert((tx, tz), Arc::new(TileCollider::new(&w, &q).plant(&seoul_world::props::build(&w, &q, true))));
                    }
                }
            }
        }
        let me = [-1.0f32, 0.0, 1.0].map(|k| Blocker { pos: pos + car.forward() * (car.spec.half_len - car.spec.half_wid) * k, vel: car.vel, radius: car.spec.half_wid });
        tr.step(dt, &net, &Scene { time: t as f64, eye: pos, look: car.forward(), grip, hour: 14.0, blockers: &me });
        let (mut things, mut obs) = (vec![], vec![]);
        for c in tr.list.iter().filter(|c| (c.pos - pos).length() < 90.0) {
            for (q, rad) in c.circles() {
                things.push(Blocker { pos: q, vel: c.vel(), radius: rad });
                if (q - pos).length() < 12.0 {
                    obs.push(Obstacle { pos: (q + Vec3::Y * 0.6).as_dvec3(), vel: c.vel(), radius: rad, mass: c.kind.mass() });
                }
            }
        }
        let inp = d.control(dt, &car, &r, &things, t as f64, grip);
        if let Some(q) = d.rescue {
            println!("  {name}: {t:.0}초 구조 ({:.0}, {:.0}) → ({:.0}, {:.0})", pos.x, pos.z, q[0], q[1]);
            saved += 1;
            car.place(&CityEnv { col: &col, grip, wind: Vec3::ZERO }, q[0] as f64, q[1] as f64, pos.y + 1.0, q[2]);
        }
        car.step(dt, &inp, &CityEnv { col: &col, grip, wind: Vec3::ZERO }, &obs);
        assert!(car.pos.is_finite());
        if car.events.impact > 2.0 {
            bump += 1;
            if bump < 6 {
                println!("  {name}: {:.0}초 {:.0} m에서 부딪힘 {:.1} m/s ({:.0}, {:.0}) 주변 차 {} {:?} 바닥 {:?} 벗어남 {:.1}", t, d.progress(&r), car.events.impact, pos.x, pos.z, obs.len(), d.why, col.ground(pos.x, pos.z, pos.y), d.off(&car, &r));
                for c in &tr.list {
                    let q = c.pos - pos;
                    if q.length() < 11.0 {
                        println!("     {:?} 앞 {:.1} 옆 {:.1} 높이 {:.1} 속도 {:.1} 방향차 {:.0}도 교차로 {} | 나 {:.1}", c.kind, q.dot(car.forward()), q.dot(car.right()), q.y, c.v, seoul_sim::wrap(c.yaw - car.yaw()).to_degrees(), c.crossing(), car.speed());
                    }
                }
            }
        }
        let o = d.off(&car, &r);
        if o > off {
            off = o;
            worst = pos;
        }
        far += (o > 3.0) as i32 as f32 * dt;
        slow += (car.speed() < 1.0) as i32 as f32 * dt;
        top = top.max(car.speed());
        if n % std::env::var("V").map_or(600, |v| v.parse().unwrap()) == 0 && std::env::var("V").is_ok() {
            println!("  {name} {t:.0}초 {:.0} m 속도 {:.1} {:?} 입력 {:.2}/{:.2} ({:.0}, {:.0}, {:.0}) 주변 {}", d.progress(&r), car.speed(), d.why, inp.throttle, inp.brake, pos.x, pos.y, pos.z, obs.len());
        }
        if let Ok(v) = std::env::var("DBG") && let Some((a, b)) = v.split_once(',') && t > a.parse().unwrap() && t < b.parse().unwrap() && n % 300 == 0 {
            println!("== {t:.0}초 ({:.1}, {:.1}) 방향 {:.0} 속도 {:.1} {:?} 남은 신호 {:?}", pos.x, pos.z, car.yaw().to_degrees(), car.speed(), d.why, r.stops.iter().filter(|q| (q.s - d.progress(&r)).abs() < 60.0).map(|q| (q.s - d.progress(&r), seoul_world::props::signal_state(q.node, q.axis, t as f64))).collect::<Vec<_>>());
            for c in tr.list.iter().filter(|c| (c.pos - pos).length() < 32.0) {
                let q = c.pos - pos;
                println!("   {} {:?} 앞 {:.1} 옆 {:.1} 방향차 {:.0} 속도 {:.1} {}", c.id, c.kind, q.dot(car.forward()), q.dot(car.right()), seoul_sim::wrap(c.yaw - car.yaw()).to_degrees(), c.v, c.tell());
            }
        }
        t += dt;
        n += 1;
    }
    let pr = d.progress(&r);
    println!("{name}: {:.0}초에 {:.1}/{:.1} km, 도착 {}, 최고 {:.0} km/h, 충돌 {bump}, 가장 크게 벗어남 {off:.1} m ({:.0}, {:.0}), 3 m 이상 벗어난 시간 {far:.1}초, 멈춘 시간 {slow:.0}초", t, pr / 1000.0, r.length() / 1000.0, d.done, top * 3.6, worst.x, worst.z);
    assert!(pr >= least.min(r.length() - 30.0), "너무 느림: {pr}");
    assert!(saved <= 1, "너무 자주 막힘");
    assert!(far < t * 0.03 + 2.0, "길에서 벗어남");
    assert!(bump <= 4, "너무 자주 부딪힘");
}
#[test]
fn yeouido_to_mapo() {
    trip("여의도→홍대", (37.5250, 126.9255), (37.5563, 126.9235), CarSpec::sedan(), 1.0, 90, 700.0, 3500.0);
}
#[test]
fn gangnam_rain() {
    trip("강남→코엑스(비)", (37.4979, 127.0276), (37.5115, 127.0595), CarSpec::taxi(), 0.72, 90, 600.0, 2500.0);
}
#[test]
fn olympic_expressway() {
    trip("여의도→김포공항(스포츠카)", (37.5265, 126.9200), (37.5587, 126.8020), CarSpec::sport(), 1.0, 60, 900.0, 9000.0);
}
#[test]
fn namsan() {
    trip("광화문→남산", (37.5700, 126.9769), (37.5510, 126.9900), CarSpec::sedan(), 1.0, 60, 600.0, 2500.0);
}
