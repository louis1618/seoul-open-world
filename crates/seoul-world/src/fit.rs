//! 역 안의 꾸밈: 매단 안내판, 점자 유도선, 기둥의 노선도, 발매기, 물품함, 소화전, 도착 안내 화면.
//! 잠실새내역 대합실 사진(참고 사진 목록)을 보고 만든다.
use crate::{depot::*, metro::*, util::*};

/// 안내판 한 칸
pub enum Bit {
    /// 글 (글, 빛깔, 크기의 비)
    Text(String, [u8; 3], f32),
    /// 동그라미 안의 글
    Dot(String, [u8; 3], [u8; 3]),
    /// 화살표: 0 위 1 아래 2 왼쪽 3 오른쪽 (보는 사람 기준)
    Arrow(u8),
    Gap(f32),
}
pub const WHITE: [u8; 3] = [245, 245, 245];
pub const GOLD: [u8; 3] = [250, 205, 60];
fn wide(t: &str) -> f32 {
    t.chars().map(|c| if c == ' ' { 0.3 } else if c as u32 > 0x1100 { 0.88 } else if c.is_ascii_uppercase() { 0.68 } else { 0.57 }).sum()
}
pub fn text(s: impl Into<String>, k: f32) -> Bit {
    Bit::Text(s.into(), WHITE, k)
}
/// 도착 안내 화면: 게임이 시각표를 보고 글을 채운다
#[derive(Clone, Copy, Debug)]
pub struct Tv {
    pub at: V3,
    pub face: V2,
    pub site: usize,
    /// 그 화면이 알리는 선로가 있는 쪽 (v의 부호)
    pub side: f32,
}

/// 역(승강장)의 꾸밈
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// 기둥 빛깔, 네모 기둥, 법랑 판
    pub post: [u8; 3],
    pub square: bool,
    pub glaze: bool,
    /// 뒷벽에 색판 기둥과 문틀이 이어진다
    pub arcade: bool,
    /// 바닥: 0 회갈색 1 얼룩이 굵은 베이지 2 짙은 회색 3 밝은 회색 4 황갈색
    pub floor: u8,
    /// 천장: 0 베이지 1 흰빛
    pub ceil: u8,
    pub wall: [u8; 3],
    /// 스크린도어 위의 휜 판
    pub upper: [u8; 3],
    /// 가로지른 들보
    pub beams: bool,
}
/// 사진으로 본 역은 그대로, 나머지는 노선이 열린 때와 역 이름으로 정한다. site가 없으면 대합실
pub fn look(s: &Station, site: Option<usize>, net: &Metro) -> Look {
    let seed = name_seed(&s.name);
    let id = net.lines[s.sites[site.unwrap_or(0)].line].id.as_str();
    let pick = |v: &[[u8; 3]], k: u32| v[(seed / k) as usize % v.len()];
    let walls = [[206, 203, 196], [196, 200, 204], [214, 208, 194], [188, 192, 194], [208, 206, 204]];
    let old = matches!(id, "1" | "2" | "2a" | "2b" | "3" | "4");
    let base = Look {
        post: if old { pick(&[[222, 214, 200], [206, 210, 204], [168, 186, 176], [212, 206, 196], [150, 168, 182], [214, 196, 168]], 7) } else { pick(&[[214, 216, 216], [226, 222, 214], [196, 204, 206], [208, 200, 186]], 7) },
        square: old && seed % 5 < 2 && site.is_some(),
        glaze: seed % 3 == 0,
        arcade: false,
        floor: if old { [1, 0, 4, 1][(seed / 11) as usize % 4] } else { [0, 3, 0, 2][(seed / 11) as usize % 4] },
        ceil: !old as u8 | (seed / 13 % 3 == 0) as u8,
        wall: pick(&walls, 1),
        upper: if old { pick(&[[150, 152, 156], [128, 112, 120], [140, 150, 158], [166, 160, 150]], 17) } else { pick(&[[176, 178, 182], [160, 166, 172]], 17) },
        beams: false,
    };
    let teal = [38, 128, 134];
    match (s.name.as_str(), id) {
        // 2024~2026년 사진: 청록 법랑 기둥, 얼룩 베이지 바닥, 스크린도어 위의 자주색 판
        ("잠실", "2") if site.is_some() => Look { post: teal, square: true, glaze: true, arcade: true, floor: 1, ceil: 0, wall: [196, 190, 176], upper: [112, 72, 94], beams: false },
        ("잠실", "8") if site.is_some() => Look { post: teal, square: false, glaze: true, arcade: true, floor: 0, ceil: 0, wall: [206, 198, 182], upper: [160, 162, 170], beams: true },
        ("잠실", _) => Look { post: teal, square: false, glaze: true, arcade: false, floor: 1, ceil: 0, wall: [206, 198, 182], upper: [112, 72, 94], beams: false },
        ("잠실새내", _) => Look { post: [222, 214, 200], square: false, glaze: false, floor: 0, ceil: 0, ..base },
        _ => base,
    }
}

/// 기둥에 거는 세로 역 이름판: 흰 바탕, 위아래 노선 줄, 번호 동그라미, 앞뒤 역
#[allow(clippy::too_many_arguments)]
pub fn name_board(net: &Metro, s: &Station, j: usize, p: &mut Pen, words: &mut Vec<Word>, q: V2, n: V2, y: f32) {
    let site = &s.sites[j];
    let l = &net.lines[site.line];
    let r = right(n);
    p.cube(add(q, mul(n, 0.018)), r, y + 1.18, 0.33, 0.018, 0.98, c(PAINT, 244, 244, 242));
    let e = [n[1], -n[0]];
    let at = p.at(add(q, mul(n, 0.039)), y);
    for h in [1.195f32, 2.115] {
        face(p, at, e, n, -0.33, 0.33, h - 0.012, h + 0.012, tint(PAINT, l.color));
    }
    row(p, words, [at[0], y + 1.99, at[2]], n, 0.115, 0.3, &[if site.code.is_empty() { dot_of(l) } else { Bit::Dot(site.code.clone(), l.color, WHITE) }]);
    let mut put = |h: f32, u: f32, t: &str, em: f32, w: f32, k: u8| words.push(Word { at: [at[0] + e[0] * u + n[0] * 0.003, y + h, at[2] + e[1] * u + n[1] * 0.003], face: n, text: t.into(), h: em, wide: w, ink: [k, k, k + 2] });
    put(1.80, 0.0, &s.name, 0.150, 0.58, 24);
    put(1.655, 0.0, &s.en, 0.060, 0.58, 40);
    let near = berth_of(net, s, site, 1.0).or_else(|| berth_of(net, s, site, -1.0));
    if let Some((k, m)) = near {
        let t = &l.tracks[k];
        let c0 = t.stops.len();
        let prev = if m > 0 { Some(m - 1) } else if t.round { Some(c0 - 1) } else { None };
        let next = if m + 1 < c0 { Some(m + 1) } else if t.round { Some(0) } else { None };
        for (i, u) in [(prev, -0.165f32), (next, 0.165)] {
            if let Some(i) = i {
                put(1.36, u, &t.stops[i].name, 0.058, 0.29, 40);
            }
        }
    }
    let a1 = [at[0], y, at[2]];
    face(p, a1, e, n, -0.24, 0.24, 1.478, 1.486, tint(PAINT, l.color));
    face(p, [a1[0] + n[0] * 0.002, y, a1[2] + n[1] * 0.002], e, n, -0.020, 0.020, 1.462, 1.502, tint(PAINT, l.color));
}

