//! 실제 자리에 세우는 거리 시설: 지하철 출입구, 버스 정류장, 신호등과 표지판, 보도 위의 자잘한 것들.
//! 모형은 tools/15_street.py가 만든다: +x = 길 진행 방향, +z = 그 오른쪽(보도 안쪽).
use crate::{data::*, props::*, roads::*, signs, util::*};

/// 지도에 적힌 자리 (월드 좌표).
#[derive(Clone, Debug)]
pub struct Place {
    pub exit: bool,
    pub at: V2,
    pub name: String,
    /// 출구 번호. 정류장이면 가운데 차로일 때 "c"
    pub no: String,
    pub lines: String,
}
#[derive(Clone, Debug)]
pub struct Exit {
    pub p: V2,
    pub d: V2,
    pub roof: bool,
    /// 계단이 들어갈 자리가 있어 땅을 뚫었는지. 아니면 번호 기둥만 선다
    pub hole: bool,
    pub place: Place,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Pole,
    Small,
    Large,
    Median,
}
#[derive(Clone, Debug)]
pub struct Stop {
    pub p: V2,
    pub d: V2,
    pub form: Form,
    pub name: String,
}
/// 계단 구멍의 반길이와 반폭.
pub const HOLE: V2 = [3.2, 1.45];

/// 길의 한 지점: 중심선 위의 점, 방향, 도로 번호.
fn near_edge(t: &TileData, p: V2, max: f32, pick: impl Fn(&Edge) -> bool) -> Option<(V2, V2, usize)> {
    let mut best: Option<(f32, V2, V2, usize)> = None;
    for (i, e) in t.edges.iter().enumerate().filter(|(_, e)| pick(e)) {
        for s in e.pts.windows(2) {
            let (a, b) = ([s[0][0], s[0][2]], [s[1][0], s[1][2]]);
            let (c, _) = closest(a, b, p);
            let k = len(sub(p, c));
            if k < best.map_or(max, |b| b.0) && len(sub(b, a)) > 0.05 {
                best = Some((k, c, norm(sub(b, a)), i));
            }
        }
    }
    best.map(|(_, c, d, i)| (c, d, i))
}
fn cover(t: &TileData, p: V2) -> u8 {
    if p[0] > 0.0 && p[1] > 0.0 && p[0] < TILE && p[1] < TILE { t.cover_at(p[0], p[1]) } else { 255 }
}
fn walled(t: &TileData, p: V2) -> bool {
    t.buildings.iter().any(|b| b.lift < 2.5 && b.kind != 12 && inside(&b.pts, p))
}
fn open(t: &TileData, p: V2) -> bool {
    cover(t, p) & 32 == 0 && cover(t, p) != 255 && !walled(t, p)
}
/// 모형 좌표 (x, z)를 타일 좌표로.
pub fn local(p: V2, d: V2, x: f32, z: f32) -> V2 {
    add(p, add(mul(d, x), mul(right(d), z)))
}
fn clear_box(t: &TileData, p: V2, d: V2, x: [f32; 2], z: [f32; 2]) -> bool {
    (0..5).all(|i| (0..3).all(|j| open(t, local(p, d, lerp(x[0], x[1], i as f32 / 4.0), lerp(z[0], z[1], j as f32 / 2.0)))))
}
fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)) >> 7
}

