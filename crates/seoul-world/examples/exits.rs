//! 지하철 출입구를 모두 적는다: 역, 번호, 자리, 방향, 계단이 있는지, 모양, 근거.
use seoul_world::World;
fn main() {
    let w = World::load(&std::path::PathBuf::from("assets/world")).unwrap();
    let mut keys: Vec<_> = w.places.iter().filter(|(_, v)| v.iter().any(|p| p.exit)).map(|(k, _)| *k).collect();
    keys.sort();
    for k in keys {
        let t = w.tile(k.0, k.1).unwrap();
        let o = t.origin();
        for e in &t.exits {
            println!("{}\t{}\t{:.1}\t{:.1}\t{:.3}\t{:.3}\t{}\t{}\t{:?}", e.place.name, e.place.no, o[0] + e.p[0], o[1] + e.p[1], e.d[0], e.d[1], e.hole as u8, e.roof as u8, e.place);
        }
    }
}
