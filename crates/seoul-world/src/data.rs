//! `assets/world` 자료 형식.
use crate::util::*;
use flate2::read::ZlibDecoder;
use serde::Deserialize;
use std::{io::Read, path::Path};

pub const TILE: f32 = 512.0;
pub const CELL: f32 = 16.0;
/// 지표 분류 격자 한 변의 칸 수 (2 m 간격).
pub const COVER: usize = 256;

#[derive(Deserialize, Clone, Debug)]
pub struct Runway {
    pub airport: String,
    #[serde(rename = "ref")]
    pub name: String,
    pub a: V2,
    pub b: V2,
    pub w: f32,
    pub y: f32,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Landmark {
    pub id: u32,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rect: Vec<V2>,
    /// 궁궐과 절의 전각이면 그 짜임 (halls.json)
    #[serde(default)]
    pub hall: Option<crate::palace::Jeon>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Place(pub String, pub String, pub f32, pub f32);

#[derive(Deserialize, Clone, Debug)]
pub struct Meta {
    pub tx0: i32,
    pub tx1: i32,
    pub tz0: i32,
    pub tz1: i32,
    pub nx: usize,
    pub nz: usize,
    pub far_n: usize,
    pub far_cell: f32,
    pub lat0: f64,
    pub lon0: f64,
    pub landmarks: Vec<Landmark>,
    pub places: Vec<Place>,
    pub runways: Vec<Runway>,
    pub names: Vec<String>,
}

/// 외벽 양식표와 간판 배색 (tools/looks.py).
#[derive(Deserialize, Clone, Debug)]
pub struct Looks {
    /// 셰이더로 그대로 보내는 값들
    pub rows: Vec<Vec<f32>>,
    pub names: std::collections::HashMap<String, u8>,
    kinds: std::collections::HashMap<String, Vec<u8>>,
    /// 체인별 간판 바탕색과 글자색 번호
    pub brands: Vec<([u8; 3], u8)>,
    pub inks: Vec<[u8; 3]>,
    /// 지도 자료에 아직 없는 건물
    pub extra: Vec<Extra>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Extra {
    pub p: Vec<V2>,
    pub s: u8,
    pub h: f32,
    pub lift: f32,
    pub m: Vec<(String, f32, u8, u8, bool)>,
}
/// 글자판의 차례와 글꼴별 글자 폭 (글자 크기에 대한 비).
#[derive(Deserialize, Clone, Debug)]
struct GlyphFile {
    chars: String,
    adv: Vec<Vec<f32>>,
}
pub struct Glyphs {
    at: std::collections::HashMap<char, u32>,
    adv: Vec<Vec<f32>>,
}
impl Glyphs {
    /// 글자판에서의 번호와 폭.
    pub fn get(&self, c: char, font: usize) -> Option<(u32, f32)> {
        let i = *self.at.get(&c)?;
        Some((i, self.adv[font][i as usize]))
    }
    pub fn width(&self, t: &str, font: usize) -> f32 {
        t.chars().map(|c| if c == ' ' { 0.3 } else { self.get(c, font).map_or(0.0, |g| g.1) }).sum()
    }
}

pub struct World {
    pub places: std::collections::HashMap<(i32, i32), Vec<crate::street::Place>>,
    pub meta: Meta,
    walls: std::collections::HashMap<(i32, i32), Vec<Fence>>,
    pub looks: Looks,
    pub glyphs: Glyphs,
    shops: (Vec<(u32, u32)>, Vec<u8>),
    pub heights: Vec<f32>,
    /// 길가를 노면에 맞춘 4 m 격자 (tools/03c_verge.py): 타일마다 몇 번째 묶음인지와, 묶음마다 128² 칸 (0.5 cm 단위)
    pub(crate) verge: (Vec<u32>, Vec<i16>),
    /// 마디 번호(Edge.a, b) → 거기 닿는 노면이 함께 따르는 기울기 (tools/tilt.py). 땅에 그대로 깔린 길이 닿는 마디는 없다
    pub(crate) tilt: std::collections::HashMap<u32, V2>,
    pub far: Vec<f32>,
    /// 16 m 간격 지표 분류 (먼 지형과 지도용). 타일당 32×32.
    pub cover16: Vec<u8>,
    pub bridges: Vec<crate::landmarks::Bridge>,
    pub monuments: Vec<Monument>,
    /// 학교·병원·공원 부지의 윤곽과, 타일마다 걸치는 것의 번호
    campus: (Vec<Vec<V2>>, std::collections::HashMap<(i32, i32), Vec<u32>>),
    /// 걸어 들어가는 큰 건물의 실내
    pub malls: Vec<crate::mall::Mall>,
    pub brook: Option<crate::brook::Brook>,
    pub metro: std::sync::Arc<crate::metro::Metro>,
    /// 아파트 단지마다 외벽 양식과 외벽에 쓰는 이름, 동의 자리(타일과 첫 꼭짓점) → 단지 번호 (tools/34_estates.py)
    estates: (Vec<(u8, String)>, std::collections::HashMap<(i32, i32, i16, i16), u16>),
    index: Vec<(u32, u32)>,
    blob: Vec<u8>,
    /// 타일 밖으로 걸치는 길 (terrain.rs의 rims)
    pub(crate) rims: std::sync::Mutex<std::collections::HashMap<(i32, i32), std::sync::Arc<Vec<Edge>>>>,
}

/// models/monuments.bin에 든 랜드마크 모형을 놓는 자리와 충돌 윤곽 (tools/19_landmarks.py가 적는다).
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Monument {
    pub part: String,
    pub x: f32,
    pub z: f32,
    /// 비어 있으면 이 자리의 땅 높이
    #[serde(default)]
    pub y: Option<f32>,
    /// 이 모형이 대신하는 world.json 랜드마크 번호 (0이면 없음)
    #[serde(default)]
    pub id: u32,
    /// 바닥 윤곽(월드 좌표), 아래와 위 높이(모형 바닥 기준)
    #[serde(default)]
    pub blocks: Vec<(Vec<V2>, f32, f32)>,
    /// 이 점을 덮은 지도의 건물은 모형이 대신한다
    #[serde(default)]
    pub clear: Vec<V2>,
    /// 이 점을 덮은 지도의 건물은 모형에 딸린 낮은 별관이다: [x, z, 높이]
    #[serde(default)]
    pub annex: Vec<[f32; 3]>,
    /// 땅을 파서 낸 길 (이화여대 ECC)
    #[serde(default)]
    pub valley: Option<Valley>,
}
/// a에서 b로 곧게 뻗은 파인 길: 반너비와 a에서 잰 거리마다의 바닥 높이
#[derive(Clone, Debug, Deserialize)]
pub struct Valley {
    pub a: V2,
    pub b: V2,
    pub w: f32,
    pub y: Vec<V2>,
}
impl Valley {
    pub fn bed(&self, x: f32, z: f32) -> Option<f32> {
        let d = sub(self.b, self.a);
        let l = len(d);
        let d = mul(d, 1.0 / l);
        let q = sub([x, z], self.a);
        let (s, u) = (dot(q, d), dot(q, right(d)));
        if s < 0.0 || s > l || u.abs() > self.w {
            return None;
        }
        let i = self.y.partition_point(|v| v[0] <= s).clamp(1, self.y.len() - 1);
        let (p, q) = (self.y[i - 1], self.y[i]);
        Some(lerp(p[1], q[1], ((s - p[0]) / (q[0] - p[0])).clamp(0.0, 1.0)))
    }
    /// 땅과 길의 면에서 파인 자리를 도려낸다
    pub fn carve(&self, o: V2, m: &mut crate::mesh::MeshBuf) {
        let d = sub(self.b, self.a);
        let l = len(d);
        let d = mul(d, 1.0 / l);
        let c = sub(mul(add(self.a, self.b), 0.5), o);
        if c[0] > -l && c[1] > -l && c[0] < TILE + l && c[1] < TILE + l {
            m.cut(c, d, l * 0.5, self.w);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Building {
    pub kind: u8,
    pub floors: u8,
    pub height: f32,
    /// 1층 바닥 높이
    pub base: f32,
    /// 벽이 닿는 가장 낮은 땅
    pub low: f32,
    /// 바닥에서 뜬 높이 (건물 일부가 위에 얹힌 경우).
    pub lift: f32,
    /// 1층이 기둥만 남기고 트인 높이 (필로티). 0이면 막힌 건물
    pub open: f32,
    pub label: u16,
    pub seed: u8,
    /// 월드 좌표가 아니라 타일 안의 좌표.
    pub pts: Vec<V2>,
    /// 외벽 양식 번호
    pub style: u8,
    /// 아파트 단지 번호
    pub estate: Option<u16>,
    /// 사진을 보고 따로 맞춘 건물인가
    pub hero: bool,
    pub shops: Vec<Shop>,
    pub marks: Vec<Mark>,
}
/// 건물에 든 실제 상호.
#[derive(Clone, Debug)]
pub struct Shop {
    pub name: String,
    pub brand: Option<u8>,
    /// 0 길가 1층, 1 낮은 층, 2 위층
    pub level: u8,
    /// 가게 안 모습 (0 모름, 1 식료품 2 카페 3 빵집 4 식당 5 옷 6 약국 7 상담실 8 술집 9 미용실 10 전자 11 잡화 12 빈 점포)
    pub trade: u8,
}
/// 이름난 건물에 붙은 큰 글자.
#[derive(Clone, Debug)]
pub struct Mark {
    pub text: String,
    pub size: f32,
    pub ink: u8,
    pub font: u8,
    /// 꼭대기면 true, 1층 위면 false
    pub top: bool,
}
#[derive(Clone, Debug)]
pub struct Edge {
    /// 0 고속 1 도시고속 2 대로 3 로 4 길 5 일반 6 골목 7 진입로 8 철도 9 보행 10 유도로
    pub k: u8,
    pub lanes: u8,
    pub flags: u8,
    pub width: f32,
    pub name: u16,
    pub a: u32,
    pub b: u32,
    pub trim: [f32; 2],
    /// 타일 안의 좌표와 높이. 높이가 NaN이면 지형을 따른다.
    pub pts: Vec<[f32; 3]>,
    pub vflags: Vec<u8>,
    /// 점마다 다른 포장 폭. width는 이 길의 대표 폭이다.
    pub wide: Vec<f32>,
}
impl Edge {
    /// 땅보다 낮은 물가 산책로: 사람만 다니고 따로 그리지 않는다
    pub const LOW: u16 = u16::MAX;
    pub fn low(&self) -> bool {
        self.name == Self::LOW
    }
    /// 시작에서 s(m) 떨어진 자리의 반폭.
    pub fn half_at(&self, s: f32) -> f32 {
        let mut left = s;
        for (p, w) in self.pts.windows(2).zip(self.wide.windows(2)) {
            let l = crate::util::len([p[1][0] - p[0][0], p[1][2] - p[0][2]]).max(1e-3);
            if left <= l {
                return crate::util::lerp(w[0], w[1], (left / l).max(0.0)) * 0.5;
            }
            left -= l;
        }
        self.wide.last().map_or(self.width, |w| *w) * 0.5
    }
    pub fn oneway(&self) -> bool {
        self.flags & 1 != 0
    }
    pub fn link(&self) -> bool {
        self.flags & 2 != 0
    }
    pub fn bridge(&self) -> bool {
        self.flags & 4 != 0
    }
    pub fn tunnel(&self) -> bool {
        self.flags & 8 != 0
    }
    pub fn signal(&self, end: usize) -> bool {
        self.flags & (16 << end) != 0
    }
    /// 신호 교차로에서 이 끝이 속한 방향 묶음 (0 또는 1).
    pub fn axis(&self, end: usize) -> u32 {
        (self.flags >> (6 + end)) as u32 & 1
    }
    /// 중앙버스전용차로가 있는 길.
    pub fn busway(&self) -> bool {
        self.lanes & 128 != 0
    }
    pub fn lane_count(&self) -> u32 {
        (self.lanes & 127) as u32
    }
    pub fn length(&self) -> f32 {
        self.pts.windows(2).map(|p| (p[1][0] - p[0][0]).hypot(p[1][2] - p[0][2])).sum()
    }
    pub fn drivable(&self) -> bool {
        self.k <= 7
    }
}
/// 땅에서 뜬 교차로에서 두 길 사이를 메우는 둥근 모퉁이. 세모마다 점 높이가 있다.
#[derive(Clone, Debug)]
pub struct Fill {
    pub k: u8,
    pub bridge: bool,
    pub tris: Vec<[V3; 3]>,
    /// 길에 닿지 않는 바깥 변 (안쪽이 한 방향으로 놓인다)
    pub rims: Vec<Vec<V3>>,
}
impl Fill {
    /// 위에서 본 p가 이 면에 들면(여유 r) 그 자리의 높이와 법선. 가장 깊이 품은 세모를 쓰고, 바깥으로 뻗은 자리는 가장자리 높이를 그대로 쓴다
    pub fn at(&self, p: V2, r: f32) -> Option<(f32, V3)> {
        let mut best: Option<(f32, [f32; 3], &[V3; 3])> = None;
        for t in &self.tris {
            let q = t.map(|v| [v[0], v[2]]);
            // 가는 세모는 변을 늘인 선까지의 거리가 끝을 한참 지나서도 짧다: 먼저 둘레 상자로 거른다
            if (0..2).any(|k| p[k] < q[0][k].min(q[1][k]).min(q[2][k]) - r || p[k] > q[0][k].max(q[1][k]).max(q[2][k]) + r) { continue }
            let d = cross(sub(q[1], q[0]), sub(q[2], q[0]));
            if d.abs() < 1e-4 { continue }
            let edge = |i: usize| { let (a, b) = (q[(i + 1) % 3], q[(i + 2) % 3]); let c = cross(sub(b, a), sub(p, a)); (c / d, c * d.signum() / len(sub(b, a)).max(1e-3)) };
            let e = [edge(0), edge(1), edge(2)];
            let m = e.iter().fold(f32::MAX, |m, v| m.min(v.1));
            if m < -r || best.as_ref().is_some_and(|b| b.0 >= m) { continue }
            best = Some((m, e.map(|v| v.0), t));
        }
        best.map(|(_, e, t)| {
            let e = e.map(|v| v.max(0.0));
            let s = (e[0] + e[1] + e[2]).max(1e-6);
            let n = cross3(sub3(t[1], t[0]), sub3(t[2], t[0]));
            ((e[0] * t[0][1] + e[1] * t[1][1] + e[2] * t[2][1]) / s, norm3(if n[1] < 0.0 { mul3(n, -1.0) } else { n }))
        })
    }
}
#[derive(Clone, Debug)]
pub struct Poly {
    pub rings: Vec<Vec<V2>>,
}
#[derive(Clone, Debug)]
pub struct Water {
    pub level: f32,
    pub sloped: bool,
    pub poly: Poly,
}
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub t: u8,
    pub x: f32,
    pub z: f32,
    pub ang: f32,
    pub par: u8,
}
/// 문 앞과 문간을 가로지르는 지도의 담을 걷어 내고, 남은 담의 끝을 문의 양옆에 붙인다
fn join_gate(walls: &mut std::collections::HashMap<(i32, i32), Vec<Fence>>, c: V2, j: &crate::palace::Jeon) {
    let (d, f) = (j.d, right(j.d));
    let deck = j.deck.first().copied().unwrap_or([j.w[0] + 2.0, -j.w[1] - 2.0, j.w[1] + 2.5, 0.0]);
    let at = |q: V2| [dot(sub(q, c), d), dot(sub(q, c), f)];
    let hit = |q: V2| { let p = at(q); p[0].abs() < deck[0].max(j.w[0] + 2.0) + 0.6 && p[1] > deck[1].min(-j.w[1] - 2.0) && p[1] < deck[2] + 1.0 };
    let mut ends: [Option<(f32, V2, Fence)>; 2] = [None, None];
    let mut gone = vec![];
    for (t, v) in walls.iter_mut() {
        let o = [t.0 as f32 * TILE, t.1 as f32 * TILE];
        if len(sub(add(o, [TILE * 0.5; 2]), c)) > TILE {
            continue;
        }
        v.retain(|w| {
            let away = !matches!(w.k, 0 | 1 | 4) || !hit(add(o, mul(add(w.a, w.b), 0.5)));
            if !away {
                gone.push((add(o, w.a), add(o, w.b), *w));
            }
            away
        });
    }
    if gone.is_empty() {
        return;
    }
    // 걷어 낸 줄의 끝: 다른 토막과 이어지지 않은 점 가운데 양쪽에서 가장 먼 것
    for (i, (a, b, w)) in gone.iter().enumerate() {
        for q in [*a, *b] {
            if gone.iter().enumerate().any(|(k, g)| k != i && (len(sub(g.0, q)) < 0.05 || len(sub(g.1, q)) < 0.05)) {
                continue;
            }
            let u = at(q)[0];
            let s = &mut ends[(u > 0.0) as usize];
            if u.abs() > j.w[0] + 1.2 && s.as_ref().is_none_or(|e| u.abs() > e.0) {
                *s = Some((u.abs(), q, *w));
            }
        }
    }
    for (i, e) in ends.into_iter().enumerate() {
        let Some((_, q, w)) = e else { continue };
        let s = i as f32 * 2.0 - 1.0;
        let g = add(c, mul(d, s * (j.w[0] + 0.35)));
        let n = (len(sub(q, g)) / 5.0).ceil().max(1.0);
        for k in 0..n as i32 {
            let p = |k: f32| add(g, mul(sub(q, g), k / n));
            let (a, b) = (p(k as f32), p(k as f32 + 1.0));
            let t = (((a[0] + b[0]) * 0.5 / TILE).floor() as i32, ((a[1] + b[1]) * 0.5 / TILE).floor() as i32);
            let o = [t.0 as f32 * TILE, t.1 as f32 * TILE];
            walls.entry(t).or_default().push(Fence { a: sub(a, o), b: sub(b, o), s: len(sub(a, g)), ..w });
        }
    }
}
/// 담장 한 토막. 타일 좌표.
#[derive(Clone, Copy)]
pub struct Fence {
    /// 0 궁궐 담 1 성곽 2 옹벽 3 방음벽 4 기와 담 5 벽돌·콘크리트 담 6~8 집 담장(벽돌, 블록, 미장)
    pub k: u8,
    pub h: f32,
    pub a: V2,
    pub b: V2,
    /// 담이 시작된 곳에서 a까지의 길이
    pub s: f32,
}
pub struct TileData {
    pub walls: Vec<Fence>,
    pub homes: Vec<crate::yard::Home>,
    pub tx: i32,
    pub tz: i32,
    pub cover: Vec<u8>,
    pub buildings: Vec<Building>,
    pub edges: Vec<Edge>,
    pub sidewalks: Vec<Poly>,
    /// 모퉁이의 굽은 경계석 안쪽: (길 등급, 모양)
    pub corners: Vec<(u8, Poly)>,
    /// 땅에서 뜬 교차로의 둥근 모퉁이
    pub fills: Vec<Fill>,
    /// 이웃 타일의 길이 이 타일로 뻗은 토막: 두 끝, 반폭, 높이 (땅 위면 NaN)
    pub beside: Vec<(V2, V2, f32, f32)>,
    pub waters: Vec<Water>,
    pub points: Vec<Point>,
    pub exits: Vec<crate::street::Exit>,
    pub stops: Vec<crate::street::Stop>,
}
impl TileData {
    pub fn origin(&self) -> V2 {
        [self.tx as f32 * TILE, self.tz as f32 * TILE]
    }
    /// 타일 안 좌표의 지표 분류 원값 (하위 5비트=종류, 32=도로, 128=건물).
    pub fn cover_at(&self, x: f32, z: f32) -> u8 {
        let i = ((x * 0.5) as i32).clamp(0, COVER as i32 - 1) as usize;
        let j = ((z * 0.5) as i32).clamp(0, COVER as i32 - 1) as usize;
        self.cover[j * COVER + i]
    }
}

/// 큰길을 가장 넓게 마주 본 벽 앞의 땅 높이
fn front(pts: &[V2], cover: &[u8], ground: impl Fn(V2) -> f32) -> Option<f32> {
    let at = |p: V2| if (0.0..TILE).contains(&p[0]) && (0.0..TILE).contains(&p[1]) { cover[(p[1] * 0.5) as usize * COVER + (p[0] * 0.5) as usize] } else { 128 };
    let mut best = (0.0, None);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let l = len(sub(b, a));
        if l < 4.0 { continue }
        let mid = mul(add(a, b), 0.5);
        let n = right(mul(sub(b, a), 1.0 / l));
        let n = if crate::util::inside(pts, add(mid, mul(n, 0.3))) { mul(n, -1.0) } else { n };
        let see = [2.0f32, 4.0, 7.0].map(|k| at(add(mid, mul(n, k))));
        if see[0] & 128 != 0 || !see.iter().any(|v| v & 128 == 0 && (v & 32 != 0 || v & 31 == 9)) { continue }
        let score = l.min(40.0) * if see.iter().any(|v| v & 160 == 0 && v & 31 == 9) { 2.5 } else { 1.0 };
        if score > best.0 {
            let y = [0.15f32, 0.5, 0.85].iter().map(|f| ground(add(add(a, mul(sub(b, a), *f)), mul(n, 0.8)))).fold(f32::MIN, f32::max);
            best = (score, Some(y));
        }
    }
    best.1
}
/// 단지 표를 읽는다.
#[allow(clippy::type_complexity)]
fn estates(dir: &Path, looks: &Looks) -> Result<(Vec<(u8, String)>, std::collections::HashMap<(i32, i32, i16, i16), u16>), String> {
    #[derive(serde::Deserialize)]
    struct Raw {
        e: Vec<(String, String)>,
        t: std::collections::HashMap<String, Vec<i32>>,
    }
    let b = std::fs::read(dir.join("estates.json.z")).map_err(|e| e.to_string())?;
    let raw: Raw = serde_json::from_slice(&inflate(&b).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let names = raw.e.into_iter().map(|(s, t)| (looks.names.get(&s).copied().unwrap_or(0), t)).collect();
    let mut at = std::collections::HashMap::new();
    for (k, v) in raw.t {
        let Some((x, z)) = k.split_once(',').and_then(|(x, z)| Some((x.parse().ok()?, z.parse().ok()?))) else { continue };
        at.extend(v.chunks_exact(3).map(|c| ((x, z, c[0] as i16, c[1] as i16), c[2] as u16)));
    }
    Ok((names, at))
}
impl Looks {
    /// 이름 없는 건물은 종류 안에서 난수로 고른다.
    fn pick(&self, kind: u8, seed: u8) -> u8 {
        let v = self.kinds.get(&kind.to_string()).map_or(&[][..], |v| v);
        v.get(seed as usize * 37 % 251 % v.len().max(1)).copied().unwrap_or(0)
    }
}

struct Rd<'a>(&'a [u8], usize);
impl Rd<'_> {
    fn n<const N: usize>(&mut self) -> [u8; N] {
        let mut o = [0; N];
        if let Some(s) = self.0.get(self.1..self.1 + N) {
            o.copy_from_slice(s);
        }
        self.1 += N;
        o
    }
    fn u8(&mut self) -> u8 {
        self.n::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.n())
    }
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.n())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.n())
    }
    fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.n())
    }
    fn ring(&mut self, n: usize) -> Vec<V2> {
        (0..n).map(|_| [self.i16() as f32 / 32.0, self.i16() as f32 / 32.0]).collect()
    }
    fn poly(&mut self) -> Poly {
        let r = self.u8();
        Poly { rings: (0..r).map(|_| { let n = self.u16() as usize; self.ring(n) }).collect() }
    }
}

