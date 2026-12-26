use glam::{DVec3, Vec2, Vec3};
use seoul_sim::{autopilot::*, car::*, plane::*, walk::*, *};
use seoul_world::{World, collide::Colliders, util::Rng};
use std::{path::Path, sync::{Arc, OnceLock}};

fn world() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap())).clone()
}
const H: f32 = 1.0 / 60.0;

fn run(c: &mut Car, secs: f32, env: &dyn Env, mut f: impl FnMut(&Car, f32) -> CarInput) {
    for i in 0..(secs / H) as i32 {
        let inp = f(c, i as f32 * H);
        c.step(H, &inp, env, &[]);
    }
}
#[test]
fn car_performance() {
    for spec in [CarSpec::sedan(), CarSpec::sport(), CarSpec::taxi()] {
        let e = Flat::default();
        let mut c = Car::new(spec, DVec3::new(0.0, 0.6, 0.0), 0.0);
        c.place(&e, 0.0, 0.0, 1.0, 0.0);
        run(&mut c, 3.0, &e, |_, _| CarInput::default());
        assert!(c.vel.length() < 0.05 && (c.pos.y as f32 - c.spec.cg).abs() < 0.06, "정지 자세 {:?} {}", c.pos, c.vel);
        let mut t100 = 99.0;
        run(&mut c, 25.0, &e, |c, t| { if c.speed() > 27.8 && t100 > 90.0 { t100 = t } CarInput { throttle: 1.0, ..Default::default() } });
        let top = c.speed() * 3.6;
        assert!(c.pos.x.abs() < 1.0, "직진 {}", c.pos.x);
        run(&mut c, 8.0, &e, |c, _| CarInput { throttle: if c.speed() < 27.8 { 1.0 } else { 0.0 }, brake: if c.speed() > 28.5 { 0.5 } else { 0.0 }, ..Default::default() });
        let (v0, p0) = (c.speed(), c.pos.z);
        let mut stop = 0.0;
        run(&mut c, 6.0, &e, |c, _| { if c.speed() > 0.3 { stop = (p0 - c.pos.z) as f32; } CarInput { brake: if c.speed() > 0.3 { 1.0 } else { 0.0 }, ..Default::default() } });
        println!("{}: 0-100 {t100:.1}s, 25초 후 {top:.0} km/h, {:.0} km/h 제동거리 {stop:.0} m", c.spec.name, v0 * 3.6);
        assert!((3.0..13.0).contains(&t100) && top > 140.0 && stop < 62.0 && c.vel.length() < 0.6);
    }
}
#[test]
fn car_handling() {
    for assist in [Assist::Easy, Assist::Standard, Assist::Real] {
        for grip in [1.0, 0.72, 0.35] {
            let e = Flat { grip, ..Default::default() };
            let mut c = Car::new(CarSpec::sedan(), DVec3::ZERO, 0.0);
            c.assist = assist;
            c.place(&e, 0.0, 0.0, 1.0, 0.0);
            run(&mut c, 9.0, &e, |_, _| CarInput { throttle: 0.8, ..Default::default() });
            let mut worst = 0.0f32;
            // 급조향 좌우 반복
            run(&mut c, 8.0, &e, |c, t| { worst = worst.max(c.vel.dot(c.right()).atan2(c.speed().max(1.0)).abs()); CarInput { throttle: 0.3, steer: if (t * 0.7) % 2.0 < 1.0 { 1.0 } else { -1.0 }, ..Default::default() } });
            println!("{assist:?} 접지 {grip}: 최대 미끄럼각 {:.0}도, 속도 {:.0} km/h, 기울기 {:.2}", worst.to_degrees(), c.speed() * 3.6, c.up().y);
            assert!(c.up().y > 0.85, "전복");
            if assist == Assist::Easy {
                assert!(worst < 0.45, "쉬움에서 미끄러짐 {worst}");
            }
        }
    }
    // 오른쪽 조향은 오른쪽(동쪽)으로
    let e = Flat::default();
    let mut c = Car::new(CarSpec::sedan(), DVec3::ZERO, 0.0);
    c.place(&e, 0.0, 0.0, 1.0, 0.0);
    run(&mut c, 4.0, &e, |_, _| CarInput { throttle: 0.4, steer: 0.5, ..Default::default() });
    assert!(c.pos.x > 2.0, "{:?}", c.pos);
    // 후진
    c.place(&e, 0.0, 0.0, 1.0, 0.0);
    run(&mut c, 4.0, &e, |_, _| CarInput { brake: 1.0, ..Default::default() });
    assert!(c.speed() < -3.0 && c.speed() > -12.0, "후진 {}", c.speed());
}
#[test]
fn car_random_city() {
    let w = world();
    let spots = [(200.0, 300.0), (12000.0, 1500.0), (4600.0, -5300.0), (-1700.0, -2900.0), (5200.0, -3300.0), (11700.0, 3000.0)];
    std::thread::scope(|s| {
        for (k, (x, z)) in spots.into_iter().enumerate() {
            let w = w.clone();
            s.spawn(move || {
                let mut col = Colliders::new(w.clone());
                let mut r = Rng::new(k as u64 + 3);
                let mut c = Car::new(if k % 2 == 0 { CarSpec::sedan() } else { CarSpec::sport() }, DVec3::ZERO, 0.0);
                c.assist = [Assist::Easy, Assist::Standard, Assist::Real][k % 3];
                col.ensure(x, z);
                c.place(&CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO }, x as f64, z as f64, w.height(x, z) + 1.0, r.f() * 6.0);
                let (mut inp, mut resets) = (CarInput::default(), 0);
                for i in 0..60 * 150 {
                    if i % 50 == 0 {
                        inp = CarInput { throttle: r.f(), brake: if r.chance(0.12) { r.f() } else { 0.0 }, steer: r.range(-1.0, 1.0), handbrake: r.chance(0.05), ..Default::default() };
                    }
                    col.ensure(c.pos.x as f32, c.pos.z as f32);
                    let e = CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO };
                    c.step(H, &inp, &e, &[]);
                    assert!(c.pos.is_finite() && c.vel.length() < 120.0, "{k}: 속도 폭주 {}", c.vel);
                    let g = e.ground(c.pos.x as f32, c.pos.z as f32, c.pos.y as f32);
                    assert!(c.pos.y as f32 > g.y - 4.5, "{k}: 바닥 아래 {} < {}", c.pos.y, g.y);
                    assert!(!(c.pos.y as f32 > g.y + 60.0), "{k}: 공중으로 튐 {} {}", c.pos.y, g.y);
                    if c.events.drowned || c.stuck() {
                        resets += 1;
                        let (x, z) = (x + r.range(-50.0, 50.0), z + r.range(-50.0, 50.0));
                        col.ensure(x, z);
                        c.place(&CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO }, x as f64, z as f64, w.height(x, z) + 1.0, r.f() * 6.0);
                    }
                }
                println!("무작위 주행 {k}: 끝 위치 ({:.0},{:.0}) 재시작 {resets}", c.pos.x, c.pos.z);
            });
        }
    });
}
#[test]
fn walker_random_city() {
    let w = world();
    let mut col = Colliders::new(w.clone());
    let mut r = Rng::new(9);
    for (x, z) in [(300.0f32, 200.0f32), (4500.0, -4000.0), (-1700.0, -2900.0), (6000.0, -900.0)] {
        col.ensure(x, z);
        let mut p = Walker::new(DVec3::new(x as f64, w.height(x, z) as f64 + 0.5, z as f64), 0.0);
        let mut inp = WalkInput::default();
        for i in 0..60 * 60 {
            if i % 90 == 0 {
                inp = WalkInput { dir: Vec2::from_angle(r.f() * 6.28), run: r.chance(0.6), jump: r.chance(0.2) };
            }
            col.ensure(p.pos.x as f32, p.pos.z as f32);
            let e = CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO };
            p.step(H, &inp, &e);
            let g = e.ground(p.pos.x as f32, p.pos.z as f32, p.pos.y as f32 + 0.3);
            assert!(p.pos.is_finite() && p.pos.y as f32 > g.y - 0.5, "발이 바닥 아래 {} {}", p.pos.y, g.y);
            // 출발점이 건물 안이면 빠져나올 시간을 준다
            if i > 120 && let Some(d) = col.push_out(p.pos.x as f32, p.pos.z as f32, p.pos.y as f32, 1.7, 0.2) {
                assert!(d[0].hypot(d[1]) < 0.35, "벽 속 {d:?} at {:?}", p.pos);
            }
        }
        assert!((p.pos.x as f32 - x).hypot(p.pos.z as f32 - z) > 1.0);
    }
}
fn fly(from: &seoul_world::data::Runway, rev: bool, to: &seoul_world::data::Runway, wind: Vec3, log: bool) -> Result<(f32, f32, f32, f32), String> {
    let w = world();
    let mut col = Colliders::new(w.clone());
    col.ensure(from.a[0], from.a[1]);
    col.ensure(from.b[0], from.b[1]);
    let mut p = Plane::on_runway(from, rev, &CityEnv { col: &col, grip: 1.0, wind });
    let mut ap = AutoPilot::new(&p, to, [wind.x, wind.z], 420.0);
    let (mut sink, mut off, mut t) = (0.0f32, 0.0f32, 0.0f32);
    while t < 1500.0 {
        col.ensure(p.pos.x as f32, p.pos.z as f32);
        let floor = terrain_floor(&w, p.pos, heading(p.vel));
        let c = ap.control(&p, floor);
        p.step(H, &c, &CityEnv { col: &col, grip: 1.0, wind });
        t += H;
        if p.events.crash {
            return Err(format!("추락 t={t:.0} {:?} 위치 {:?} 속도 {:.0} 고도 {:.0} 기울기 {:.2} 피치 {:.2} 하강 {:.1}", ap.phase, p.pos, p.airspeed, p.agl, p.bank(), p.pitch(), -p.vel.y));
        }
        if let Some(s) = p.events.touchdown && ap.phase != Phase::TakeOff {
            sink = sink.max(s);
            off = off.max(Glide::of(&p, to).map_or(0.0, |g| g.off.abs()));
        }
        if log && (t * 60.0) as i32 % 600 == 0 {
            println!("{t:.0}s {:?} ({:.0},{:.0}) 고도 {:.0}/{:.0} 속도 {:.0} 기울기 {:.2} 상승 {:.1}", ap.phase, p.pos.x, p.pos.z, p.pos.y, p.agl, p.airspeed, p.bank(), p.vel.y);
        }
        if ap.phase == Phase::Done {
            let g = Glide::of(&p, to).unwrap();
            if w.runway_at(p.pos.x as f32, p.pos.z as f32).is_none() {
                return Err(format!("활주로 밖에서 멈춤 {:?}", p.pos));
            }
            return Ok((t, sink, off, g.dist));
        }
    }
    Err(format!("시간 초과 {:?} {:?}", ap.phase, p.pos))
}
#[test]
fn flights() {
    let w = world();
    let rw = |ap: &str, n: usize| w.meta.runways.iter().filter(|r| r.airport.contains(ap)).nth(n).unwrap().clone();
    let (y, g, i) = (rw("여의도", 0), rw("김포", 0), rw("인천", 3));
    let cases = [
        ("여의도→김포", y.clone(), false, g.clone(), Vec3::ZERO),
        ("김포→여의도", g.clone(), false, y.clone(), Vec3::ZERO),
        ("김포→여의도 옆바람", g.clone(), false, y.clone(), Vec3::new(2.0, 0.0, 4.0)),
        ("여의도→인천", y.clone(), true, i.clone(), Vec3::ZERO),
        ("김포→인천 옆바람 12kt", g.clone(), true, i.clone(), Vec3::new(4.0, 0.0, 4.6)),
        ("인천→김포", i.clone(), true, g.clone(), Vec3::new(-3.0, 0.0, 2.0)),
        ("여의도→여의도", y.clone(), false, y.clone(), Vec3::new(1.5, 0.0, -1.0)),
        ("인천→인천 옆바람 12kt", i.clone(), false, i.clone(), Vec3::new(4.5, 0.0, -4.2)),
    ];
    let out = std::thread::scope(|s| {
        let h: Vec<_> = cases.iter().map(|(n, a, r, b, wd)| s.spawn(move || (n, fly(a, *r, b, *wd, false)))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>()
    });
    let mut bad = 0;
    for (n, r) in &out {
        match r {
            Ok((t, s, o, d)) => println!("{n}: {t:.0}초, 접지 하강 {s:.1} m/s, 중심선 오차 {o:.1} m, 목표점에서 {:.0} m 뒤 정지", -d),
            Err(e) => { bad += 1; println!("{n}: 실패 {e}") }
        }
    }
    assert_eq!(bad, 0);
}
/// 쉬움 단계에서 아무렇게나 조종해도 스스로 추락하지 않는다 (높은 하늘).
#[test]
fn easy_flight_is_forgiving() {
    let e = Flat::default();
    for seed in 0..6 {
        let mut r = Rng::new(seed);
        let mut p = Plane::in_air(DVec3::new(0.0, 400.0, 0.0), 0.0, 45.0);
        let mut c = PlaneInput::default();
        let (mut slow, mut bank) = (99.0f32, 0.0f32);
        for i in 0..60 * 120 {
            if i % 60 == 0 {
                c = PlaneInput { pitch: r.range(-0.6, 1.0), roll: r.range(-1.0, 1.0), yaw: r.range(-0.3, 0.3), throttle: r.f(), ..Default::default() };
            }
            p.step(H, &c, &e);
            assert!(!p.events.crash, "시드 {seed} t={} 고도 {} 속도 {}", i / 60, p.pos.y, p.airspeed);
            slow = slow.min(p.airspeed);
            bank = bank.max(p.bank().abs());
        }
        println!("시드 {seed}: 최저 속도 {slow:.0} m/s, 최대 기울기 {:.0}도, 끝 고도 {:.0} m", bank.to_degrees(), p.pos.y);
        assert!(slow > VS * 0.92 && bank < 1.1);
    }
    // 놓으면 수평으로 돌아온다
    let mut p = Plane::in_air(DVec3::new(0.0, 400.0, 0.0), 0.0, 45.0);
    for i in 0..60 * 25 {
        p.step(H, &PlaneInput { roll: if i < 180 { 1.0 } else { 0.0 }, throttle: 0.6, ..Default::default() }, &e);
        if i == 170 {
            assert!(p.bank() > 0.5, "오른쪽 조작은 오른쪽으로 기울어야 함 {}", p.bank());
        }
    }
    assert!(p.bank().abs() < 0.05 && p.vel.y.abs() < 1.5 && p.pos.x > 100.0, "{} {}", p.bank(), p.vel.y);
}
#[test]
fn deterministic() {
    let e = Flat::default();
    let go = || {
        let mut c = Car::new(CarSpec::sport(), DVec3::ZERO, 0.3);
        c.place(&e, 0.0, 0.0, 1.0, 0.3);
        run(&mut c, 12.0, &e, |_, t| CarInput { throttle: 0.9, steer: (t * 1.3).sin(), ..Default::default() });
        (c.pos, c.vel)
    };
    assert_eq!(go(), go());
}
