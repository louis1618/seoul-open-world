//! 도로 전수 검사: 모든 찻길을 촘촘히 훑어 턱, 겹침, 솟은 땅, 차도 안의 물체, 급한 꺾임, 끊긴 끝을 센다.
//! audit [tx0 tx1 tz0 tz1] (없으면 서울 안쪽) — 환경 변수 OUT=자세한 목록을 적을 파일, MESH=0이면 물체 검사는 건너뛴다
use seoul_world::{collide::*, data::*, props, roads::*, util::*, *};
use std::{collections::HashMap, sync::{Arc, Mutex, atomic::{AtomicI32, Ordering::Relaxed}}};

struct Strip {
    id: (i32, i32, usize),
    k: u8,
    /// 가장 넓은 곳의 반폭
    half: f32,
    bridge: bool,
    tunnel: bool,
    oneway: bool,
    link: bool,
    lanes: u32,
    name: u16,
    node: [u32; 2],
    rb: Vec<Rib>,
    /// 자리 (월드), 노면 높이
    len: f32,
}
#[derive(Clone)]
struct Hit { n: usize, what: &'static str, sub: String, at: V3, dy: f32, k: u8, name: String }

const G: f32 = 8.0;
struct Field { o: V2, n: usize, strips: Vec<Strip>, grid: Vec<Vec<(u32, u32)>> }
impl Field {
    fn new(w: &World, tiles: &[Arc<TileData>], cx: i32, cz: i32) -> Field {
        let o = [cx as f32 * TILE - 96.0, cz as f32 * TILE - 96.0];
        let n = ((TILE + 192.0) / G) as usize;
        let mut f = Field { o, n, strips: vec![], grid: vec![vec![]; n * n] };
        for t in tiles {
            let to = t.origin();
            for (i, e) in t.edges.iter().enumerate() {
                if e.k > 7 || e.low() { continue }
                let mut rb = ribbon(w, to, e, 4.0);
                if rb.len() < 2 { continue }
                for r in &mut rb { r.p = add(r.p, to) }
                let half = rb.iter().fold(0.0f32, |m, r| m.max(r.half));
                let (min, max) = bounds(&rb.iter().map(|r| r.p).collect::<Vec<_>>());
                if max[0] + half < o[0] || max[1] + half < o[1] || min[0] - half > o[0] + TILE + 192.0 || min[1] - half > o[1] + TILE + 192.0 { continue }
                let id = f.strips.len() as u32;
                for (j, s) in rb.windows(2).enumerate() {
                    let (a, b) = bounds(&[s[0].p, s[1].p]);
                    let c = |v: f32, a: usize| (((v - o[a]) / G).floor() as i32).clamp(0, n as i32 - 1) as usize;
                    for q in c(a[1] - half, 1)..=c(b[1] + half, 1) {
                        for p in c(a[0] - half, 0)..=c(b[0] + half, 0) {
                            f.grid[q * n + p].push((id, j as u32));
                        }
                    }
                }
                let len = rb.last().unwrap().s;
                f.strips.push(Strip { id: (t.tx, t.tz, i), k: e.k, half, bridge: e.bridge(), tunnel: e.tunnel(), oneway: e.oneway(), link: e.link(), lanes: e.lane_count(), name: e.name, node: [e.a, e.b], rb, len });
            }
        }
        f
    }
    /// p를 덮는 길들: (번호, 가운데에서 떨어진 거리, 노면 높이, 구간, 끝의 둥근 자리인지)
    fn over(&self, w: &World, p: V2, out: &mut Vec<(u32, f32, f32, f32, bool)>) {
        out.clear();
        let c = [((p[0] - self.o[0]) / G) as i32, ((p[1] - self.o[1]) / G) as i32];
        if c[0] < 0 || c[1] < 0 || c[0] >= self.n as i32 || c[1] >= self.n as i32 { return }
        for (i, j) in &self.grid[c[1] as usize * self.n + c[0] as usize] {
            let s = &self.strips[*i as usize];
            let (a, b) = (&s.rb[*j as usize], &s.rb[*j as usize + 1]);
            let (q, t) = closest(a.p, b.p, p);
            let d = len(sub(q, p));
            let half = lerp(a.half, b.half, t);
            if d > half { continue }
            let cap = (t <= 0.0 && *j == 0 || t >= 1.0 && *j as usize + 2 == s.rb.len()) && dot(sub(p, q), norm(sub(b.p, a.p))).abs() > 0.05;
            let y = level(w, a, b, t, p);
            let u = lerp(a.s, b.s, t);
            match out.iter_mut().find(|q| q.0 == *i) {
                Some(q) => if d < q.1 { *q = (*i, d, y, u, cap) },
                None => out.push((*i, d, y, u, cap)),
            }
        }
    }
}

/// 두 갈비 사이 t, 자리 p에서의 노면 높이.
fn level(w: &World, a: &Rib, b: &Rib, t: f32, p: V2) -> f32 {
    if a.on_ground && b.on_ground { return w.height(p[0], p[1]) + ROAD_LIFT }
    let x = dot(sub(p, add(a.p, mul(sub(b.p, a.p), t))), right(norm(sub(b.p, a.p))));
    let k = (x > 0.0) as usize;
    let y = lerp(a.y, b.y, t);
    y + (lerp(a.side[k], b.side[k], t) - y) * (x.abs() / lerp(a.half, b.half, t).max(0.5)).min(1.0)
}
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = Arc::new(World::load(std::path::Path::new("assets/world")).unwrap());
    let r = if a.len() == 4 { [a[0], a[1], a[2], a[3]] } else { [-36, 36, -38, 22] };
    let mesh = std::env::var("MESH").map_or(true, |v| v != "0");
    let hits = Mutex::new(Vec::<Hit>::new());
    let km = Mutex::new([0.0f64; 8]);
    let next = AtomicI32::new(r[2]);
    // 마디마다 달린 길: 온 도시
    let mut deg: HashMap<u32, u32> = HashMap::new();
    for tz in w.meta.tz0..w.meta.tz1 { for tx in w.meta.tx0..w.meta.tx1 { if tx >= r[0] - 2 && tx <= r[1] + 2 && tz >= r[2] - 2 && tz <= r[3] + 2 && let Some(t) = w.tile(tx, tz) {
        for e in t.edges.iter().filter(|e| e.k <= 7 && !e.low()) { *deg.entry(e.a).or_default() += 1; *deg.entry(e.b).or_default() += 1; }
    } } }
    let deg = &deg;
    let th = std::env::var("TH").map_or(4, |v| v.parse().unwrap());
    std::thread::scope(|s| {
        for _ in 0..th {
            s.spawn(|| loop {
                let tz = next.fetch_add(1, Relaxed);
                if tz >= r[3] { break }
                let mut have: HashMap<(i32, i32), Arc<TileData>> = HashMap::new();
                for tx in r[0]..r[1] {
                    have.retain(|k, _| k.0 >= tx - 1);
                    for i in -1..=1 { for j in -1..=1 {
                        let k = (tx + i, tz + j);
                        if !have.contains_key(&k) && let Some(t) = w.tile(k.0, k.1) { have.insert(k, Arc::new(t)); }
                    } }
                    if !have.contains_key(&(tx, tz)) { continue }
                    let ts: Vec<_> = have.iter().filter(|(k, _)| (k.0 - tx).abs() <= 1 && (k.1 - tz).abs() <= 1).map(|q| q.1.clone()).collect();
                    let mut out = vec![];
                    let mut l = [0.0f64; 8];
                    tile(&w, &ts, tx, tz, mesh, deg, &mut out, &mut l);
                    // 같은 자리의 같은 문제는 하나로 모은다
                    let mut one: HashMap<(&str, String, i32, i32), Hit> = HashMap::new();
                    for h in out {
                        let k = (h.what, h.sub.clone(), (h.at[0] / 25.0).floor() as i32, (h.at[2] / 25.0).floor() as i32);
                        match one.get_mut(&k) {
                            Some(q) => { let n = q.n + 1; if h.dy.abs() > q.dy.abs() { *q = h } q.n = n }
                            None => { one.insert(k, h); }
                        }
                    }
                    hits.lock().unwrap().extend(one.into_values());
                    let mut k = km.lock().unwrap();
                    for i in 0..8 { k[i] += l[i] }
                }
            });
        }
    });
    let km = km.into_inner().unwrap();
    println!("길이 km: 큰길(0~3) {:.0}, 길(4~5) {:.0}, 골목(6~7) {:.0}", km[..4].iter().sum::<f64>() / 1e3, (km[4] + km[5]) / 1e3, (km[6] + km[7]) / 1e3);
    let hits = hits.into_inner().unwrap();
    // 25 m 안에 모인 것은 한 곳으로 센다
    let mut by: std::collections::BTreeMap<&str, Vec<&Hit>> = Default::default();
    for h in &hits { by.entry(h.what).or_default().push(h) }
    let mut file = String::new();
    for (k, v) in &by {
        let mut cells: HashMap<(i32, i32), &Hit> = HashMap::new();
        for h in v {
            let c = cells.entry(((h.at[0] / 25.0).floor() as i32, (h.at[2] / 25.0).floor() as i32)).or_insert(h);
            if h.dy.abs() > c.dy.abs() { *c = h }
        }
        let mut c: Vec<_> = cells.into_values().collect();
        c.sort_by(|a, b| (a.k, -a.dy.abs()).partial_cmp(&(b.k, -b.dy.abs())).unwrap());
        let big = c.iter().filter(|h| h.k <= 3).count();
        let mid = c.iter().filter(|h| h.k == 4 || h.k == 5).count();
        println!("{k}: 표본 {} · 곳 {} (큰길 {big}, 길 {mid}, 골목 {})", v.iter().map(|h| h.n).sum::<usize>(), c.len(), c.len() - big - mid);
        let mut sub: HashMap<&str, usize> = HashMap::new();
        for h in &c { *sub.entry(&h.sub).or_default() += 1 }
        let mut sub: Vec<_> = sub.into_iter().collect();
        sub.sort_by_key(|q| std::cmp::Reverse(q.1));
        println!("    {}", sub.iter().take(18).map(|q| format!("{} {}", q.0, q.1)).collect::<Vec<_>>().join(" · "));
        for h in &c { file += &format!("{k}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\tk{}\t{}\n", h.sub, h.at[0], h.at[1], h.at[2], h.dy, h.k, h.name) }
    }
    if let Ok(p) = std::env::var("OUT") { std::fs::write(p, file).unwrap() }
}

