//! 건물 메시. 창문과 재질은 셰이더가 그리고, 여기서는 형태와 속성만 만든다.
//!
//! 정점 색: r=(종류*8+부위)/255, g=난수, b=높이/2/255, a=벽 길이*2/255. uv=(벽 중심에서 옆으로 m, 바닥에서 위로 m)
use crate::{data::*, mesh::*, shine::Light, signs::{self, Face, Ink, Pen}, util::*};
use crate::{clutter::{Item, Side, Strew}, props::Lanes};

pub const WALL: u8 = 0;
pub const SHOP: u8 = 1;
pub const BLANK: u8 = 2;
pub const ROOF: u8 = 3;
pub const PLANT: u8 = 4;
pub const METAL: u8 = 5;
pub const TANK_Y: u8 = 6;
pub const TANK_B: u8 = 7;

/// 재질 번호 (종류) — 셰이더와 맞춘다.
pub const K_TILE: u8 = 9;
pub const K_NEON: u8 = 13;
/// 에어컨 실외기
pub const K_AC: u8 = 21;

pub fn code(kind: u8, part: u8, seed: u8, h: f32, l: f32) -> [f32; 4] {
    [(kind * 8 + part) as f32 / 255.0, seed as f32 / 255.0, (h / 2.0).clamp(0.0, 255.0) / 255.0, (l * 2.0).clamp(0.0, 255.0) / 255.0]
}

#[derive(Default)]
pub struct CityMesh {
    pub walls: MeshBuf,
    /// 바탕이 있는 간판
    pub signs: MeshBuf,
    /// 벽에 바로 붙은 글자
    pub letters: MeshBuf,
    /// 간판과 가게 창이 거리에 뿌리는 빛
    pub lit: Vec<Light>,
    /// 가게 앞의 유리 자리: shops와 차례가 같고 한 칸에 꼭짓점이 네 개씩이다
    pub bays: MeshBuf,
    pub shops: Vec<Bay>,
    /// 가게 앞과 골목에 놓인 물건
    pub items: Vec<Item>,
}
/// 가까이 가면 진짜 물건이 든 방을 놓는 가게 한 칸.
#[derive(Clone, Copy, Debug)]
pub struct Bay {
    /// 벽면 위, 바닥 높이의 칸 가운데 (타일 좌표)
    pub at: V3,
    pub out: V2,
    pub wide: f32,
    /// 천장과 방 깊이를 줄이는 비율. deep이 0이면 방을 놓을 자리가 없다
    pub tall: f32,
    pub deep: f32,
    pub trade: u8,
    pub seed: u8,
    /// 벽 왼쪽에서 몇째 칸인지
    pub cell: u8,
}
/// 가게 방의 깊이와 높이 (tools/21_shops.py)
const ROOM: V2 = [5.32, 2.9];

/// 외벽 양식표에서 간판 자리를 정할 때 쓰는 값. 셰이더(facade.wesl)의 층 나누기와 같은 식.
struct Layout {
    /// 1층 높이, 층 높이, 층 수
    gf: f32,
    fh: f32,
    floors: f32,
    gtype: u8,
    y0: f32,
    y1: f32,
}
fn layout(w: &World, style: u8, h: f32, shop: bool) -> Layout {
    let r = &w.looks.rows[style as usize];
    // 주택 양식이어도 가게가 든 앞면은 1층을 유리 가게로 쓴다
    let swap = shop && r[36] < 0.5;
    let (fh, gf, top) = (r[0], if swap { 3.4 } else { r[1] }.min(h - 0.25), r[34].min(h * 0.2));
    let up = h - top - gf;
    let mut n = (up / fh + 0.5).floor();
    if gf <= 0.0 {
        n = n.max(1.0);
    }
    Layout { gf, fh: (up / n.max(1.0)).max(1.8), floors: n, gtype: if swap { 1 } else { r[36] as u8 }, y0: r[5], y1: r[6] }
}

/// 벽에서 창과 문을 비킨 자리 가운데 u에 가장 가까운 곳. facade.wesl의 칸 나누기와 같은 식이다.
fn gap(w: &World, b: &Building, len: f32, u: f32, ground: bool) -> f32 {
    let r = &w.looks.rows[b.style as usize];
    let (e, cw) = if ground && r[36] == 1.0 {
        (0.0, 4.6)
    } else {
        let tight = len - 2.0 * r[37] < r[2] * 0.8;
        if tight && r[37] > 0.7 {
            return u;
        }
        (if tight { 0.0 } else { r[37] }, r[2])
    };
    let wide = len - 2.0 * e;
    let cw = wide / (wide / cw).round().max(1.0);
    (((u + len * 0.5 - e) / cw).round() * cw + e - len * 0.5).clamp(-len * 0.5 + 0.3, len * 0.5 - 0.3)
}

pub(crate) struct Wall {
    /// 바깥에서 볼 때 왼쪽/오른쪽 끝.
    pub l: V2,
    pub r: V2,
    pub out: V2,
    pub len: f32,
    /// 네 칸 묶음마다 벽 메시의 꼭짓점 자리. 가게 앞면만 쓴다
    groups: Vec<[usize; 2]>,
    /// 뚫어 둔 유리 자리의 첫 번호
    bays: Option<usize>,
    /// 비탈에 선 가게: 칸마다 앞길에 맞춰 바닥을 내린 만큼 (0 또는 음수)
    drops: Vec<f32>,
}
pub(crate) fn walls(p: &[V2]) -> impl Iterator<Item = Wall> + '_ {
    (0..p.len()).filter_map(move |i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let d = sub(b, a);
        let l = len(d);
        if l < 0.08 {
            return None;
        }
        Some(Wall { l: b, r: a, out: [d[1] / l, -d[0] / l], len: l, groups: vec![], bays: None, drops: vec![] })
    })
}

pub fn build(w: &World, t: &TileData, detail: bool) -> CityMesh {
    let mut m = CityMesh { walls: MeshBuf { exact: true, ..Default::default() }, bays: MeshBuf { exact: true, ..Default::default() }, ..Default::default() };
    let lanes = if detail { crate::props::Lanes::new(w, t) } else { Default::default() };
    let busy = if detail { bustle(t) } else { vec![0.0; t.buildings.len()] };
    for (b, busy) in t.buildings.iter().zip(busy) {
        building(w, t, b, &lanes, detail, busy, &mut m);
        m.walls.uv1.resize(m.walls.pos.len(), [0.0; 2]);
    }
    if detail {
        for h in &t.homes {
            porch(w, t, h, &mut m);
        }
        m.walls.uv1.resize(m.walls.pos.len(), [0.0; 2]);
    }
    crate::walls::build(w, t, detail, &mut m.walls);
    crate::hero::build(t, &mut m);
    crate::brook::stone(w, t, detail, &mut m.walls);
    m.walls.uv1.resize(m.walls.pos.len(), [0.0; 2]);
    m
}

/// 공동현관 위로 튀어나온 계단실과 문등의 불빛.
fn porch(world: &World, t: &TileData, h: &crate::yard::Home, m: &mut CityMesh) {
    use crate::yard::Front;
    let b = &t.buildings[h.b];
    let lit = |m: &mut CityMesh, p: V2, y: f32, k: f32| m.lit.push(Light { p, y, n: [0.0; 2], rgb: [1.0 * k, 0.84 * k, 0.62 * k] });
    match h.front {
        Front::Piloti => {
            lit(m, h.p(-h.half * 0.45, -2.2), 2.3, 1.5);
            lit(m, h.p(h.half * 0.45, -2.2), 2.3, 1.5);
        }
        Front::Hall => lit(m, h.p(0.0, 0.7), 2.4, 1.1),
        _ if h.seed % 5 < 3 => lit(m, h.p(0.0, 0.5), 2.2, 0.5),
        _ => {}
    }
    if h.front != Front::Hall || b.floors < 3 || h.seed % 4 == 0 {
        return;
    }
    let lay = layout(world, b.style, b.height, false);
    let (hw, out, shift) = (1.22, 0.46, lay.fh * 0.5);
    let (y0, top) = (b.base + 2.80, b.base + b.height + 0.55);
    let r = h.right();
    let q = |u: f32, o: f32| h.p(u, o);
    let w = &mut m.walls;
    let mut face = |l: V2, z: V2, n: V2, part: u8| {
        let l_ = len(sub(z, l));
        let f = Wall { l, r: z, out: n, len: l_, groups: vec![], bays: None, drops: vec![] };
        w.uv1.resize(w.pos.len(), [0.0; 2]);
        wall_part(w, &f, y0, top, b.base - shift, code(b.kind, part, b.seed, b.height + shift, l_), 0.0, 1.0);
        w.uv1.resize(w.pos.len(), [pack(b.style, l_), b.height + shift]);
    };
    face(q(-hw, out), q(hw, out), h.out, WALL);
    face(q(hw, out), q(hw, -0.02), r, BLANK);
    face(q(-hw, -0.02), q(-hw, out), mul(r, -1.0), BLANK);
    let c = code(b.kind, ROOF, b.seed, b.height, 0.0);
    let p = |u: f32, o: f32, y: f32| { let v = q(u, o); [v[0], y, v[1]] };
    w.quad([p(-hw, out, top), p(hw, out, top), p(hw, -0.02, top), p(-hw, -0.02, top)], [[-hw, 0.0], [hw, 0.0], [hw, 0.5], [-hw, 0.5]], c);
    w.quad([p(-hw, -0.02, y0), p(hw, -0.02, y0), p(hw, out, y0), p(-hw, out, y0)], [[-hw, 0.0], [hw, 0.0], [hw, 0.5], [-hw, 0.5]], code(b.kind, PLANT, b.seed, 1.0, 1.0));
}

/// 아주 먼 타일: 눈에 띄는 건물만 네 면짜리 상자로.
pub fn build_far(t: &TileData, min_h: f32) -> MeshBuf {
    let mut m = MeshBuf { exact: true, ..Default::default() };
    for b in &t.buildings {
        if b.height < min_h || b.kind == 12 {
            continue;
        }
        let (c, d, hx, hz) = obb(&b.pts);
        let col = code(b.kind, WALL, b.seed, b.height, hx * 2.0);
        m.block2([c[0], b.base, c[1]], d, hx, hz, b.height, col, code(b.kind, ROOF, b.seed, b.height, 0.0), false);
        let n = m.pos.len();
        m.uv1.resize(n - 12, [pack(b.style, hx * 2.0), b.height]);
        m.uv1.resize(n - 4, [pack(b.style, hz * 2.0), b.height]);
        if matches!(b.kind, 3 | 10) && hx > hz * 1.55 {
            m.col[n - 12..n - 4].fill(code(b.kind, BLANK, b.seed, b.height, hz * 2.0));
        }
        m.uv1.resize(n, [0.0; 2]);
    }
    m
}

