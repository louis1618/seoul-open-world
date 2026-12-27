//! 간판: 실제 상호를 글자판(SDF)으로 짜 맞춘다.
//!
//! 정점 색 rgb=바탕색, a=(글자색 번호 + 글꼴*64)/255. uv=글자판 좌표, uv1=(빛나는 방식, 난수).
use crate::{data::*, mesh::*, util::*};

/// 글자판 한 칸과 그 안의 글자 크기 (화소).
const CELL: f32 = 64.0;
const EM: f32 = 52.0;
const SIZE: V2 = [4096.0, 2048.0];
/// 글자가 없는 칸.
const BLANK: V2 = [1.0 - 32.0 / SIZE[0], 1.0 - 32.0 / SIZE[1]];

/// 빛나는 방식.
pub const DARK: f32 = 0.0;
pub const PANEL: f32 = 1.0;
pub const LETTERS: f32 = 2.0;

/// 간판이 놓인 평면: 가운데, 보는 사람의 오른쪽, 바깥쪽.
#[derive(Clone, Copy)]
pub struct Face {
    pub at: V3,
    pub right: V2,
    pub out: V2,
}
impl Face {
    fn p(&self, u: f32, v: f32, o: f32) -> V3 {
        [self.at[0] + self.right[0] * u + self.out[0] * o, self.at[1] + v, self.at[2] + self.right[1] * u + self.out[1] * o]
    }
}
#[derive(Clone, Copy)]
pub struct Ink {
    pub bg: [u8; 3],
    pub ink: u8,
    pub font: u8,
    pub glow: f32,
    pub seed: f32,
}
impl Ink {
    fn color(&self) -> [f32; 4] {
        [self.bg[0] as f32 / 255.0, self.bg[1] as f32 / 255.0, self.bg[2] as f32 / 255.0, (self.ink as f32 + self.font as f32 * 64.0) / 255.0]
    }
}

fn put(m: &mut MeshBuf, f: &Face, r: [f32; 4], o: f32, uv: [f32; 4], k: &Ink) {
    m.quad([f.p(r[0], r[1], o), f.p(r[2], r[1], o), f.p(r[2], r[3], o), f.p(r[0], r[3], o)], [[uv[0], uv[3]], [uv[2], uv[3]], [uv[2], uv[1]], [uv[0], uv[1]]], k.color());
    m.uv1.resize(m.pos.len(), [k.glow, k.seed]);
}
fn blank(m: &mut MeshBuf, f: &Face, r: [f32; 4], o: f32, k: &Ink) {
    if r[2] - r[0] > 1e-3 && r[3] - r[1] > 1e-3 {
        put(m, f, r, o, [BLANK[0], BLANK[1], BLANK[0], BLANK[1]], k);
    }
}
fn cell(i: u32) -> V2 {
    [((i % 64) as f32 + 0.5) * CELL / SIZE[0], ((i / 64) as f32 + 0.5) * CELL / SIZE[1]]
}

/// 옆면과 밑면. 앞면은 따로 붙인다.
fn sides(m: &mut MeshBuf, f: &Face, hw: f32, hh: f32, o0: f32, o1: f32, k: &Ink, both: bool) {
    let d = Ink { bg: k.bg.map(|c| (c as f32 * 0.35 + 30.0) as u8), glow: DARK, ..*k };
    let e = [BLANK; 4];
    let c = d.color();
    m.quad([f.p(-hw, -hh, o0), f.p(-hw, -hh, o1), f.p(-hw, hh, o1), f.p(-hw, hh, o0)], e, c);
    m.quad([f.p(hw, -hh, o1), f.p(hw, -hh, o0), f.p(hw, hh, o0), f.p(hw, hh, o1)], e, c);
    m.quad([f.p(-hw, -hh, o0), f.p(hw, -hh, o0), f.p(hw, -hh, o1), f.p(-hw, -hh, o1)], e, c);
    m.quad([f.p(-hw, hh, o1), f.p(hw, hh, o1), f.p(hw, hh, o0), f.p(-hw, hh, o0)], e, c);
    if both {
        m.quad([f.p(hw, -hh, o0), f.p(-hw, -hh, o0), f.p(-hw, hh, o0), f.p(hw, hh, o0)], e, c);
    }
    m.uv1.resize(m.pos.len(), [DARK, k.seed]);
}

