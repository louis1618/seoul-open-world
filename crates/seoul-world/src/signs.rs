//! 간판: 실제 상호를 글자판(SDF)으로 짜 맞춘다.
//!
//! 정점 색 rgb=바탕색, a=(글자색 번호 + 글꼴 채널*64)/255. uv=글자판 좌표(무늬 판은 8 m를 1로 한 자리), uv1=(빛나는 방식, 난수).
use crate::{data::*, mesh::*, shine::{Light, linear}, util::*};

/// 글자판 한 칸과 그 안의 글자 크기 (화소).
const CELL: f32 = 64.0;
const EM: f32 = 52.0;
const SIZE: V2 = [4096.0, 4096.0];
/// 글자가 없는 칸.
const BLANK: V2 = [1.0 - 32.0 / SIZE[0], 1.0 - 32.0 / SIZE[1]];

/// 빛나는 방식.
pub const DARK: f32 = 0.0;
pub const PANEL: f32 = 1.0;
pub const LETTERS: f32 = 2.0;
/// 검은 판에 줄지어 박힌 색색의 LED
pub const LED: f32 = 3.0;
/// 간판 테두리를 따라 도는 전구 줄
pub const BULB: f32 = 4.0;
/// 네온관과 LED 띠
pub const NEON: f32 = 5.0;
/// 사진 배너 (사진판 4x4 칸)
pub const POSTER: f32 = 6.0;
/// 위에서 등으로 비춘 나무·금속 판
pub const WASH: f32 = 7.0;
/// 천막 차양: 천을 뚫고 가게 불빛이 비친다. ink 0 무지, 1 흰 줄무늬
pub const CLOTH: f32 = 8.0;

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
        [self.bg[0] as f32 / 255.0, self.bg[1] as f32 / 255.0, self.bg[2] as f32 / 255.0, (self.ink as f32 + (self.font % 4) as f32 * 64.0) / 255.0]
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
/// 글꼴 0~3은 글자판 윗절반, 4~7은 아랫절반의 네 채널에 들어 있다.
fn cell(i: u32, font: usize) -> V2 {
    [((i % 64) as f32 + 0.5) * CELL / SIZE[0], ((i / 64) as f32 + 0.5) * CELL / SIZE[1] + if font >= 4 { 0.5 } else { 0.0 }]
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
        let q = cell(i, font);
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
        let q = cell(*i, font);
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
            let q = cell(i, font);
            let (w, hh) = (a * 0.5 + pad, 0.5 * (CELL - 4.0) / EM);
            let (hu, hv) = (w * EM / SIZE[0], hh * EM / SIZE[1]);
            let cx = x + a * em * 0.5;
            put(m, &f, [cx - w * em, -hh * em, cx + w * em, hh * em], o, [q[0] - hu, q[1] - hv, q[0] + hu, q[1] + hv], &kk);
            x += a * em;
        }
    }
}

/// 역과 열차의 글자 한 줄 (hall.wesl): 색을 그대로 싣는다. 폭 wide를 넘으면 줄인다. lit이면 스스로 빛난다
pub fn script(m: &mut MeshBuf, g: &Glyphs, at: V3, right: V2, out: V2, em: f32, wide: f32, text: &str, ink: [u8; 3], lit: bool) {
    let f = Face { at, right, out };
    let em = em.min(wide / g.width(text, 0).max(0.1));
    let pad = 2.0 / EM;
    let c = [0.0, ink[0] as f32 / 255.0, ink[1] as f32 / 255.0, ink[2] as f32 / 255.0];
    let mut x = -g.width(text, 0) * em * 0.5;
    for ch in text.chars() {
        let Some((i, a)) = (if ch == ' ' { None } else { g.get(ch, 0) }) else {
            x += 0.3 * em;
            continue;
        };
        let q = cell(i, 0);
        let (w, hh) = (a * 0.5 + pad, 0.5 * (CELL - 4.0) / EM);
        let (hu, hv) = (w * EM / SIZE[0], hh * EM / SIZE[1]);
        let cx = x + a * em * 0.5;
        let (r, uv) = ([cx - w * em, -hh * em, cx + w * em, hh * em], [q[0] - hu, q[1] - hv, q[0] + hu, q[1] + hv]);
        m.quad([f.p(r[0], r[1], 0.0), f.p(r[2], r[1], 0.0), f.p(r[2], r[3], 0.0), f.p(r[0], r[3], 0.0)], [[uv[0], uv[3]], [uv[2], uv[3]], [uv[2], uv[1]], [uv[0], uv[1]]], c);
        m.uv1.resize(m.pos.len(), [0.0, if lit { 99.0 } else { 1.0 }]);
        x += a * em;
    }
}