/// 앞을 보는 네모 한 장
#[allow(clippy::too_many_arguments)]
fn face(p: &mut Pen, at: V3, r: V2, n: V2, u0: f32, u1: f32, v0: f32, v1: f32, col: [f32; 4]) {
    let q = |u: f32, v: f32| [at[0] + r[0] * u, at[1] + v, at[2] + r[1] * u];
    p.quad([q(u0, v0), q(u1, v0), q(u1, v1), q(u0, v1)], [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], [n[0], 0.0, n[1]], col);
}
fn arrow(p: &mut Pen, at: V3, r: V2, n: V2, u: f32, s: f32, way: u8, ink: [u8; 3]) {
    arrow_ink(p, at, r, n, u, s, way, tint(LAMP, ink.map(|v| (v as f32 * 0.62) as u8)));
}
/// 빛나는 광고판 한 장. n은 보는 쪽, e는 보는 사람의 오른쪽
fn ad(p: &mut Pen, q: V2, n: V2, e: V2, y: f32, w: f32, h: f32, id: u32) {
    let at = |u: f32, v: f32| p_at(p.o, add(q, mul(e, u)), y + v);
    let v = [at(-w, 0.0), at(w, 0.0), at(w, h), at(-w, h)];
    // 그림의 비를 지키며 가운데를 잘라 쓴다
    let k = (w * 2.0 / h).min(1.0) * 0.5;
    p.quad(v, [[0.5 - k, 1.0], [0.5 + k, 1.0], [0.5 + k, 0.0], [0.5 - k, 0.0]], [n[0], 0.0, n[1]], c(AD, (id % 24) as u8, 0, 0));
}
/// 수도권 노선도 (종이)
fn poster(p: &mut Pen, q: V2, n: V2, e: V2, y: f32, w: f32, h: f32) {
    let at = |u: f32, v: f32| p_at(p.o, add(q, mul(e, u)), y + v);
    let v = [at(-w, 0.0), at(w, 0.0), at(w, h), at(-w, h)];
    p.quad(v, [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], [n[0], 0.0, n[1]], c(AD, 200, 0, 0));
}
#[allow(clippy::too_many_arguments)]
fn arrow_ink(p: &mut Pen, at: V3, r: V2, n: V2, u: f32, s: f32, way: u8, col: [f32; 4]) {
    let t = |x: f32, y: f32| { let (x, y) = match way { 0 => (x, y), 1 => (x, -y), 2 => (-y, x), _ => (y, x) }; let x = x * s + u; [at[0] + r[0] * x, at[1] + y * s, at[2] + r[1] * x] };
    let f = [n[0], 0.0, n[1]];
    p.quad([t(-0.07, -0.42), t(0.07, -0.42), t(0.07, 0.30), t(-0.07, 0.30)], [[0.0; 2]; 4], f, col);
    for k in [-1.0f32, 1.0] {
        p.quad([t(k * 0.36, 0.04), t(k * 0.26, -0.06), t(0.0, 0.26), t(0.0, 0.46)], [[0.0; 2]; 4], f, col);
    }
}
/// 판 한 면에 왼쪽부터 늘어놓는다. at은 판 앞면의 가운데
#[allow(clippy::too_many_arguments)]
pub fn row(p: &mut Pen, words: &mut Vec<Word>, at: V3, n: V2, em: f32, half: f32, bits: &[Bit]) {
    // 보는 사람의 오른쪽
    let r = [n[1], -n[0]];
    let w = |b: &Bit| match b { Bit::Text(t, _, k) => wide(t) * em * k + em * 0.30, Bit::Dot(t, ..) => (wide(t) * em * 0.62 + em * 0.72).max(em * 1.30) + em * 0.22, Bit::Arrow(_) => em * 1.15, Bit::Gap(g) => *g };
    let total: f32 = bits.iter().map(w).sum();
    let k = (half * 2.0 - 0.10).min(total) / total.max(0.01);
    let em = em * k;
    let mut u = -total * k * 0.5;
    let o = 0.004;
    let q = |u: f32, v: f32, o: f32| [at[0] + r[0] * u + n[0] * o, at[1] + v, at[2] + r[1] * u + n[1] * o];
    for b in bits {
        let l = w(b) * k;
        let m = u + l * 0.5;
        match b {
            Bit::Text(t, ink, z) => words.push(Word { at: q(m, 0.0, o), face: n, text: t.clone(), h: em * z, wide: l, ink: *ink }),
            Bit::Dot(t, back, ink) => {
                let (rx, ry) = ((l - em * 0.22) * 0.5, em * 0.64);
                let col = tint(PAINT, *back);
                let n8 = 22;
                let c0 = q(m, 0.0, o);
                for i in 0..n8 {
                    // 알약꼴: 가운데를 늘인 원
                    let s = |i: i32| { let a = i as f32 / n8 as f32 * std::f32::consts::TAU; let x = a.cos(); (x * ry + x.signum() * (rx - ry).max(0.0), a.sin() * ry) };
                    let (a, b) = (s(i), s(i + 1));
                    p.quad([c0, q(m + a.0, a.1, o), q(m + b.0, b.1, o), q(m + (a.0 + b.0) * 0.25, (a.1 + b.1) * 0.25, o)], [[0.0; 2]; 4], [n[0], 0.0, n[1]], col);
                }
                words.push(Word { at: q(m, 0.0, o * 2.0), face: n, text: t.clone(), h: em * 0.80, wide: rx * 1.7, ink: *ink });
            }
            Bit::Arrow(way) => arrow(p, q(0.0, 0.0, o), r, n, m, em * 0.95, *way, WHITE),
            Bit::Gap(_) => {}
        }
        u += l;
    }
}
/// 천장에서 매단 안내판. r은 판의 긴 축, y는 아랫변
#[allow(clippy::too_many_arguments)]
pub fn hang(p: &mut Pen, words: &mut Vec<Word>, q: V2, r: V2, y: f32, half: f32, h: f32, top: f32, em: f32, front: (&[Bit], V2), back: Option<&[Bit]>) {
    p.cube(q, r, y, half, 0.055, h, c(PAINT, 27, 28, 31));
    p.cube(q, r, y - 0.012, half + 0.012, 0.062, 0.016, c(STEEL, 0, 0, 0));
    p.cube(q, r, y + h - 0.004, half + 0.012, 0.062, 0.016, c(STEEL, 0, 0, 0));
    for k in [-0.78f32, 0.78] {
        let s = add(q, mul(r, k * half));
        p.tube(p.at(s, y + h), p.at(s, top), 0.012, 6, c(STEEL, 0, 0, 0));
        p.tube(p.at(s, top - 0.03), p.at(s, top), 0.040, 10, c(PAINT, 190, 190, 188));
    }
    let n = front.1;
    let at = p.at(add(q, mul(n, 0.056)), y + h * 0.5);
    row(p, words, at, n, em, half, front.0);
    if let Some(b) = back {
        let at = p.at(sub(q, mul(n, 0.056)), y + h * 0.5);
        row(p, words, at, mul(n, -1.0), em, half, b);
    }
}