/// 가로 간판. em은 글자 크기(m)이고 폭에 맞지 않으면 줄인다.
#[allow(clippy::too_many_arguments)]
pub fn plate(m: &mut MeshBuf, g: &Glyphs, f: Face, w: f32, h: f32, thick: f32, em: f32, text: &str, k: Ink) {
    let (hw, hh) = (w * 0.5, h * 0.5);
    if thick > 0.04 {
        sides(m, &f, hw, hh, 0.0, thick, &k, false);
    }
    line(m, g, &f, [hw, hh], thick, em, text, &k);
}
fn line(m: &mut MeshBuf, g: &Glyphs, f: &Face, half: V2, o: f32, em: f32, text: &str, k: &Ink) {
    let [hw, hh] = half;
    let font = k.font as usize;
    let tw = g.width(text, font);
    let em = em.min(hw * 1.84 / tw.max(0.1)).min(hh * 1.7);
    // 글자 줄의 위아래는 빈 칸으로 채운다
    let band = (em * 0.5 * (CELL - 6.0) / EM).min(hh);
    blank(m, f, [-hw, band, hw, hh], o, k);
    blank(m, f, [-hw, -hh, hw, -band], o, k);
    let mut x = -tw * em * 0.5;
    blank(m, f, [-hw, -band, x, band], o, k);
    let vv = band / em * EM / SIZE[1];
    for c in text.chars() {
        let Some((i, a)) = (if c == ' ' { None } else { g.get(c, font) }) else {
            blank(m, f, [x, -band, x + 0.3 * em, band], o, k);
            x += 0.3 * em;
            continue;
        };
        let q = cell(i);
        let hu = a * 0.5 * EM / SIZE[0];
        put(m, f, [x, -band, x + a * em, band], o, [q[0] - hu, q[1] - vv, q[0] + hu, q[1] + vv], k);
        x += a * em;
    }
    blank(m, f, [x, -band, hw, band], o, k);
}

/// 세로로 매단 돌출 간판. f의 out은 건물 밖, 판은 그 방향으로 뻗고 양쪽 면에 글자가 있다.
#[allow(clippy::too_many_arguments)]
pub fn blade(m: &mut MeshBuf, g: &Glyphs, f: Face, w: f32, h: f32, gap: f32, text: &str, k: Ink) {
    let t = 0.11;
    let mid = f.p(0.0, 0.0, gap + w * 0.5);
    for s in [1.0f32, -1.0] {
        // 길 양쪽에서 읽히는 두 면
        let face = Face { at: mid, right: mul(f.out, s), out: mul(f.right, -s) };
        if s > 0.0 {
            sides(m, &face, w * 0.5, h * 0.5, -t, t, &k, false);
        }
        stack(m, g, &face, [w * 0.5, h * 0.5], t, text, &k);
    }
    let bar = Ink { bg: [70, 72, 74], glow: DARK, ..k };
    for y in [-0.36f32, 0.36] {
        let b = Face { at: f.p(0.0, y * h, 0.0), ..f };
        let c = bar.color();
        m.quad([b.p(-0.03, -0.03, 0.0), b.p(-0.03, -0.03, gap), b.p(-0.03, 0.03, gap), b.p(-0.03, 0.03, 0.0)], [BLANK; 4], c);
        m.quad([b.p(0.03, -0.03, gap), b.p(0.03, -0.03, 0.0), b.p(0.03, 0.03, 0.0), b.p(0.03, 0.03, gap)], [BLANK; 4], c);
        m.uv1.resize(m.pos.len(), [DARK, 0.0]);
    }
}
fn stack(m: &mut MeshBuf, g: &Glyphs, f: &Face, half: V2, o: f32, text: &str, k: &Ink) {
    let [hw, hh] = half;
    let font = k.font as usize;
    // 영문은 눕히지 않고 한 줄에 작게 쓴다
    if text.chars().any(|c| c.is_ascii_alphabetic()) && text.chars().count() > 5 {
        return line(m, g, f, half, o, hw * 0.9, text, k);
    }
    let v: Vec<_> = text.chars().filter_map(|c| g.get(c, font)).collect();
    let n = v.len().max(1) as f32;
    let em = (hw * 1.62).min(hh * 1.88 / n);
    let side = (em * 0.5 * (CELL - 6.0) / EM).min(hw);
    let step = em.max((hh * 1.7 / n).min(em * 1.35));
    let row = em * 0.5;
    let top = step * n * 0.5;
    blank(m, f, [-hw, -hh, -side, hh], o, k);
    blank(m, f, [side, -hh, hw, hh], o, k);
    let mut y = hh;
    for (j, (i, _)) in v.iter().enumerate() {
        let c = top - step * (j as f32 + 0.5);
        blank(m, f, [-side, c + row, side, y], o, k);
        let q = cell(*i);
        let (hu, hv) = (side / em * EM / SIZE[0], row / em * EM / SIZE[1]);
        put(m, f, [-side, c - row, side, c + row], o, [q[0] - hu, q[1] - hv, q[0] + hu, q[1] + hv], k);
        y = c - row;
    }
    blank(m, f, [-side, -hh, side, y], o, k);
}