/// 양식 번호와 벽 길이를 수 하나에 싣는다.
pub fn pack(style: u8, len: f32) -> f32 {
    style as f32 + (len / 1024.0).min(0.99)
}

fn building(world: &World, t: &TileData, b: &Building, lanes: &Lanes, detail: bool, busy: f32, m: &mut CityMesh) {
    let mut rng = Rng::new((b.pts[0][0] * 32.0) as u64 ^ ((b.pts[0][1] * 32.0) as u64) << 20 ^ (b.seed as u64) << 40 ^ ((t.tx + 500) as u64) << 48);
    let w = &mut m.walls;
    let (c, d, hx, hz) = obb(&b.pts);
    let fill = area(&b.pts).abs() / (4.0 * hx * hz).max(1.0);
    let top = b.base + b.height;
    let y0 = if b.lift > 0.1 { b.base + b.lift } else if detail && b.open > 0.0 { b.base + b.open } else { b.low - 1.2 };
    let canopy = b.kind == 12;
    if b.kind == 9 {
        if b.hero {
            return; // hero.rs가 따로 세운다
        }
        for q in walls(&b.pts) {
            wall_quad(w, &q, y0, top + 0.06, b.base, code(crate::hanok::K_HAN, 0, b.seed, b.height * 20.0, q.len));
        }
        return crate::hanok::build(w, b, detail);
    }
    // 경사 지붕 주택
    let pitched = (b.kind == 2 && fill > 0.8 && hx < 9.0 && b.seed % 5 < 2) || (b.kind == 11 && fill > 0.7);
    let eave = if pitched { (hz * 0.5).clamp(0.8, 5.0) } else { 0.0 };
    let wall_top = if pitched { (top - eave * 0.5).max(b.base + 2.2) } else { top };
    let parapet = if !pitched && !canopy && b.lift < 0.1 && b.height > 3.5 { if b.kind == 3 || b.kind == 10 { 1.2 } else { 0.9 } } else { 0.0 };
    let slab = (b.kind == 3 || b.kind == 10) && hx > hz * 1.55;
    if canopy && b.floors == 2 {
        return crate::hanok::arbor(w, b, detail);
    }
    if canopy {
        for q in walls(&b.pts) {
            let col = code(12, METAL, b.seed, b.height, q.len);
            wall_quad(w, &q, top - 0.5, top, b.base, col);
        }
        w.polygon(std::slice::from_ref(&b.pts), |_| top, code(12, ROOF, b.seed, b.height, 0.0));
        for p in b.pts.iter().step_by((b.pts.len() / 8).max(1)) {
            let q = [lerp(p[0], c[0], 0.06), lerp(p[1], c[1], 0.06)];
            w.block([q[0], b.base - 0.5, q[1]], d, 0.18, 0.18, b.height, code(12, METAL, b.seed, 3.0, 0.3));
        }
        return;
    }
    // 낮고 넓은 유리 건물은 전시장이나 터미널이라 가게 간판을 달지 않는다
    let hall = b.kind == 4 && b.floors <= 5 && hx * hz * 4.0 > 1300.0 && !b.hero;
    let lay = layout(world, b.style, b.height, false);
    let front = layout(world, b.style, b.height, true);
    // 교보생명은 좁은 끝면만 푸른 유리다
    let kyobo = ["kyobo", "kyobo_end"].map(|n| world.looks.names.get(n).copied().unwrap_or(0));
    let mut fronts: Vec<Wall> = vec![];
    let mut backs: Vec<Wall> = vec![];
    let mut ends: Vec<Wall> = vec![];
    let shop_kind = matches!(b.kind, 0 | 4 | 5 | 10) && !hall || b.hero || !b.shops.is_empty() && !matches!(b.kind, 3 | 9);
    for mut q in walls(&b.pts) {
        let along = dot(norm(sub(q.r, q.l)), d).abs();
        let part = if slab && along < 0.5 && q.len > 4.0 {
            BLANK
        } else if shop_kind && detail && q.len > 3.0 && b.lift < 0.1 && {
            let mid = mul(add(q.l, q.r), 0.5);
            [2.0f32, 4.0, 7.0].iter().any(|k| {
                let p = add(mid, mul(q.out, *k));
                let v = t.cover_at(p[0], p[1]);
                v & 128 == 0 && (v & 32 != 0 || v & 31 == 9 || v & 31 == 6)
            })
        } {
            SHOP
        } else {
            WALL
        };
        let style = if b.hero && b.style == kyobo[0] && q.len < 42.0 { kyobo[1] } else { b.style };
        let mut col = code(b.kind, part, b.seed, b.height, q.len);
        if part == SHOP && style > 0 {
            (col[2], col[3]) = (0.0, 0.0);
        }
        w.uv1.resize(w.pos.len(), [0.0; 2]);
        let n = if part == SHOP { bays(q.len) } else { 1 };
        // 유리 자리를 뚫을 높이: facade.wesl의 가게 칸과 같은 식
        let hi = (front.gf.min(wall_top - b.base - 0.25) - 0.3).min(2.78);
        if part == SHOP && front.gtype == 1 && style > 0 && style == b.style && hi > 1.9 {
            q.bays = Some(m.shops.len());
            q.drops = drops(world, t.origin(), b.base, &q);
            shop_wall(w, &mut m.bays, &mut q, [y0, wall_top + parapet], b.base, [hi, front.gf.min(wall_top - b.base - 0.05)], col);
            m.bays.uv1.resize(m.bays.pos.len(), [pack(style, q.len), wall_top - b.base]);
            let sw = q.len / n as f32;
            for i in 0..n {
                let f = q.face((i as f32 + 0.5) * sw - q.len * 0.5, b.base + q.drop(i), 0.0);
                m.shops.push(Bay { at: f.at, out: q.out, wide: sw, tall: ((wall_top - b.base - 0.12) / ROOM[1]).min(1.0), deep: 0.0, trade: 0, seed: b.seed, cell: i.min(255) as u8 });
            }
        } else {
            for i in (0..n).step_by(4) {
                // 가게 앞면은 네 칸씩 나눈다: 칸마다 어떤 가게인지 색 두 바이트에 싣기 위해서다
                let (a, z) = (i as f32 / n as f32, (i + 4).min(n) as f32 / n as f32);
                let at = w.pos.len();
                wall_part(w, &q, y0, wall_top + parapet, b.base, col, a, z);
                q.groups.push([at, w.pos.len()]);
            }
        }
        w.uv1.resize(w.pos.len(), [pack(style, q.len), wall_top - b.base]);
        if parapet > 0.0 && detail {
            // 난간 안쪽 면
            let i = mul(q.out, -0.02);
            let (l, r) = (add(q.l, i), add(q.r, i));
            let c4 = code(b.kind, PLANT, b.seed, b.height, q.len);
            w.quad([[r[0], top, r[1]], [l[0], top, l[1]], [l[0], top + parapet, l[1]], [r[0], top + parapet, r[1]]], [[0.0, 0.0], [q.len, 0.0], [q.len, parapet], [0.0, parapet]], c4);
        }
        if part == BLANK && b.label > 0 && b.height > 15.0 && q.len > 6.0 {
            number(&mut m.letters, world, b, &q, top);
        }
        if part == SHOP {
            fronts.push(q);
        } else if b.hero && q.len > 12.0 {
            ends.push(q);
        } else if part == WALL && q.len > 2.6 && b.lift < 0.1 {
            backs.push(q);
        }
    }
    fronts.sort_by(|a, b| b.len.total_cmp(&a.len));
    if detail {
        let mut pen = Pen { s: &mut m.signs, l: &mut m.letters, lit: &mut m.lit, base: b.base };
        let mut named = shop_signs(&mut pen, world, t, b, lanes, &front, &fronts, busy, &mut rng);
        // 간판이 없는 칸은 비었거나, 이름 없이 쓰는 사무실과 창고다
        for (at, q) in fronts.iter().enumerate().filter(|(_, q)| q.bays.is_some()) {
            for i in 0..bays(q.len) {
                if !named.iter().any(|x| (x.0, x.1) == (at, i)) {
                    // 큰 사무 건물의 1층은 로비다
                    let tall = matches!(b.kind, 4 | 5 | 10) && b.height > 26.0;
                    named.push((at, i, if tall { 14 } else { [12, 7, 12, 11, 5, 7][(b.seed as usize * 7 + i * 5 + at) % 6] }));
                }
            }
        }
        let open = named.clone();
        rooms(b, &fronts, &mut m.shops);
        for (at, bay, trade) in named {
            let q = &fronts[at];
            // 불 켠 가게 창: 편의점과 옷가게는 희고, 밥집과 카페는 누렇다
            let sw = q.len / bays(q.len) as f32;
            let f = q.face((bay as f32 + 0.5) * sw - q.len * 0.5, b.base + 1.5, 0.0);
            let c = match trade {
                12 => [0.0; 3],
                1 | 5 | 6 | 7 | 10 | 14 => [0.55, 0.58, 0.60],
                8 => [0.46, 0.27, 0.13],
                _ => [0.55, 0.40, 0.25],
            };
            m.lit.push(Light { p: [f.at[0], f.at[2]], y: 1.5, n: q.out, rgb: c.map(|v| v * sw * 1.9) });
            let k = 2 + bay % 4 / 2;
            // 방을 놓을 자리가 없는 모퉁이 칸은 유리에 시트지를 붙인다 (13): 가까이서 그림 방이 드러나지 않게
            let film = q.bays.is_some_and(|k| m.shops[k + bay].deep == 0.0) && trade != 12;
            let code = if film { 13 } else { trade as u32 };
            let more = (code * [1, 16][bay % 2]) as f32 / 255.0;
            let g = q.groups[bay / 4];
            if w.uv1[g[0]][0] >= 1.0 {
                w.col[g[0]..g[1]].iter_mut().for_each(|c| c[k] += more);
            }
            if let Some(first) = q.bays {
                let (a, z) = (first + bay / 4 * 4, (first + bay / 4 * 4 + 4).min(first + bays(q.len)));
                m.bays.col[a * 4..z * 4].iter_mut().for_each(|c| c[k] += more);
                m.shops[first + bay].trade = trade;
            }
        }
        let own = Rng::new((b.pts[0][0] * 64.0) as u64 ^ ((b.pts[0][1] * 64.0) as u64) << 22 ^ 0x5EED);
        let mut strew = Strew { w: world, t, rng: own, list: &mut m.items, lanes };
        let side = |q: &Wall, a: f32, z: f32| Side { mid: add(q.l, mul(sub(q.r, q.l), (a + z) * 0.5)), right: norm(sub(q.r, q.l)), out: q.out, half: q.len * (z - a) * 0.5 };
        if b.kind < 6 && !b.hero {
            for (at, i, trade) in &open {
                let (q, n) = (&fronts[*at], bays(fronts[*at].len) as f32);
                strew.shop(&side(q, *i as f32 / n, (*i as f32 + 1.0) / n), *trade, b.base + q.drop(*i), busy);
            }
        }
        if matches!(b.kind, 0..=2) && !b.hero {
            for q in backs.iter().take(if b.open > 0.0 { 0 } else { 8 }) {
                strew.back(&side(q, 0.0, 1.0), b.kind, b.base, b.height, busy, |u| gap(world, b, q.len, u, true));
            }
            clutter(w, b, &lay, &backs, &mut rng, &mut strew);
        }
        if matches!(b.kind, 1 | 2) && !b.hero && b.lift < 0.1 {
            homely(world, b, &lay, fronts.iter().filter(|q| q.bays.is_none()).chain(&backs), &mut strew);
        }
    }
    marks(&mut m.letters, world, b, &lay, &fronts, &ends, top, detail);
    if pitched {
        roof_pitched(w, b, c, d, hx, hz, wall_top, eave);
    } else {
        // 멀리서는 난간 안쪽이 보이지 않는다: 지붕을 난간 높이까지 올려 윤곽만 맞춘다
        w.polygon(std::slice::from_ref(&b.pts), |_| if detail { top } else { top + parapet }, code(b.kind, ROOF, b.seed, b.height, 0.0));
        if detail && b.lift < 0.1 {
            roof_props(w, b, c, d, hx, hz, top, fill, &mut rng);
        }
        if matches!(b.kind, 3 | 10) && b.lift < 0.1 && b.height > 14.0 && fill > 0.35 && !(b.kind == 10 && b.height > 75.0 && b.seed % 4 != 3) {
            attic(world, w, b, c, d, hx, hz, if detail { top } else { top + parapet - 0.02 }, slab, detail);
        }
    }
    if b.kind == 8 && detail {
        steeple(w, b, c, d, hx, hz, top);
    }
}

