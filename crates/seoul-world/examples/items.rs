//! 둘레의 거리 물건을 센다: items -- x z 반경 [이름]. 이름을 주면 자리를 적는다.
use seoul_world::{city, clutter::NAMES, data::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let v = |i: usize| a[i].parse::<f32>().unwrap();
    let (x, z, r) = (v(0), v(1), v(2));
    let w = World::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/world")).unwrap();
    let mut n = vec![0; NAMES.len()];
    let t0 = std::time::Instant::now();
    for tz in ((z - r) / TILE).floor() as i32..=((z + r) / TILE).floor() as i32 {
        for tx in ((x - r) / TILE).floor() as i32..=((x + r) / TILE).floor() as i32 {
            let Some(t) = w.tile(tx, tz) else { continue };
            let o = t.origin();
            for i in city::build(&w, &t, true).items {
                let p = [o[0] + i.at[0], o[1] + i.at[2]];
                if (p[0] - x).hypot(p[1] - z) > r {
                    continue;
                }
                n[i.id as usize] += 1;
                if a.get(3).is_some_and(|s| s == "all" || s == NAMES[i.id as usize]) {
                    println!("{} {:.1} {:.1} {:.1} {:.2} {:.2} {:.1}", NAMES[i.id as usize], p[0], i.at[1], p[1], i.out[0], i.out[1], i.lift);
                }
            }
        }
    }
    eprintln!("{:?} {:?}", NAMES.iter().zip(&n).collect::<Vec<_>>(), t0.elapsed());
}