/// 점자 유도선: 30 cm 폭의 선형 블록. 꺾이거나 끝나는 곳은 점형
pub fn guide(p: &mut Pen, y: f32, way: &[V2]) {
    for w in way.windows(2) {
        let l = len(sub(w[1], w[0]));
        if l < 0.35 {
            continue;
        }
        let d = norm(sub(w[1], w[0]));
        let s = mul(right(d), 0.15);
        let (a, b) = (add(w[0], mul(d, 0.30)), sub(w[1], mul(d, 0.30)));
        let m = len(sub(b, a));
        if dot(sub(b, a), d) > 0.05 {
            let v = [p.at(sub(a, s), y + 0.004), p.at(sub(b, s), y + 0.004), p.at(add(b, s), y + 0.004), p.at(add(a, s), y + 0.004)];
            p.quad(v, [[0.0, 0.0], [m, 0.0], [m, 0.3], [0.0, 0.3]], [0.0, 1.0, 0.0], c(TACT, 1, 0, 0));
        }
    }
    for w in way {
        dots(p, y, *w, [1.0, 0.0], 0.30, 0.30);
    }
}
/// 점형 블록 한 판
pub fn dots(p: &mut Pen, y: f32, q: V2, d: V2, hx: f32, hz: f32) {
    let (a, s) = (mul(d, hx), mul(right(d), hz));
    let v = [p.at(sub(sub(q, a), s), y + 0.005), p.at(sub(add(q, a), s), y + 0.005), p.at(add(add(q, a), s), y + 0.005), p.at(add(sub(q, a), s), y + 0.005)];
    p.quad(v, [[0.0, 0.0], [hx * 2.0, 0.0], [hx * 2.0, hz * 2.0], [0.0, hz * 2.0]], [0.0, 1.0, 0.0], c(TACT, 0, 0, 0));
}
/// 대합실 바닥에서 a에서 b로 막힘 없이 가는가
fn clear(s: &Station, a: V2, b: V2) -> bool {
    let l = len(sub(b, a));
    let n = (l / 0.3).ceil().max(1.0) as i32;
    let Some(r) = s.rings.first() else { return false };
    (0..=n).all(|i| {
        let q = add(a, mul(sub(b, a), i as f32 / n as f32));
        inside(&r.p, q) && !s.rings[1..].iter().any(|h| inside(&h.p, q)) && !s.cols.iter().any(|c| len(sub(c.0, q)) < c.1 + 0.62) && !s.wells.iter().any(|w| inside(w, q) || (0..w.len()).any(|i| { let (e, _) = closest(w[i], w[(i + 1) % w.len()], q); len(sub(e, q)) < 0.35 }))
    }) && !s.fence.iter().any(|f| { let k = |p: V2, q: V2, r: V2| { let (u, v) = (sub(q, p), sub(r, p)); u[0] * v[1] - u[1] * v[0] }; k(a, b, f.0) * k(a, b, f.1) < 0.0 && k(f.0, f.1, a) * k(f.0, f.1, b) < 0.0 })
}
/// 축에 나란히 꺾어 가는 길
fn route(s: &Station, a: V2, b: V2, axis: V2) -> Option<Vec<V2>> {
    let side = right(axis);
    let r = sub(b, a);
    let (u, v) = (dot(r, axis), dot(r, side));
    let at = |x: f32, y: f32| add(a, add(mul(axis, x), mul(side, y)));
    let mut all = vec![vec![a, at(u, 0.0), b], vec![a, at(0.0, v), b]];
    for k in [0.5f32, 0.3, 0.7, 0.15, 0.85] {
        all.push(vec![a, at(u * k, 0.0), at(u * k, v), b]);
        all.push(vec![a, at(0.0, v * k), at(u, v * k), b]);
    }
    for k in [-6.0f32, -3.0, 3.0, 6.0] {
        all.push(vec![a, at(0.0, k), at(u, k), b]);
        all.push(vec![a, at(k, 0.0), at(k, v), b]);
    }
    all.into_iter().find(|w| w.windows(2).all(|q| clear(s, q[0], q[1])))
}

/// 노선의 다음 역들. k번째 선로, 정차 번호 n에서
pub fn ahead(t: &Track, n: usize, k: usize) -> Option<&str> {
    let m = t.stops.len();
    if t.round { Some(t.stops[(n + k) % m].name.as_str()) } else { t.stops.get(n + k).map(|s| s.name.as_str()) }
}
/// 승강장 q에서 v쪽 선로의 (선로 번호, 정차 번호)
pub fn berth_of(net: &Metro, s: &Station, q: &Site, side: f32) -> Option<(usize, usize)> {
    let l = &net.lines[q.line];
    l.tracks.iter().enumerate().flat_map(|(k, t)| t.stops.iter().enumerate().filter(|(_, p)| p.name == s.name).map(move |(n, p)| (k, n, t.at(p.s)))).filter(|(_, _, a)| (a[1] as f32 - q.y).abs() < 4.0).map(|(k, n, a)| (k, n, q.uv([a[0] as f32, a[2] as f32]))).filter(|(_, _, uv)| uv[1] * side > 0.0 && uv[0].abs() < 40.0 && uv[1].abs() < q.h + 12.0).min_by(|a, b| a.2[0].abs().total_cmp(&b.2[0].abs())).map(|r| (r.0, r.1))
}
/// 그쪽 선로가 가는 곳: 다음 역과 앞쪽의 큰 역
pub fn bound(net: &Metro, s: &Station, q: &Site, side: f32) -> Option<String> {
    let (k, n) = berth_of(net, s, q, side)?;
    let t = &net.lines[q.line].tracks[k];
    let a = ahead(t, n, 1)?;
    let last = t.stops.len() - 1;
    let b = if t.round { ahead(t, n, 5) } else if last > n + 1 { Some(t.stops[last].name.as_str()) } else { None };
    Some(match b { Some(b) if b != a => format!("{a} · {b}"), _ => a.to_string() })
}
pub fn dot_of(l: &Line) -> Bit {
    let n: String = l.name.chars().take_while(|c| c.is_ascii_digit()).collect();
    Bit::Dot(if n.is_empty() { l.name.trim_end_matches("선").chars().take(4).collect() } else { n }, l.color, WHITE)
}

