//! 청계천: 물가로 걸어 내려가고, 옹벽에 막히고, 다리 위로는 길이 이어지는지.
use seoul_world::{World, collide::{Colliders, Surface}, data::TILE, util::*};
use std::{path::Path, sync::Arc};

#[test]
fn walk_down_and_under() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let b = w.brook.as_ref().unwrap();
    let mut col = Colliders::new(w.clone());
    let (mut bed, mut under, mut wet) = (0, 0, 0);
    let mut x = 4784.0f32;
    while x < 8850.0 {
        // 물길을 가로질러 남북으로 훑는다
        col.ensure(x, -4850.0);
        let mut z = -5230.0;
        while z < -4690.0 {
            // 자연 물가와 만나는 끝쪽은 얕아지므로 뺀다
            if let Some(q) = b.bed(x, z).filter(|q| q.top.min(w.height(x, z)) - q.y > 2.4) {
                bed += 1;
                let top = w.height(x, z);
                let g = col.ground(x, z, q.y + 0.1);
                assert!((g.y - q.y).abs() < 0.5 || col.push_out(x, z, q.y, 1.7, 0.3).is_some(), "물가의 바닥 {x} {z}: {g:?} {} {} {top}", q.y, q.span);
                if q.span {
                    under += 1;
                    let g = col.ground(x, z, top + 0.3);
                    assert!((g.y - top).abs() < 0.6 && g.surface != Surface::Water, "다리 위 {x} {z}: {} {top}", g.y);
                }
                wet += q.water as i32;
            }
            z += 1.5;
        }
        x += 7.0;
    }
    assert!(bed > 5000 && under > 200 && wet > 500, "{bed} {under} {wet}");
}

#[test]
fn stairs_connect_and_people_have_a_path() {
    let w = Arc::new(World::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world"))).unwrap());
    let b = w.brook.as_ref().unwrap();
    let mut col = Colliders::new(w.clone());
    let list = b.stair_lines();
    assert!(list.len() >= 12, "계단 {}", list.len());
    for l in &list {
        let mut y = l[0][1] + 0.2;
        for k in 0..l.len() - 1 {
            for i in 0..20 {
                let t = i as f32 / 20.0;
                let (x, z) = (lerp(l[k][0], l[k + 1][0], t), lerp(l[k][2], l[k + 1][2], t));
                col.ensure(x, z);
                let g = col.ground(x, z, y);
                assert!((g.y - y).abs() < 0.62, "계단에서 높이가 튄다 {x} {z} ({k}, {i}): {} -> {} 선 {l:?}", y, g.y);
                assert!(col.push_out(x, z, g.y, 1.75, 0.3).is_none(), "계단이 막혔다 {x} {z} ({k}, {i}) {:?}", col.push_out(x, z, g.y, 1.75, 0.3));
                y = g.y;
            }
        }
        assert!(l[0][1] - y > 2.0, "다 내려오지 않았다");
    }
    let mut n = 0;
    for tx in 9..=17 {
        for tz in -11..=-9 {
            let t = w.tile(tx, tz).unwrap();
            for e in t.edges.iter().filter(|e| e.low()) {
                n += 1;
                for p in &e.pts {
                    let (x, z) = (tx as f32 * TILE + p[0], tz as f32 * TILE + p[2]);
                    col.ensure(x, z);
                    let g = col.ground(x, z, p[1] + 0.3);
                    assert!((g.y - p[1]).abs() < 0.3 && g.surface != Surface::Water, "산책로 {x} {z}: {} {}", g.y, p[1]);
                }
            }
        }
    }
    assert!(n > 12, "산책로 {n}");
}