/// 1층 점포 칸 수. facade.wesl과 같은 식.
fn bays(len: f32) -> usize {
    (len / 4.6).round().max(1.0) as usize
}
fn wall_quad(w: &mut MeshBuf, q: &Wall, y0: f32, y1: f32, base: f32, col: [f32; 4]) {
    wall_part(w, q, y0, y1, base, col, 0.0, 1.0);
}
/// 벽의 왼쪽에서 a~z(0~1) 토막.
#[allow(clippy::too_many_arguments)]
fn wall_part(w: &mut MeshBuf, q: &Wall, y0: f32, y1: f32, base: f32, col: [f32; 4], a: f32, z: f32) {
    let (l, r) = (add(q.l, mul(sub(q.r, q.l), a)), if z >= 1.0 { q.r } else { add(q.l, mul(sub(q.r, q.l), z)) });
    let (a, z) = ((a - 0.5) * q.len, (z - 0.5) * q.len);
    w.quad_n(
        [[l[0], y0, l[1]], [r[0], y0, r[1]], [r[0], y1, r[1]], [l[0], y1, l[1]]],
        [[q.out[0], 0.0, q.out[1]]; 4],
        [[a, y0 - base], [z, y0 - base], [z, y1 - base], [a, y1 - base]],
        col,
    );
}

/// 유리 자리를 뚫은 가게 앞벽. 모든 조각이 꼭짓점을 나눠 가져 틈이 생기지 않는다.
fn shop_wall(w: &mut MeshBuf, glass: &mut MeshBuf, q: &mut Wall, y: V2, base: f32, [hi, gf]: V2, col: [f32; 4]) {
    let n = bays(q.len);
    let sw = q.len / n as f32;
    let nor = [q.out[0], 0.0, q.out[1]];
    let d = mul(sub(q.r, q.l), 1.0 / q.len);
    // v는 무늬의 높이다: 내려앉은 칸은 제 바닥에서 재고, 음수면 기단 돌로 칠해진다
    let at = |m: &mut MeshBuf, u: f32, y: f32, v: f32| m.v([q.l[0] + d[0] * u, y, q.l[1] + d[1] * u], nor, [u - q.len * 0.5, v], col);
    let put = |m: &mut MeshBuf, u: f32, y: f32| at(m, u, y, y - base);
    let (lo, top) = (base + 0.06, base + hi);
    for i in (0..n).step_by(4) {
        let e = (i + 4).min(n);
        let from = w.pos.len();
        if (i..e).any(|k| q.drop(k) < 0.0) {
            for k in i..e {
                let o = q.drop(k);
                let (l, r) = (k as f32 * sw, (k + 1) as f32 * sw);
                let mut face = |a: f32, z: f32, y0: f32, y1: f32, v0: f32| {
                    if y1 - y0 > 0.004 {
                        let v = [at(w, a, y0, v0), at(w, z, y0, v0), at(w, z, y1, v0 + y1 - y0), at(w, a, y1, v0 + y1 - y0)];
                        w.idx.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
                    }
                };
                let b = base + o;
                face(l, r, y[0].min(b - 0.3), b + 0.06, y[0].min(b - 0.3) - b);
                face(l, l + 0.16, b + 0.06, b + hi, 0.06);
                face(r - 0.16, r, b + 0.06, b + hi, 0.06);
                face(l, r, b + hi, b + gf, hi);
                // 간판 위로 남는 벽: 기단과 같은 돌
                face(l, r, b + gf, base + gf, o - 0.02);
                face(l, r, base + gf, y[1], gf);
            }
        } else {
            let mut us = vec![i as f32 * sw];
            for k in i..e {
                us.extend([k as f32 * sw + 0.16, (k + 1) as f32 * sw - 0.16]);
            }
            us.push(e as f32 * sw);
            let k = us.len() as u32;
            let low: Vec<u32> = us.iter().map(|u| put(w, *u, lo)).collect();
            let high: Vec<u32> = us.iter().map(|u| put(w, *u, top)).collect();
            let (bl, br) = (put(w, us[0], y[0]), put(w, us[k as usize - 1], y[0]));
            let (tl, tr) = (put(w, us[0], y[1]), put(w, us[k as usize - 1], y[1]));
            for j in 0..k as usize - 1 {
                w.idx.extend([bl, low[j + 1], low[j], high[j], high[j + 1], tl]);
                if j % 2 == 0 {
                    w.idx.extend([low[j], low[j + 1], high[j + 1], low[j], high[j + 1], high[j]]);
                }
            }
            w.idx.extend([bl, br, low[k as usize - 1], high[k as usize - 1], tr, tl]);
        }
        q.groups.push([from, w.pos.len()]);
        for k in i..e {
            let (a, z, o) = (k as f32 * sw + 0.16, (k + 1) as f32 * sw - 0.16, q.drop(k));
            let v = [at(glass, a, lo + o, 0.06), at(glass, z, lo + o, 0.06), at(glass, z, top + o, hi), at(glass, a, top + o, hi)];
            glass.idx.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
        }
    }
}
/// 비탈길에 선 가게는 칸마다 앞길 높이로 내려앉는다. 방 안으로 솟는 땅은 dug가 도려낸다.
fn drops(w: &World, o: V2, base: f32, q: &Wall) -> Vec<f32> {
    let n = bays(q.len);
    let d = mul(sub(q.r, q.l), 1.0 / q.len);
    (0..n)
        .map(|i| {
            let mut g = f32::MIN;
            for f in [0.05f32, 0.5, 0.95] {
                let p = add(q.l, mul(d, (i as f32 + f) * q.len / n as f32));
                for k in [0.6f32, 0.1, -0.4] {
                    let p = add(add(p, mul(q.out, k)), o);
                    g = g.max(w.height(p[0], p[1]));
                }
            }
            let v = g + 0.17 - base;
            if v > -0.3 { 0.0 } else { v.max(-4.2) }
        })
        .collect()
}
/// 가게 방바닥보다 땅이 높은 자리: 땅 그물에서 도려낼 네모
pub fn dug(w: &World, o: V2, shops: &[Bay]) -> Vec<[V2; 4]> {
    shops.iter().filter(|s| s.deep > 0.0).filter_map(|s| {
        let d = right(s.out);
        let p = |u: f32, k: f32| [s.at[0] + d[0] * u - s.out[0] * k, s.at[2] + d[1] * u - s.out[1] * k];
        let (h, z) = (s.wide * 0.5, ROOM[0] * s.deep + 0.1);
        let high = [0.4f32, 1.5, 3.0, 4.5, 6.0].iter().filter(|k| **k <= z + 0.8).any(|k| [-h, 0.0, h].iter().any(|u| { let q = p(*u, *k); w.height(q[0] + o[0], q[1] + o[1]) > s.at[1] - 0.03 }));
        high.then(|| [p(-h, 0.02), p(h, 0.02), p(h, z), p(-h, z)])
    }).collect()
}
/// 건물 안에 방이 들어갈 자리가 있는지: 벽을 뚫고 나가거나 다른 가게와 겹치면 얕게 줄이고, 그래도 안 되면 놓지 않는다.
fn rooms(b: &Building, fronts: &[Wall], shops: &mut [Bay]) {
    let mut taken: Vec<[V2; 4]> = vec![];
    let apart = |a: &[V2; 4], b: &[V2; 4]| {
        [(a, b), (b, a)].iter().any(|(p, q)| {
            (0..2).any(|i| {
                let n = sub(p[i + 1], p[i]);
                let span = |s: &[V2; 4]| s.iter().map(|v| dot(*v, n)).fold((f32::MAX, f32::MIN), |r, v| (r.0.min(v), r.1.max(v)));
                let (x, y) = (span(p), span(q));
                x.1 <= y.0 || y.1 <= x.0
            })
        })
    };
    for q in fronts {
        let Some(first) = q.bays else { continue };
        let d = norm(sub(q.r, q.l));
        for s in &mut shops[first..first + bays(q.len)] {
            let p = |u: f32, w: f32| [s.at[0] + d[0] * u - s.out[0] * w, s.at[2] + d[1] * u - s.out[1] * w];
            let h = s.wide * 0.5 - 0.06;
            let fit = |k: &f32| {
                let z = ROOM[0] * k + 0.05;
                let r = [p(-h, 0.32), p(h, 0.32), p(h, z), p(-h, z)];
                let inner = r.iter().chain(&[p(0.0, z), p(-h, z * 0.5), p(h, z * 0.5)]).all(|v| inside(&b.pts, *v));
                (inner && taken.iter().all(|t| apart(t, &r))).then_some((*k, r))
            };
            if let Some((k, r)) = [1.0f32, 0.82, 0.66, 0.5, 0.38].iter().find_map(fit) {
                s.deep = k;
                taken.push(r);
            }
        }
    }
}