/// 대합실에 안내판과 유도선, 기둥 노선도를 단다
#[allow(clippy::too_many_arguments)]
pub fn hall(net: &Metro, s: &Station, p: &mut Pen, words: &mut Vec<Word>, tvs: &mut Vec<Tv>, axis: V2, top: f32) {
    let y = s.y;
    let low = y + (s.h - 0.74).max(2.26);
    let mut lines: Vec<usize> = vec![];
    for q in &s.sites {
        if !lines.iter().any(|l| net.lines[*l].name == net.lines[q.line].name) {
            lines.push(q.line);
        }
    }
    let nos: Vec<&str> = { let mut v: Vec<&str> = s.flights.iter().map(|f| f.no.as_str()).filter(|n| !n.is_empty()).collect(); v.sort_by_key(|n| (n.split('-').next().and_then(|k| k.parse::<u32>().ok()).unwrap_or(99), n.len())); v.dedup(); v };
    // 개찰구 위: 밖에서는 타는 곳, 안에서는 나가는 곳
    for (q, d, n) in &s.gates {
        let half = (*n as f32 * 0.45 + 0.5).clamp(1.9, 4.4);
        let mut a = vec![text("타는 곳", 1.0), text("Tracks", 0.62), Bit::Gap(0.12)];
        for l in &lines {
            a.push(dot_of(&net.lines[*l]));
        }
        if lines.len() < 3 && half > 2.4 {
            let q = &s.sites[0];
            if let Some(b) = bound(net, s, q, 1.0) { a.push(text(format!("{b} 방면"), 0.62)) }
        }
        let mut b = vec![Bit::Text("나가는 곳".into(), GOLD, 1.0), Bit::Text("Exit".into(), GOLD, 0.72), Bit::Gap(0.10)];
        for no in nos.iter().take(if half > 2.6 { 8 } else { 4 }) {
            b.push(Bit::Dot(no.to_string(), GOLD, [26, 26, 28]));
        }
        hang(p, words, add(*q, mul(*d, 1.5)), right(*d), low, half, 0.38, top, 0.20, (&a, *d), Some(&b));
        // 화면 둘: 개찰구 안쪽 위
        for (i, k) in [-1.0f32, 1.0].iter().enumerate() {
            let site = i % s.sites.len();
            let at = add(add(*q, mul(*d, 3.4)), mul(right(*d), k * (half + 0.9)));
            if s.rings.first().is_some_and(|r| inside(&r.p, at)) {
                monitor(p, at, *d, low - 0.10, top);
                tvs.push(Tv { at: p.at(add(at, mul(*d, 0.052)), low + 0.24), face: *d, site, side: *k });
            }
        }
    }
    // 승강장으로 내려가는 계단 앞
    let mut ends: Vec<(V2, V2, f32, bool)> = vec![];
    for r in &s.stairs {
        for (at, d, yy) in [(r.a, mul(r.d, -1.0), r.y0), (r.b(), r.d, r.y1)] {
            if (yy - y).abs() > 0.1 {
                continue;
            }
            ends.push((at, d, r.hw, true));
            let (far, fy) = if (r.y0 - y).abs() < 0.1 { (r.b(), r.y1) } else { (r.a, r.y0) };
            let q = s.sites.iter().min_by(|a, b| { let f = |q: &Site| { let k = q.uv(far); k[1].abs() + (k[0].abs() - q.lp * 0.5).max(0.0) * 3.0 + (q.floor() - fy).abs() * 4.0 }; f(a).total_cmp(&f(b)) });
            let Some(q) = q else { continue };
            let mut b = vec![Bit::Arrow(if q.floor() < y { 1 } else { 0 }), text("타는 곳", 0.95), dot_of(&net.lines[q.line])];
            let v = q.uv(far)[1];
            let names: Vec<String> = if q.island { [-1.0f32, 1.0].iter().filter_map(|k| bound(net, s, q, *k)).map(|b| b.split(" · ").next().unwrap_or("").to_string()).collect() } else { bound(net, s, q, v.signum()).into_iter().collect() };
            if !names.is_empty() {
                b.push(text(format!("{} 방면", names.join(" · ")), 0.72));
            }
            hang(p, words, add(at, mul(d, 0.7)), right(d), low, (r.hw + 0.35).clamp(1.5, 2.6), 0.36, top, 0.19, (&b, d), None);
        }
    }
    for f in &s.flights {
        let r = &f.r;
        let (at, d) = (r.b(), r.d);
        if (r.y1 - y).abs() > 0.1 {
            continue;
        }
        ends.push((at, d, r.hw, false));
        let b = [Bit::Arrow(if r.y0 < y { 1 } else { 0 }), Bit::Dot(f.no.clone(), GOLD, [26, 26, 28]), Bit::Text("나가는 곳".into(), GOLD, 0.95), Bit::Text("Exit".into(), GOLD, 0.62)];
        hang(p, words, add(at, mul(d, 0.8)), right(d), low, (r.hw + 0.3).clamp(1.35, 2.2), 0.36, top, 0.19, (&b, d), None);
    }
    // 유도선: 계단마다 가까운 개찰구까지
    let nodes: Vec<(V2, bool)> = s.gates.iter().flat_map(|(q, d, n)| { let lane = add(*q, mul(right(*d), (*n as f32 - 1.0) * 0.45)); [(sub(lane, mul(*d, 1.9)), true), (add(lane, mul(*d, 1.9)), false)] }).collect();
    for (q, d, n) in &s.gates {
        let lane = add(*q, mul(right(*d), (*n as f32 - 1.0) * 0.45));
        for k in [-1.9f32, 1.9] {
            guide(p, y, &[add(lane, mul(*d, k.signum() * 1.15)), add(lane, mul(*d, k))]);
        }
    }
    for (at, d, hw, paid) in &ends {
        dots(p, y, add(*at, mul(*d, 0.45)), *d, 0.15, hw - 0.12);
        let from = add(*at, mul(*d, 0.9));
        let mut near: Vec<&(V2, bool)> = nodes.iter().filter(|n| n.1 == *paid).collect();
        near.sort_by(|a, b| len(sub(a.0, from)).total_cmp(&len(sub(b.0, from))));
        if let Some(w) = near.iter().take(2).filter(|n| len(sub(n.0, from)) < 75.0).find_map(|n| route(s, from, n.0, axis)) {
            guide(p, y, &w);
        }
    }
    // 기둥의 노선도: 개찰구에 가까운 기둥 몇 곳
    let mut cols: Vec<(f32, V2, f32, V2)> = s.cols.iter().filter_map(|(q, r)| s.gates.iter().map(|g| (len(sub(g.0, *q)), g.1)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|g| (g.0, *q, *r, g.1))).filter(|c| c.2 > 0.2).collect();
    cols.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, (_, q, r, d)) in cols.into_iter().take(6).enumerate() {
        let near = s.gates.iter().min_by(|a, b| len(sub(a.0, q)).total_cmp(&len(sub(b.0, q)))).unwrap();
        let out = if dot(sub(q, near.0), d) > 0.0 { d } else { mul(d, -1.0) };
        let l = lines[i % lines.len()];
        round_map(net, s, p, words, q, r, if i % 2 == 0 { out } else { mul(out, -1.0) }, y, l);
        if i % 2 == 1 {
            bins(p, add(q, mul(right(out), r + 0.62)), y);
        }
    }
}