#[allow(clippy::too_many_arguments)]
fn tile(w: &World, ts: &[Arc<TileData>], tx: i32, tz: i32, mesh: bool, deg: &HashMap<u32, u32>, out: &mut Vec<Hit>, km: &mut [f64; 8]) {
    let f = Field::new(w, ts, tx, tz);
    let me = ts.iter().find(|t| t.tx == tx && t.tz == tz).unwrap();
    let mut ov = vec![];
    let mine = |s: &Strip| s.id.0 == tx && s.id.1 == tz;
    let hit = |out: &mut Vec<Hit>, what, sub: String, p: V2, y: f32, dy: f32, s: &Strip| out.push(Hit { n: 1, what, sub, at: [p[0], y, p[1]], dy, k: s.k, name: w.name(s.name).into() });
    for (si, s) in f.strips.iter().enumerate().filter(|q| mine(q.1)) {
        km[s.k as usize] += s.len as f64;
        // 급한 꺾임: 도로 가운데에서 꺾이는 각도 (끝 마디 말고)
        for q in s.rb.windows(3) {
            let (a, b) = (norm(sub(q[1].p, q[0].p)), norm(sub(q[2].p, q[1].p)));
            let ang = (a[0] * b[1] - a[1] * b[0]).atan2(dot(a, b)).to_degrees().abs();
            if ang > if s.k <= 3 { 9.0 } else { 14.0 } { hit(out, "꺾임", if ang > 60.0 { "60도 넘음" } else if ang > 30.0 { "30~60도" } else { "작은 꺾임" }.into(), q[1].p, q[1].y, ang, s) }
            // 오르내림이 갑자기 바뀌는 곳
            let g = |a: &Rib, b: &Rib| (b.y - a.y) / len(sub(b.p, a.p)).max(0.5);
            let dg = g(&q[1], &q[2]) - g(&q[0], &q[1]);
            if s.k <= 6 && dg.abs() > 0.07 { hit(out, "울컥", if dg > 0.0 { "움푹" } else { "볼록" }.into(), q[1].p, q[1].y, dg, s) }
        }
        // 끊긴 끝
        for end in 0..2 {
            if deg.get(&s.node[end]).copied().unwrap_or(0) != 1 { continue }
            let r = if end == 0 { &s.rb[0] } else { s.rb.last().unwrap() };
            f.over(w, r.p, &mut ov);
            let near = ov.iter().any(|q| q.0 != si as u32);
            if s.k <= 4 || near { hit(out, "끊긴 끝", if near { "다른 길에 닿았는데 이어지지 않음" } else { "큰길이 허공에서 끝남" }.into(), r.p, r.y, 1.0, s) }
        }
        // 이어지는 두 길의 폭 차이
        let mut u = 0.0;
        let mut j = 0;
        while u < s.len {
            while j + 2 < s.rb.len() && s.rb[j + 1].s < u { j += 1 }
            let (a, b) = (&s.rb[j], &s.rb[j + 1]);
            let t = ((u - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            let (c, n) = ([lerp(a.p[0], b.p[0], t), lerp(a.p[1], b.p[1], t)], norm(right(norm(sub(b.p, a.p)))));
            let ground = a.on_ground && b.on_ground;
            let half = lerp(a.half, b.half, t);
            let m = (half * 2.0 / 1.5).ceil().max(2.0) as i32;
            for i in 0..=m {
                let x = (i as f32 / m as f32 * 2.0 - 1.0) * (half - 0.25);
                let p = add(c, mul(n, x));
                let y = level(w, a, b, t, p);
                // 땅이 노면 위로 솟음
                if !ground && !s.tunnel && (a.vf | b.vf) & 2 == 0 {
                    let g = w.height(p[0], p[1]);
                    if g > y + 0.02 { hit(out, "솟은 땅", if g > y + 0.4 { "40 cm 넘게" } else { "조금" }.into(), p, y, g - y, s) }
                }
                f.over(w, p, &mut ov);
                let Some(own) = ov.iter().find(|q| q.0 == si as u32).copied() else { continue };
                for q in ov.iter().filter(|q| q.0 != si as u32) {
                    let o = &f.strips[q.0 as usize];
                    if mine(o) && (q.0 as usize) < si && !q.4 && !own.4 { continue }
                    let dy = q.2 - own.2;
                    let joined = o.node.iter().any(|n| s.node.contains(n));
                    let ad = dy.abs();
                    let at = if joined { "갈림목" } else { "따로 가는 길" };
                    if ad > 0.06 && ad <= 0.30 { hit(out, "겹침: 낮은 턱", at.into(), p, y, dy, s) }
                    else if ad > 0.30 && ad <= 2.0 { hit(out, "겹침: 턱", at.into(), p, y, dy, s) }
                    else if ad > 2.0 && ad < 4.6 && !(s.tunnel || o.tunnel) { hit(out, "겹침: 파고듦", at.into(), p, y, dy, s) }
                }
            }
            u += 2.0;
        }
        // 나란히 겹친 길: 다른 길의 가운데가 이 길 안에 길게 들어 있다
        let mut run: HashMap<u32, f32> = HashMap::new();
        for r in s.rb.windows(2) {
            let (p, d) = (r[0].p, norm(sub(r[1].p, r[0].p)));
            for x in [-r[0].half * 0.9, r[0].half * 0.9] {
                let q = add(p, mul(right(d), x));
                f.over(w, q, &mut ov);
                for o in ov.iter().filter(|q| q.0 != si as u32 && !q.4 && (q.2 - r[0].y).abs() < 1.0) {
                    let e = &f.strips[o.0 as usize];
                    let j = e.rb.partition_point(|q| q.s < o.3).clamp(1, e.rb.len() - 1);
                    let d2 = norm(sub(e.rb[j].p, e.rb[j - 1].p));
                    if dot(d, d2).abs() > 0.96 && o.1 < e.rb[j].half - 0.8 { *run.entry(o.0).or_default() += r[1].s - r[0].s; if run[&o.0] > 14.0 && s.k <= 5 && e.k <= 5 { hit(out, "나란히 겹침", if e.link || s.link { "진출입로" } else if s.oneway && e.oneway { "상·하행" } else { "그 밖" }.into(), q, r[0].y, e.rb[j].half - o.1, s) } }
                }
            }
        }
    }
    if !mesh { return }
    // 그리는 것 모두: 차가 지나는 부피 안에 있는 조각
    let detail = std::env::var("FINE").is_ok();
    let o = me.origin();
    let c = city::build(w, me, true);
    let rd = roads::build(w, me, 0);
    let p = props::build(w, me, true);
    let mut look = |name: &str, q: V3, out: &mut Vec<Hit>, ov: &mut Vec<(u32, f32, f32, f32, bool)>, low: f32, high: f32, gap: f32| {
        let v = [q[0] + o[0], q[2] + o[1]];
        f.over(w, v, ov);
        for h in ov.iter() {
            let s = &f.strips[h.0 as usize];
            let j = s.rb.partition_point(|q| q.s < h.3).clamp(1, s.rb.len() - 1);
            let half = s.rb[j].half.min(s.rb[j - 1].half);
            if h.4 || h.1 > half - gap { continue }
            // 길을 반으로 가르는 울타리와 경계봉은 제자리다
            if h.1 < 0.45 && s.k <= 5 && !s.oneway && matches!(name, "post" | "fence" | "거리 시설") { continue }
            if q[1] > h.2 + low && q[1] < h.2 + high {
                let name = if detail && matches!(name, "벽" | "간판" | "거리 시설" | "글자") {
                    let p = [q[0], q[2]];
                    let b = me.buildings.iter().map(|b| (if inside(&b.pts, p) { 0.0 } else { (0..b.pts.len()).map(|i| len(sub(closest(b.pts[i], b.pts[(i + 1) % b.pts.len()], p).0, p))).fold(9.0, f32::min) }, b)).min_by(|a, b| a.0.total_cmp(&b.0));
                    let hi = if q[1] > h.2 + 2.3 { "높이" } else if q[1] > h.2 + 0.6 { "가운데" } else { "바닥" };
                    b.map_or(name.to_string(), |(d, b)| if d > 2.5 { format!("{name} 집에서 멂 {hi}") } else { format!("{name} 종류{}{} {} {hi}", b.kind, if b.hero { "*" } else { "" }, if d == 0.0 { "안" } else if d < 0.5 { "겉" } else { "밖" }) })
                } else { name.to_string() };
                out.push(Hit { n: 1, what: "차도 안 물체", sub: name, at: [v[0], q[1], v[1]], dy: half - h.1, k: s.k, name: w.name(s.name).into() }); return
            }
        }
    };
    let conc = |col: &[f32; 4]| (col[0] * 16.0).round() as u8 == M_CONC;
    for (name, m) in [("벽", &c.walls), ("가게 유리", &c.bays), ("간판", &c.signs), ("글자", &c.letters), ("거리 시설", &p.solid), ("전각", &p.mono), ("표지", &p.signs), ("난간·교각", &rd.road)] {
        for t in m.idx.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| m.pos[t[i] as usize]);
            let own = name == "난간·교각";
            if own && !conc(&m.col[t[0] as usize]) { continue }
            let id = (m.col[t[0] as usize][2] * 32.0).round() as i32;
            let label = if own { format!("{name}{id}") } else { name.into() };
            let mut stack = vec![(v, 0)];
            while let Some((v, d)) = stack.pop() {
                let l = [0, 1, 2].map(|i| len3(sub3(v[(i + 1) % 3], v[i])));
                let c = [0, 1, 2].map(|a| (v[0][a] + v[1][a] + v[2][a]) / 3.0);
                // 길에서 먼 조각은 쪼개지 않는다
                let r = l[0].max(l[1]).max(l[2]);
                let cell = [((c[0] + 96.0) / G) as i32, ((c[2] + 96.0) / G) as i32];
                let k = (r / G).ceil() as i32;
                let empty = (cell[1] - k..=cell[1] + k).all(|j| (cell[0] - k..=cell[0] + k).all(|i| i < 0 || j < 0 || i >= f.n as i32 || j >= f.n as i32 || f.grid[j as usize * f.n + i as usize].is_empty()));
                if empty { continue }
                if r > 1.2 && d < 9 {
                    let i = if l[0] >= l[1] && l[0] >= l[2] { 0 } else if l[1] >= l[2] { 1 } else { 2 };
                    let m = [0, 1, 2].map(|a| (v[i][a] + v[(i + 1) % 3][a]) * 0.5);
                    stack.push(([v[i], m, v[(i + 2) % 3]], d + 1));
                    stack.push(([m, v[(i + 1) % 3], v[(i + 2) % 3]], d + 1));
                    continue;
                }
                look(&label, c, out, &mut ov, if own { 0.14 } else { 0.22 }, 3.7, 0.45);
            }
        }
    }
    for i in &p.inst {
        let n = (i.id as usize).checked_sub(props::TREES as usize).map_or("나무", |k| props::THINGS[k].0);
        look(n, [i.at[0], i.at[1] + 0.3, i.at[2]], out, &mut ov, -1.0, 3.5, if n.starts_with("pole") { 0.36 } else { 0.25 });
    }
    for q in &p.masts { look("기둥", [q[0], q[1] + 0.3, q[2]], out, &mut ov, -1.0, 3.5, 0.25) }
    for q in &c.items { look("가게 물건", [q.at[0], q.at[1] + 0.3, q.at[2]], out, &mut ov, -1.0, 3.5, 0.25) }
    for q in &p.cars { look("세운 차", [q.at[0], q.at[1] + 0.3, q.at[2]], out, &mut ov, -1.0, 3.5, 1.8) }
    // 랜드마크 덩이의 바닥 둘레
    let oo = add(o, [TILE * 0.5, TILE * 0.5]);
    for m in &w.monuments { for (pts, y0, y1) in &m.blocks {
        if *y1 < 0.3 || *y0 > 3.0 { continue }
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            if len(sub(a, oo)) > TILE * 1.2 { break }
            let n = (len(sub(b, a)) / 1.0).ceil() as i32;
            for k in 0..n { let q = add(a, mul(sub(b, a), k as f32 / n as f32)); let v = sub(q, o); if v[0] >= 0.0 && v[1] >= 0.0 && v[0] < TILE && v[1] < TILE { let y = w.height(q[0], q[1]) + 0.5; look("랜드마크", [v[0], y, v[1]], out, &mut ov, -1.0, 3.5, 0.25) } }
        }
    } }
}
fn len3(a: V3) -> f32 { dot3(a, a).sqrt() }