/// 출입구와 정류장의 자리를 정한다. 출입구 지붕이 건물로 적힌 곳은 그 자리와 방향을 그대로 쓴다.
pub fn locate(w: &World, t: &mut TileData) {
    let Some(list) = w.places.get(&(t.tx, t.tz)) else {
        t.points.retain(|p| p.t != 1);
        return;
    };
    let o = t.origin();
    for q in list.iter().filter(|q| q.exit) {
        let p = sub(q.at, o);
        let house = t.buildings.iter().position(|b| {
            b.height < 9.0 && !b.hero && area(&b.pts).abs() < 170.0 && (inside(&b.pts, p) || (0..b.pts.len()).any(|i| len(sub(closest(b.pts[i], b.pts[(i + 1) % b.pts.len()], p).0, p)) < 3.0)) && {
                let (_, _, hx, hz) = obb(&b.pts);
                hz < 3.6 && hx > 2.0
            }
        });
        let mut put = None;
        if let Some(i) = house {
            let (c, d, _, _) = obb(&t.buildings[i].pts);
            t.buildings.remove(i);
            // 지도의 점은 계단 어귀에 찍혀 있다
            let d = if dot(sub(p, c), d) > 0.3 { mul(d, -1.0) } else { d };
            put = Some((c, d, true));
        } else if let Some((_, d, _)) = near_edge(t, p, 48.0, |e| (1..=6).contains(&e.k) && !e.tunnel()) {
            'find: for off in [0.0f32, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.5, -4.5] {
                for d in [d, mul(d, -1.0)] {
                    for x in [3.4f32, 1.2, 0.0] {
                        let c = local(p, d, x, off);
                        if clear_box(t, c, d, [-4.4, 3.9], [-2.2, 2.2]) && [c, local(c, d, -3.6, 0.0)].iter().all(|k| k[0] > 6.0 && k[1] > 6.0 && k[0] < TILE - 6.0 && k[1] < TILE - 6.0) {
                            let bare = ["광화문", "종각", "시청", "경복궁", "안국"].contains(&q.name.as_str());
                            put = Some((c, d, !bare && hash(&format!("{}{}", q.name, q.no)) % 5 < 3));
                            break 'find;
                        }
                    }
                }
            }
        }
        match put {
            Some((p, d, roof)) if !t.exits.iter().any(|e: &Exit| e.hole && len(sub(e.p, p)) < 7.5) => t.exits.push(Exit { p, d, roof, hole: true, place: q.clone() }),
            _ if open(t, p) => t.exits.push(Exit { p, d: [1.0, 0.0], roof: false, hole: false, place: q.clone() }),
            _ => {}
        }
    }
    for q in list.iter().filter(|q| !q.exit) {
        let p = sub(q.at, o);
        if let Some(s) = place_stop(t, p, q) {
            t.stops.push(s);
        }
    }
    t.points.retain(|p| p.t != 1);
    for s in &t.stops {
        let c = local(s.p, s.d, 0.0, 0.35);
        t.points.push(Point { t: 1, x: c[0], z: c[1], ang: s.d[1].atan2(s.d[0]), par: 0 });
    }
}
fn place_stop(t: &TileData, p: V2, q: &Place) -> Option<Stop> {
    let (c, d, i) = near_edge(t, p, 30.0, |e| (1..=6).contains(&e.k) && !e.tunnel() && !e.bridge())?;
    let e = &t.edges[i];
    let stop = |p: V2, d: V2, form: Form| Some(Stop { p, d, form, name: q.name.clone() });
    if q.no == "c" {
        // 가운데 섬 보도를 찾는다: 양옆이 찻길이고 폭이 6 m를 넘지 않는 띠
        let n = right(d);
        for along in [0.0f32, 8.0, -8.0, 16.0, -16.0, 24.0, -24.0] {
            let b = add(p, mul(d, along));
            let road: Vec<bool> = (-32..=32).map(|k| cover(t, add(b, mul(n, k as f32 * 0.5))) & 160 == 32).collect();
            let mut best: Option<(f32, f32)> = None;
            let mut k = 1;
            while k < 64 {
                if !road[k] && road[k - 1] {
                    let s = k;
                    while k < 64 && !road[k] {
                        k += 1;
                    }
                    let mid = ((s + k - 1) as f32 * 0.5 - 32.0) * 0.5;
                    if road[k] && (k - s) as f32 * 0.5 < 6.0 && best.is_none_or(|b| mid.abs() < b.0.abs()) {
                        best = Some((mid, 0.0));
                    }
                }
                k += 1;
            }
            if let Some((mid, _)) = best {
                let m = add(b, mul(n, mid));
                if (-3..=3).all(|k| cover(t, add(m, mul(d, k as f32 * 3.4))) & 32 == 0 && cover(t, add(m, mul(d, k as f32 * 3.4))) != 255) {
                    let d = if dot(sub(p, m), n) > 0.0 { mul(d, -1.0) } else { d };
                    let o = local(m, d, 0.0, -0.55);
                    return if t.stops.iter().any(|s| s.form == Form::Median && len(sub(s.p, o)) < 22.0) { None } else { stop(o, d, Form::Median) };
                }
            }
        }
        return None;
    }
    let mut d = d;
    if dot(sub(p, c), right(d)) < 0.0 && !e.oneway() {
        d = mul(d, -1.0);
    }
    let n = right(d);
    let half = e.width * 0.5;
    let mut kerb = half;
    while cover(t, add(c, mul(n, kerb + 0.7))) & 32 != 0 {
        kerb += 0.5;
        if kerb > half + 14.0 {
            return None;
        }
    }
    for s in [0.0f32, -9.0, 9.0, -18.0] {
        let o = add(add(c, mul(d, s)), mul(n, kerb + 0.75));
        if !open(t, o) || t.stops.iter().any(|q| len(sub(q.p, o)) < 8.5) || t.exits.iter().any(|x| len(sub(x.p, o)) < if x.hole { 7.5 } else { 2.0 }) {
            continue;
        }
        let roomy = e.k <= 4 || e.k == 5 && hash(&q.name) % 10 < 7;
        for (form, h) in [(Form::Large, 3.3), (Form::Small, 2.4)] {
            if roomy && clear_box(t, o, d, [-h, h], [0.0, 1.5]) {
                return stop(o, d, form);
            }
        }
        return stop(o, d, Form::Pole);
    }
    None
}