impl Face {
    /// 같은 평면에서 옆으로 u, 위로 v, 앞으로 o 옮긴 자리.
    pub fn shift(&self, u: f32, v: f32, o: f32) -> Face {
        Face { at: self.p(u, v, o), ..*self }
    }
}
/// 바탕 없는 글자 한 줄. 자리는 f의 가운데 그대로.
pub fn words(m: &mut MeshBuf, g: &Glyphs, f: &Face, em: f32, text: &str, k: Ink) {
    letters(m, g, f.shift(0.0, 0.0, -0.04), em, text, k, 0.0, 1);
}
/// 무늬를 입힌 판. uv는 8 m를 1로 한 자리.
fn tile(m: &mut MeshBuf, f: &Face, half: V2, o: f32, k: &Ink) {
    let [hw, hh] = half;
    put(m, f, [-hw, -hh, hw, hh], o, [0.0, hh / 4.0, hw / 4.0, 0.0], k);
}
/// 판 둘레를 도는 띠: 전구 줄이나 네온관.
fn rim(m: &mut MeshBuf, f: &Face, half: V2, o: f32, t: f32, k: &Ink) {
    let [hw, hh] = half;
    for (r, len) in [([-hw, hh - t, hw, hh], hw * 2.0), ([-hw, -hh, hw, -hh + t], hw * 2.0)] {
        put(m, f, r, o, [0.0, t / 8.0, len / 8.0, 0.0], k);
    }
    // 세로 띠는 길이 방향이 uv의 x가 되게 돌려 넣는다
    for x in [-hw, hw - t] {
        let (a, l) = (hh - t, (hh - t) / 4.0);
        m.quad([f.p(x, -a, o), f.p(x + t, -a, o), f.p(x + t, a, o), f.p(x, a, o)], [[0.0, 0.0], [0.0, t / 8.0], [l, t / 8.0], [l, 0.0]], k.color());
        m.uv1.resize(m.pos.len(), [k.glow, k.seed]);
    }
}
/// 벽을 따라 뻗은 네온관이나 LED 띠.
pub fn strip(m: &mut MeshBuf, f: &Face, half: V2, o: f32, k: &Ink) {
    let [hw, hh] = half;
    put(m, f, [-hw, -hh, hw, hh], o, if hw > hh { [0.0, hh / 4.0, hw / 4.0, 0.0] } else { [0.0, 0.01, 0.01, 0.0] }, k);
}
/// 사진 배너. i는 사진판의 칸 번호.
pub fn poster(m: &mut MeshBuf, f: &Face, half: V2, o: f32, i: u32, k: &Ink) {
    let (x, y) = ((i % 4) as f32 * 0.25, (i / 4 % 4) as f32 * 0.25);
    // 칸의 가운데를 판의 비율에 맞춰 잘라 쓴다
    let a = half[0] / half[1];
    let (cu, cv) = (0.1235 * a.min(1.0), 0.1235 / a.max(1.0));
    put(m, f, [-half[0], -half[1], half[0], half[1]], o, [x + 0.125 - cu, y + 0.125 - cv, x + 0.125 + cu, y + 0.125 + cv], &Ink { glow: POSTER, ..*k });
}
/// 둥근 판: 앞면과 테.
pub fn disc(m: &mut MeshBuf, f: &Face, r: f32, t: f32, k: &Ink) {
    let n = m.pos.len();
    m.tube(f.p(0.0, 0.0, 0.0), f.p(0.0, 0.0, t), r, r, 20, k.color(), true);
    m.uv.truncate(n);
    m.uv.resize(m.pos.len(), BLANK);
    m.uv1.resize(m.pos.len(), [k.glow, k.seed]);
}
fn pale(c: [u8; 3]) -> bool {
    c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32 > 1350
}
fn on(c: [u8; 3]) -> u8 {
    if pale(c) { 1 } else { 0 }
}

