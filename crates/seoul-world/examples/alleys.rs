//! 골목과 안길의 너비, 그 옆 땅의 종류를 센다 (주차 자리를 정할 때 쓴다).
use seoul_world::{data::*, props, roads::*, util::*};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for (n, la, lo) in [("연남동", 37.5621, 126.9253), ("신림 빌라", 37.4825, 126.9300), ("이태원", 37.5345, 126.9940), ("상계동", 37.6560, 127.0650), ("반포", 37.5060, 126.9950), ("잠실", 37.5090, 127.0850), ("화곡동", 37.5400, 126.8450)] {
        let p = w.from_latlon(la, lo);
        let t = w.tile((p[0] / TILE).floor() as i32, (p[1] / TILE).floor() as i32).unwrap();
        let c = props::Ctx::new(&w, &t, true);
        for k in [6u8, 7] {
            let mut wide = std::collections::BTreeMap::<i32, f32>::new();
            let mut side = std::collections::BTreeMap::<String, u32>::new();
            for e in t.edges.iter().filter(|e| e.k == k && !e.low()) {
                let rb = ribbon(&w, t.origin(), e, 6.0);
                if rb.len() < 2 { continue; }
                *wide.entry(e.width.round() as i32).or_default() += rb.last().unwrap().s;
                for s in rb.windows(2) {
                    let (m, d) = (mul(add(s[0].p, s[1].p), 0.5), norm(sub(s[1].p, s[0].p)));
                    for z in [-1.0, 1.0] {
                        let q = add(m, mul(right(d), z * (e.width * 0.5 + 1.2)));
                        if !c.inside(q) { continue; }
                        let v = t.cover_at(q[0], q[1]);
                        let s = if v & 128 != 0 { "건물".into() } else if v & 32 != 0 { "차도".into() } else { format!("{}", v & 31) };
                        *side.entry(s).or_default() += 1;
                    }
                }
            }
            println!("{n} k{k}: 너비별 길이 {:?}  옆 {:?}  아파트 {}", wide.iter().map(|(a, b)| (*a, *b as i32)).collect::<Vec<_>>(), side, t.buildings.iter().filter(|b| b.kind == 3).count());
        }
    }
}
