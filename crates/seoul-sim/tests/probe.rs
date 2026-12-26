use seoul_world::{World, collide::*, data::TILE, net::*};
use std::{path::Path, sync::Arc};
#[test]
#[ignore]
fn probe() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let v: Vec<f32> = std::env::var("AT").unwrap().split(',').map(|v| v.parse().unwrap()).collect();
    let mut col = Colliders::new(w.clone());
    col.ensure(v[0], v[1]);
    // 위가 북쪽인 지도: 숫자는 기준 높이와의 차, #=건물, .=땅, 대문자 없음
    if std::env::var("MAP").is_ok() {
        for j in -14i32..=14 {
            let mut l = String::new();
            for i in -28i32..=28 {
                let (x, z) = (v[0] + i as f32, v[1] + j as f32 * 2.0);
                let g = col.ground(x, z, v[3]);
                let h = g.y - v[3];
                l.push(if i == 0 && j == 0 { '@' } else if col.push_out(x, z, g.y + 0.3, 1.1, 0.1).is_some() { '#' } else if h > 1.2 { '^' } else if h < -1.2 { 'v' } else if g.deck { '=' } else if g.surface == Surface::Road { '-' } else { '.' });
            }
            println!("지도 {l}");
        }
    }
    for r in 0..8 {
        let mut l = String::new();
        for a in 0..16 {
            let (sn, cs) = (a as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
            let (x, z) = (v[0] + cs * r as f32, v[1] + sn * r as f32);
            let g = col.ground(x, z, v[3]);
            l += &format!("{:.1}{} ", g.y, if col.push_out(x, z, g.y + 0.3, 1.1, 0.9).is_some() { "#" } else { "" });
        }
        println!("고리( {r} {l}");
    }
    let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
    for z in tz - 1..=tz + 1 {
        for x in tx - 1..=tx + 1 {
            let Some(t) = w.tile(x, z) else { continue };
            for (id, e) in tile_edges(&w, &t) {
                let d = e.pts.windows(2).map(|q| { let (c, _) = seoul_world::util::closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], [v[0], v[1]]); (c[0] - v[0]).hypot(c[1] - v[1]) }).fold(f32::MAX, f32::min);
                if d < e.half + v[2] && e.k <= 7 {
                    println!("길 {id} k{} 반폭 {:.1} 거리 {d:.1} 일방 {} 다리 {} 굴 {} 이름 {} 마디 {:?} trim {:?} 길이 {:.0}", e.k, e.half, e.oneway, e.bridge, e.tunnel, w.name(e.name), e.node, e.trim, e.len);
                    let i = id as usize;
                    let _ = i;
                    for p in e.pts.iter().filter(|p| (p[0] - v[0]).hypot(p[2] - v[1]) < 45.0) {
                        let g = col.ground(p[0], p[2], p[1] + 0.5);
                        println!("    ({:.0}, {:.0}) 길 {:.1} 땅 {:.1} 밟는 면 {:.1} {} {:?}", p[0], p[2], p[1], w.height(p[0], p[2]), g.y, g.deck, g.surface);
                    }
                }
            }
        }
    }
}
/// 한 점을 둘러싼 자료를 모두 적는다: `AT=x,z`
#[test]
#[ignore]
fn point() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let v: Vec<f32> = std::env::var("AT").unwrap().split(',').map(|v| v.parse().unwrap()).collect();
    let mut col = Colliders::new(w.clone());
    col.ensure(v[0], v[1]);
    println!("땅 {} 지표 {} 바닥 {:?} 밀어냄 {:?}", w.height(v[0], v[1]), col.cover(v[0], v[1]), col.ground(v[0], v[1], w.height(v[0], v[1]) + 0.6), col.push_out(v[0], v[1], w.height(v[0], v[1]) + 0.3, 1.8, 1.0));
    let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
    for z in tz - 1..=tz + 1 {
        for x in tx - 1..=tx + 1 {
            let Some(t) = w.tile(x, z) else { continue };
            let p = [v[0] - x as f32 * TILE, v[1] - z as f32 * TILE];
            for b in t.buildings.iter().filter(|b| seoul_world::util::inside(&b.pts, p)) {
                println!("건물 종류 {} 층 {} 높이 {} 바닥 {} 낮은 땅 {} 뜸 {} 꼭짓점 {}", b.kind, b.floors, b.height, b.base, b.low, b.lift, b.pts.len());
            }
            for q in t.waters.iter() {
                let d = q.poly.rings.iter().flatten().map(|a| (a[0] - p[0]).hypot(a[1] - p[1])).fold(f32::MAX, f32::min);
                if d < 200.0 { println!("물 높이 {} 비탈 {} 고리 {} 가까운 꼭짓점 {d:.0}", q.level, q.sloped, q.poly.rings.len()); }
            }
        }
    }
}
/// 둘레 60 m 안의 건물 윤곽을 적는다
#[test]
#[ignore]
fn outlines() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let v: Vec<f32> = std::env::var("AT").unwrap().split(',').map(|v| v.parse().unwrap()).collect();
    let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
    for z in tz - 1..=tz + 1 {
        for x in tx - 1..=tx + 1 {
            let Some(t) = w.tile(x, z) else { continue };
            for b in &t.buildings {
                let q: Vec<_> = b.pts.iter().map(|p| [(p[0] + x as f32 * TILE - v[0]).round(), (p[1] + z as f32 * TILE - v[1]).round()]).collect();
                if q.iter().any(|p| p[0].hypot(p[1]) < 45.0) { println!("윤곽 {} {} {:?}", b.kind, b.height, q); }
            }
        }
    }
}
/// 한옥(또는 `KIND`)이 가장 촘촘한 골목 자리를 찾는다: `AT=x,z,반경`
#[test]
#[ignore]
fn hanok() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let v: Vec<f32> = std::env::var("AT").unwrap().split(',').map(|v| v.parse().unwrap()).collect();
    let mut col = Colliders::new(w.clone());
    let kind: u8 = std::env::var("KIND").map_or(9, |k| k.parse().unwrap());
    let (mut homes, mut other, mut lanes) = (vec![], vec![], vec![]);
    let n = (v[2] / TILE).ceil() as i32;
    let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
    for z in tz - n..=tz + n {
        for x in tx - n..=tx + n {
            let Some(t) = w.tile(x, z) else { continue };
            for b in &t.buildings {
                let c = b.pts.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / b.pts.len() as f32, s[1] + p[1] / b.pts.len() as f32]);
                let c = [c[0] + x as f32 * TILE, c[1] + z as f32 * TILE];
                if b.kind == kind { homes.push(c) } else { other.push((c, b.height)) }
            }
            lanes.extend(tile_edges(&w, &t).into_iter().map(|(_, e)| e).filter(|e| matches!(e.k, 4..=6)));
        }
    }
    let mut out = vec![];
    for e in &lanes {
        for q in e.pts.windows(2) {
            let d = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let l = d[0].hypot(d[1]).max(0.1);
            for s in [1.0f32, -1.0] {
                let (dx, dz) = (d[0] / l * s, d[1] / l * s);
                let p = q[0];
                if (p[0] - v[0]).hypot(p[2] - v[1]) > v[2] { continue }
                let see = |c: &[f32; 2]| { let r = [c[0] - p[0], c[1] - p[2]]; let f = r[0] * dx + r[1] * dz; f > 4.0 && f < 60.0 && (r[0] * -dz + r[1] * dx).abs() < 7.0 + f * 0.35 };
                let k = homes.iter().filter(|c| see(c)).count() as f32 - other.iter().filter(|c| see(&c.0)).map(|c| c.1 / 6.0).sum::<f32>();
                out.push((k, p, (dx.atan2(-dz)).to_degrees(), e.half));
            }
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("한옥 {}", homes.len());
    let mut got: Vec<[f32; 4]> = vec![];
    for o in out {
        if got.iter().all(|g| (g[0] - o.1[0]).hypot(g[2] - o.1[2]) > 40.0) {
            col.ensure(o.1[0], o.1[2]);
            println!("점수 {:.1} ({:.0}, {:.0}) 높이 {:.0} 방향 {:.0} 반폭 {:.1}", o.0, o.1[0], o.1[2], o.1[1], o.2, o.3);
            got.push(o.1);
            if got.len() > 9 { break }
        }
    }
}

/// 차로를 막는 것이 무엇인지 본다: `AT=x,z;x,z`
#[test]
#[ignore]
fn walls() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    for q in std::env::var("AT").unwrap().split(';') {
        let v: Vec<f32> = q.split(',').map(|v| v.parse().unwrap()).collect();
        println!("== {q} 땅 {:.1}", w.height(v[0], v[1]));
        let (tx, tz) = ((v[0] / TILE).floor() as i32, (v[1] / TILE).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        let p = [v[0] - t.origin()[0], v[1] - t.origin()[1]];
        for b in &t.buildings {
            let d = (0..b.pts.len()).map(|i| { let (c, _) = seoul_world::util::closest(b.pts[i], b.pts[(i + 1) % b.pts.len()], p); (c[0] - p[0]).hypot(c[1] - p[1]) }).fold(f32::MAX, f32::min);
            if d < 5.0 || seoul_world::util::inside(&b.pts, p) {
                println!("  건물 종류 {} 층 {} 높이 {:.1} 바닥 {:.1} 낮은 땅 {:.1} 띄움 {:.1} 이름 {} 거리 {d:.1} 점 {}", b.kind, b.floors, b.height, b.base, b.low, b.lift, w.name(b.label), b.pts.len());
            }
        }
        for (_, e) in tile_edges(&w, &t) {
            for q in e.pts.windows(2) {
                let (c, u) = seoul_world::util::closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], [v[0], v[1]]);
                if (c[0] - v[0]).hypot(c[1] - v[1]) < e.half {
                    println!("  길 k{} {} 폭 {:.1} 높이 {:.1} 다리 {} 굴 {}", e.k, w.name(e.name), e.half * 2.0, q[0][1] + (q[1][1] - q[0][1]) * u, e.bridge, e.tunnel);
                }
            }
        }
    }
}