fn inflate(b: &[u8]) -> Result<Vec<u8>, String> {
    let mut o = Vec::new();
    ZlibDecoder::new(b).read_to_end(&mut o).map_err(|e| e.to_string())?;
    Ok(o)
}
fn undelta(b: &[u8], w: usize, s: f32) -> Vec<f32> {
    let mut o = Vec::with_capacity(b.len() / 2);
    for r in b.chunks_exact(w * 2) {
        let mut a = 0i16;
        for c in r.chunks_exact(2) {
            a = a.wrapping_add(i16::from_le_bytes([c[0], c[1]]));
            o.push(a as f32 * s);
        }
    }
    o
}

impl World {
    /// 단지 외벽에 쓰는 이름
    pub fn estate(&self, b: &Building) -> &str {
        b.estate.map_or("", |e| &self.estates.0[e as usize].1)
    }
    pub fn load(dir: &Path) -> Result<World, String> {
        let rd = |f: &str| std::fs::read(dir.join(f)).map_err(|e| format!("{}: {e}", dir.join(f).display()));
        let mut meta: Meta = serde_json::from_slice(&rd("world.json")?).map_err(|e| e.to_string())?;
        let mut halls: Vec<Landmark> = serde_json::from_slice(&rd("halls.json")?).map_err(|e| e.to_string())?;
        let mut heights = undelta(&inflate(&rd("terrain.bin")?)?, meta.nx, 1.0 / 32.0);
        level(&mut heights, &meta, &mut halls);
        meta.landmarks.extend(halls);
        let verge = rd("verge.bin").ok().and_then(|b| {
            let n = 4 + (meta.tx1 - meta.tx0) as usize * (meta.tz1 - meta.tz0) as usize * 4;
            let at = b.get(4..n)?.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            Some((at, inflate(&b[n..]).ok()?.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()))
        }).unwrap_or_default();
        let tilt = rd("tilt.bin").ok().and_then(|b| {
            let b = inflate(&b).ok()?;
            let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
            let g = |i: usize| i16::from_le_bytes([b[4 + n * 4 + i * 2], b[5 + n * 4 + i * 2]]) as f32 / 32768.0;
            (b.len() >= 4 + n * 8).then(|| (0..n).map(|i| (u32::from_le_bytes([b[4 + i * 4], b[5 + i * 4], b[6 + i * 4], b[7 + i * 4]]), [g(i * 2), g(i * 2 + 1)])).collect())
        }).unwrap_or_default();
        let far = undelta(&inflate(&rd("far.bin")?)?, meta.far_n, 1.0 / 8.0);
        let index: Vec<_> = rd("tiles.idx")?
            .chunks_exact(8)
            .map(|c| (u32::from_le_bytes([c[0], c[1], c[2], c[3]]), u32::from_le_bytes([c[4], c[5], c[6], c[7]])))
            .collect();
        let cover16 = inflate(&rd("cover16.bin")?)?;
        let n = ((meta.tx1 - meta.tx0) * (meta.tz1 - meta.tz0)) as usize;
        if heights.len() != meta.nx * meta.nz || index.len() != n || cover16.len() != n * 1024 {
            return Err("지도 자료의 크기가 맞지 않습니다. 자료를 다시 내려받아 주세요.".into());
        }
        let bridges = serde_json::from_slice(&rd("bridges.json")?).map_err(|e| e.to_string())?;
        let grounds: Vec<Vec<V2>> = rd("campus.json").ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut at_tile = std::collections::HashMap::<(i32, i32), Vec<u32>>::new();
        for (i, r) in grounds.iter().enumerate() {
            let k = |f: fn(f32, f32) -> f32, a: usize| (r.iter().map(|p| p[a]).reduce(f).unwrap_or(0.0) / TILE).floor() as i32;
            for tz in k(f32::min, 1)..=k(f32::max, 1) {
                for tx in k(f32::min, 0)..=k(f32::max, 0) {
                    at_tile.entry((tx, tz)).or_default().push(i as u32);
                }
            }
        }
        let campus = (grounds, at_tile);
        let monuments = serde_json::from_slice(&rd("monuments.json")?).map_err(|e| e.to_string())?;
        let looks = serde_json::from_slice(&rd("looks.json")?).map_err(|e| e.to_string())?;
        let g: GlyphFile = serde_json::from_slice(&rd("glyphs.json")?).map_err(|e| e.to_string())?;
        let glyphs = Glyphs { at: g.chars.chars().enumerate().map(|(i, c)| (c, i as u32)).collect(), adv: g.adv };
        let sb = rd("signs.bin")?;
        let at = sb.get(..n * 8).ok_or("간판 자료의 크기가 맞지 않습니다.")?.chunks_exact(8).map(|c| (u32::from_le_bytes([c[0], c[1], c[2], c[3]]), u32::from_le_bytes([c[4], c[5], c[6], c[7]]))).collect();
        // 지하철 출입구와 버스 정류장 (이름, 번호)
        let mut places: std::collections::HashMap<(i32, i32), Vec<_>> = Default::default();
        for l in String::from_utf8_lossy(&inflate(&rd("stops.tsv.z")?)?).lines() {
            let v: Vec<&str> = l.split('\t').collect();
            let [k, x, z, name, no, lines, ref more @ ..] = v[..] else { continue };
            let (Ok(x), Ok(z)) = (x.parse::<f32>(), z.parse::<f32>()) else { continue };
            places.entry(((x / TILE).floor() as i32, (z / TILE).floor() as i32)).or_default().push(crate::street::Place { exit: k == "E", at: [x, z], name: name.into(), no: no.into(), lines: lines.into(), more: more.iter().map(|s| s.to_string()).collect() });
        }
        let mut walls: std::collections::HashMap<(i32, i32), Vec<Fence>> = Default::default();
        for l in String::from_utf8_lossy(&inflate(&rd("walls.tsv.z")?)?).lines() {
            let v: Vec<&str> = l.split('\t').collect();
            let [k, h, p] = v[..] else { continue };
            let (Ok(k), Ok(h)) = (k.parse::<u8>(), h.parse::<f32>()) else { continue };
            let p: Vec<V2> = p.split(' ').filter_map(|q| q.split_once(',')).filter_map(|(x, z)| Some([x.parse().ok()?, z.parse().ok()?])).collect();
            let mut s = 0.0;
            for q in p.windows(2) {
                let l = len(sub(q[1], q[0]));
                let n = (l / 5.0).ceil().max(1.0);
                for i in 0..n as i32 {
                    let at = |i: f32| add(q[0], mul(sub(q[1], q[0]), i / n));
                    let (a, b) = (at(i as f32), at(i as f32 + 1.0));
                    let t = (((a[0] + b[0]) * 0.5 / TILE).floor() as i32, ((a[1] + b[1]) * 0.5 / TILE).floor() as i32);
                    let o = [t.0 as f32 * TILE, t.1 as f32 * TILE];
                    walls.entry(t).or_default().push(Fence { k, h, a: sub(a, o), b: sub(b, o), s: s + l * i as f32 / n });
                }
                s += l;
            }
        }
        for l in &meta.landmarks {
            if let Some(j) = l.hall.as_ref().filter(|j| j.fill == "door") {
                join_gate(&mut walls, [l.x, l.z], j);
            }
        }
        let brook = rd("stream.json")?;
        let metro = std::sync::Arc::new(crate::metro::Metro::load(dir)?);
        let malls = crate::mall::load(dir)?;
        let estates = estates(dir, &looks)?;
        let mut w = World { estates, malls, metro, brook: None, places, walls, meta, looks, glyphs, shops: (at, sb[n * 8..].to_vec()), heights, verge, tilt, far, cover16, bridges, monuments, campus, index, blob: { let mut b = rd("tiles.bin")?; if let Ok(r) = rd("tiles.bin.2") { b.extend(r) } b }, rims: Default::default() };
        for i in 0..w.monuments.len() {
            let (x, z) = (w.monuments[i].x, w.monuments[i].z);
            let y = w.height(x, z);
            w.monuments[i].y.get_or_insert(y);
        }
        w.brook = Some(crate::brook::Brook::load(&brook, |x, z| w.height(x, z))?);
        Ok(w)
    }
    pub fn has_tile(&self, tx: i32, tz: i32) -> bool {
        let m = &self.meta;
        tx >= m.tx0 && tx < m.tx1 && tz >= m.tz0 && tz < m.tz1
    }
    /// 손으로 지은 랜드마크 모형이 그 자리에 서 있어 치워야 할 지도의 건물인가
    fn replaced(&self, o: V2, b: &Building) -> bool {
        let (min, max) = crate::collide::bounds(&b.pts);
        let mid = add(o, mul(add(min, max), 0.5));
        let c = mul(b.pts.iter().fold([0.0; 2], |a, p| add(a, *p)), 1.0 / b.pts.len() as f32);
        if self.meta.landmarks.iter().any(|l| {
            l.hall.as_ref().is_some_and(|j| {
                let q = sub(add(o, c), [l.x, l.z]);
                dot(q, j.d).abs() < j.w[0] + j.over - 0.5 && dot(q, right(j.d)).abs() < j.w[1] + j.over - 0.5
            })
        }) {
            return true;
        }
        if self.monuments.iter().flat_map(|m| &m.clear).any(|q| crate::util::inside(&b.pts, sub(*q, o))) {
            return true;
        }
        if b.pts.len() > 10 && self.monuments.iter().filter_map(|m| m.valley.as_ref()).any(|v| {
            let wide = Valley { w: v.w + 4.0, ..v.clone() };
            b.pts.iter().filter(|p| wide.bed(o[0] + p[0], o[1] + p[1]).is_some()).count() >= 3
        }) {
            return true;
        }
        let near = |m: &&Monument| !matches!(m.part.as_str(), "ntower" | "mast" | "sevit" | "banpo") && len(sub([m.x, m.z], mid)) < 260.0;
        self.monuments.iter().filter(near).any(|m| {
            let c = mul(b.pts.iter().fold([0.0; 2], |a, p| add(a, *p)), 1.0 / b.pts.len() as f32);
            let hit = |q: V2| m.blocks.iter().any(|(p, _, y1)| *y1 > 6.0 && crate::util::inside(p, q));
            // 꼭짓점을 가운데로 조금 당겨 재서, 맞닿은 이웃 건물은 남긴다
            if b.pts.iter().filter(|p| hit(add(o, add(c, mul(sub(**p, c), 0.82))))).count() * 10 >= b.pts.len() * 6 {
                return true;
            }
            // 오목한 건물은 넓이로 잰다
            let (mut all, mut on) = (0, 0);
            for i in 0..100 {
                let q = add(min, [(max[0] - min[0]) * ((i % 10) as f32 + 0.5) / 10.0, (max[1] - min[1]) * ((i / 10) as f32 + 0.5) / 10.0]);
                if crate::util::inside(&b.pts, q) {
                    all += 1;
                    on += hit(add(o, q)) as i32;
                }
            }
            all > 3 && on * 10 >= all * 6
        })
    }
    /// 스스로 그리는 노선의 땅 위 선로와 겹치는 것을 치운다: 지도의 철길 가운데 우리 선로와 같은 것을 지운다. 찻길은 도로를 만들 때 이미 비켜 두었다 (tools/rails.py).
    fn beside_rails(&self, o: V2, edges: Vec<Edge>) -> Vec<Edge> {
        let near = |p: &crate::util::V3, r: f32| {
            let q = [o[0] + p[0], o[1] + p[2]];
            self.metro.lines.iter().filter(|l| l.own).flat_map(|l| &l.tracks).filter_map(|t| t.above(q, r)).min_by(|a, b| len(sub(a.0, q)).total_cmp(&len(sub(b.0, q)))).map(|(c, y)| (sub(q, c), y))
        };
        let mut out = vec![];
        for e in edges {
            if e.k == 8 {
                let on: Vec<bool> = e.pts.iter().map(|p| near(p, 5.0).is_some()).collect();
                if !on.contains(&true) {
                    out.push(e);
                    continue;
                }
                // 겹치지 않는 토막만 남긴다
                let mut i = 0;
                while i < on.len() {
                    let j = (i..on.len()).find(|j| on[*j]).unwrap_or(on.len());
                    if j - i > 2 {
                        out.push(Edge { pts: e.pts[i..j].to_vec(), vflags: e.vflags[i..j].to_vec(), wide: e.wide[i..j].to_vec(), trim: [if i == 0 { e.trim[0] } else { 0.0 }, if j == on.len() { e.trim[1] } else { 0.0 }], ..e.clone() });
                    }
                    i = j + 1;
                }
                continue;
            }
            out.push(e);
        }
        out
    }
    /// 지표 분류만 빨리 읽는다: 옆 타일의 가장자리 칸을 볼 때 쓴다
    pub fn cover_raw(&self, tx: i32, tz: i32) -> Option<Vec<u8>> {
        let m = &self.meta;
        if !self.has_tile(tx, tz) {
            return None;
        }
        let (o, l) = self.index[((tz - m.tz0) * (m.tx1 - m.tx0) + tx - m.tx0) as usize];
        let mut c = vec![0; COVER * COVER];
        ZlibDecoder::new(self.blob.get(o as usize..(o + l) as usize)?).read_exact(&mut c).ok()?;
        Some(c)
    }
    pub fn tile(&self, tx: i32, tz: i32) -> Option<TileData> {
        let m = &self.meta;
        if !self.has_tile(tx, tz) {
            return None;
        }
        let (o, l) = self.index[((tz - m.tz0) * (m.tx1 - m.tx0) + tx - m.tx0) as usize];
        let raw = inflate(self.blob.get(o as usize..(o + l) as usize)?).ok()?;
        let mut r = Rd(&raw, COVER * COVER);
        let cover = raw.get(..COVER * COVER)?.to_vec();
        let nb = r.u32();
        let mut buildings: Vec<Building> = (0..nb)
            .map(|_| {
                let (kind, floors, h, base, lift, label, seed, n) = (r.u8(), r.u8(), r.u16(), r.i16(), r.u16(), r.u16(), r.u8(), r.u8());
                let pts = r.ring(n as usize);
                let low = base as f32 / 16.0;
                // 비탈에서는 둘레 땅의 70% 지점을 1층 바닥으로 삼는다: 낮은 쪽은 기단이 드러나고 높은 쪽은 조금 묻힌다
                let o = [tx as f32 * TILE, tz as f32 * TILE];
                let mut g: Vec<f32> = (0..pts.len()).flat_map(|i| { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); [a, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]] }).map(|p| self.height(o[0] + p[0], o[1] + p[1])).collect();
                g.sort_by(f32::total_cmp);
                // 전각 둘레에서 땅을 고른 자리는 적어 둔 바닥보다 낮을 수 있다
                let low = if g.first().is_some_and(|v| *v < low - 0.3) { g[0] - 0.3 } else { low };
                let base = g.get(g.len() * 7 / 10).copied().unwrap_or(low).clamp(low, low + 4.0) + 0.12;
                // 길에 면한 가게와 사무실은 큰길 쪽 앞땅이 1층 바닥이다. 뒤쪽 언덕을 따라 올라앉으면 길에서는 민짜 기단만 보인다
                let base = if matches!(kind, 0 | 4 | 5 | 10) && lift == 0 { front(&pts, &cover, |p| self.height(o[0] + p[0], o[1] + p[1])).map_or(base, |y| base.min(y + 0.14).max(low)) } else { base };
                let estate = if matches!(kind, 3 | 10) { pts.first().and_then(|p| self.estates.1.get(&(tx, tz, (p[0] * 32.0) as i16, (p[1] * 32.0) as i16)).copied()) } else { None };
                Building { kind, floors, estate, height: h as f32 / 16.0, base, low: low.min(base), lift: lift as f32 / 16.0, open: 0.0, label, seed, pts, style: estate.map_or_else(|| self.looks.pick(kind, seed), |e| self.estates.0[e as usize].0), hero: false, shops: vec![], marks: vec![] }
            })
            .collect();
        self.dress(tx, tz, &mut buildings);
        let o = [tx as f32 * TILE, tz as f32 * TILE];
        buildings.retain(|b| b.height > 0.0 && !self.replaced(o, b));
        for q in self.monuments.iter().flat_map(|m| &m.annex) {
            for b in buildings.iter_mut().filter(|b| crate::util::inside(&b.pts, sub([q[0], q[1]], o))) {
                (b.kind, b.height, b.floors) = (7, q[2], (q[2] / 3.9) as u8);
                b.style = self.looks.pick(7, b.seed);
            }
        }
        // 학교·병원·공원 안의 쓰임을 모르는 건물은 간판 달린 상가나 빌라가 아니다
        for i in self.campus.1.get(&(tx, tz)).into_iter().flatten() {
            let ring = &self.campus.0[*i as usize];
            for b in buildings.iter_mut().filter(|b| b.kind <= 2 && b.marks.len() < 3 && b.lift == 0.0) {
                let n = b.pts.len().max(1) as f32;
                let c = b.pts.iter().fold([0.0; 2], |s, p| add(s, mul(*p, 1.0 / n)));
                if crate::util::inside(ring, add(o, c)) {
                    b.kind = 7;
                    b.style = self.looks.pick(7, b.seed);
                }
            }
        }
        let ne = r.u32();
        let edges: Vec<Edge> = (0..ne)
            .map(|_| {
                let (k, lanes, flags, w, name, a, b, t0, t1, n) = (r.u8(), r.u8(), r.u8(), r.u16(), r.u16(), r.u32(), r.u32(), r.u8(), r.u8(), r.u16() as usize);
                let pts = (0..n)
                    .map(|_| {
                        let (x, z, y) = (r.i16(), r.i16(), r.i16());
                        [x as f32 / 16.0, if y == i16::MIN { f32::NAN } else { y as f32 / 32.0 }, z as f32 / 16.0]
                    })
                    .collect();
                let vflags = (0..n).map(|_| r.u8()).collect();
                let wide = (0..n).map(|_| r.u16() as f32 / 128.0).collect();
                Edge { k, lanes, flags, width: w as f32 / 32.0, name, a, b, trim: [t0 as f32 / 4.0, t1 as f32 / 4.0], pts, vflags, wide }
            })
            .collect();
        let mut edges = self.beside_rails([tx as f32 * TILE, tz as f32 * TILE], edges);
        let o = [tx as f32 * TILE, tz as f32 * TILE];
        for v in self.monuments.iter().filter_map(|m| m.valley.as_ref()) {
            edges.retain(|e| e.pts.iter().filter(|p| v.bed(o[0] + p[0], o[1] + p[2]).is_some()).count() * 3 < e.pts.len());
        }
        let ns = r.u16();
        let sidewalks = (0..ns).map(|_| r.poly()).collect();
        let nw = r.u16();
        let waters = (0..nw).map(|_| { let s = r.u8(); let l = r.f32(); Water { level: l, sloped: s == 1, poly: r.poly() } }).collect();
        let np = r.u32();
        let points = (0..np)
            .map(|_| {
                let (t, x, z, a, par) = (r.u8(), r.i16(), r.i16(), r.u8(), r.u8());
                Point { t, x: x as f32 / 32.0, z: z as f32 / 32.0, ang: a as f32 / 256.0 * std::f32::consts::TAU, par }
            })
            .collect();
        let nc = r.u16();
        let corners = (0..nc).map(|_| (r.u8(), r.poly())).collect();
        let nf = r.u16();
        let fills = (0..nf)
            .map(|_| {
                let (k, bridge, n) = (r.u8(), r.u8() != 0, r.u16());
                let v = |r: &mut Rd| -> V3 {
                    let (x, z) = (r.i16() as f32 / 32.0, r.i16() as f32 / 32.0);
                    [x, r.f32(), z]
                };
                let tris = (0..n).map(|_| [v(&mut r), v(&mut r), v(&mut r)]).collect();
                let nr = r.u8();
                Fill { k, bridge, tris, rims: (0..nr).map(|_| { let n = r.u16(); (0..n).map(|_| v(&mut r)).collect() }).collect() }
            })
            .collect();
        let nb = r.u32();
        let beside: Vec<(V2, V2, f32, f32)> = (0..nb).map(|_| { let v: [f32; 6] = std::array::from_fn(|_| r.i16() as f32); ([v[0] / 16.0, v[1] / 16.0], [v[2] / 16.0, v[3] / 16.0], v[4] / 128.0, if v[5] < -32700.0 { f32::NAN } else { v[5] / 32.0 }) }).collect();
        if r.1 != raw.len() {
            return None;
        }
        // 큰길가 보도와 건물 사이의 빈 땅은 보도블록으로 이어진다 (칸 열둘, 24 m까지)
        let mut cover = cover;
        for _ in 0..12 {
            let old = cover.clone();
            for j in 1..COVER - 1 {
                for i in 1..COVER - 1 {
                    let k = j * COVER + i;
                    if old[k] == 0 && [k - 1, k + 1, k - COVER, k + COVER].iter().any(|n| matches!(old[*n] & 159, 9 | 6) && old[*n] & 32 == 0) {
                        cover[k] = 6;
                    }
                }
            }
        }
        // 길이 지나는 곳은 문으로 보고 비운다
        let road = |p: V2| cover[((p[1] * 0.5) as usize).min(COVER - 1) * COVER + ((p[0] * 0.5) as usize).min(COVER - 1)] & 32 != 0;
        // 낮은 고가나 다리목이 위로 지나는 자리에서 담장이 노면을 뚫고 올라오지 않게 한다
        let above = |p: V2, h: f32| {
            let g = self.height(tx as f32 * TILE + p[0], tz as f32 * TILE + p[1]);
            let hit = |a: V2, b: V2, w: f32, y: f32| y > g - 0.5 && y < g + h + 1.2 && len(sub(closest(a, b, p).0, p)) < w + 0.4;
            edges.iter().filter(|e| e.k <= 8).any(|e| (1..e.pts.len()).any(|i| {
                let (a, b) = (e.pts[i - 1], e.pts[i]);
                !a[1].is_nan() && !b[1].is_nan() && hit([a[0], a[2]], [b[0], b[2]], e.wide[i - 1].max(e.wide[i]) * 0.5, a[1].min(b[1]))
            })) || beside.iter().any(|q| !q.3.is_nan() && hit(q.0, q.1, q.2, q.3))
        };
        let walls = self.walls.get(&(tx, tz)).map_or(vec![], |v| v.iter().filter(|f| { let (d, r) = (sub(f.b, f.a), right(norm(sub(f.b, f.a)))); let n = (len(d) / 1.5).ceil().max(1.0); (0..=n as i32).all(|i| { let p = add(f.a, mul(d, i as f32 / n)); [-0.8, 0.0, 0.8].iter().all(|o| !road(add(p, mul(r, *o)))) && !above(p, f.h) }) }).copied().collect());
        let mut t = TileData { walls, homes: vec![], tx, tz, cover, buildings, edges, sidewalks, corners, fills, beside, waters, points, exits: vec![], stops: vec![] };
        crate::hero::patch(self, &mut t);
        crate::street::locate(self, &mut t);
        if let Some(b) = self.brook.as_ref().filter(|_| crate::brook::near(&t)) {
            b.patch(&mut t);
        }
        crate::roads::mend(self, t.origin(), &t.edges, &mut t.fills);
        crate::yard::plan(self, &mut t);
        Some(t)
    }
    /// 이름난 건물의 양식과 큰 글자, 건물마다 든 상호를 붙인다.
    fn dress(&self, tx: i32, tz: i32, b: &mut [Building]) -> Option<()> {
        let m = &self.meta;
        let (o, l) = self.shops.0[((tz - m.tz0) * (m.tx1 - m.tx0) + tx - m.tx0) as usize];
        if l == 0 {
            return None;
        }
        let raw = inflate(self.shops.1.get(o as usize..(o + l) as usize)?).ok()?;
        let mut r = Rd(&raw, 0);
        let text = |r: &mut Rd| { let n = r.u8() as usize; let t = raw.get(r.1..r.1 + n).map_or(String::new(), |b| String::from_utf8_lossy(b).into_owned()); r.1 += n; t };
        for _ in 0..r.u16() {
            let (i, style, h, n) = (r.u16() as usize, r.u8(), r.u16(), r.u8());
            let marks = (0..n).map(|_| { let (size, ink, font, place) = (r.u8() as f32 / 20.0, r.u8(), r.u8(), r.u8()); Mark { size, ink, font, top: place == 0, text: text(&mut r) } }).collect();
            let b = b.get_mut(i)?;
            if style == 255 {
                b.height = 0.0;
                continue;
            }
            (b.style, b.hero, b.marks) = (style, true, marks);
            if h > 0 {
                b.height = h as f32 / 16.0;
                b.floors = (b.height / 3.9) as u8;
            }
        }
        for _ in 0..r.u16() {
            let (i, brand, level) = (r.u16() as usize, r.u8(), r.u8());
            let (level, trade) = (level & 3, level >> 2);
            let name = text(&mut r);
            b.get_mut(i)?.shops.push(Shop { name, brand: (brand != 255).then_some(brand), level, trade });
        }
        Some(())
    }
    pub fn name(&self, i: u16) -> &str {
        self.meta.names.get(i as usize).map_or("", |s| s)
    }
    /// 위도·경도 → 월드 좌표 (1 m 이내 근사, 표시용).
    pub fn from_latlon(&self, lat: f64, lon: f64) -> V2 {
        let r = 6_378_137.0f64;
        let p = lat.to_radians();
        let k = 1.0 - 0.006_694_38 * p.sin().powi(2);
        let n = r / k.sqrt();
        let m = r * (1.0 - 0.006_694_38) / k.powf(1.5);
        let dl = (lon - self.meta.lon0).to_radians();
        let x = n * p.cos() * dl;
        let z = -(m * (lat - self.meta.lat0).to_radians() + n * p.sin() * p.cos() * dl * dl / 2.0);
        [x as f32, z as f32]
    }
}