/// 보는 사람을 향한 면. out은 면이 바라보는 쪽.
fn face(p: V2, y: f32, out: V2) -> signs::Face {
    signs::Face { at: [p[0], y, p[1]], right: [out[1], -out[0]], out }
}
fn ink(bg: [u8; 3], ink: u8) -> signs::Ink {
    signs::Ink { bg, ink, font: 0, glow: signs::DARK, seed: 0.5 }
}
const WHITE: u8 = 0;
const BLACK: u8 = 1;
const YELLOW: u8 = 5;
fn line_color(c: char) -> [u8; 3] {
    match c {
        '1' => [0, 82, 164],
        '2' => [0, 168, 77],
        '3' => [239, 124, 28],
        '4' => [0, 165, 222],
        '5' => [153, 108, 172],
        '6' => [205, 124, 47],
        '7' => [116, 127, 0],
        '8' => [230, 24, 108],
        _ => [189, 176, 146],
    }
}

/// 자리가 정해진 것들: 출입구, 정류장, 신호등, 건널목, 표지판.
pub fn fixed(c: &Ctx, m: &mut PropMesh) {
    crate::hero::scene(c, m);
    let g = &c.w.glyphs;
    for e in &c.t.exits {
        let q = &e.place;
        let sign = if e.hole { local(e.p, e.d, -4.0, -1.95) } else { e.p };
        let mouth = local(e.p, e.d, -HOLE[0], 0.0);
        let y = c.y(mouth) + WALK_LIFT;
        if e.hole {
            m.put(if e.roof { "exit_r" } else { "exit" }, [e.p[0], y, e.p[1]], e.d);
            for x in [-3.5f32, -1.2, 1.2, 3.4] {
                c.take(local(e.p, e.d, x, 0.0), 2.3);
            }
            if e.roof {
                let f = face(local(e.p, e.d, -3.62, 0.0), y + 2.77, mul(e.d, -1.0));
                signs::letters(&mut m.letters, g, f, 0.20, &format!("{}역 {}", q.name, q.no), ink([0; 3], WHITE), 0.0, 1);
            }
        }
        if !open(c.t, sign) {
            continue;
        }
        let y = c.y(sign) + WALK_LIFT;
        let d = if e.hole { e.d } else { [1.0, 0.0] };
        m.put("exit_sign", [sign[0], y, sign[1]], d);
        c.take(sign, 1.0);
        for a in [150.0f32, 270.0, 30.0] {
            let (s, k) = a.to_radians().sin_cos();
            let out = norm(add(mul(d, k), mul(right(d), -s)));
            let f = |h: f32, o: f32| face(add(sign, mul(out, 0.105 + o)), y + h, out);
            let big = if q.no.len() > 2 { 0.17 } else { 0.27 };
            signs::letters(&mut m.letters, g, f(2.80, 0.0), big, &q.no, ink([0; 3], YELLOW), 0.0, 1);
            signs::letters(&mut m.letters, g, f(2.595, 0.0), 0.066, "번 출구", ink([0; 3], WHITE), 0.0, 1);
            signs::letters(&mut m.letters, g, f(3.30, 0.0), 0.115, "지하철", ink([0; 3], BLACK), 0.0, 1);
            let n = q.lines.chars().count();
            for (i, l) in q.lines.chars().enumerate() {
                let r = [out[1], -out[0]];
                let k = add(add(sign, mul(out, 0.152)), mul(r, (i as f32 - (n as f32 - 1.0) * 0.5) * 0.15));
                signs::plate(&mut m.signs, g, signs::Face { at: [k[0], y + 3.13, k[1]], right: r, out }, 0.13, 0.13, 0.006, 0.12, &l.to_string(), ink(line_color(l), WHITE));
            }
            let n = q.name.chars().count().max(1) as f32;
            let em = (1.12 / n / 1.12).min(0.20);
            for (i, ch) in q.name.chars().enumerate() {
                signs::letters(&mut m.letters, g, f(2.46 - (i as f32 + 0.5) * em * 1.12, 0.0), em, &ch.to_string(), ink([0; 3], WHITE), 0.0, 1);
            }
        }
    }
    for s in &c.t.stops {
        let n = right(s.d);
        let front = mul(n, -1.0);
        let y = c.y(s.p) + if s.form == Form::Median { 0.03 } else { WALK_LIFT };
        let at = [s.p[0], y, s.p[1]];
        let (id, h) = match s.form {
            Form::Pole => ("", 0.0),
            Form::Small => ("shelter_s", 1.8),
            Form::Large => ("shelter_l", 2.7),
            Form::Median => ("shelter_c", 7.0),
        };
        if !id.is_empty() {
            m.put(id, at, s.d);
            for x in [-h, -h * 0.4, h * 0.4, h] {
                c.take(local(s.p, s.d, x, 0.6), 1.7);
            }
            signs::letters(&mut m.letters, g, face(local(s.p, s.d, 0.0, -0.40), y + 2.855, front), if h > 6.0 { 0.17 } else { 0.115 }, &s.name, ink([0; 3], WHITE), 0.0, 1);
        }
        let pole = local(s.p, s.d, if id.is_empty() { 0.0 } else { h + 0.9 }, 0.1);
        if s.form != Form::Median && open(c.t, pole) {
            let y = c.y(pole) + WALK_LIFT;
            // 표지는 달려오는 차를 마주 본다
            m.put("stop_pole", [pole[0], y, pole[1]], n);
            c.take(pole, 1.0);
            for out in [s.d, mul(s.d, -1.0)] {
                signs::letters(&mut m.letters, g, face(add(pole, mul(out, -0.022)), y + 2.27, out), 0.085f32.min(0.44 / g.width(&s.name, 0).max(0.5)), &s.name, ink([0; 3], WHITE), 0.0, 1);
            }
        }
    }
    for p in c.t.points.iter().filter(|p| p.t == 3) {
        zebra(c, m, p);
    }
    for (i, e) in c.t.edges.iter().enumerate() {
        if (1..=5).contains(&e.k) && e.width > 5.2 {
            boards(c, m, i, e);
        }
    }
}
/// 건널목 양 끝: 볼라드와 노란 점자블록, 큰길에는 그늘막.
fn zebra(c: &Ctx, m: &mut PropMesh, p: &Point) {
    let d = [p.ang.cos(), p.ang.sin()];
    let n = right(d);
    let half = p.par as f32 * 0.5;
    if half < 3.0 {
        return;
    }
    for s in [-1.0f32, 1.0] {
        let k = add([p.x, p.z], mul(n, s * (half + 0.55)));
        if !open(c.t, k) || cover(c.t, k) & 31 != 9 {
            continue;
        }
        let at = |x: f32, o: f32| add(k, add(mul(d, x), mul(n, s * o)));
        let y = c.y(k) + WALK_LIFT;
        m.solid.block([k[0], y + 0.004, k[1]], d, 2.1, 0.30, 0.008, [0.60, 0.40, 0.07, 0.0]);
        for x in [-2.75f32, 2.75] {
            let q = at(x, 0.1);
            if open(c.t, q) && c.free(q, 0.8) {
                m.put(if half > 7.0 { "bollard_g" } else { "bollard" }, [q[0], c.y(q) + WALK_LIFT, q[1]], d);
                c.take(q, 0.5);
            }
        }
        let q = at(-3.6, 1.7);
        let h = (p.x * 13.0 + p.z * 7.0 + s * 31.0) as i32;
        if half > 7.0 && h.rem_euclid(5) < 2 && clear_box(c.t, q, d, [-1.6, 1.6], [-1.2, 1.6]) && c.free(q, 1.6) {
            m.put("shade_o", [q[0], c.y(q) + WALK_LIFT, q[1]], d);
            c.take(q, 1.2);
        }
    }
}
/// 교차로 앞 초록 방향 표지판. 실제로 그 교차로에서 갈라지는 길 이름을 적는다.
fn boards(c: &Ctx, m: &mut PropMesh, me: usize, e: &Edge) {
    let rb = ribbon(c.w, c.o, e, 8.0);
    if rb.len() < 2 {
        return;
    }
    let total = rb[rb.len() - 1].s;
    for end in [1usize, 0] {
        if !e.signal(end) || end == 0 && e.oneway() || total < 78.0 || e.k > 4 {
            continue;
        }
        let node = if end == 1 { e.b } else { e.a };
        let tip = |e: &Edge, first: bool| -> V2 {
            let v = &e.pts;
            let n = v.len();
            let (a, b) = if first { (v[0], v[1.min(n - 1)]) } else { (v[n - 1], v[n.saturating_sub(2)]) };
            norm([b[0] - a[0], b[2] - a[2]])
        };
        // 이 교차로로 들어가는 방향
        let go = mul(tip(e, end == 0), -1.0);
        let mut ways: [&str; 3] = [""; 3];
        for (i, q) in c.t.edges.iter().enumerate() {
            if i == me || q.k > 5 || q.k == 0 || !(q.a == node || q.b == node || (q.a >> 6) == (node >> 6) || (q.b >> 6) == (node >> 6)) {
                continue;
            }
            let v = tip(q, q.a == node || (q.a >> 6) == (node >> 6));
            let (f, s) = (dot(v, go), dot(v, right(go)));
            let k = if f > 0.75 { 1 } else if f < -0.6 { continue } else if s < 0.0 { 0 } else { 2 };
            let name = c.w.name(q.name);
            if !name.is_empty() && name.chars().count() <= 8 && ways[k].is_empty() {
                ways[k] = name;
            }
        }
        let rows: Vec<String> = [(1, "↑"), (0, "←"), (2, "→")].iter().filter(|(k, _)| !ways[*k].is_empty()).map(|(k, a)| if *k == 2 { format!("{} {a}", ways[*k]) } else { format!("{a} {}", ways[*k]) }).collect();
        if rows.len() < 2 {
            continue;
        }
        let s = if end == 1 { total - e.trim[1] - 42.0 } else { e.trim[0] + 42.0 };
        let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
        let (a, b) = (rb[i - 1], rb[i]);
        if (a.vf | b.vf) & 2 != 0 || !a.on_ground || !b.on_ground {
            continue;
        }
        let u = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
        let d = norm(sub(b.p, a.p));
        let d = if end == 1 { d } else { mul(d, -1.0) };
        let r = right(d);
        let post = add(add(a.p, mul(sub(b.p, a.p), u)), mul(r, e.width * 0.5 + 0.8));
        if !open(c.t, post) || !c.free(post, 1.0) {
            continue;
        }
        c.take(post, 1.0);
        let y = c.y(post);
        let grey = [0.05, 0.052, 0.056, 0.4];
        m.solid.tube([post[0], y - 0.3, post[1]], [post[0], y + 7.4, post[1]], 0.14, 0.10, 10, grey, true);
        let (bw, rh) = (3.7f32, 0.62f32);
        let h = rh * rows.len() as f32 + 0.16;
        let mid = add(post, mul(r, -(bw * 0.5 + 0.7)));
        for k in [-0.28f32, 0.28] {
            let q = add(post, mul(r, -bw - 0.4));
            m.solid.tube([post[0], y + 6.1 + k * h, post[1]], [q[0], y + 6.1 + k * h, q[1]], 0.045, 0.045, 6, grey, true);
        }
        let out = mul(d, -1.0);
        let f = |h: f32, o: f32| face(add(mid, mul(out, o)), y + 6.1 + h, out);
        let green = [0, 98, 60];
        signs::plate(&mut m.signs, &c.w.glyphs, f(0.0, 0.06), bw + 0.10, h + 0.10, 0.05, 0.1, " ", ink([236, 238, 236], WHITE));
        signs::plate(&mut m.signs, &c.w.glyphs, f(0.0, 0.112), bw, h, 0.004, 0.1, " ", ink(green, WHITE));
        for (i, t) in rows.iter().enumerate() {
            signs::letters(&mut m.letters, &c.w.glyphs, f((rows.len() as f32 * 0.5 - i as f32 - 0.5) * rh, 0.075), 0.40, t, ink([0; 3], WHITE), 0.0, 1);
        }
        // 뒷면
        let b = face(add(mid, mul(d, -0.055)), y + 6.1, d);
        signs::plate(&mut m.signs, &c.w.glyphs, b, bw + 0.10, h + 0.10, 0.004, 0.1, " ", ink([120, 124, 126], WHITE));
    }
}