/// 바탕 없이 벽에 붙은 글자. 여러 겹을 띄워 두께를 만든다.
pub fn letters(m: &mut MeshBuf, g: &Glyphs, f: Face, em: f32, text: &str, k: Ink, thick: f32, layers: u32) {
    let font = k.font as usize;
    let pad = 2.0 / EM;
    for l in 0..layers {
        let front = l + 1 == layers;
        let o = 0.05 + thick * l as f32 / layers.saturating_sub(1).max(1) as f32;
        let kk = if front { k } else { Ink { glow: DARK, bg: [1, 0, 0], ..k } };
        let mut x = -g.width(text, font) * em * 0.5;
        for c in text.chars() {
            let Some((i, a)) = (if c == ' ' { None } else { g.get(c, font) }) else {
                x += 0.3 * em;
                continue;
            };
            let q = cell(i);
            let (w, hh) = (a * 0.5 + pad, 0.5 * (CELL - 4.0) / EM);
            let (hu, hv) = (w * EM / SIZE[0], hh * EM / SIZE[1]);
            let cx = x + a * em * 0.5;
            put(m, &f, [cx - w * em, -hh * em, cx + w * em, hh * em], o, [q[0] - hu, q[1] - hv, q[0] + hu, q[1] + hv], &kk);
            x += a * em;
        }
    }
}

/// 체인이 아닌 가게의 배색: (바탕, 글자색 번호, 글꼴, 방식). 요즘 종로 거리의 간판 비율에 맞췄다.
const SCHEMES: [([u8; 3], u8, u8, f32); 22] = [
    ([28, 28, 30], 0, 0, LETTERS), ([28, 28, 30], 0, 2, LETTERS), ([36, 34, 33], 8, 0, LETTERS), ([244, 243, 238], 1, 0, PANEL), ([240, 238, 230], 2, 1, PANEL), ([246, 246, 244], 3, 0, PANEL),
    ([150, 26, 30], 0, 1, PANEL), ([176, 34, 28], 5, 1, PANEL), ([24, 58, 120], 0, 0, PANEL), ([20, 92, 66], 0, 0, PANEL), ([236, 186, 40], 1, 1, PANEL), ([236, 236, 230], 4, 0, PANEL),
    ([96, 62, 40], 8, 3, LETTERS), ([74, 50, 36], 0, 0, LETTERS), ([58, 62, 66], 0, 0, LETTERS), ([230, 224, 210], 7, 3, LETTERS), ([20, 44, 60], 0, 2, LETTERS), ([222, 108, 34], 0, 1, PANEL),
    ([250, 250, 248], 1, 2, PANEL), ([44, 40, 60], 0, 0, PANEL), ([28, 28, 30], 5, 1, LETTERS), ([240, 240, 236], 9, 0, PANEL),
];
pub fn scheme(w: &World, s: &Shop) -> Ink {
    let h = s.name.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    let seed = (h >> 8 & 255) as f32 / 255.0;
    if let Some((bg, ink)) = s.brand.and_then(|b| w.looks.brands.get(b as usize)) {
        return Ink { bg: *bg, ink: *ink, font: 0, glow: if bg.iter().all(|c| *c < 60) { LETTERS } else { PANEL }, seed };
    }
    let (bg, ink, font, glow) = SCHEMES[(h >> 16) as usize % SCHEMES.len()];
    let v = 0.86 + 0.28 * (h >> 4 & 15) as f32 / 15.0;
    Ink { bg: bg.map(|c| (c as f32 * v).min(250.0) as u8), ink, font, glow, seed }
}