/// 매단 화면의 몸통
pub fn monitor(p: &mut Pen, q: V2, n: V2, y: f32, top: f32) {
    let r = right(n);
    p.cube(q, r, y, 0.66, 0.048, 0.60, c(PAINT, 22, 22, 24));
    let at = p.at(add(q, mul(n, 0.049)), y + 0.30);
    face(p, at, [n[1], -n[0]], n, -0.62, 0.62, -0.265, 0.265, c(SCREEN, 2, 0, 0));
    for k in [-0.4f32, 0.4] {
        let s = add(q, mul(r, k));
        p.tube(p.at(s, y + 0.60), p.at(s, top), 0.016, 8, c(PAINT, 60, 60, 62));
    }
}

/// 기둥에 두른 노선도: 짙은 머리에 앞뒤 역, 흰 판에 세로로 선 노선과 역 이름
#[allow(clippy::too_many_arguments)]
fn round_map(net: &Metro, s: &Station, p: &mut Pen, words: &mut Vec<Word>, q: V2, r: f32, n: V2, y: f32, li: usize) {
    let l = &net.lines[li];
    let Some((t, k)) = l.tracks.iter().find_map(|t| t.stops.iter().position(|x| x.name == s.name).map(|k| (t, k))) else { return };
    let side = [n[1], -n[0]];
    let rr = r + 0.012;
    let half = (0.62 / r).min(1.25);
    let org = p.o;
    let at = |a: f32, h: f32, o: f32| { let (sn, cs) = a.sin_cos(); let d = add(mul(n, cs), mul(side, sn)); (p_at(org, add(q, mul(d, rr + o)), h), d) };
    let mut patch = |a0: f32, a1: f32, h0: f32, h1: f32, o: f32, col: [f32; 4]| {
        let m = ((a1 - a0) / 0.10).ceil().max(1.0) as i32;
        for i in 0..m {
            let (x, z) = (lerp(a0, a1, i as f32 / m as f32), lerp(a0, a1, (i + 1) as f32 / m as f32));
            let ((v0, d0), (v1, _), (v2, _), (v3, _)) = (at(x, h0, o), at(z, h0, o), at(z, h1, o), at(x, h1, o));
            p.quad([v0, v1, v2, v3], [[x * r, h0 - y], [z * r, h0 - y], [z * r, h1 - y], [x * r, h1 - y]], [d0[0], 0.0, d0[1]], col);
        }
    };
    let (b0, b1, b2) = (y + 0.62, y + 1.86, y + 2.06);
    patch(-half - 0.02, half + 0.02, b0 - 0.012, b2 + 0.012, 0.0, c(STEEL, 0, 0, 0));
    patch(-half, half, b0, b1, 0.004, c(PAINT, 246, 246, 244));
    patch(-half, half, b1, b2, 0.004, c(PAINT, 30, 31, 34));
    // 세로 노선 둘에 역을 차례로
    let m = t.stops.len();
    let show = m.min(44);
    let from = if t.round || m <= show { 0 } else { k.saturating_sub(show / 2).min(m - show) };
    let rows = show.div_ceil(2);
    let step = (b1 - b0 - 0.10) / rows.max(2) as f32;
    let mut put: Vec<(f32, f32, String, f32, f32, [u8; 3])> = vec![];
    for c0 in 0..2 {
        let a = if c0 == 0 { -half * 0.62 } else { half * 0.18 };
        patch(a - 0.010 / r, a + 0.010 / r, b0 + 0.04, b1 - 0.04, 0.0055, tint(PAINT, l.color));
        for i in 0..rows {
            let j = from + c0 * rows + i;
            if j >= from + show || j >= m {
                break;
            }
            let h = b1 - 0.06 - step * (i as f32 + 0.5);
            let here = t.stops[j].name == s.name;
            let z = if here { 0.017 } else { 0.010 };
            patch(a - z / r, a + z / r, h - z, h + z, 0.0065, if here { c(PAINT, 214, 34, 30) } else { c(PAINT, 250, 250, 250) });
            put.push((a + 0.115 / r, h, t.stops[j].name.clone(), (step * 0.62).min(0.040), 0.17, if here { [205, 24, 22] } else { [40, 40, 44] }));
        }
    }
    let nb = |d: i32| -> String { let j = k as i32 + d; if t.round { t.stops[j.rem_euclid(m as i32) as usize].name.clone() } else if j >= 0 && (j as usize) < m { t.stops[j as usize].name.clone() } else { String::new() } };
    put.push((0.0, b1 + 0.068, s.name.clone(), 0.075, 0.42, WHITE));
    put.push((-half * 0.68, b1 + 0.062, nb(-1), 0.050, 0.34, [205, 205, 205]));
    put.push((half * 0.68, b1 + 0.062, nb(1), 0.050, 0.34, [205, 205, 205]));
    for (a, h, t, em, w, ink) in put {
        if !t.is_empty() {
            let (v, d) = at(a, h, 0.010);
            words.push(Word { at: v, face: d, text: t, h: em, wide: w, ink });
        }
    }
    let mid = at(0.0, b1 + 0.150, 0.006);
    let code = s.sites.iter().find(|q| net.lines[q.line].name == l.name).map_or(String::new(), |q| q.code.clone());
    row(p, words, mid.0, mid.1, 0.052, 0.4, &[if code.is_empty() { dot_of(l) } else { Bit::Dot(code, l.color, WHITE) }]);
}
fn p_at(o: V2, q: V2, y: f32) -> V3 {
    [q[0] - o[0], y, q[1] - o[1]]
}
/// 재활용과 쓰레기통 한 벌
fn bins(p: &mut Pen, q: V2, y: f32) {
    for (i, col) in [[58, 120, 76], [70, 78, 88]].iter().enumerate() {
        let b = add(q, [0.0, i as f32 * 0.46 - 0.23]);
        p.tube(p.at(b, y), p.at(b, y + 0.76), 0.19, 18, tint(PAINT, *col));
        p.tube(p.at(b, y + 0.76), p.at(b, y + 0.80), 0.20, 18, c(STEEL, 0, 0, 0));
        p.tube(p.at(b, y + 0.80), p.at(b, y + 0.806), 0.11, 14, c(RUBBER, 10, 10, 11));
    }
}