/// 신호등과 도로 이름판.
pub fn signal_post(c: &Ctx, m: &mut PropMesh, e: &Edge, end: usize, q: V2, d: V2, y: f32) {
    let half = e.width * 0.5;
    let r = right(d);
    c.take(q, 1.0);
    let grey = [0.045, 0.046, 0.050, 0.4];
    m.solid.tube([q[0], y - 0.4, q[1]], [q[0], y + 6.7, q[1]], 0.14, 0.10, 10, grey, true);
    m.solid.tube([q[0], y, q[1]], [q[0], y + 0.05, q[1]], 0.24, 0.24, 10, grey, true);
    let reach = (if e.oneway() { half * 1.25 } else { half * 0.72 }).clamp(2.4, 9.5);
    let tip = add(q, mul(r, -reach));
    m.solid.tube([q[0], y + 6.05, q[1]], [tip[0], y + 6.45, tip[1]], 0.085, 0.05, 8, grey, true);
    let ph = signal_phase(if end == 1 { e.b } else { e.a });
    let ax = e.axis(end) as f32;
    let major = e.k <= 4;
    let heads: &[f32] = if reach > 6.0 { &[0.98, 0.45] } else { &[0.97] };
    for k in heads {
        let h = add(q, mul(r, -reach * k));
        let hy = y + 6.05 + 0.4 * k - 0.30;
        let (id, us): (&str, &[(i32, f32)]) = if major { ("sig4", &[(0, -0.54), (1, -0.18), (4, 0.18), (2, 0.54)]) } else { ("sig3", &[(0, -0.36), (1, 0.0), (2, 0.36)]) };
        // 모형의 앞(-z)이 달려오는 차를 본다: 오른쪽(+z)이 진행 방향이 되게 놓는다
        m.put(id, [h[0], hy, h[1]], [d[1], -d[0]]);
        for (i, u) in us {
            let k = [h[0] + r[0] * u - d[0] * 0.105, hy, h[1] + r[1] * u - d[1] * 0.105];
            if *i < 4 {
                disc(&mut m.glow, k, r, 0.135, [0.25 + 0.25 * *i as f32, ph, ax, 1.0]);
            } else {
                disc(&mut m.solid, k, r, 0.135, [0.012, 0.03, 0.02, 0.5]);
            }
        }
    }
    // 보행 신호: 이 길을 건너는 사람이 본다. 차가 멈춘 동안(다른 방향이 갈 때) 초록
    let ped = add(q, mul(r, -0.24));
    let py = y + 2.75;
    m.put("walksig", [ped[0], py, ped[1]], d);
    for (i, v) in [(1.0f32, 0.21f32), (3.0, -0.21)] {
        let k = add(ped, mul(r, -0.095));
        let w = |a: f32, b: f32| [k[0] - d[0] * a * 0.165, py + v + b * 0.165, k[1] - d[1] * a * 0.165];
        m.glow.quad([w(-1.0, -1.0), w(1.0, -1.0), w(1.0, 1.0), w(-1.0, 1.0)], [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]], [0.25 * i, ph, 1.0 - ax, 0.0]);
    }
    // 파란 도로 이름판
    let name = c.w.name(e.name);
    if !name.is_empty() && name.chars().count() <= 10 {
        let p = add(q, mul(d, 0.85));
        for out in [r, mul(r, -1.0)] {
            signs::plate(&mut m.signs, &c.w.glyphs, face(add(p, mul(out, 0.015)), y + 3.75, out), 1.35, 0.34, 0.01, 0.24, name, ink([16, 58, 140], WHITE));
        }
    }
}

