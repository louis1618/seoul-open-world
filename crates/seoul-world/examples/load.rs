//! 네 곳에서 화면에 올라가는 삼각형 수와 꼭짓점 메모리를 센다
use seoul_world::{*, data::TILE};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for (n, x, z) in [("광화문", 4629.0f32, -5000.0f32), ("강남", 9116.0, 3000.0), ("여의도", 0.0, 0.0), ("홍대", -80.0, -3360.0)] {
        for q in [0.55f32, 0.85] {
            let (mut tri, mut vert, mut objs) = ([0u64; 5], [0u64; 5], 0u64);
            let (mut trees, mut near_trees, mut inst) = (0u64, 0u64, 0u64);
            for tz in w.meta.tz0..w.meta.tz1 { for tx in w.meta.tx0..w.meta.tx1 {
                let dx = (tx as f32 * TILE - x).max(x - (tx + 1) as f32 * TILE).max(0.0); let dz = (tz as f32 * TILE - z).max(z - (tz + 1) as f32 * TILE).max(0.0); let d = dx.hypot(dz);
                let Some(l) = [520.0, 2300.0 * q, 6200.0 * q, 12500.0 * q].iter().position(|r| d < *r) else { continue };
                let Some(t) = w.tile(tx, tz) else { continue };
                tri[4] += [2048u64, 2048, 512, 128][l]; vert[4] += [1200u64, 1200, 350, 100][l];
                let mut add = |k: usize, m: &mesh::MeshBuf| { tri[k] += m.idx.len() as u64 / 3; vert[k] += m.pos.len() as u64; objs += !m.idx.is_empty() as u64; };
                if l == 3 { add(0, &city::build_far(&t, 24.0)); add(1, &roads::build(&w, &t, 2).water); continue; }
                let c = city::build(&w, &t, l == 0); add(0, &c.walls); add(3, &c.signs); add(3, &c.letters);
                let r = roads::build(&w, &t, l as u8); add(1, &r.road); add(1, &r.water);
                if l < 2 { let p = props::build(&w, &t, l == 0); for m in [&p.solid, &p.leaf, &p.wire, &p.signs, &p.letters, &p.glow] { add(2, m); }
                    for i in &p.inst { let e = ((tx as f32 * TILE + i.at[0] - x).powi(2) + (tz as f32 * TILE + i.at[2] - z).powi(2)).sqrt(); if i.id < props::TREES { trees += 1; near_trees += (e < 60.0) as u64; } else if e < 200.0 { inst += 1; } } }
            } }
            let s: u64 = tri.iter().sum(); let v: u64 = vert.iter().sum();
            println!("{n} q{q}: 삼각형 {:.1}백만 (벽 {:.1} 길 {:.1} 물건 {:.1} 간판 {:.1}) 꼭짓점 {:.1}백만 ≈ {:.0} MB, 메시 {objs}, 나무 {trees} (가까이 {near_trees}), 시설 {inst}", s as f64 / 1e6, tri[0] as f64 / 1e6, tri[1] as f64 / 1e6, tri[2] as f64 / 1e6, tri[3] as f64 / 1e6, v as f64 / 1e6, v as f64 * 40.0 / 1e6);
        }
    }
    for l in 0..2 { println!("나무 단계 {l}: {:?}", (0..trees::KINDS).map(|k| trees::grow(k, 0, l).idx.len() / 3).collect::<Vec<_>>()); }
}
