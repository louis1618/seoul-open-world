//! 타일 하나의 무게: 단계별 메시의 삼각형과 꼭짓점 (만 단위), 세운 물건 수. 사용: weigh x,z ...
use seoul_world::*;
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for a in std::env::args().skip(1) {
        let v: Vec<f32> = a.split(',').map(|v| v.parse().unwrap()).collect();
        let (tx, tz) = ((v[0] / 512.0).floor() as i32, (v[1] / 512.0).floor() as i32);
        let t = w.tile(tx, tz).unwrap();
        println!("== {a} 타일 {tx},{tz} 건물 {}", t.buildings.len());
        for lod in 0..3u8 {
            let c = city::build(&w, &t, lod == 0);
            let r = roads::build(&w, &t, lod);
            let p = if lod < 2 { props::build(&w, &t, lod == 0) } else { Default::default() };
            let f = |n: &str, m: &mesh::MeshBuf| print!("{n} {:.1}만/{:.1}만  ", m.idx.len() as f32 / 30000.0, m.pos.len() as f32 / 10000.0);
            print!("  단계 {lod}: ");
            f("벽", &c.walls); f("유리칸", &c.bays); f("간판", &c.signs); f("글자", &c.letters); f("길", &r.road); f("물", &r.water);
            f("물건", &p.solid); f("돌", &p.mono); f("잎", &p.leaf); f("전선", &p.wire); f("불", &p.glow); f("표지", &p.signs); f("표지글", &p.letters);
            println!(" 세운 것 {} 차 {} 숲 {} 가게칸 {}", p.inst.len(), p.cars.len(), p.wild.len(), c.shops.len());
        }
        println!("  단계 3: 벽 {:.1}만", city::build_far(&t, 24.0).idx.len() as f32 / 30000.0);
    }
}