/// 대합실 벽 앞의 자리 하나. 종류 9는 광고판
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub q: V2,
    pub d: V2,
    pub n: V2,
    pub kind: u32,
    /// 벽에서 나온 깊이와 반길이 (몸을 막는다)
    pub deep: f32,
    pub half: f32,
    pub seed: u32,
}
pub fn name_seed(s: &str) -> u32 {
    s.chars().fold(7u32, |a, c| a.wrapping_mul(31).wrapping_add(c as u32))
}
/// 긴 벽을 나눠 광고판, 소화전, 물품함, 자판기, 발매기, 의자를 둔다. 길목은 비운다
pub fn spots(s: &Station) -> Vec<Spot> {
    let mut v = vec![];
    let seed = name_seed(&s.name);
    for (ri, r) in s.rings.iter().enumerate() {
        let turn = area(&r.p).signum() * if ri == 0 { 1.0 } else { -1.0 };
        for i in 0..r.p.len() {
            let (a, b) = (r.p[i], r.p[(i + 1) % r.p.len()]);
            let l = len(sub(b, a));
            if r.open[i] || l < 5.0 {
                continue;
            }
            let d = norm(sub(b, a));
            let n = mul(right(d), turn);
            let k = (l / 4.4).floor() as i32;
            for j in 0..k {
                let q = add(a, mul(d, (j as f32 + 0.5) / k as f32 * l));
                let h = seed.wrapping_add(j as u32 * 7919 + i as u32 * 104729).wrapping_mul(2654435761) >> 8;
                let front = add(q, mul(n, 3.6));
                let roomy = inside(&s.rings[0].p, front) && !s.rings[1..].iter().any(|r| inside(&r.p, front))
                    && !s.gates.iter().any(|g| len(sub(g.0, q)) < g.2 as f32 * 0.45 + 3.2)
                    && !s.flights.iter().any(|f| len(sub(f.r.b(), q)) < 4.4)
                    && !s.stairs.iter().any(|f| len(sub(f.b(), q)) < f.hw + 2.6 || len(sub(f.a, q)) < f.hw + 2.6 || { let (c, _) = closest(f.a, f.b(), q); len(sub(c, q)) < f.hw + 2.0 })
                    && !s.fence.iter().any(|f| { let (c, _) = closest(f.0, f.1, q); len(sub(c, q)) < 2.6 })
                    && !s.wells.iter().any(|w| w.iter().any(|p| len(sub(*p, q)) < 2.6));
                let kind = if !roomy { if h % 3 == 0 { 99 } else { 9 } } else { [9, 9, 2, 9, 1, 9, 3, 9, 4, 9][h as usize % 10] };
                let (deep, half) = match kind { 1 => (0.58, 1.62), 2 => (0.09, 0.6), 3 => (0.74, 0.53), 4 => (0.48, 0.95), _ => (0.0, 0.0) };
                if kind != 99 {
                    v.push(Spot { q, d, n, kind, deep, half, seed: h });
                }
            }
        }
    }
    // 발매기: 개찰구마다 바깥쪽에서 가장 가까운 넓은 자리
    for (g, d, _) in &s.gates {
        if let Some(t) = v.iter_mut().filter(|t| !matches!(t.kind, 0) && t.deep > 0.0 && dot(sub(t.q, *g), *d) > 1.0 && len(sub(t.q, *g)) < 30.0).min_by(|a, b| len(sub(a.q, *g)).total_cmp(&len(sub(b.q, *g)))) {
            (t.kind, t.deep, t.half) = (0, 0.57, 1.44);
        }
    }
    v
}

