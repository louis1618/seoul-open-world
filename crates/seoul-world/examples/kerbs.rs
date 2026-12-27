//! 차도 안에 선 시설을 센다: 이름마다 (전체, 0.1 m 넘게 걸친 수, 1 m 넘게 걸친 수)
use seoul_world::{data::*, props};
use std::collections::BTreeMap;
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let mut n: BTreeMap<&str, (u32, u32, u32, String)> = Default::default();
    for (x, z) in [(5000, -4900), (5070, -3885), (12000, 1200), (11300, 3000), (-560, -825), (-206, -708), (100, -2650), (16600, 1300), (2000, 500), (-200, -3300), (9000, 3000), (5500, -1650)] {
        let Some(t) = w.tile((x as f32 / TILE).floor() as i32, (z as f32 / TILE).floor() as i32) else { continue };
        let c = props::Ctx::new(&w, &t, true);
        for i in props::build(&w, &t, true).inst {
            let name = (i.id as usize).checked_sub(props::TREES as usize).map_or("나무", |k| props::THINGS[k].0);
            let k = c.kerb([i.at[0], i.at[2]]);
            let e = n.entry(name).or_default();
            e.0 += 1;
            e.1 += (k < -0.1) as u32;
            e.2 += (k < -1.0) as u32;
            if k < -1.0 && e.3.len() < 60 {
                e.3 += &format!(" ({:.0},{:.0})", c.o[0] + i.at[0], c.o[1] + i.at[2]);
            }
        }
    }
    for (k, v) in n {
        println!("{k:14} {:5} {:5} {:5}{}", v.0, v.1, v.2, v.3);
    }
}
