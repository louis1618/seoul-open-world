//! 둘레의 가게 칸을 적는다: bays -- x z 반경
use seoul_world::{city, data::{self, TILE}};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = data::World::load(std::path::Path::new("assets/world")).unwrap();
    let r = a[2];
    let k = |v: f32| (v / TILE).floor() as i32;
    let (mut n, mut ok) = (0, 0);
    for tz in k(a[1] - r)..=k(a[1] + r) {
        for tx in k(a[0] - r)..=k(a[0] + r) {
            let Some(t) = w.tile(tx, tz) else { continue };
            for b in city::build(&w, &t, true).shops {
                let p = [b.at[0] + tx as f32 * TILE, b.at[2] + tz as f32 * TILE];
                if (p[0] - a[0]).hypot(p[1] - a[1]) < r {
                    n += 1;
                    ok += (b.deep > 0.0) as i32;
                    println!("{:.1} {:.2} {:.1} {:.3} {:.3} {:.2} {:.2} {:.2} {} {} {}", p[0], b.at[1], p[1], b.out[0], b.out[1], b.wide, b.tall, b.deep, b.trade, b.seed, b.cell);
                }
            }
        }
    }
    eprintln!("칸 {n}, 방을 놓는 칸 {ok}");
}