/// 간판 하나에 들어갈 말과 배색.
#[derive(Clone)]
pub struct Board {
    pub name: String,
    /// 업종에 흔히 덧붙는 말. 없으면 빈 줄
    pub sub: &'static str,
    /// 몇 층 가게인가. 0이면 적지 않는다
    pub floor: u8,
    pub k: Ink,
    pub acc: [u8; 3],
    /// 꾸밈새를 고르는 난수
    pub form: u32,
}
/// 판(불투명)과 글자(바탕 없음)를 함께 쌓는다.
pub struct Pen<'a> {
    pub s: &'a mut MeshBuf,
    pub l: &'a mut MeshBuf,
    /// 이 간판들이 거리에 뿌리는 빛
    pub lit: &'a mut Vec<Light>,
    /// 건물 앞 땅의 높이
    pub base: f32,
}
impl Pen<'_> {
    /// 간판 앞면이 내는 빛. 밝기와 꺼진 간판은 sign.wesl과 같은 난수로 정한다.
    fn cast(&mut self, f: &Face, half: V2, k: &Ink, led: bool) {
        if k.glow == DARK || (k.seed * 17.0).fract() < 0.09 {
            return;
        }
        let bg = linear(k.bg);
        let c = if led { [0.30, 0.24, 0.20] } else if k.glow == LETTERS { bg.map(|v| 0.16 + v * 0.4) } else { bg.map(|v| v * 0.85 + 0.05) };
        let s = half[0] * half[1] * 4.0 * (0.90 + 1.10 * (k.seed * 3.1).fract());
        self.lit.push(Light { p: [f.at[0], f.at[2]], y: (f.at[1] - self.base).max(0.0), n: f.out, rgb: c.map(|v| v * s) });
    }
    fn text(&mut self, g: &Glyphs, f: &Face, o: f32, em: f32, wide: f32, text: &str, k: Ink) {
        let em = em.min(wide / g.width(text, k.font as usize).max(0.1));
        words(self.l, g, &f.shift(0.0, 0.0, o), em, text, k);
    }
    /// 세로 돌출 간판의 한 면.
    fn front(&mut self, g: &Glyphs, f: &Face, half: V2, o: f32, b: &Board) {
        let [hw, hh] = half;
        let k = b.k;
        self.cast(f, half, &k, b.form % 10 < 2 && hh > 0.8);
        let floor = if b.floor > 1 { format!("{}F", b.floor) } else { String::new() };
        let cap = Ink { bg: b.acc, ink: on(b.acc), font: 0, glow: PANEL, ..k };
        match b.form % 10 {
            // 색색의 LED 판, 전구 테두리, 네온 글자
            0 | 1 if hh > 0.8 => {
                tile(self.s, f, half, o, &Ink { bg: [6, 6, 8], glow: LED, ..k });
                rim(self.s, f, half, o + 0.012, 0.075, &Ink { bg: [255, 196, 96], glow: BULB, ..k });
                let ink = [0u8, 5, 10, 6][(b.form / 10 % 4) as usize];
                self.down(g, &f.shift(0.0, 0.0, o + 0.02), [hw - 0.1, hh - 0.1], &b.name, Ink { ink, glow: LETTERS, ..k });
            }
            // 위아래에 다른 색 띠: 업종과 층
            2..=5 if hh > 0.75 => {
                let top = if b.sub.is_empty() { 0.0 } else { (hw * 0.24).min(hh * 0.2) };
                let low = if floor.is_empty() { 0.0 } else { (hw * 0.26).min(hh * 0.2) };
                if top > 0.0 {
                    line(self.s, g, &f.shift(0.0, hh - top, 0.0), [hw, top], o, top * 1.3, b.sub, &cap);
                }
                if low > 0.0 {
                    let inv = if b.form % 2 == 0 { cap } else { Ink { font: 0, ..k } };
                    line(self.s, g, &f.shift(0.0, -hh + low, 0.0), [hw, low], o, low * 1.45, &floor, &inv);
                }
                stack(self.s, g, &f.shift(0.0, low - top, 0.0), [hw, hh - top - low], o, &b.name, &k);
                if b.form % 10 == 5 {
                    rim(self.s, f, half, o + 0.012, 0.028, &Ink { bg: b.acc, glow: NEON, ..k });
                }
            }
            // 위는 사진, 아래는 이름
            6 if hh > 1.2 && matches!(b.k.seed, s if s < 0.6) => {
                let up = hw.min(hh * 0.5);
                poster(self.s, &f.shift(0.0, hh - up, 0.0), [hw, up], o, b.form / 10, &k);
                stack(self.s, g, &f.shift(0.0, -up, 0.0), [hw, hh - up], o, &b.name, &k);
            }
            _ => stack(self.s, g, f, half, o, &b.name, &k),
        }
    }
    /// 바탕 없는 글자를 세로로 내려쓴다.
    fn down(&mut self, g: &Glyphs, f: &Face, half: V2, text: &str, k: Ink) {
        let v: Vec<char> = text.chars().filter(|c| *c != ' ').collect();
        if v.iter().all(|c| c.is_ascii()) && v.len() > 4 {
            return self.text(g, f, 0.0, half[0], half[0] * 1.9, text, k);
        }
        let n = v.len().max(1) as f32;
        let em = (half[0] * 1.7).min(half[1] * 1.9 / n);
        let step = em.max((half[1] * 1.8 / n).min(em * 1.25));
        for (i, c) in v.iter().enumerate() {
            words(self.l, g, &f.shift(0.0, step * ((n - 1.0) * 0.5 - i as f32), 0.0), em, &c.to_string(), k);
        }
    }
    /// 건물에서 뻗어 나온 세로 간판. f의 out은 건물 밖.
    pub fn tower(&mut self, g: &Glyphs, f: Face, w: f32, h: f32, gap: f32, b: &Board) {
        let t = 0.10;
        let round = b.form % 10 == 9 && h < 1.5;
        let mid = f.p(0.0, 0.0, gap + w * 0.5);
        for s in [1.0f32, -1.0] {
            let face = Face { at: mid, right: mul(f.out, s), out: mul(f.right, -s) };
            if round {
                disc(self.s, &face, w * 0.5, t, &b.k);
                self.text(g, &face, t + 0.005, w * 0.42, w * 0.82, &b.name, b.k);
                continue;
            }
            if s > 0.0 {
                sides(self.s, &face, w * 0.5, h * 0.5, -t, t, &b.k, false);
            }
            self.front(g, &face, [w * 0.5, h * 0.5], t, b);
        }
        let bar = Ink { bg: [70, 72, 74], glow: DARK, ..b.k };
        for y in [-0.36f32, 0.36] {
            let q = Face { at: f.p(0.0, y * h, 0.0), ..f };
            let c = bar.color();
            self.s.quad([q.p(-0.03, -0.03, 0.0), q.p(-0.03, -0.03, gap), q.p(-0.03, 0.03, gap), q.p(-0.03, 0.03, 0.0)], [BLANK; 4], c);
            self.s.quad([q.p(0.03, -0.03, gap), q.p(0.03, -0.03, 0.0), q.p(0.03, 0.03, 0.0), q.p(0.03, 0.03, gap)], [BLANK; 4], c);
            self.s.uv1.resize(self.s.pos.len(), [DARK, 0.0]);
        }
    }
    /// 가게 앞에 세운 불 켜진 입간판.
    pub fn stand(&mut self, g: &Glyphs, f: Face, b: &Board) {
        if b.form % 5 < 2 && b.k.glow != LETTERS {
            self.balloon(g, f, b);
            return;
        }
        let (hw, hh) = (0.30, 0.78);
        let base = Ink { bg: [22, 22, 24], glow: DARK, ..b.k };
        let c = f.shift(0.0, hh + 0.22, 0.0);
        for s in [1.0f32, -1.0] {
            let q = Face { at: c.at, right: mul(f.out, s), out: mul(f.right, -s) };
            if s > 0.0 {
                sides(self.s, &q, hw, hh, -0.15, 0.15, &b.k, false);
                sides(self.s, &f_at(&q, -hh - 0.11), 0.36, 0.11, -0.22, 0.22, &base, true);
                blank(self.s, &f_at(&q, -hh - 0.11), [-0.36, -0.11, 0.36, 0.11], 0.22, &base);
            }
            self.front(g, &q, [hw, hh], 0.15, &Board { form: b.form % 4 + 2, floor: 0, ..b.clone() });
        }
    }
    /// 바람을 넣어 세운 풍선 간판: 둥근 기둥이 안에서부터 빛나고 이름이 앞뒤로 내려온다.
    fn balloon(&mut self, g: &Glyphs, f: Face, b: &Board) {
        let (r, h) = (0.36, 2.15);
        let k = Ink { glow: PANEL, ..b.k };
        // 천이 조금씩 접힌 단면: 높이마다 반지름이 다르다
        let prof = [(0.10, 0.90), (0.22, 1.0), (0.75, 0.985), (1.30, 1.0), (1.72, 0.985), (1.90, 0.90), (2.03, 0.70), (2.11, 0.42), (h, 0.02)];
        let at = |a: f32, y: f32, q: f32| {
            let (s, c) = a.sin_cos();
            f.p(s * r * q, y, c * r * q)
        };
        let nrm = |a: f32, up: f32| {
            let (s, c) = a.sin_cos();
            let l = (1.0 + up * up).sqrt();
            [(f.right[0] * s + f.out[0] * c) / l, up / l, (f.right[1] * s + f.out[1] * c) / l]
        };
        let n = 26;
        const TAU: f32 = std::f32::consts::TAU;
        for w in prof.windows(2) {
            let ((y0, q0), (y1, q1)) = (w[0], w[1]);
            let up = (q0 - q1) * r / (y1 - y0);
            for i in 0..n {
                let (a, c) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
                self.s.quad_n([at(a, y0, q0), at(c, y0, q0), at(c, y1, q1), at(a, y1, q1)], [nrm(a, up), nrm(c, up), nrm(c, up), nrm(a, up)], [BLANK; 4], k.color());
            }
        }
        self.s.uv1.resize(self.s.pos.len(), [k.glow, k.seed]);
        let base = Ink { bg: [24, 24, 26], glow: DARK, ..k };
        sides(self.s, &f.shift(0.0, 0.07, 0.0), 0.31, 0.07, -0.31, 0.31, &base, true);
        blank(self.s, &f.shift(0.0, 0.07, 0.0), [-0.31, -0.07, 0.31, 0.07], 0.31, &base);
        let v: Vec<char> = b.name.chars().filter(|c| *c != ' ').take(6).collect();
        let em = (1.45 / v.len().max(1) as f32).min(0.40);
        for s in [1.0f32, -1.0] {
            let q = Face { at: f.at, right: mul(f.right, s), out: mul(f.out, s) };
            for (i, c) in v.iter().enumerate() {
                letters(self.l, g, q.shift(0.0, 1.78 - em * (i as f32 + 0.5), r - 0.044), em * 0.92, &c.to_string(), Ink { glow: PANEL, ..k }, 0.004, 1);
            }
        }
        self.lit.push(Light { p: [f.at[0], f.at[2]], y: 1.2, n: [0.0; 2], rgb: linear(k.bg).map(|c| (c + 0.02) * 6.0) });
    }
    /// 가게 앞면을 두르는 가는 LED 띠: 간판 둘레나 유리창 틀을 따라 간다.
    pub fn trim(&mut self, f: &Face, half: V2, o: f32, rgb: [u8; 3], seed: f32) {
        let k = Ink { bg: rgb, ink: 0, font: 0, glow: NEON, seed };
        rim(self.s, f, half, o, 0.035, &k);
        self.lit.push(Light { p: [f.at[0], f.at[2]], y: f.at[1] - self.base, n: f.out, rgb: linear(rgb).map(|c| c * half[0].min(4.0) * 5.0) });
    }
    /// 가게 앞 천막 차양: f는 천이 벽에 붙는 줄의 가운데, w 폭, d 내민 길이, drop 앞이 처진 높이.
    pub fn awning(&mut self, f: &Face, w: f32, d: f32, drop: f32, rgb: [u8; 3], striped: bool, seed: f32) {
        let k = Ink { bg: rgb, ink: striped as u8, font: 0, glow: CLOTH, seed };
        let hw = w * 0.5;
        let uv = |u: f32, v: f32| [u / 8.0, v / 8.0];
        let mut quad = |p: [V3; 4], v: [f32; 2]| {
            let t = [uv(-hw, v[0]), uv(hw, v[0]), uv(hw, v[1]), uv(-hw, v[1])];
            self.s.quad(p, t, k.color());
            self.s.quad([p[1], p[0], p[3], p[2]], [t[1], t[0], t[3], t[2]], k.color());
            self.s.uv1.resize(self.s.pos.len(), [k.glow, k.seed]);
        };
        let (y1, y2) = (-drop, -drop - 0.20);
        quad([f.p(-hw, y1, d), f.p(hw, y1, d), f.p(hw, 0.0, 0.03), f.p(-hw, 0.0, 0.03)], [0.2, 0.2 + d]);
        quad([f.p(-hw, y2, d + 0.004), f.p(hw, y2, d + 0.004), f.p(hw, y1, d + 0.004), f.p(-hw, y1, d + 0.004)], [0.0, 0.2]);
        // 양옆의 세모꼴 천
        for s in [-hw, hw] {
            let p = [f.p(s, y1, d), f.p(s, 0.0, 0.03), f.p(s, y1, 0.03)];
            for q in [[p[0], p[1], p[2], p[2]], [p[1], p[0], p[2], p[2]]] {
                self.s.quad(q, [uv(0.0, 0.3), uv(0.0, 0.3), uv(0.0, 0.3), uv(0.0, 0.3)], k.color());
            }
            self.s.uv1.resize(self.s.pos.len(), [k.glow, k.seed]);
        }
    }
    /// 가게 위 가로 간판.
    pub fn fascia(&mut self, g: &Glyphs, f: Face, w: f32, h: f32, b: &Board) {
        let (hw, hh, t) = (w * 0.5, h * 0.5, 0.17);
        let k = b.k;
        let dark = Ink { bg: [k.bg[0].min(70), k.bg[1].min(70), k.bg[2].min(74)], ..k };
        let form = b.form / 7 % 12;
        self.cast(&f, [hw, hh], &k, matches!(form, 2 | 3) && w > 2.6);
        if k.glow == LETTERS || matches!(form, 0 | 1) && !pale(k.bg) {
            // 어두운 판에 띄운 입체 글자. 뒤로 빛이 번진다
            sides(self.s, &f, hw, hh, 0.0, 0.10, &dark, false);
            tile(self.s, &f, [hw, hh], 0.10, &Ink { glow: WASH, ..dark });
            let sub = !b.sub.is_empty() && w > 3.4 && b.form % 3 != 0;
            let em = (h * 0.62).min(w * if sub { 0.60 } else { 0.86 } / g.width(&b.name, k.font as usize).max(0.1));
            let ink = if k.ink == 1 { 0 } else { k.ink };
            let half = g.width(&b.name, k.font as usize) * em * 0.5;
            let at = if sub { -hw * 0.94 + half + 0.1 } else { 0.0 };
            letters(self.l, g, f.shift(at, 0.0, 0.07), em, &b.name, Ink { ink, glow: LETTERS, bg: [90, 84, 76], ..k }, 0.06, 3);
            if sub {
                let u = hw * 0.94 - g.width(b.sub, 0) * h * 0.13;
                self.text(g, &f.shift(u, -hh * 0.18, 0.0), 0.11, h * 0.25, w * 0.3, b.sub, Ink { ink: 0, font: 0, ..k });
            }
            return;
        }
        if matches!(form, 2 | 3) && w > 2.6 {
            sides(self.s, &f, hw, hh, 0.0, t, &dark, false);
            tile(self.s, &f, [hw, hh], t, &Ink { bg: [6, 6, 8], glow: LED, ..k });
            rim(self.s, &f, [hw, hh], t + 0.012, 0.08, &Ink { bg: [255, 196, 96], glow: BULB, ..k });
            self.text(g, &f, t + 0.02, h * 0.6, w * 0.8, &b.name, Ink { ink: [0, 5, 10, 0][(b.form / 90 % 4) as usize], glow: LETTERS, ..k });
            return;
        }
        if matches!(form, 4..=7) && w > 2.4 {
            // 둥근 표장, 이름, 작은 글
            sides(self.s, &f, hw, hh, 0.0, t, &k, false);
            blank(self.s, &f, [-hw, -hh, hw, hh], t, &k);
            let em = (h * 0.60).min(w * 0.56 / g.width(&b.name, k.font as usize).max(0.1));
            let half = g.width(&b.name, k.font as usize) * em * 0.5;
            let r = h * 0.33;
            let left = -(half * 2.0 + r * 2.4) * 0.5;
            if form < 6 {
                let c = f.shift(left + r, 0.0, t);
                disc(self.s, &c, r, 0.012, &Ink { bg: b.acc, ..k });
                let one: String = b.name.chars().take(1).collect();
                self.text(g, &c, 0.02, r * 1.25, r * 1.3, &one, Ink { ink: on(b.acc), ..k });
            } else {
                blank(self.s, &f, [-hw, -hh, hw, -hh + h * 0.14], t + 0.004, &Ink { bg: b.acc, ..k });
                blank(self.s, &f, [-hw, hh - h * 0.05, hw, hh], t + 0.004, &Ink { bg: b.acc, ..k });
            }
            let u = if form < 6 { left + r * 2.4 + half } else { 0.0 };
            self.text(g, &f.shift(u, h * 0.02, 0.0), t + 0.006, em, w * 0.7, &b.name, k);
            if !b.sub.is_empty() && hw - u - half > h * 1.3 {
                self.text(g, &f.shift((u + half + hw) * 0.5, -h * 0.05, 0.0), t + 0.006, h * 0.24, hw - u - half - 0.2, b.sub, Ink { font: 0, ..k });
            }
            return;
        }
        plate(self.s, g, f, w, h, t, h * 0.62, &b.name, k);
        if form == 8 {
            rim(self.s, &f, [hw, hh], t + 0.012, 0.03, &Ink { bg: b.acc, glow: NEON, ..k });
        }
    }
}
fn f_at(f: &Face, v: f32) -> Face {
    f.shift(0.0, v, 0.0)
}