fn roof_pitched(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32, rise: f32) {
    let over = if b.kind == 11 { 0.05 } else { 0.4 };
    let (hx, hz) = (hx + over, hz + over);
    let n = right(d);
    let col = code(if b.kind == 11 { 11 } else { K_TILE }, ROOF, b.seed, b.height, 40.0);
    let p = |a: f32, s: f32, y: f32| [c[0] + d[0] * a + n[0] * s, y, c[1] + d[1] * a + n[1] * s];
    let ridge = hx - 0.3;
    for side in [1.0f32, -1.0] {
        let (y0, y1, s1) = (y - over * 0.25 + rise, y - over * 0.25, hz * side);
        let q = if side > 0.0 { [p(-hx, s1, y1), p(hx, s1, y1), p(ridge, 0.0, y0), p(-ridge, 0.0, y0)] } else { [p(hx, s1, y1), p(-hx, s1, y1), p(-ridge, 0.0, y0), p(ridge, 0.0, y0)] };
        w.quad(q, [[-hx, hz], [hx, hz], [ridge, 0.0], [-ridge, 0.0]], col);
    }
    // 박공벽
    let g = code(b.kind, BLANK, b.seed, b.height, hz * 2.0);
    for e in [1.0f32, -1.0] {
        let a = (hx - over) * e;
        let base = w.pos.len() as u32;
        let nn = [d[0] * e, 0.0, d[1] * e];
        let (l, r) = (p(a, -(hz - over) * e, y), p(a, (hz - over) * e, y));
        let tp = p(a, 0.0, y + rise * 0.96);
        for (q, u) in [(r, hz - over), (l, over - hz), (tp, 0.0)] {
            w.v(q, nn, [u, q[1] - b.base], g);
        }
        w.idx.extend([base, base + 1, base + 2]);
    }
}