/// 벽을 따라 놓이는 것들. q는 벽면에서 살짝 나온 자리, d는 벽의 방향, n은 벽이 보는 쪽
#[allow(clippy::too_many_arguments)]
pub fn fixture(p: &mut Pen, g: &mut Pen, words: &mut Vec<Word>, q: V2, d: V2, n: V2, y: f32, kind: u32, seed: u32) {
    let r = [n[1], -n[0]];
    match kind {
        // 교통카드 발매기 석 대
        0 => for i in 0..3 {
            let o = add(add(q, mul(d, (i as f32 - 1.0) * 0.96)), mul(n, 0.26));
            p.cube(o, d, y + 0.06, 0.44, 0.30, 1.74, c(PAINT, 206, 208, 209));
            p.cube(o, d, y, 0.42, 0.28, 0.06, c(PAINT, 50, 50, 52));
            let f = add(o, mul(n, 0.301));
            let at = p.at(f, y);
            face(p, at, r, n, -0.44, 0.44, 1.52, 1.80, c(PAINT, 24, 74, 150));
            face(p, at, r, n, -0.31, 0.31, 1.02, 1.44, c(RUBBER, 16, 17, 20));
            let e = p.at(add(f, mul(n, 0.004)), y);
            face(p, e, r, n, -0.28, 0.28, 1.05, 1.41, c(SCREEN, 3, 0, 0));
            face(p, e, r, n, -0.36, -0.06, 0.72, 0.92, c(PAINT, 60, 62, 66));
            face(p, e, r, n, 0.06, 0.36, 0.72, 0.92, c(PAINT, 60, 62, 66));
            face(p, e, r, n, -0.30, 0.30, 0.30, 0.46, c(RUBBER, 14, 14, 16));
            words.push(Word { at: [e[0], y + 1.665, e[2]], face: n, text: "교통카드 발매기".into(), h: 0.115, wide: 0.80, ink: WHITE });
        },
        // 물품보관함
        1 => {
            let o = add(q, mul(n, 0.28));
            p.cube(o, d, y, 1.62, 0.30, 1.92, c(PAINT, 226, 226, 224));
            let at = p.at(add(o, mul(n, 0.303)), y);
            let col = [[230, 122, 34], [52, 116, 176], [92, 150, 74]][seed as usize % 3];
            face(p, at, r, n, -1.62, 1.62, 1.74, 1.92, tint(PAINT, col));
            for i in 0..8 {
                let u = -1.60 + i as f32 * 0.40;
                if i == 4 {
                    face(p, at, r, n, u + 0.03, u + 0.37, 0.95, 1.55, c(SCREEN, 3, 0, 0));
                    face(p, at, r, n, u + 0.03, u + 0.37, 0.12, 0.90, c(PAINT, 60, 62, 66));
                    continue;
                }
                let mut v = 0.08;
                for h in [0.62f32, 0.34, 0.34, 0.34] {
                    face(p, at, r, n, u + 0.008, u + 0.392, v + 0.006, v + h - 0.006, c(PAINT, 206, 208, 210));
                    face(p, [at[0] + n[0] * 0.002, at[1], at[2] + n[1] * 0.002], r, n, u + 0.31, u + 0.36, v + h * 0.5 - 0.05, v + h * 0.5 + 0.05, c(RUBBER, 30, 30, 32));
                    v += h;
                }
            }
            words.push(Word { at: [at[0] + n[0] * 0.004, y + 1.83, at[2] + n[1] * 0.004], face: n, text: "물품보관함  Lockers".into(), h: 0.105, wide: 2.4, ink: WHITE });
        }
        // 소화전: 스테인리스 함과 빨간 불
        2 => {
            p.cube(add(q, mul(n, 0.02)), d, y + 0.30, 0.60, 0.06, 1.30, c(STEEL, 1, 0, 0));
            let at = p.at(add(q, mul(n, 0.083)), y);
            face(p, at, r, n, -0.004, 0.004, 0.32, 1.30, c(RUBBER, 20, 20, 20));
            words.push(Word { at: [at[0], y + 0.98, at[2]], face: n, text: "소화전".into(), h: 0.15, wide: 0.9, ink: [196, 26, 22] });
            let l = add(q, mul(n, 0.08));
            p.tube(p.at(l, y + 1.44), p.at(add(l, mul(n, 0.05)), y + 1.44), 0.045, 14, c(LAMP, 235, 30, 24));
            p.tube(p.at(add(l, mul(d, 0.34)), y + 1.44), p.at(add(l, mul(n, 0.012)), y + 1.44), 0.004, 5, c(STEEL, 0, 0, 0));
        }
        // 음료 자판기: 환한 진열창 뒤의 캔과 병
        3 => {
            let o = add(q, mul(n, 0.36));
            let col = [[24, 88, 166], [196, 34, 38], [32, 34, 38]][seed as usize % 3];
            p.cube(o, d, y, 0.52, 0.36, 1.84, tint(PAINT, col));
            let at = |k: f32| add(o, mul(n, 0.36 + k));
            let a0 = p.at(at(0.002), y);
            face(p, a0, r, n, -0.46, 0.20, 0.78, 1.74, c(LAMP, 150, 156, 160));
            for i in 0..4 {
                let h = 0.80 + i as f32 * 0.235;
                face(p, p_at(p.o, at(0.05), y), r, n, -0.46, 0.20, h - 0.018, h, c(PAINT, 236, 236, 236));
                for j in 0..7 {
                    let hue = [[206, 36, 38], [36, 120, 62], [240, 196, 44], [38, 84, 168], [226, 226, 224], [120, 66, 32], [236, 120, 30]][(i * 3 + j * 5 + seed as usize) % 7];
                    let b = add(at(0.035), mul(r, -0.415 + j as f32 * 0.093));
                    let tall = if i == 0 { 0.185 } else { 0.125 };
                    p.tube(p.at(b, y + h), p.at(b, y + h + tall), 0.029, 9, tint(PAINT, hue));
                }
            }
            g.wall(add(at(0.075), mul(r, -0.47)), add(at(0.075), mul(r, 0.21)), [y + 0.77; 2], [y + 1.75; 2], y, 0.0, n, c(GLASS, 0, 0, 0));
            for (u0, u1, v0, v1) in [(-0.49f32, 0.23f32, 0.74f32, 0.78f32), (-0.49, 0.23, 1.74, 1.78)] {
                let e = add(at(0.036), mul(r, (u0 + u1) * 0.5));
                p.cube(e, r, y + v0, (u1 - u0) * 0.5, 0.040, v1 - v0, c(PAINT, 40, 40, 42));
            }
            for u in [-0.48f32, 0.22] {
                p.cube(add(at(0.036), mul(r, u)), r, y + 0.76, 0.012, 0.040, 1.0, c(PAINT, 40, 40, 42));
            }
            face(p, a0, r, n, 0.28, 0.46, 1.16, 1.34, c(SCREEN, 3, 0, 0));
            face(p, a0, r, n, 0.30, 0.44, 0.98, 1.10, c(RUBBER, 24, 24, 26));
            face(p, a0, r, n, -0.34, 0.12, 0.26, 0.46, c(RUBBER, 12, 12, 14));
        }
        // 긴 의자
        _ => {
            let o = add(q, mul(n, 0.26));
            p.cube(o, d, y + 0.41, 0.95, 0.20, 0.035, c(PAINT, 170, 132, 92));
            for t in [-0.7f32, 0.0, 0.7] {
                p.cube(add(o, mul(d, t)), right(d), y, 0.17, 0.025, 0.41, c(STEEL, 0, 0, 0));
            }
        }
    }
}