/// 체인이 아닌 가게의 배색: (바탕, 글자색 번호, 방식, 곁들인 색). 종로 거리 사진의 간판 비율에 맞췄다.
const SCHEMES: [([u8; 3], u8, f32, [u8; 3]); 38] = [
    ([28, 28, 30], 0, LETTERS, [200, 40, 40]), ([22, 22, 24], 0, PANEL, [214, 32, 40]), ([36, 34, 33], 8, LETTERS, [180, 140, 80]), ([248, 248, 244], 1, PANEL, [206, 30, 36]), ([246, 244, 236], 2, PANEL, [30, 32, 36]), ([248, 248, 248], 3, PANEL, [236, 120, 30]),
    ([190, 24, 30], 0, PANEL, [250, 220, 60]), ([206, 30, 30], 5, PANEL, [30, 26, 26]), ([24, 70, 160], 0, PANEL, [250, 250, 250]), ([14, 110, 80], 0, PANEL, [240, 230, 180]), ([250, 206, 30], 1, PANEL, [200, 26, 32]), ([244, 246, 240], 4, PANEL, [16, 110, 70]),
    ([96, 62, 40], 8, LETTERS, [226, 200, 150]), ([74, 50, 36], 0, LETTERS, [230, 170, 70]), ([58, 62, 66], 0, LETTERS, [90, 200, 220]), ([252, 214, 40], 2, PANEL, [30, 30, 34]), ([20, 44, 60], 0, LETTERS, [240, 200, 70]), ([230, 100, 24], 0, PANEL, [40, 28, 24]),
    ([250, 250, 248], 1, PANEL, [240, 190, 30]), ([50, 34, 110], 0, PANEL, [250, 210, 60]), ([22, 22, 24], 5, PANEL, [206, 28, 34]), ([244, 244, 246], 9, PANEL, [110, 50, 150]), ([0, 120, 190], 0, PANEL, [250, 250, 250]), ([110, 40, 130], 0, PANEL, [250, 230, 90]),
    ([252, 252, 252], 2, PANEL, [20, 70, 160]), ([26, 26, 30], 10, LETTERS, [230, 60, 150]),
    ([216, 14, 40], 0, PANEL, [250, 220, 40]), ([255, 122, 0], 0, PANEL, [30, 26, 26]), ([0, 150, 84], 0, PANEL, [250, 214, 40]), ([18, 52, 190], 5, PANEL, [240, 60, 40]), ([252, 224, 0], 1, PANEL, [220, 20, 30]), ([226, 0, 104], 0, PANEL, [250, 240, 90]),
    ([0, 156, 214], 0, PANEL, [250, 210, 30]), ([128, 196, 30], 1, PANEL, [20, 90, 50]), ([252, 226, 20], 3, PANEL, [20, 60, 160]), ([210, 20, 30], 0, PANEL, [250, 250, 250]), ([20, 84, 200], 0, PANEL, [250, 220, 30]), ([250, 250, 250], 2, PANEL, [250, 200, 0]),
];
/// 업종마다 어울리는 글꼴: 식당과 술집은 붓글씨와 둥근 글씨, 병원과 학원은 반듯한 글씨.
fn face_of(trade: u8, h: u32) -> u8 {
    let v: &[u8] = match trade {
        4 | 8 => &[1, 6, 7, 4, 6, 2, 7, 1],
        2 | 3 => &[5, 0, 3, 7, 4],
        7 | 6 | 10 => &[0, 0, 1, 5, 2],
        9 | 5 => &[5, 3, 0, 4],
        _ => &[0, 1, 2, 4, 5],
    };
    v[(h % v.len() as u32) as usize]
}
fn sub_of(trade: u8, h: u32) -> &'static str {
    let v: &[&str] = match trade {
        1 => &["24시 영업", "", "정품 할인"],
        2 => &["커피 디저트", "", "테라스"],
        3 => &["", "커피 디저트"],
        4 => &["숯불구이 전문", "점심특선", "단체석 완비", "포장 배달", "맛집", ""],
        8 => &["국산 생맥주", "안주 세트", "모임 회식 환영", "소주 막걸리", "하이볼 와인", ""],
        5 => &["신메뉴 출시", "할인 세일", ""][1..],
        9 => &["", "네일 속눈썹"],
        10 => &["번호이동 기기변경", "", "정품"],
        11 => &["전문점", "", "직영"],
        _ => &["", "", "전문점"],
    };
    v[(h % v.len() as u32) as usize]
}
pub fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
}
pub fn scheme(w: &World, s: &Shop) -> Ink {
    board(w, s, 0, 0).k
}
/// 상호 하나로 간판을 짠다. 같은 가게는 어디서나 같은 배색이고, salt로 꾸밈새만 달라진다.
pub fn board(w: &World, s: &Shop, floor: u8, salt: u32) -> Board {
    let h = hash(&s.name);
    let seed = (h >> 8 & 255) as f32 / 255.0;
    let form = h.rotate_left(11).wrapping_add(salt.wrapping_mul(2_654_435_761)) >> 9;
    if let Some((bg, ink)) = s.brand.and_then(|b| w.looks.brands.get(b as usize)) {
        // 널리 알려진 체인은 바탕색과 글자색만 맞춘다
        let k = Ink { bg: *bg, ink: *ink, font: 0, glow: if bg.iter().all(|c| *c < 60) { LETTERS } else { PANEL }, seed };
        return Board { name: s.name.clone(), sub: "", floor, k, acc: bg.map(|c| (c as f32 * 0.7) as u8), form: 8 * 7 + 7 + form % 2 };
    }
    // 검은 판은 셋에 하나만 남기고 나머지는 색 있는 판으로: 종로3가 사진의 간판은 대부분 흰색, 빨강, 노랑, 파랑, 초록이다
    let i = (h >> 16) as usize % SCHEMES.len();
    let dark = SCHEMES[i].0.iter().all(|c| *c < 80) && (h >> 23) % 3 != 0;
    let (bg, ink, glow, acc) = SCHEMES[if dark { (h >> 9) as usize % 9 + if h >> 25 & 1 == 0 { 3 } else { 26 } } else { i }];
    let v = 0.88 + 0.24 * (h >> 4 & 15) as f32 / 15.0;
    let k = Ink { bg: bg.map(|c| (c as f32 * v).min(252.0) as u8), ink, font: face_of(s.trade, h >> 5), glow, seed };
    Board { name: s.name.clone(), sub: sub_of(s.trade, h >> 13), floor, k, acc, form }
}