/// 아파트 옥상: 계단실과 승강기 옥탑, 그 위에 지은 때마다 다른 머리 장식. 하늘을 등진 윤곽이라 먼 타일에도 세운다.
#[allow(clippy::too_many_arguments)]
fn attic(world: &World, w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32, slab: bool, detail: bool) {
    let n = right(d);
    let at = |a: f32, s: f32, h: f32| [c[0] + d[0] * a + n[0] * s, y + h - 0.02, c[1] + d[1] * a + n[1] * s];
    let ok = |a: f32, s: f32| inside(&b.pts, [c[0] + d[0] * a + n[0] * s, c[1] + d[1] * a + n[1] * s]);
    let form = world.looks.rows[b.style as usize].get(43).map_or(0, |v| *v as u32) >> 11;
    let (plain, two) = ([pack(b.style, 0.0), 1.0], [pack(b.style, 0.0), -1.0]);
    let plant = |k: f32| code(b.kind, PLANT, b.seed, 3.0, k);
    let roof = code(b.kind, ROOF, b.seed, 3.0, 0.0);
    w.uv1.resize(w.pos.len(), [0.0; 2]);
    let cores = if slab { ((hx * 2.0 / 27.0).round() as i32).max(1) } else { 1 };
    let (cx, cz) = (3.3f32.min(hx * 0.5), (hz * 0.55).min(3.5));
    let tall = if b.kind == 10 || form >= 2 { 5.6 } else { 4.4 };
    for i in 0..cores {
        let a = ((i as f32 + 0.5) / cores as f32 * 2.0 - 1.0) * hx;
        if !ok(a, 0.0) {
            continue;
        }
        w.block2(at(a, hz * 0.05, 0.0), d, cx, cz, tall, plant(6.8), roof, false);
        w.uv1.resize(w.pos.len(), plain);
        match form {
            1 => {
                // 박공: 옥탑 위의 뾰족지붕
                let (rx, rz, rise) = (cx + 0.7, cz + 0.6, 2.6);
                let p = |u: f32, s: f32, h: f32| at(a + u, hz * 0.05 + s, tall + h);
                for k in [1.0f32, -1.0] {
                    w.quad([p(-rx * k, rz * k, 0.0), p(rx * k, rz * k, 0.0), p(rx * k, 0.0, rise), p(-rx * k, 0.0, rise)], [[-rx, 0.0], [rx, 0.0], [rx, rz], [-rx, rz]], plant(20.0));
                    let (l, r, t) = (p(rx * k, rz * k, 0.0), p(rx * k, -rz * k, 0.0), p(rx * k, 0.0, rise));
                    let o = w.pos.len() as u32;
                    for (q, uv) in [(l, [-rz, 0.0]), (r, [rz, 0.0]), (t, [0.0, rise])] {
                        w.v(q, [d[0] * k, 0.0, d[1] * k], uv, plant(20.0));
                    }
                    w.idx.extend([o, o + 1, o + 2]);
                }
                w.uv1.resize(w.pos.len(), two);
            }
            2 => {
                // 옥탑 양옆에 선 벽과 이를 잇는 테
                let (rx, rz, h) = (cx + 2.6, (cz + 1.2).min(hz * 0.94), tall + 2.4);
                if ok(a + rx, 0.0) && ok(a - rx, 0.0) {
                    for k in [1.0f32, -1.0] {
                        w.block2(at(a + rx * k, hz * 0.05, 0.0), d, 0.28, rz, h, plant(20.0), plant(20.0), false);
                        w.block2(at(a, hz * 0.05 + (rz - 0.35) * k, h - 0.9), d, rx, 0.35, 0.9, plant(20.0), plant(20.0), true);
                    }
                    w.uv1.resize(w.pos.len(), two);
                }
            }
            3 => {
                // 얇고 넓은 차양
                let (rx, rz) = (cx + 3.4, (cz + 2.0).min(hz * 0.96));
                if ok(a + rx, 0.0) && ok(a - rx, 0.0) {
                    w.block2(at(a, hz * 0.05, tall + 0.6), d, rx, rz, 0.42, plant(20.0), plant(20.0), true);
                    w.uv1.resize(w.pos.len(), two);
                    for (u, s) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().take(if detail { 4 } else { 0 }) {
                        w.block2(at(a + (rx - 0.4) * u, hz * 0.05 + (rz - 0.4) * s, 0.0), d, 0.16, 0.16, tall + 0.6, plant(20.0), plant(20.0), false);
                    }
                    w.uv1.resize(w.pos.len(), plain);
                }
            }
            _ => {}
        }
        if detail {
            let p = at(a, 0.0, 0.0);
            w.tube([p[0], y + tall - 0.4, p[2]], [p[0], y + tall + 5.0, p[2]], 0.06, 0.03, 4, code(b.kind, METAL, b.seed, 1.0, 0.1), false);
            w.uv1.resize(w.pos.len(), [0.0; 2]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn roof_props(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32, fill: f32, rng: &mut Rng) {
    if hx * hz < 9.0 || fill < 0.35 || b.height < 5.5 {
        return;
    }
    let n = right(d);
    let at = |a: f32, s: f32| [c[0] + d[0] * a + n[0] * s, y - 0.02, c[1] + d[1] * a + n[1] * s];
    let ok = |a: f32, s: f32| inside(&b.pts, [c[0] + d[0] * a + n[0] * s, c[1] + d[1] * a + n[1] * s]);
    let plant = |k: f32| code(b.kind, PLANT, b.seed, 3.0, k);
    let metal = |k: f32| code(b.kind, METAL, b.seed, 1.0, k);
    if matches!(b.kind, 4 | 5 | 7 | 0) && b.height > 24.0 && hx > 8.0 && hz > 6.5 {
        // 두 단으로 물러난 기계실과 냉각탑
        let (px, pz) = (hx * rng.range(0.36, 0.52), hz * rng.range(0.34, 0.46));
        if [(px, pz), (-px, pz), (px, -pz), (-px, -pz)].iter().all(|q| ok(q.0, q.1)) {
            w.block2(at(0.0, 0.0), d, px, pz, 4.6, plant(px * 2.0), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            let u = [at(0.0, 0.0)[0], y + 4.5, at(0.0, 0.0)[2]];
            w.block2(u, d, px * 0.5, pz * 0.6, 2.6, plant(px), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            w.tube([u[0], y + 7.0, u[2]], [u[0], y + 14.0, u[2]], 0.09, 0.03, 5, metal(0.1), false);
        }
        let n_ = ((hx * 1.4 / 4.2) as i32).clamp(2, 7);
        for i in 0..n_ {
            let (a, s) = (((i as f32 + 0.5) / n_ as f32 * 2.0 - 1.0) * hx * 0.72, hz * 0.74);
            if ok(a, s + 1.5) && ok(a, s - 1.5) {
                w.block2(at(a, s), d, 1.55, 1.35, 2.3, metal(1.0), metal(1.0), false);
                let p = at(a, s);
                w.tube([p[0], y + 2.3, p[2]], [p[0], y + 2.9, p[2]], 1.05, 1.15, 14, metal(1.0), false);
                w.tube([p[0], y + 2.45, p[2]], [p[0], y + 2.5, p[2]], 1.02, 1.02, 14, code(b.kind, METAL, b.seed, 1.0, 0.0), true);
            }
        }
        // 굵은 배관과 창 닦는 곤돌라
        for k in [0.0f32, 0.55] {
            let (p, q) = (at(-hx * 0.7, hz * 0.55 - k), at(hx * 0.7, hz * 0.55 - k));
            if ok(-hx * 0.7, hz * 0.55 - k) && ok(hx * 0.7, hz * 0.55 - k) {
                w.tube([p[0], y + 0.5, p[2]], [q[0], y + 0.5, q[2]], 0.2, 0.2, 8, metal(1.0), true);
            }
        }
        if b.height > 60.0 && ok(hx * 0.62, -hz * 0.72) {
            w.block2(at(hx * 0.62, -hz * 0.72), d, 1.6, 0.9, 2.2, metal(1.0), metal(1.0), false);
            let (p, q) = (at(hx * 0.62, -hz * 0.72), at(hx * 0.62, -hz * 0.72 - 4.0));
            w.tube([p[0], y + 2.6, p[2]], [q[0], y + 5.2, q[2]], 0.22, 0.14, 6, metal(1.0), true);
        }
        return;
    }
    match b.kind {
        10 if b.height > 75.0 && b.seed % 4 != 3 => {
            // 높은 주상복합의 머리 장식: 물러난 두 단, 모서리에서 올라온 기둥과 이를 잇는 테, 피뢰침
            let fit = [0.86f32, 0.70, 0.52, 0.36].into_iter().find(|k| [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].iter().all(|q| ok(q.0 * k * hx, q.1 * k * hz)));
            let Some(k) = fit else { return };
            let (px, pz, tall) = (hx * k, hz * k, (b.height * 0.085).clamp(6.5, 13.0));
            let roof = code(b.kind, ROOF, b.seed, 3.0, 0.0);
            let lift = |a: f32, s: f32, h: f32| { let p = at(a, s); [p[0], p[1] + h, p[2]] };
            w.block2(at(0.0, 0.0), d, px * 0.80, pz * 0.80, tall * 0.55, plant(px * 1.6), roof, false);
            w.block2(lift(0.0, 0.0, tall * 0.55 - 0.02), d, px * 0.46, pz * 0.50, tall * 0.45, plant(px), roof, false);
            if b.seed % 4 != 1 {
                let t = 0.55;
                for (i, j) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    w.block2(at(i * (px - t), j * (pz - t)), d, t, t, tall, plant(20.0), plant(20.0), false);
                }
                for h in [tall * 0.52, tall - 0.8] {
                    for j in [-1.0f32, 1.0] {
                        w.block2(lift(0.0, j * (pz - t), h), d, px, t * 0.8, 0.8, plant(20.0), plant(20.0), true);
                        w.block2(lift(j * (px - t), 0.0, h), d, t * 0.8, pz, 0.8, plant(20.0), plant(20.0), true);
                    }
                }
            }
            let p = at(0.0, 0.0);
            w.tube([p[0], y + tall - 0.1, p[2]], [p[0], y + tall + 11.0, p[2]], 0.16, 0.04, 6, metal(0.1), false);
        }
        0 | 1 | 2 | 5 | 7 => {
            let a = rng.range(-0.45, 0.45) * hx;
            let s = rng.range(-0.3, 0.3) * hz;
            if ok(a, s) && hx > 3.2 && hz > 2.6 {
                let (px, pz, tall) = (rng.range(1.5, 2.5).min(hx * 0.45), rng.range(1.35, 1.9).min(hz * 0.5), rng.range(2.45, 2.95));
                w.block2(at(a, s), d, px, pz, tall, plant(4.0), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
                // 처마처럼 조금 내민 지붕판
                let p = at(a, s);
                w.block2([p[0], p[1] + tall, p[2]], d, px + 0.18, pz + 0.18, 0.14, plant(20.0), code(b.kind, ROOF, b.seed, 3.0, 0.0), true);
            }
            // 물탱크
            if b.kind != 7 && rng.chance(0.6) {
                let (a2, s2) = (rng.range(-0.6, 0.6) * hx, rng.range(-0.55, 0.55) * hz);
                if ok(a2, s2) && (a2 - a).abs() > 3.0 {
                    let p = at(a2, s2);
                    let k = if rng.chance(0.62) { TANK_Y } else { TANK_B };
                    // 가운데가 부른 통에 테 두 줄, 어깨, 뚜껑
                    let c = code(b.kind, k, b.seed, 1.0, 1.0);
                    let big = rng.range(0.85, 1.15);
                    for (y0, y1, r0, r1, cap) in [(0.0, 0.62, 0.72, 0.80, false), (0.62, 0.70, 0.85, 0.85, false), (0.70, 1.24, 0.80, 0.74, false), (1.24, 1.32, 0.79, 0.79, false), (1.32, 1.62, 0.74, 0.34, false), (1.62, 1.76, 0.31, 0.29, true)] {
                        w.tube([p[0], p[1] + y0 * big, p[2]], [p[0], p[1] + y1 * big, p[2]], r0 * big, r1 * big, 12, c, cap);
                    }
                }
            }
            for _ in 0..rng.below(4) {
                let (a3, s3) = (rng.range(-0.8, 0.8) * hx, rng.range(-0.8, 0.8) * hz);
                if ok(a3, s3) {
                    w.block(at(a3, s3), d, 0.45, 0.2, 0.8, code(b.kind, METAL, b.seed, 1.0, 1.0));
                }
            }
        }
        4 => {
            if ok(0.0, 0.0) {
                w.block2(at(0.0, 0.0), d, hx * 0.5, hz * 0.45, 4.5, plant(hx), code(b.kind, ROOF, b.seed, 3.0, 0.0), false);
            }
            for i in 0..4 {
                let (a, s) = ((i as f32 - 1.5) * hx * 0.4, hz * 0.68);
                if ok(a, s) {
                    let p = at(a, s);
                    w.block2(p, d, 1.55, 1.40, 2.3, metal(1.0), metal(0.5), false);
                    w.tube([p[0], y + 2.3, p[2]], [p[0], y + 2.85, p[2]], 1.05, 1.15, 16, metal(0.5), false);
                    w.tube([p[0], y + 2.40, p[2]], [p[0], y + 2.45, p[2]], 1.02, 1.02, 16, metal(0.0), true);
                }
            }
        }
        6 => {
            for i in 0..3 {
                let a = (i as f32 - 1.0) * hx * 0.6;
                if ok(a, 0.0) {
                    w.block(at(a, 0.0), d, 0.9, 0.9, 1.2, code(b.kind, METAL, b.seed, 1.0, 1.0));
                }
            }
        }
        _ => {}
    }
}

/// 교회 첨탑과 붉은 십자가.
fn steeple(w: &mut MeshBuf, b: &Building, c: V2, d: V2, hx: f32, hz: f32, y: f32) {
    let r = (hx.min(hz) * 0.28).clamp(1.0, 2.6);
    let p = [c[0] + d[0] * (hx - r * 1.4), y - 1.0, c[1] + d[1] * (hx - r * 1.4)];
    let h = (b.height * 0.55).clamp(5.0, 14.0);
    w.block(p, d, r, r, h, code(8, PLANT, b.seed, h, r * 2.0));
    let q = [p[0], p[1] + h, p[2]];
    w.tube(q, [q[0], q[1] + h * 0.55, q[2]], r * 1.25, 0.05, 4, code(8, METAL, b.seed, h, 1.0), false);
    let k = code(K_NEON, METAL, 0, 1.0, 1.0);
    let q = [q[0], q[1] + h * 0.5, q[2]];
    w.block(q, d, 0.12, 0.12, 2.6, k);
    w.block([q[0], q[1] + 1.55, q[2]], right(d), 0.78, 0.12, 0.24, k);
}

impl Wall {
    fn drop(&self, bay: usize) -> f32 {
        self.drops.get(bay).copied().unwrap_or(0.0)
    }
    /// 벽 위의 자리: 가운데에서 오른쪽으로 u, 높이 y, 벽에서 띄운 거리 o.
    fn face(&self, u: f32, y: f32, o: f32) -> Face {
        let d = norm(sub(self.r, self.l));
        let p = add(add(mul(add(self.l, self.r), 0.5), mul(d, u)), mul(self.out, o));
        Face { at: [p[0], y, p[1]], right: d, out: self.out }
    }
}

/// 상호를 모르는 칸에는 지어낸 이름 대신 흔한 업종 이름만 적는다: (이름, 가게 안 모습은 data.rs의 Shop::trade)
const TRADES: [(&str, u8); 40] = [("커피", 2), ("카페", 2), ("김밥", 4), ("약국", 6), ("안경", 6), ("편의점", 1), ("꽃집", 11), ("식당", 4), ("분식", 4), ("네일", 9), ("부동산", 7), ("임대문의", 12), ("치킨", 8), ("호프", 8), ("노래방", 7), ("당구장", 7), ("미용실", 9), ("세탁소", 5), ("포차", 8), ("국수", 4), ("만두", 4), ("인쇄", 11), ("사진관", 7), ("학원", 7), ("족발 보쌈", 4), ("순대국", 4), ("해장국", 4), ("칼국수", 4), ("냉면", 4), ("돈까스", 4), ("떡볶이", 4), ("문구", 11), ("귀금속", 6), ("고기집", 4), ("횟집", 4), ("헤어", 9), ("마라탕", 4), ("삼겹살", 4), ("곱창", 4), ("라멘", 4)];
const UPPER: [(&str, u8); 32] = [("노래방", 8), ("PC방", 10), ("당구장", 7), ("치과", 7), ("한의원", 7), ("어학원", 7), ("피부과", 7), ("스크린골프", 7), ("만화카페", 2), ("호프", 8), ("이자카야", 8), ("곱창", 4), ("삼겹살", 4), ("마라탕", 4), ("횟집", 4), ("헬스", 7), ("필라테스", 7), ("미용실", 9), ("네일", 9), ("고시원", 7), ("사주 타로", 7), ("공인중개사", 7), ("보드게임", 7), ("안과", 7), ("정형외과", 7), ("코인노래", 8), ("칵테일", 8), ("편입", 7), ("일본어", 7), ("영어", 7), ("양꼬치", 4), ("보청기", 7)];
/// 창에 한 칸씩 나눠 붙이는 글자.
const PANES: [&str; 14] = ["임대", "학원", "영어", "편입", "토익", "치과", "헬스", "당구장", "노래방", "PC방", "공무원", "일본어", "피부과", "만화카페"];

/// 둘레 70 m 안에 상호와 상가 건물이 얼마나 빽빽한가: 0 한적한 골목, 1 종각·강남 같은 번화가.
/// 지도에 상호가 다 올라 있지 않으므로 이름이 없는 3층 넘는 상가도 가게 하나로 친다
fn bustle(t: &TileData) -> Vec<f32> {
    let at: Vec<(V2, f32)> = t.buildings.iter().map(|b| (obb(&b.pts).0, b.shops.len() as f32 + if matches!(b.kind, 0 | 5) && b.floors >= 3 { 0.9 } else { 0.0 })).collect();
    let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let key = |p: V2| ((p[0] / 70.0).floor() as i32, (p[1] / 70.0).floor() as i32);
    for (i, a) in at.iter().enumerate().filter(|(_, a)| a.1 > 0.0) {
        grid.entry(key(a.0)).or_default().push(i);
    }
    at.iter()
        .map(|(p, _)| {
            let k = key(*p);
            let n: f32 = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (k.0 + i, k.1 + j))).filter_map(|q| grid.get(&q)).flatten().filter(|i| len(sub(at[**i].0, *p)) < 70.0).map(|i| at[*i].1).sum();
            ((n - 9.0) / 34.0).clamp(0.0, 1.0)
        })
        .collect()
}
/// 가게 유리에 붙는 글귀. 상표나 전화번호는 넣지 않는다.
fn decals(trade: u8) -> Option<&'static [&'static str]> {
    Some(match trade {
        1 => &["24시간 영업", "택배 접수", "금연", "즉석 커피"],
        2 => &["COFFEE", "커피와 디저트", "테이크아웃", "직접 볶은 커피", "OPEN"],
        3 => &["매일 굽는 빵", "BAKERY", "갓 구운 빵", "케이크 주문"],
        4 => &["포장 됩니다", "영업중", "점심특선", "배달 포장", "단체석 완비"],
        5 => &["신상품 입고", "SALE", "NEW", "균일가"],
        6 => &["처방 조제", "건강 상담", "영양제"],
        7 => &["무료 상담", "방문 환영", "상담 문의"],
        8 => &["생맥주", "안주 일체", "영업중", "소주 맥주"],
        9 => &["커트 펌 염색", "예약 환영", "HAIR", "두피 관리"],
        10 => &["신규 개통", "번호이동", "요금 상담"],
        11 => &["선물 포장", "각종 문구", "꽃다발", "신상 입고"],
        12 => &["임대", "임대문의"],
        _ => return None,
    })
}
fn generic((name, trade): (&str, u8)) -> Shop {
    Shop { name: name.into(), brand: None, level: 0, trade }
}

#[allow(clippy::too_many_arguments)]
fn shop_signs(pen: &mut Pen, w: &World, t: &TileData, b: &Building, lanes: &Lanes, lay: &Layout, fronts: &[Wall], busy: f32, rng: &mut Rng) -> Vec<(usize, usize, u8)> {
    let mut inside = vec![];
    if fronts.is_empty() || b.height < 2.8 || (b.hero && lay.gtype != 1) || (lay.gtype != 1 && b.shops.is_empty()) {
        return inside;
    }
    let g = &w.glyphs;
    let gf = if lay.gf > 1.0 { lay.gf } else { 3.0f32.min(b.height) };
    let mut ground: Vec<&Shop> = b.shops.iter().filter(|s| s.level == 0).collect();
    let mut upper: Vec<&Shop> = vec![];
    for x in b.shops.iter().filter(|s| s.level > 0) {
        if x.level == 1 && ground.len() < fronts.len() * 2 || lay.floors < 1.0 { ground.push(x) } else { upper.push(x) }
    }
    // 1층: 점포 칸마다 하나
    let y = b.base + (2.86 + gf.min(4.2)) * 0.5 - 0.02;
    let hh = (gf.min(4.2) - 2.9).clamp(0.5, 0.95);
    let low = b.kind < 3;
    let mut gi = 0;
    for (at, q) in fronts.iter().enumerate() {
        let n = bays(q.len) as f32;
        let sw = q.len / n;
        let mut i = 0;
        while i < n as i32 {
            let one = ground.get(gi);
            gi += 1;
            let made;
            let x = match one {
                Some(x) => *x,
                None if q.len > 2.4 && rng.chance(0.66 + 0.24 * busy) => {
                    made = generic(TRADES[rng.below(if low { TRADES.len() as u32 } else { 12 }) as usize]);
                    &made
                }
                None => {
                    if rng.chance(0.5) {
                        let k = Ink { bg: [[46, 47, 50], [210, 208, 200], [92, 70, 52], [70, 82, 92]][rng.below(4) as usize], ink: 0, font: 0, glow: signs::DARK, seed: 0.0 };
                        signs::plate(pen.s, g, q.face((i as f32 + 0.5) * sw - q.len * 0.5, y + q.drop(i as usize), 0.0), sw * 0.97, hh, 0.14, 0.1, "", k);
                    }
                    i += 1;
                    continue;
                }
            };
            // 가게가 적고 앞이 넓으면 두세 칸을 함께 쓴다
            let spare = (n as i32 - i) - (ground.len() as i32 - gi as i32);
            let drop = q.drop(i as usize);
            let span = if spare > 2 && i + 1 < n as i32 && rng.chance(0.5) && (q.drop(i as usize + 1) - drop).abs() < 0.05 { 2 } else { 1 };
            pen.base = b.base + drop;
            let c = (i as f32 + span as f32 * 0.5) * sw - q.len * 0.5;
            let bd = signs::board(w, x, 0, i as u32);
            // 번화가의 간판은 크기도 두께도 제각각이다
            let tall = if low { hh * rng.range(0.92, 1.0 + 0.5 * busy) } else { hh };
            let wide = sw * span as f32 * rng.range(0.90, 0.985);
            let f = q.face(c, y + drop + (tall - hh) * 0.5, rng.range(0.0, 0.08) * busy);
            pen.fascia(g, f, wide, tall, &bd);
            // 번화가에서는 간판 둘레나 가게 앞면을 LED 띠로 두른다
            if low && rng.chance(0.30 * busy) {
                let hues = if rng.chance(0.6) { 2 } else { 6 };
                let rgb = [[255, 214, 140], [255, 226, 170], [255, 255, 255], [120, 190, 255], [255, 110, 200], [120, 255, 190]][rng.below(hues) as usize];
                pen.trim(&f, [wide * 0.5 + 0.03, tall * 0.5 + 0.03], 0.185, rgb, bd.k.seed);
                if rng.chance(0.45) {
                    let (lo, hi) = (b.base + drop + 0.05, y + drop - hh * 0.5 - 0.06);
                    pen.trim(&q.face(c, (lo + hi) * 0.5, 0.0), [wide * 0.5 - 0.05, (hi - lo) * 0.5], 0.05, rgb, bd.k.seed);
                }
            }
            // 천막 차양: 밥집, 꽃집, 옷가게, 카페 앞에 색색으로 내건다
            if low && matches!(x.trade, 1..=6 | 8 | 9 | 11) && rng.chance(0.16 + 0.24 * busy) {
                let f = q.face(c, y + drop - hh * 0.5 + 0.02, 0.0);
                // 좁은 골목에서는 차도 위로 나오지 않을 만큼만 편다
                let d = rng.range(0.85, 1.35).min(lanes.room([f.at[0], f.at[2]], q.out, 1.6) + 0.22);
                let front = add([f.at[0], f.at[2]], mul(q.out, d + 0.25));
                if d > 0.45 && t.cover_at(front[0], front[1]) & 128 == 0 {
                    let hue = [[206, 30, 36], [24, 112, 70], [28, 78, 168], [240, 120, 26], [226, 60, 110], [120, 40, 44], [250, 196, 40], [40, 150, 150], [90, 60, 44], [30, 34, 40]][rng.below(10) as usize];
                    pen.awning(&f, wide, d, rng.range(0.28, 0.46), hue, rng.chance(0.42), bd.k.seed);
                }
            }
            // 유리에 오려 붙인 글자: 눈높이 아래, 문이 아닌 쪽
            if let Some(list) = decals(x.trade) && sw * span as f32 > 3.0 && rng.chance(0.62) {
                // 문과 살을 피해 넓은 유리 한 장의 가운데에 붙인다 (facade.wesl의 살 나누기와 같은 식)
                let glass = sw - 0.32 - 1.12;
                let side = (sw * 0.5 - 0.16 - glass / (glass / 1.5).round().max(1.0) * 0.5) * if x.trade == 1 { 1.0 } else { -1.0 };
                let word = list[rng.below(list.len() as u32) as usize];
                let em = rng.range(0.13, 0.24).min(1.25 / g.width(word, 0).max(1.0));
                let k = Ink { bg: [0; 3], ink: [0u8, 0, 0, 5, 2][rng.below(5) as usize], font: [0u8, 1, 2, 5][rng.below(4) as usize], glow: signs::DARK, seed: rng.f() };
                signs::words(pen.l, g, &q.face((i as f32 + 0.5) * sw - q.len * 0.5 + side, b.base + drop + rng.range(0.95, 1.45), -0.24), em, word, k);
            }
            // 먹고 마시는 가게는 길가에 불 켜진 입간판을 내놓는다
            if low && matches!(x.trade, 2 | 4 | 8) && rng.chance(0.18 + 0.34 * busy) {
                let f = q.face(c + sw * rng.range(-0.4, 0.4), b.base + drop + 0.02, rng.range(0.7, 1.1));
                if t.cover_at(f.at[0], f.at[2]) & 128 == 0 && lanes.kerb([f.at[0], f.at[2]]) > 0.30 {
                    let a = rng.range(-0.5, 0.5);
                    let (s, k) = a.sin_cos();
                    let out = [f.out[0] * k - f.out[1] * s, f.out[0] * s + f.out[1] * k];
                    pen.stand(g, Face { at: f.at, right: [out[1], -out[0]], out }, &bd);
                }
            }
            inside.extend((i..i + span).map(|i| (at, i as usize, x.trade)));
            i += span;
        }
    }
    pen.base = b.base;
    let floors = (lay.floors as i32).min(9);
    let mut pool: Vec<Shop> = vec![];
    // 위층: 층마다 창 아래 벽에
    let zone = (lay.y0 + 1.0 - lay.y1) * lay.fh;
    let h = (zone * 0.70).clamp(0.45, 1.05);
    let row = |f: i32, h: f32| {
        let yy = b.base + lay.gf + f as f32 * lay.fh + (lay.y0 - (1.0 - lay.y1)) * 0.5 * lay.fh;
        if f == 0 { yy.max(y + hh * (0.5 + 0.3 * busy) + h * 0.5 + 0.10) } else { yy }
    };
    let mut slot = 0;
    for x in &upper {
        if floors < 1 {
            break;
        }
        let q = &fronts[(slot / floors) as usize % fronts.len()];
        let f = slot % floors;
        let col = slot / floors / fronts.len() as i32;
        slot += 1;
        let bd = signs::board(w, x, f as u8 + 2, 7);
        let tw = g.width(&x.name, bd.k.font as usize) * h * 0.66;
        let wide = (tw + h * rng.range(0.9, 2.6)).clamp(1.6, q.len * 0.94);
        let cols = (q.len / 6.0).floor().max(1.0);
        if col as f32 >= cols {
            break;
        }
        let u = if cols < 2.0 { 0.0 } else { ((col as f32 + 0.5) / cols - 0.5) * q.len };
        let u = u.clamp(-(q.len - wide) * 0.5, (q.len - wide) * 0.5);
        pen.fascia(g, q.face(u, row(f, h), 0.0), wide, h, &bd);
    }
    // 큰길가의 낮은 사무 건물에도 학원과 병원 간판이 층마다 달린다
    let mid = b.kind == 5 && !b.hero && b.floors <= 11;
    if !low && !matches!(b.kind, 4 | 5) || b.hero {
        if b.shops.is_empty() {
            return inside;
        }
    } else if (low || mid) && busy > 0.10 {
        // 이름을 모르는 위층도 비워 두지 않는다
        for q in fronts.iter().filter(|q| q.len > 4.5) {
            for f in 0..floors.min(6) {
                let used = slot > f && std::ptr::eq(q, &fronts[0]);
                // 번화한 거리의 넓은 앞면은 한 층에 가게가 둘셋이다
                let cols = (q.len / 7.6).round().clamp(1.0, 4.0) as i32;
                let mut bare = true;
                for c in 0..if used { 0 } else { cols } {
                    if !rng.chance((0.24 + 0.58 * busy) * if mid { 0.6 } else { 1.0 }) {
                        continue;
                    }
                    let x = generic(UPPER[rng.below(UPPER.len() as u32) as usize]);
                    let bd = signs::board(w, &x, f as u8 + 2, rng.next_u32() & 255);
                    let room = q.len / cols as f32;
                    let wide = (g.width(&x.name, bd.k.font as usize) * h * rng.range(0.9, 2.4) + h).clamp(1.6, room * 0.94);
                    let u = (c as f32 + 0.5 - cols as f32 * 0.5) * room + rng.range(-1.0, 1.0) * (room - wide) * 0.45;
                    pen.fascia(g, q.face(u, row(f, h), 0.0), wide, h, &bd);
                    pool.push(x);
                    bare = false;
                }
                if rng.chance(if bare { 0.85 } else { 0.42 } * (0.25 + 0.75 * busy)) {
                    panes(pen, w, b, lay, q, f, rng);
                }
            }
        }
    }
    // 돌출 간판: 모서리마다 층층이 쌓는다
    let top = b.base + b.height;
    if b.height > 6.0 && (low || mid && busy > 0.2 || !b.shops.is_empty()) {
        // 한 건물에 같은 간판이 두 번 걸리지 않는다
        let mut seen: Vec<String> = vec![];
        for (j, q) in fronts.iter().enumerate().filter(|(_, q)| q.len > 4.2) {
            let first = if rng.chance(0.5) { 1.0f32 } else { -1.0 };
            let both = busy > 0.35 && q.len > 9.0 && rng.chance(0.75);
            for (n, e) in [first, -first].into_iter().take(if both { 2 } else { 1 }).enumerate() {
                let mut count = 0;
                let mut list: Vec<Shop> = upper.iter().chain(ground.iter()).skip(j * 3 + n * 4).map(|s| (*s).clone()).chain(pool.iter().cloned()).collect();
                if list.is_empty() && busy < 0.15 && !rng.chance(0.25) {
                    continue;
                }
                let most = (2.0 + 6.0 * busy) as usize;
                if low || mid {
                    while list.len() < most + 3 {
                        list.push(generic(UPPER[rng.below(UPPER.len() as u32) as usize]));
                    }
                }
                let mut yb = b.base + gf.max(3.3) + rng.range(0.25, 0.7);
                // 한 기둥의 간판은 폭이 비슷하고, 가끔 하나가 크게 튀어나온다
                let wide = rng.range(0.66, 0.92);
                for (i, x) in list.iter().enumerate() {
                    if count >= most || seen.contains(&x.name) {
                        continue;
                    }
                    let n = x.name.chars().filter(|c| *c != ' ').count() as f32;
                    let latin = x.name.chars().any(|c| c.is_ascii_alphabetic()) && n > 5.0;
                    let mut bd = signs::board(w, x, (((yb - b.base - gf) / lay.fh.max(2.8)) as i32 + 2).clamp(2, 12) as u8, 31 + i as u32);
                    let bw = if latin { 1.15 } else { wide * rng.range(0.92, 1.25) };
                    let mut bh = if latin { rng.range(0.8, 1.3) } else { (n * bw * rng.range(0.78, 1.0) + 0.5).clamp(1.1, 4.4) };
                    if bd.form % 10 == 9 && n <= 3.0 && x.brand.is_none() {
                        bh = bw;
                    } else if bd.form % 10 == 9 {
                        bd.form += 1;
                    }
                    if yb + bh > top - 0.2 {
                        break;
                    }
                    seen.push(x.name.clone());
                    count += 1;
                    pen.tower(g, q.face(e * (q.len * 0.5 - 0.35), yb + bh * 0.5, 0.0), bw, bh, rng.range(0.16, 0.34), &bd);
                    yb += bh + if rng.chance(0.7) { 0.05 } else { rng.range(0.2, 1.4) };
                }
            }
        }
    }
    if (low || mid) && busy > 0.1 {
        extras(pen, w, b, lay, fronts, y + hh, busy, rng);
    }
    inside
}
/// 창마다 한 글자씩 붙인 시트지.
fn panes(pen: &mut Pen, w: &World, b: &Building, lay: &Layout, q: &Wall, f: i32, rng: &mut Rng) {
    let r = &w.looks.rows[b.style as usize];
    let (cw, e) = (r[2], if q.len - 2.0 * r[37] < r[2] * 0.8 { 0.0 } else { r[37] });
    let n = ((q.len - 2.0 * e) / cw).round().max(1.0);
    let pitch = (q.len - 2.0 * e) / n;
    let word: Vec<char> = PANES[rng.below(PANES.len() as u32) as usize].chars().collect();
    if (n as usize) < word.len() {
        return;
    }
    let start = rng.below(n as u32 - word.len() as u32 + 1);
    let em = (pitch * 0.62).min((lay.y1 - lay.y0) * lay.fh * 0.62).min(1.25);
    let k = Ink { bg: [0; 3], ink: [0u8, 5, 0, 2, 10, 4][rng.below(6) as usize], font: [0u8, 1, 2][rng.below(3) as usize], glow: if rng.chance(0.5) { signs::LETTERS } else { signs::DARK }, seed: rng.f() };
    let y = b.base + lay.gf + (f as f32 + (lay.y0 + lay.y1) * 0.5) * lay.fh;
    for (i, c) in word.iter().enumerate() {
        signs::words(pen.l, &w.glyphs, &q.face((start as f32 + i as f32 + 0.5 - n * 0.5) * pitch, y, 0.0), em, &c.to_string(), k);
    }
}
/// 사진 배너, 현수막, 네온 띠, 옥상 광고판.
#[allow(clippy::too_many_arguments)]
fn extras(pen: &mut Pen, w: &World, b: &Building, lay: &Layout, fronts: &[Wall], y: f32, busy: f32, rng: &mut Rng) {
    let g = &w.glyphs;
    let top = b.base + b.height;
    let k = |bg: [u8; 3], ink: u8, font: u8, glow: f32, r: &mut Rng| Ink { bg, ink, font, glow, seed: r.f() };
    let q = &fronts[0];
    let room = top - y;
    if q.len > 6.0 && room > 3.6 && rng.chance(0.12 + 0.36 * busy) {
        // 창을 덮은 메뉴 사진
        let (hw, hh) = (rng.range(0.8, 1.3), (room * 0.4).min(rng.range(1.3, 2.2)));
        let f = q.face(rng.range(-0.25, 0.25) * q.len, y + hh + rng.range(0.1, 0.5), 0.0);
        let i = k([200, 200, 200], 0, 0, signs::POSTER, rng);
        signs::plate(pen.s, g, f, hw * 2.0 + 0.1, hh * 2.0 + 0.1, 0.16, 0.1, "", Ink { bg: [40, 40, 42], glow: signs::DARK, ..i });
        signs::poster(pen.s, &f, [hw, hh], 0.165, rng.next_u32() >> 8, &i);
    }
    if q.len > 7.0 && lay.floors > 1.0 && rng.chance(0.20 + 0.22 * busy) {
        // 현수막
        let text = ["임대문의", "할인 세일", "단체석 완비", "점심특선", "신메뉴 출시", "영어 토익"][rng.below(6) as usize];
        let (bg, ink) = [([250, 250, 246], 2), ([252, 220, 20], 2), ([212, 18, 34], 0), ([20, 66, 190], 0), ([250, 250, 250], 3), ([0, 140, 80], 0), ([252, 220, 20], 3)][rng.below(7) as usize];
        let ww = (q.len * 0.6).min(6.0);
        let f = (rng.below(lay.floors as u32) as f32 + lay.y0 * 0.5) * lay.fh;
        signs::plate(pen.s, g, q.face(rng.range(-0.15, 0.15) * q.len, (b.base + lay.gf + f).max(y + 0.6), 0.03), ww, 0.85, 0.012, 0.62, text, k(bg, ink, 1, signs::DARK, rng));
    }
    if busy > 0.3 && rng.chance(0.30 * busy) {
        // 처마와 모서리를 두른 빛 띠
        let c = [[255, 214, 150], [255, 236, 210], [255, 60, 150], [70, 190, 255], [255, 214, 150]][rng.below(5) as usize];
        let i = k(c, 0, 0, signs::NEON, rng);
        for q in fronts.iter().filter(|q| q.len > 3.5) {
            signs::strip(pen.s, &q.face(0.0, y + 0.18, 0.0), [q.len * 0.49, 0.035], 0.05, &i);
            if room > 4.0 {
                signs::strip(pen.s, &q.face(0.0, top - 0.25, 0.0), [q.len * 0.49, 0.035], 0.05, &i);
                for e in [-0.49f32, 0.49] {
                    signs::strip(pen.s, &q.face(q.len * e, (y + top) * 0.5, 0.0), [0.035, room * 0.5 - 0.2], 0.05, &i);
                }
            }
        }
    }
    if b.height > 12.0 && b.height < 48.0 && q.len > 8.0 && rng.chance(0.12 + 0.24 * busy) {
        // 옥상 광고판: 앞은 길을 보고, 뒤는 철골이 받친다
        let (ww, h) = (q.len * rng.range(0.55, 0.85), rng.range(2.6, 4.6));
        let f = q.face(0.0, top + 1.4 + h * 0.5, -1.0);
        let steel = Ink { bg: [96, 98, 100], ink: 0, font: 0, glow: signs::DARK, seed: 0.0 };
        let n = (ww / 2.6).ceil().max(2.0) as i32;
        for i in 0..=n {
            let u = (i as f32 / n as f32 - 0.5) * (ww - 0.4);
            signs::plate(pen.s, g, f.shift(u, -0.7, -0.24), 0.10, h + 1.4, 0.10, 0.1, "", steel);
        }
        let shop = b.shops.iter().find(|s| s.brand.is_some()).or(b.shops.first()).cloned().unwrap_or_else(|| generic(UPPER[rng.below(UPPER.len() as u32) as usize]));
        let bd = signs::board(w, &shop, 0, 0);
        signs::plate(pen.s, g, f, ww, h, 0.22, h * 0.42, &shop.name, Ink { glow: signs::PANEL, ..bd.k });
        let back = Face { at: f.shift(0.0, 0.0, -0.01).at, right: mul(f.right, -1.0), out: mul(f.out, -1.0) };
        signs::plate(pen.s, g, back, ww, h, 0.005, 0.1, "", steel);
    }
}

/// 이름난 건물의 큰 글자. 꼭대기 글자는 길 쪽으로 넓은 두 면에 붙인다.
fn marks(s: &mut MeshBuf, w: &World, b: &Building, lay: &Layout, fronts: &[Wall], ends: &[Wall], top: f32, detail: bool) {
    for m in &b.marks {
        let tw = w.glyphs.width(&m.text, m.font as usize);
        // 꼭대기 글자는 창 없는 옆면에도 붙는다
        for q in fronts.iter().filter(|q| q.len > 7.0).take(if m.top { 3 } else { 2 }).chain(ends.iter().filter(|_| m.top)) {
            let em = m.size.min(q.len * 0.8 / tw);
            let band = (b.height - lay.gf - lay.floors * lay.fh).max(0.8);
            let y = if m.top { top - (band * 0.5).max(em * 0.62) } else { b.base + lay.gf - 0.55f32.max(em * 0.5) };
            let k = Ink { bg: [0, 0, 0], ink: m.ink, font: m.font, glow: signs::LETTERS, seed: 0.5 };
            signs::letters(s, &w.glyphs, q.face(0.0, y, 0.0), em, &m.text, k, em * 0.09, if detail { 4 } else { 1 });
        }
    }
}

/// 낮은 건물 옆과 뒤의 실외기, 가스관, 빗물 홈통.
fn clutter(w: &mut MeshBuf, b: &Building, lay: &Layout, backs: &[Wall], rng: &mut Rng, near: &mut Strew) {
    let pipe = |w: &mut MeshBuf, f: Face, y0: f32, y1: f32, r: f32, c: [f32; 4]| {
        let p = [f.at[0] + f.out[0] * (r + 0.03), y0, f.at[2] + f.out[1] * (r + 0.03)];
        w.tube(p, [p[0], y1, p[2]], r, r, 4, c, false);
    };
    for q in backs.iter().take(6) {
        let d = norm(sub(q.r, q.l));
        // 홈통은 모서리에, 노란 가스관은 창 옆에
        if b.open == 0.0 && rng.chance(0.55) {
            pipe(w, q.face(q.len * 0.5 - 0.25, 0.0, 0.0), b.base, b.base + b.height - 0.1, 0.05, code(b.kind, METAL, b.seed, 1.0, 1.0));
        }
        if b.open == 0.0 && rng.chance(0.6) && matches!(b.kind, 1 | 2) && lay.floors < 7.0 {
            let u = -(q.len * 0.5 - 0.35);
            pipe(w, q.face(u, 0.0, 0.0), b.low - 0.2, b.base + b.height - 1.6, 0.022, code(b.kind, TANK_Y, b.seed, 1.0, 1.0));
        }
        let n = (q.len / 3.4).floor() as i32;
        for f in 0..(lay.floors as i32).min(6) {
            for i in 0..n {
                if !rng.chance(if b.kind == 0 { 0.42 } else { 0.24 }) || f == 0 && b.open > 0.0 {
                    continue;
                }
                let u = ((i as f32 + rng.range(0.25, 0.75)) / n as f32 - 0.5) * (q.len - 1.0);
                let y = b.base + lay.gf + f as f32 * lay.fh + (lay.y0 * lay.fh - 0.75).max(0.05);
                // 가까이에서는 이 상자를 감싸는 진짜 모양을 세운다. 앞면은 그 날개 뒤에 숨는다
                near.hang("ac", q.face(u, y - 0.055, 0.315).at, q.out, 1.0, b.base);
                let p = q.face(u, y, 0.20);
                let g = rng.below(256) as u8;
                let (cs, cf) = (code(K_AC, 1, g, 1.0, 1.0), code(K_AC, 0, g, 1.0, 1.0));
                w.block2(p.at, d, 0.385, 0.18, 0.55, cs, cs, true);
                // 앞면만 팬 무늬로
                let m = q.face(u, y, 0.385);
                let at = |x: f32, h: f32| [m.at[0] + d[0] * x, y + h, m.at[2] + d[1] * x];
                w.quad([at(-0.385, 0.0), at(0.385, 0.0), at(0.385, 0.55), at(-0.385, 0.55)], [[-0.41, 0.0], [0.41, 0.0], [0.41, 0.6], [-0.41, 0.6]], cf);
                // 받침대
                for x in [-0.3f32, 0.3] {
                    let a = q.face(u + x, y - 0.04, 0.0).at;
                    w.block([a[0] + q.out[0] * 0.22, a[1], a[2] + q.out[1] * 0.22], q.out, 0.24, 0.02, 0.04, code(b.kind, METAL, b.seed, 1.0, 1.0));
                }
            }
        }
    }
}

/// 집의 창에 딸린 쇠붙이: 1층 방범창, 위층 창밖 난간, 옆구리의 바깥 계단. 집마다 하는 집과 안 하는 집이 갈린다.
fn homely<'a>(w: &World, b: &Building, lay: &Layout, sides: impl Iterator<Item = &'a Wall>, near: &mut Strew) {
    let r = &w.looks.rows[b.style as usize];
    let [cw, x0, x1] = [r[2], r[3], r[4]];
    if x0 <= 0.0 || x1 <= x0 || lay.floors < 1.0 {
        return;
    }
    let old = if b.kind == 2 { 1.0 } else if lay.floors <= 4.0 { 0.75 } else { 0.35 };
    let (barred, railed) = (near.rng.f() < 0.72 * old, near.rng.f() < 0.55 * old);
    let mut climb = lay.floors >= 2.0 && lay.floors <= 4.0 && b.open == 0.0 && near.rng.f() < if b.kind == 2 { 0.62 } else { 0.28 };
    let (basket, stair) = (if near.rng.f() < 0.6 { "basket0" } else { "basket1" }, if near.rng.f() < 0.5 { "stair0" } else { "stair1" });
    let shade = near.rng.f() < 0.30;
    let second = if lay.gf > 1.0 { lay.gf } else { lay.fh };
    let rise = second / 2.9;
    for q in sides {
        let o = near.t.origin();
        // 빈 옆벽에 계단을 붙인다: 계단이 놓일 자리와 그 앞이 비어 있어야 한다
        let mut busy = [f32::MAX, f32::MIN];
        if climb && q.len > 5.9 && (0.86..1.2).contains(&rise) {
            let u = (q.len * 0.5 - 3.10 * rise).min(0.0);
            let free = (0..=10).all(|i| {
                [0.35f32, 0.95, 1.45].iter().all(|k| {
                    let f = q.face(u + (i as f32 * 0.53 - 2.30) * rise, b.base, *k);
                    let (x, z) = (f.at[0], f.at[2]);
                    x > 0.0 && z > 0.0 && x < TILE && z < TILE && near.t.cover_at(x, z) & 160 == 0 && (w.height(o[0] + x, o[1] + z) + crate::roads::WALK_LIFT - b.base).abs() < 0.7
                })
            });
            if free {
                near.hang(stair, q.face(u, b.base, 0.0).at, q.out, rise, b.base);
                busy = [u - 2.5 * rise, u + 3.15 * rise];
                climb = false;
            }
        }
        let tight = q.len - 2.0 * r[37] < cw * 0.8;
        if tight && r[37] > 0.7 {
            continue;
        }
        let e = if tight { 0.0 } else { r[37] };
        let n = ((q.len - 2.0 * e) / cw).round().max(1.0);
        let c = (q.len - 2.0 * e) / n;
        let (wide, tall) = ((x1 - x0) * c, (lay.y1 - lay.y0) * lay.fh);
        if !(0.95..2.5).contains(&wide) {
            continue;
        }
        for f in 0..(lay.floors as i32).min(6) {
            let ground = f == 0 && lay.gf < 1.0;
            if ground && !barred && b.open == 0.0 && shade {
                for i in 0..n as i32 {
                    let u = e + (i as f32 + (x0 + x1) * 0.5) * c - q.len * 0.5;
                    if (u < busy[0] - 0.8 || u > busy[1] + 0.8) && near.rng.chance(0.5) {
                        near.hang("visor", q.face(u, b.base + lay.gf + lay.y1 * lay.fh + 0.12, 0.0).at, q.out, (wide + 0.3) / 1.9, b.base);
                    }
                }
            }
            if ground && (!barred || b.open > 0.0) || !ground && !railed {
                continue;
            }
            for i in 0..n as i32 {
                let u = e + (i as f32 + (x0 + x1) * 0.5) * c - q.len * 0.5;
                let y = b.base + lay.gf + (f as f32 + lay.y0) * lay.fh;
                if u > busy[0] - 0.8 && u < busy[1] + 0.8 && f < 2 {
                    continue;
                }
                let k = (wide + 0.14) / 1.74;
                if ground {
                    if (0.72..1.45).contains(&(1.40 * k / (tall + 0.06))) && near.rng.chance(0.92) {
                        near.hang("bars", q.face(u, y - 0.02, 0.0).at, q.out, k, b.base);
                    }
                } else if near.rng.chance(0.62) {
                    near.hang(basket, q.face(u, y - 0.06, 0.0).at, q.out, (k * 1.02).min(1.25), b.base);
                }
            }
        }
    }
}

/// 아파트 측벽의 동 번호.
fn number(s: &mut MeshBuf, w: &World, b: &Building, q: &Wall, top: f32) {
    let r = &w.looks.rows[b.style as usize];
    let mot = r.get(43).map_or(0, |v| *v as u32);
    // 짙게 칠한 벽에는 흰 글자, 밝은 벽에는 단지 색이나 짙은 회색
    let dark = |c: &[f32]| c[0] * 0.21 + c[1] * 0.72 + c[2] * 0.07 < 0.30;
    let over = mot & 128 != 0 || mot & 512 != 0 || mot & 256 != 0;
    let ink = if dark(if over { &r[40..43] } else { &r[8..11] }) { 12 } else { 11 };
    let ink = |k: f32| Ink { bg: [0, 0, 0], ink, font: 0, glow: signs::DARK, seed: k };
    let txt = b.label.to_string();
    let em = (q.len * 0.74 / w.glyphs.width(&txt, 0)).min(3.9);
    let name = w.estate(b);
    let named = name.chars().count() > 1 && q.len > 7.0 && b.height > 30.0;
    signs::letters(s, &w.glyphs, q.face(0.0, top - if named { 8.0 } else { 5.6 }, 0.0), em, &txt, ink(0.0), 0.02, 1);
    if named {
        let em = (q.len * 0.70 / w.glyphs.width(name, 0)).min(2.3);
        signs::letters(s, &w.glyphs, q.face(0.0, top - 3.0, 0.0), em, name, ink(0.0), 0.02, 1);
    }
}