/// 보도 위에 흩어진 것들. 찻길 쪽 띠에만 둔다.
pub fn loose(c: &Ctx, m: &mut PropMesh, rng: &mut Rng) {
    for e in &c.t.edges {
        if !(1..=6).contains(&e.k) || e.bridge() || e.tunnel() {
            continue;
        }
        let rb = ribbon(c.w, c.o, e, 6.0);
        if rb.len() < 2 {
            continue;
        }
        let total = rb[rb.len() - 1].s;
        let half = e.width * 0.5;
        let mut s = e.trim[0] + rng.range(3.0, 9.0);
        while s < total - e.trim[1] - 3.0 {
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            let u = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            let base = add(a.p, mul(sub(b.p, a.p), u));
            let dir = norm(sub(b.p, a.p));
            for side in [1.0f32, -1.0] {
                let d = mul(dir, side);
                let n = right(d);
                let r = rng.f();
                let gap = rng.f();
                if !a.on_ground || !b.on_ground {
                    continue;
                }
                if e.k == 6 {
                    // 골목: 벽에 붙여 세운 오토바이, 고깔, 쓰레기통
                    let q = add(base, mul(n, half - 0.05));
                    let id = match r { r if r < 0.10 => ["moto0", "moto1", "moto2", "moto3", "moto_plain"][(gap * 5.0) as usize], r if r < 0.13 => "cone", r if r < 0.15 => "bins", _ => continue };
                    if !walled(c.t, add(q, mul(n, 0.4))) && cover(c.t, q) != 255 && c.free(q, 1.1) && e.width > 4.6 {
                        c.take(q, 1.0);
                        m.put(id, [q[0], c.y(q) + ROAD_LIFT, q[1]], if gap < 0.5 { d } else { mul(d, -1.0) });
                    }
                    continue;
                }
                let q = add(base, mul(n, half + 1.0));
                let wide = open(c.t, add(q, mul(n, 2.2)));
                if !open(c.t, q) || cover(c.t, q) & 31 != 9 || !c.free(q, 1.9) || !c.inside(q) {
                    continue;
                }
                let busy = c.shops(q);
                let (id, off) = match r {
                    r if r < 0.07 => ("cabinet", 0.15),
                    r if r < 0.13 => ("cabinet_s", -0.1),
                    r if r < 0.17 => ("bins", 0.0),
                    r if r < 0.20 => ("hydrant", 0.0),
                    r if r < 0.25 => ("cctv", -0.15),
                    r if r < 0.31 && wide => (if e.k <= 4 { "bench_g" } else { "bench_w" }, 0.2),
                    r if r < 0.40 && wide && e.k <= 4 => ("planter", 0.1),
                    r if r < 0.44 && wide && busy && e.k <= 4 => ("kiosk", 0.7),
                    r if r < 0.455 && wide => ("phone", 0.2),
                    r if r < 0.55 && busy => (["moto0", "moto1", "moto2", "moto3", "moto_plain"][(gap * 5.0) as usize], 0.1),
                    r if r < 0.57 && wide && busy => ("stall", 0.8),
                    r if r < 0.60 => ("planter_r", 0.1),
                    _ => continue,
                };
                let q = add(q, mul(n, off));
                if off > 0.5 && !clear_box(c.t, q, d, [-1.6, 1.6], [-0.9, 1.2]) {
                    continue;
                }
                c.take(q, if off > 0.5 { 2.0 } else { 1.2 });
                m.put(id, [q[0], c.y(q) + WALK_LIFT, q[1]], if id.starts_with("moto") && gap > 0.5 { mul(d, -1.0) } else { d });
            }
            s += rng.range(8.0, 15.0);
        }
    }
    // 큰길 가운데의 시선 유도봉: 교차로 앞 노란 선 위
    for e in c.t.edges.iter().filter(|e| (2..=4).contains(&e.k) && !e.oneway() && e.width > 12.0 && !e.bridge() && !e.tunnel()) {
        let rb = ribbon(c.w, c.o, e, 6.0);
        let Some(last) = rb.last() else { continue };
        for end in [0usize, 1] {
            if !e.signal(end) || last.s < 60.0 {
                continue;
            }
            for k in 0..9 {
                let s = if end == 0 { e.trim[0] + 6.0 + k as f32 * 3.0 } else { last.s - e.trim[1] - 6.0 - k as f32 * 3.0 };
                let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
                let (a, b) = (rb[i - 1], rb[i]);
                let q = add(a.p, mul(sub(b.p, a.p), ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0)));
                if a.on_ground && c.inside(q) {
                    m.put("post", [q[0], c.y(q) + ROAD_LIFT, q[1]], [1.0, 0.0]);
                }
            }
        }
    }
}
/// 따릉이 대여소: 줄지어 선 거치대와 안내판.
pub fn bikes(c: &Ctx, m: &mut PropMesh, p: &Point) {
    let mut q = [p.x, p.z];
    let (d, n) = match near_edge(c.t, q, 26.0, |e| (1..=6).contains(&e.k)) {
        Some((k, d, _)) => {
            let d = if dot(sub(q, k), right(d)) < 0.0 { mul(d, -1.0) } else { d };
            (d, right(d))
        }
        None => ([p.ang.cos(), p.ang.sin()], right([p.ang.cos(), p.ang.sin()])),
    };
    for _ in 0..12 {
        if cover(c.t, q) & 32 == 0 {
            break;
        }
        q = add(q, mul(n, 0.6));
    }
    q = add(q, mul(n, 0.9));
    let mut rng = Rng::new((p.x * 91.0 + p.z * 37.0).abs() as u64);
    let count = 7 + rng.below(6) as i32;
    let mut any = false;
    for i in 0..count {
        let k = add(q, mul(d, (i as f32 - count as f32 * 0.5) * 0.62));
        if !open(c.t, k) || !open(c.t, add(k, mul(n, 0.9))) || !c.free(k, 0.5) {
            continue;
        }
        let y = c.y(k) + WALK_LIFT;
        any = true;
        if i % 2 == 0 {
            let a = add(k, mul(d, 0.31));
            m.put("dock", [a[0], y, a[1]], d);
        }
        if rng.chance(0.78) {
            let j = rng.range(-0.06, 0.06);
            let dir = norm(add(mul(n, -1.0), mul(d, j)));
            let b = add(k, mul(n, 0.35 + rng.range(-0.05, 0.08)));
            m.put("bike", [b[0], y, b[1]], dir);
        }
    }
    if any {
        for i in 0..=(count / 2) {
            c.take(add(q, mul(d, (i * 2 - count / 2) as f32 * 0.62)), 1.2);
        }
        let k = add(q, mul(d, count as f32 * 0.31 + 0.9));
        if open(c.t, k) {
            let y = c.y(k) + WALK_LIFT;
            m.put("bike_sign", [k[0], y, k[1]], d);
            for out in [n, mul(n, -1.0)] {
                signs::letters(&mut m.letters, &c.w.glyphs, face(add(k, mul(out, 0.06)), y + 1.87, out), 0.15, "따릉이", ink([0; 3], WHITE), 0.0, 1);
            }
        }
    }
}