/// 승강장: 문마다 바닥의 줄 서는 자리와 문 번호, 머리 위 노선 띠, 매단 이름판과 화면
#[allow(clippy::too_many_arguments)]
pub fn platform(net: &Metro, s: &Station, j: usize, p: &mut Pen, words: &mut Vec<Word>, tvs: &mut Vec<Tv>, v: f32, to: f32, room: f32, open: &[f32]) {
    let at = v - to * 0.07;
    let q = &s.sites[j];
    let l = &net.lines[q.line];
    let e = q.lp * 0.5;
    let head = PLAT + HEAD;
    let berth = berth_of(net, s, q, if q.island { to } else { v.signum() });
    let per = doors(l.car).len().max(1);
    let n = open.len();
    // 열차가 +u로 가는가: 첫 칸이 어느 쪽인가
    let fore = berth.map_or(1.0, |(k, m)| { let t = &l.tracks[k]; let a = t.dir(t.stops[m].s); let d = q.d(0.0); if a[0] as f32 * d[0] + a[1] as f32 * d[1] < 0.0 { -1.0 } else { 1.0 } });
    for (i, u) in open.iter().enumerate() {
        if u.abs() > e - 1.0 {
            continue;
        }
        let (d, r0) = (q.d(*u), q.rail(*u));
        let r = mul(right(d), -to);
        let y = r0 + PLAT;
        // 줄 서는 자리: 문 양옆의 두 줄
        for k in [-1.0f32, 1.0] {
            let (a, b) = (q.p(u + k * 1.02, v - to * 1.02), q.p(u + k * 1.42, v - to * 2.05));
            let g = norm(sub(b, a));
            let w = mul(right(g), 0.028);
            let z = [p.at(sub(a, w), y + 0.004), p.at(sub(b, w), y + 0.004), p.at(add(b, w), y + 0.004), p.at(add(a, w), y + 0.004)];
            p.quad(z, [[0.0; 2]; 4], [0.0, 1.0, 0.0], tint(PAINT, l.color.map(|c| (c as f32 * 0.7 + 60.0) as u8)));
        }
        // 문 번호: 칸-문. 띠의 아랫단에 작게
        let o = if fore > 0.0 { n - 1 - i } else { i };
        let org = p.o;
        let at2 = |du: f32, h: f32| p_at(org, q.p(u + du, at - to * 0.106), r0 + h);
        let e2 = [r[1], -r[0]];
        let kk = if dot(e2, d) > 0.0 { 1.0 } else { -1.0 };
        words.push(Word { at: at2(0.10 * kk, head + 0.022), face: r, text: format!("{}-{}", o / per + 1, o % per + 1), h: 0.040, wide: 0.2, ink: [30, 30, 32] });
        for x in 0..4 {
            face(p, at2((-0.16 + x as f32 * 0.045) * kk, head + 0.022), e2, r, -0.015, 0.015, -0.015, 0.015, c(PAINT, 120, 122, 124));
        }
        let Some((tk, m)) = berth else { continue };
        let t = &l.tracks[tk];
        let count = t.stops.len() as i32;
        let stop = |k: i32| { let j = m as i32 + k; if t.round { Some(&t.stops[j.rem_euclid(count) as usize].name) } else { usize::try_from(j).ok().and_then(|j| t.stops.get(j)).map(|s| &s.name) } };
        // 앞 역 → 이번 역 → 다음 역. 열차가 가는 쪽으로 화살표
        let way = if fore * kk > 0.0 { 1.0 } else { -1.0 };
        let base = |du: f32, h: f32, k: f32| { let v = at2(du * kk, h); [v[0] + r[0] * k, v[1], v[2] + r[1] * k] };
        let y1 = head + 0.215;
        if i % 2 == 0 {
            face(p, base(0.0, y1, 0.001), e2, r, -0.92, 0.92, -0.090, 0.090, c(PAINT, 232, 233, 231));
            let ink = [34, 34, 38];
            let code = if q.code.is_empty() { l.name.chars().take_while(|c| c.is_ascii_digit()).collect::<String>() } else { q.code.clone() };
            if !code.is_empty() {
                row(p, words, base(-0.215, y1, 0.002), r, 0.062, 0.12, &[Bit::Dot(code, l.color, WHITE)]);
            }
            words.push(Word { at: base(0.03, y1 + 0.012, 0.003), face: r, text: s.name.clone(), h: 0.105, wide: 0.36, ink });
            words.push(Word { at: base(0.03, y1 - 0.064, 0.003), face: r, text: s.en.clone(), h: 0.032, wide: 0.36, ink });
            if let Some(a) = stop(-1) {
                words.push(Word { at: base(-0.62 * way, y1, 0.003), face: r, text: a.clone(), h: 0.066, wide: 0.42, ink });
            }
            if let Some(b) = stop(1) {
                words.push(Word { at: base(0.64 * way, y1, 0.003), face: r, text: b.clone(), h: 0.066, wide: 0.42, ink });
                arrow_ink(p, base(0.0, y1, 0.003), e2, r, 0.345 * way, 0.075, if way > 0.0 { 3 } else { 2 }, c(PAINT, 34, 34, 38));
            }
        } else if i % 4 == 1 {
            // 노선 띠
            let c0 = base(0.0, y1, 0.001);
            face(p, c0, e2, r, -1.45, 1.45, -0.095, 0.095, c(PAINT, 244, 244, 242));
            face(p, base(0.0, y1, 0.003), e2, r, -1.36, 1.36, 0.012, 0.036, tint(PAINT, l.color));
            for x in 0..9i32 {
                let Some(name) = stop(x - 2) else { continue };
                let u2 = (-1.24 + x as f32 * 0.31) * way;
                let here = x == 2;
                let z = if here { 0.028 } else { 0.018 };
                face(p, base(0.0, y1, 0.005), e2, r, u2 - z, u2 + z, 0.024 - z, 0.024 + z, if here { c(PAINT, 214, 34, 30) } else { c(PAINT, 255, 255, 255) });
                words.push(Word { at: base(u2, y1 - 0.048, 0.005), face: r, text: name.clone(), h: if here { 0.056 } else { 0.045 }, wide: 0.29, ink: if here { [205, 24, 22] } else { [34, 34, 38] } });
            }
        }
        // 문과 문 사이의 붙박이 유리: 빛나는 광고판, 노선도
        let Some(nx) = open.get(i + 1) else { continue };
        let um = (u + nx) * 0.5;
        if um.abs() > e - 1.2 || nx - u < 3.4 {
            continue;
        }
        let (dm, rm) = (q.d(um), mul(right(q.d(um)), -to));
        let em = [rm[1], -rm[0]];
        let ym = q.rail(um) + PLAT;
        let w = |du: f32, k: f32| q.p(um + du, at - to * k);
        let seed = name_seed(&s.name).wrapping_add(i as u32 * 7 + (to > 0.0) as u32 * 3);
        match i % 4 {
            0 | 2 => {
                p.cube(w(0.0, 0.085), dm, ym + 0.22, 0.86, 0.045, 1.80, c(PAINT, 176, 178, 180));
                ad(p, w(0.0, 0.132), rm, em, ym + 0.30, 0.79, 1.62, seed);
                if i % 4 == 0 {
                    // 띠 위에 비스듬히 걸린 광고판
                    let h = ym + HEAD + 0.30;
                    if HEAD + 0.98 < room + 0.02 {
                        p.cube(w(0.0, 0.20), dm, h, 0.80, 0.06, 0.56, c(PAINT, 188, 190, 192));
                        ad(p, w(0.0, 0.262), rm, em, h + 0.03, 0.76, 0.50, seed.wrapping_add(3));
                    }
                }
            }
            k => {
                // 노선도 딱지
                let v = w(if k == 1 { 0.55 } else { -0.5 }, 0.060);
                poster(p, v, rm, em, ym + 1.05, 0.36, 0.86);
            }
        }
    }
    // 매단 판: 승강장 가운데로 스무 남짓 m마다
    let mid = v - to * if q.island { q.h - EDGE } else { WIDE * 0.52 };
    if room > 2.6 && (!q.island || to > 0.0) {
        let m = (q.lp / 26.0).floor().max(1.0) as i32;
        for i in 0..m {
            let u = (i as f32 + 0.5 - m as f32 * 0.5) * 26.0 + 4.0;
            let w = q.p(u, mid);
            let y = q.rail(u) + PLAT;
            if s.stairs.iter().any(|r| { let (c0, _) = closest(r.a, r.b(), w); len(sub(c0, w)) < r.hw + 2.2 }) {
                continue;
            }
            let d = q.d(u);
            let nos = [Bit::Text("나가는 곳".into(), GOLD, 0.95), Bit::Text("Exit".into(), GOLD, 0.62), Bit::Gap(0.15), dot_of(l), text(s.name.clone(), 1.0), text(s.en.clone(), 0.5)];
            hang(p, words, w, right(d), y + room - 0.62, 1.75, 0.34, y + room, 0.17, (&nos, d), Some(&nos));
            // 도착 안내
            let u2 = u + 8.0;
            for sg in if q.island { vec![-1.0f32, 1.0] } else { vec![v.signum()] } {
                let w = q.p(u2, if q.island { sg * (q.h - EDGE) * 0.45 } else { mid });
                if s.stairs.iter().any(|r| { let (c0, _) = closest(r.a, r.b(), w); len(sub(c0, w)) < r.hw + 1.4 }) {
                    continue;
                }
                let y = q.rail(u2) + PLAT + room - 0.80;
                for f in [1.0f32, -1.0] {
                    let n = mul(q.d(u2), f);
                    let w = add(w, mul(n, 0.05));
                    monitor(p, w, n, y, y + 0.80);
                    tvs.push(Tv { at: p.at(add(w, mul(n, 0.052)), y + 0.30), face: n, site: j, side: if q.island { sg } else { v.signum() } });
                }
            }
        }
    }
}