/// 전각이 앉은 자리의 땅을 고른다: 지도의 높이는 숲과 지붕에 가려 울퉁불퉁하다. 격자가 16 m라 둘레 한 칸까지 고르고, 그 바깥 한 칸에 걸쳐 이어 붙인다.
/// 이웃한 전각끼리는 가까운 쪽을 더 따른다
fn level(h: &mut [f32], m: &Meta, halls: &mut [Landmark]) {
    let o = [m.tx0 as f32 * TILE, m.tz0 as f32 * TILE];
    let mut sum: std::collections::HashMap<usize, [f32; 3]> = Default::default();
    for l in halls.iter() {
        let Some(j) = &l.hall else { continue };
        let [w, z0, z1] = j.seat();
        let z1 = z1.max(j.court[0] + j.court[1]);
        let r = right(j.d);
        let far = w.max(z1).max(-z0) * 1.42 + 30.0;
        let at = |v: f32, o: f32| ((v - o) / CELL) as usize;
        for k in at(l.z - far, o[1])..=at(l.z + far, o[1]) {
            for i in at(l.x - far, o[0])..=at(l.x + far, o[0]) {
                let q = [o[0] + i as f32 * CELL - l.x, o[1] + k as f32 * CELL - l.z];
                let (a, b) = (dot(q, j.d), dot(q, r));
                let d = (a.abs() - w).max(b - z1).max(z0 - b);
                if d < 28.0 && i < m.nx && k < m.nz {
                    let t = 1.0 - ((d - 11.0) / 17.0).max(0.0);
                    let near = (-(d + 12.0).max(0.0) * 0.14).exp().max(1e-6);
                    let e = sum.entry(k * m.nx + i).or_default();
                    *e = [e[0] + l.y * near, e[1] + near, e[2].max(t * t * (3.0 - 2.0 * t))];
                }
            }
        }
    }
    for (i, [y, n, t]) in sum {
        h[i] = lerp(h[i], y / n, t);
    }
    // 월대 밑은 고른 땅의 높이에 맞춘다
    for l in halls.iter_mut() {
        let (u, v) = ((l.x - o[0]) / CELL, (l.z - o[1]) / CELL);
        let (i, k, a, b) = (u as usize, v as usize, u.fract(), v.fract());
        let g = |i: usize, k: usize| h[k * m.nx + i];
        l.y = lerp(lerp(g(i, k), g(i + 1, k), a), lerp(g(i, k + 1), g(i + 1, k + 1), a), b);
    }
}
