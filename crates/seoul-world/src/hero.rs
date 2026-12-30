//! 광화문~종각의 이름난 곳. 지도 자료만으로는 모양이 나오지 않는 건물을 사진에 맞춰 고친다.
use crate::{city::{CityMesh, code}, collide::bounds, data::*, props::*, signs, util::*};

const STONE: u8 = 18;
/// 월드 좌표의 점이 이 타일 안에 있으면 타일 좌표로.
fn here(t: &TileData, x: f32, z: f32) -> Option<V2> {
    let p = sub([x, z], t.origin());
    (p[0] >= 0.0 && p[1] >= 0.0 && p[0] < TILE && p[1] < TILE).then_some(p)
}
const SEJONG_HALL: V2 = [4515.1, -5222.5];
const PAVILION: V2 = [4684.0, -4994.0];

pub fn patch(w: &World, t: &mut TileData) {
    let o = t.origin();
    // 지도 자료에 아직 없는 건물
    for e in &w.looks.extra {
        let c = mul(e.p.iter().fold([0.0; 2], |a, p| add(a, *p)), 1.0 / e.p.len() as f32);
        if here(t, c[0], c[1]).is_none() {
            continue;
        }
        let pts: Vec<V2> = e.p.iter().map(|p| sub(*p, o)).collect();
        let base = w.height(c[0], c[1]) + 0.12;
        let marks = e.m.iter().map(|(text, size, ink, font, top)| Mark { size: *size, ink: *ink, font: *font, top: *top, text: text.clone() }).collect();
        if e.lift < 0.1 {
            let (min, max) = bounds(&pts);
            for i in (min[0] / 2.0) as i32..=(max[0] / 2.0) as i32 {
                for j in (min[1] / 2.0) as i32..=(max[1] / 2.0) as i32 {
                    if (0..256).contains(&i) && (0..256).contains(&j) && inside(&pts, [i as f32 * 2.0 + 1.0, j as f32 * 2.0 + 1.0]) {
                        t.cover[(j * 256 + i) as usize] |= 128;
                    }
                }
            }
        }
        t.buildings.push(Building { estate: None, kind: 5, floors: (e.h / 4.1) as u8, height: e.h, base, low: base - 0.5, lift: e.lift, open: 0.0, label: 0, seed: 90, pts, style: e.s, hero: true, shops: vec![], marks });
    }
    // 이순신 장군 동상 앞의 네모난 잔디밭
    if let Some(p) = here(t, LAWN[0], LAWN[1]) {
        let k = |v: f32| (v * 0.5).round() as usize;
        for j in k(p[1])..k(p[1] + LAWN[3] - LAWN[1] + 6.0) {
            for i in k(p[0] - 6.0)..k(p[0] + 14.0) {
                let v = &mut t.cover[j * COVER + i];
                if *v & 160 == 0 && *v & 31 != 9 {
                    *v = if j < k(p[1] + LAWN[3] - LAWN[1]) && i >= k(p[0]) && i < k(p[0] + LAWN[2] - LAWN[0]) { 1 } else { 6 };
                }
            }
        }
    }
    // 종로타워: 유리 몸통, 금속 원기둥 셋, 꼭대기의 열린 고리
    if let Some(p) = here(t, 5223.0, -5022.0) {
        let n = |s: &str| w.looks.names.get(s).copied().unwrap_or(0);
        for b in t.buildings.iter_mut().filter(|b| b.kind == 5 && len(sub(obb(&b.pts).0, p)) < 36.0) {
            b.style = n(if b.lift > 100.0 { "jt_ring" } else if b.height > 110.0 { "jt_shaft" } else { "jt_base" });
            b.hero = true;
            if b.lift < 1.0 && b.height < 60.0 {
                b.marks = vec![Mark { size: 1.5, ink: 0, font: 0, top: false, text: "종로타워".into() }];
            }
        }
    }
    // 궁궐과 도성의 문 둘레, 근정전 마당은 돌을 깐 바닥이다
    for l in w.meta.landmarks.iter().filter(|l| (9..=12).contains(&l.id) && l.rect.len() == 4) {
        let (mut c, f) = (sub([l.x, l.z], o), crate::landmarks::axes(l));
        let d = f.d;
        let (hx, hz) = if l.id == 9 { (36.0, 58.0) } else { let e = [len(sub(l.rect[1], l.rect[0])), len(sub(l.rect[2], l.rect[1]))]; (e[0].max(e[1]) * 0.5 + 9.0, e[0].min(e[1]) * 0.5 + 9.0) };
        if l.id == 9 {
            c = add(c, mul(f.r, 36.0));
        }
        if c[0] < -90.0 || c[1] < -90.0 || c[0] > TILE + 90.0 || c[1] > TILE + 90.0 {
            continue;
        }
        for (k, v) in t.cover.iter_mut().enumerate() {
            let q = sub([(k % 256) as f32 * 2.0 + 1.0, (k / 256) as f32 * 2.0 + 1.0], c);
            if *v & 160 == 0 && dot(q, d).abs() < hx && dot(q, right(d)).abs() < hz {
                *v = 6;
            }
        }
    }
    // 전각의 월대와 처마 밑, 앞마당은 흙과 박석이다
    for (l, j) in w.meta.landmarks.iter().filter_map(|l| Some((l, l.hall.as_ref()?))) {
        let c = sub([l.x, l.z], o);
        let [hw, z0, z1] = j.seat();
        let z1 = z1.max(j.court[0] + j.court[1]);
        let far = hw.max(z1).max(-z0) * 1.42;
        if c[0] < -far || c[1] < -far || c[0] > TILE + far || c[1] > TILE + far {
            continue;
        }
        for (k, v) in t.cover.iter_mut().enumerate() {
            let q = sub([(k % 256) as f32 * 2.0 + 1.0, (k / 256) as f32 * 2.0 + 1.0], c);
            let (a, b) = (dot(q, j.d), dot(q, right(j.d)));
            if *v & 160 == 0 && a.abs() < hw + 1.5 && b > z0 - 1.5 && b < z1 + 1.5 {
                *v = 6;
            }
        }
    }
    // 랜드마크 모형의 바닥: 떠 있는 지붕 밑에도 잔디와 나무가 아니라 돌을 깐 광장이 있다
    for b in w.monuments.iter().filter(|m| !matches!(m.part.as_str(), "ntower" | "mast" | "sevit" | "banpo")).flat_map(|m| &m.blocks) {
        let p: Vec<V2> = b.0.iter().map(|q| sub(*q, o)).collect();
        let (lo, hi) = p.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
        if lo[0] > TILE || lo[1] > TILE || hi[0] < 0.0 || hi[1] < 0.0 {
            continue;
        }
        for (k, v) in t.cover.iter_mut().enumerate() {
            let q = [(k % 256) as f32 * 2.0 + 1.0, (k / 256) as f32 * 2.0 + 1.0];
            if *v & 160 == 0 && q[0] > lo[0] && q[1] > lo[1] && q[0] < hi[0] && q[1] < hi[1] && crate::util::inside(&p, q) {
                *v = 6;
            }
        }
    }
    // 남산 꼭대기: 탑과 팔각정을 잇는 계단 광장에는 나무가 없고, 둘레의 시설은 숲에 묻힐 만큼 낮다
    let (tower, pavilion) = ([5630.6f32, -2862.1], [5581.0f32, -2905.7]);
    if o[0] < tower[0] + 200.0 && o[0] + TILE > tower[0] - 200.0 && o[1] < tower[1] + 200.0 && o[1] + TILE > tower[1] - 200.0 {
        let (tower, pavilion) = (sub(tower, o), sub(pavilion, o));
        let d = norm(sub(pavilion, tower));
        for (k, v) in t.cover.iter_mut().enumerate() {
            let q = sub([(k % 256) as f32 * 2.0 + 1.0, (k / 256) as f32 * 2.0 + 1.0], tower);
            let (s, u) = (dot(q, d), dot(q, right(d)));
            if *v & 160 == 0 && (len(q) < 24.0 || (s > 0.0 && s < 66.0 && u.abs() < 14.0) || len(sub(add(q, tower), pavilion)) < 13.0) {
                *v = 6;
            }
        }
        for b in t.buildings.iter_mut() {
            let (c, a) = (obb(&b.pts).0, crate::util::area(&b.pts).abs());
            if len(sub(c, pavilion)) < 7.0 {
                b.kind = 9;
                b.height = 6.4;
                b.floors = 1;
                b.pts = (0..8).map(|i| { let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_4 + 0.39).sin_cos(); add(c, [k * 5.6, s * 5.6]) }).collect();
                b.shops.clear();
                b.hero = true;
            } else if len(sub(c, tower)) < 170.0 && len(sub(c, tower)) > 16.0 {
                b.floors = if a > 120.0 { 2 } else { 1 };
                b.height = 0.9 + 3.6 * b.floors as f32;
                b.kind = 7;
                b.shops.clear();
            }
        }
    }
    // 63빌딩의 낮은 별관은 본관과 같은 금빛 유리다
    if let Some(p) = here(t, 1348.0, 655.0) {
        let gold = w.looks.names.get("gold63").copied().unwrap_or(0);
        for b in t.buildings.iter_mut().filter(|b| len(sub(obb(&b.pts).0, p)) < 14.0) {
            (b.kind, b.style) = (5, gold);
        }
    }
    // 고종 즉위 40년 칭경기념비전: 단청을 칠한 한 칸짜리 전각
    if let Some(p) = here(t, PAVILION[0], PAVILION[1]) {
        for (k, v) in t.cover.iter_mut().enumerate() {
            let q = [(k % 256) as f32 * 2.0 + 1.0, (k / 256) as f32 * 2.0 + 1.0];
            if len(sub(q, p)) < 17.0 && *v & 160 == 0 {
                *v = 6;
            }
        }
        t.buildings.retain(|b| !(b.kind == 12 && len(sub(obb(&b.pts).0, p)) < 6.0));
        if let Some(b) = t.buildings.iter_mut().find(|b| len(sub(obb(&b.pts).0, p)) < 6.0 && b.height < 10.0) {
            b.kind = 9;
            b.height = 5.2;
            b.base += 0.95;
            b.pts = [[-4.6f32, -4.6], [4.6, -4.6], [4.6, 4.6], [-4.6, 4.6]].map(|q| add(p, q)).to_vec();
            b.shops.clear();
            b.hero = true;
        }
    }
    // 세종문화회관: 앞면을 물려 열주와 처마가 설 자리를 만든다
    if let Some(p) = here(t, SEJONG_HALL[0], SEJONG_HALL[1]) {
        if let Some(b) = t.buildings.iter_mut().find(|b| len(sub(obb(&b.pts).0, p)) < 12.0 && b.height < 40.0) {
            let edge = b.pts.iter().map(|q| q[0]).fold(f32::MIN, f32::max) - 9.0;
            for q in &mut b.pts {
                q[0] = q[0].min(edge);
            }
            b.pts.dedup_by(|a, b| len(sub(*a, *b)) < 0.05);
            b.height = 18.0;
            b.hero = true;
        }
    }
}

/// 건물 재질로 그리는 덧붙임.
pub fn build(t: &TileData, m: &mut CityMesh) {
    let w = &mut m.walls;
    if let Some(p) = here(t, SEJONG_HALL[0], SEJONG_HALL[1]) {
        let Some(b) = t.buildings.iter().find(|b| b.hero && len(sub(obb(&b.pts).0, p)) < 14.0 && b.kind != 9) else { return };
        let (min, max) = bounds(&b.pts);
        let (c, h) = ([(min[0] + max[0] + 9.0) * 0.5, (min[1] + max[1]) * 0.5], [(max[0] + 9.0 - min[0]) * 0.5, (max[1] - min[1]) * 0.5]);
        let y = b.base;
        let d = [1.0, 0.0];
        let st = |h: f32, l: f32| code(STONE, 1, 130, h, l);
        let dark = |h: f32, l: f32| code(STONE, 1, 40, h, l);
        // 처마: 아래로 갈수록 들어가는 세 겹의 넓은 판
        for (a, k, out) in [(15.6f32, 1.3f32, 1.0f32), (16.9, 0.9, 3.0), (17.8, 1.9, 5.2), (19.7, 0.8, 3.6)] {
            let s = if out > 5.0 { st(k, h[0] * 2.0) } else { dark(k, h[0] * 2.0) };
            w.block2([c[0], y + a, c[1]], d, h[0] + out, h[1] + out, k, s, st(k, 40.0), true);
        }
        // 뒤로 물러난 무대 탑
        w.block2([c[0] - 16.0, y + 20.4, c[1]], d, 24.0, 22.0, 10.5, st(10.5, 48.0), st(3.0, 40.0), false);
        w.block2([c[0] - 16.0, y + 30.9, c[1]], d, 25.2, 23.2, 1.2, dark(1.2, 48.0), st(1.2, 40.0), true);
        // 열주와 들보
        let x = c[0] + h[0] - 1.6;
        for i in 0..6 {
            let z = c[1] + (i as f32 - 2.5) * (h[1] * 2.0 - 6.0) / 5.0;
            for k in [-1.3f32, 1.3] {
                w.block([x, y - 1.6, z + k], d, 0.95, 0.72, 17.4, st(17.4, 1.9));
            }
            w.block2([x - 4.0, y + 14.6, z], d, 5.0, 2.3, 1.1, dark(1.1, 8.0), dark(1.1, 8.0), true);
            w.block([x, y - 1.6, z], d, 1.6, 2.6, 2.0, st(2.0, 3.0));
        }
        // 계단
        for i in 0..9 {
            w.block([x - 3.0 + i as f32 * 0.42, y - 2.4, c[1]], d, 5.4, h[1] - 4.0, 2.4 - i as f32 * 0.16 + 0.05, st(1.0, 60.0));
        }
    }
    if let Some(p) = here(t, PAVILION[0], PAVILION[1]) {
        // 돌로 쌓은 두 단의 기단과 난간
        let y = t.buildings.iter().find(|b| b.kind == 9 && len(sub(obb(&b.pts).0, p)) < 3.0).map_or(28.0, |b| b.base);
        let c = |h: f32, l: f32| code(STONE, 0, 120, h, l);
        w.block([p[0], y - 1.9, p[1]], [1.0, 0.0], 8.2, 8.2, 1.35, c(1.4, 16.0));
        w.block([p[0], y - 1.9, p[1]], [1.0, 0.0], 6.6, 6.6, 1.88, c(1.9, 13.0));
        for i in 0..24 {
            let (s, k) = (i / 6, (i % 6) as f32 / 6.0 * 15.6 - 7.8);
            let q = match s { 0 => [k, -7.8], 1 => [7.8, k], 2 => [-k, 7.8], _ => [-7.8, -k] };
            if q[1] > 7.0 && q[0].abs() < 1.6 {
                continue;
            }
            w.block([p[0] + q[0], y - 0.6, p[1] + q[1]], [1.0, 0.0], 0.20, 0.20, 1.25, c(1.2, 0.4));
            let n = match s { 0 | 2 => [1.0, 0.0], _ => [0.0, 1.0] };
            let e = add(q, mul(n, if s < 2 { 1.3 } else { -1.3 }));
            w.block2([p[0] + e[0], y + 0.10, p[1] + e[1]], n, 1.1, 0.11, 0.24, c(0.3, 2.0), c(0.3, 2.0), true);
        }
        let k = crate::palace::pavilion();
        w.append(&k.solid.moved([p[0], y, p[1]]));
        // 남쪽의 홍예문
        for k in [-1.0f32, 1.0] {
            w.block([p[0] + k * 1.55, y - 1.9, p[1] + 9.0], [1.0, 0.0], 0.45, 0.45, 3.6, c(3.6, 0.9));
        }
        for i in 0..9 {
            let a = |i: i32| { let a = i as f32 / 9.0 * std::f32::consts::PI; [p[0] + 1.55 * a.cos(), y + 1.7 + 1.35 * a.sin(), p[1] + 9.0] };
            w.tube(a(i), a(i + 1), 0.42, 0.42, 6, c(1.0, 1.0), true);
        }
    }
}

/// 광화문광장 이순신 장군 동상 앞의 잔디밭 (서쪽, 북쪽, 동쪽, 남쪽 끝)
const LAWN: [f32; 4] = [4626.0, -5022.0, 4634.0, -4994.0];
/// 광장에 놓인 꽃과 나무 화분: 이름, 자리, 모형의 +x가 향하는 방향. 기준은 참고 사진의 이순신 장군 동상 앞
fn plaza() -> Vec<(&'static str, V2, V2)> {
    let e = [1.0, 0.0];
    let mut v = vec![("hut", [4605.0, -4999.0], [0.0, 1.0])];
    v.extend([[4619.4, -4996.5], [4615.6, -4995.6], [4618.4, -5002.6], [4614.6, -5001.8], [4617.4, -5008.8], [4613.6, -5008.0]].map(|q| ("yew_pot", q, e)));
    v.extend([[4620.6, -4990.6], [4612.4, -4990.2], [4616.6, -4990.8], [4608.8, -4991.6]].map(|q| ("flower_box", q, e)));
    v.extend([(0, 4624.2, -5026.0), (1, 4628.6, -5026.4), (2, 4633.0, -5026.0), (2, 4626.4, -5030.0), (0, 4630.8, -5030.2)].map(|(k, x, z)| (["trough0", "trough1", "trough2"][k], [x, z], e)));
    // 배롱나무는 동쪽 산책로 안쪽에 줄지어 선다
    v.extend((0..12).map(|i| -5024.0 - 4.7 * i as f32).filter(|z| *z > -5078.0).map(|z| ("myrtle", [4638.7 - (z + 5016.0) * 0.105 - 3.6, z], e)));
    // 이순신 장군과 세종대왕 사이: 꽃 화분과 주목이 두 줄로 이어진다
    for i in 0..13 {
        let z = -5078.0 - 13.5 * i as f32;
        for s in [-1.0f32, 1.0] {
            let q = [4627.0 - (z + 5048.0) * 0.012 + s * 8.6, z];
            v.push(match (i + (s > 0.0) as i32) % 3 { 0 => ("yew_pot", q, e), 1 => (["trough0", "trough1", "trough2"][(i % 3) as usize], q, [0.0, 1.0]), _ => ("flower_box", q, [0.0, 1.0]) });
        }
    }
    v
}

/// 동상과 전광판.
pub fn scene(c: &Ctx, m: &mut PropMesh) {
    for (name, q, d) in plaza() {
        let Some(p) = here(c.t, q[0], q[1]) else { continue };
        if c.cover(p) & (128 | 32) != 0 {
            continue;
        }
        let r = match name { "hut" => 3.0, "myrtle" => 1.8, "yew_pot" => 1.2, _ => 1.4 };
        for k in if name == "hut" { -2..=2 } else { 0..=0 } {
            c.take(add(p, mul(d, k as f32 * 2.8)), r);
        }
        m.put(name, [p[0], c.y(p) + 0.03, p[1]], d);
    }
    // 잔디밭 둘레의 화강석 띠와 가운데 물길
    if let Some(p) = here(c.t, LAWN[0], LAWN[1]) {
        let (w, l) = (LAWN[2] - LAWN[0], LAWN[3] - LAWN[1]);
        let stone = |k: f32| [0.27 * k, 0.264 * k, 0.250 * k, 0.0];
        // 땅의 기울기를 따라 이어지는 길이 1 m의 판석
        let mut slab = |a: V2, b: V2, hw: f32, h: f32, k: f32| {
            let n = mul(right(norm(sub(b, a))), hw);
            let at = |q: V2, s: f32, up: f32| { let r = add(q, mul(n, s)); [r[0], c.y(q) + up, r[1]] };
            let from = m.solid.pos.len();
            m.solid.quad([at(a, 1.0, h), at(b, 1.0, h), at(b, -1.0, h), at(a, -1.0, h)], [[0.0; 2]; 4], stone(k));
            m.solid.quad([at(a, 1.0, -0.1), at(b, 1.0, -0.1), at(b, 1.0, h), at(a, 1.0, h)], [[0.0; 2]; 4], stone(k * 0.9));
            m.solid.quad([at(b, -1.0, -0.1), at(a, -1.0, -0.1), at(a, -1.0, h), at(b, -1.0, h)], [[0.0; 2]; 4], stone(k * 0.9));
            m.solid.quad([at(a, -1.0, -0.1), at(a, 1.0, -0.1), at(a, 1.0, h), at(a, -1.0, h)], [[0.0; 2]; 4], stone(k * 0.9));
            m.solid.quad([at(b, 1.0, -0.1), at(b, -1.0, -0.1), at(b, -1.0, h), at(b, 1.0, h)], [[0.0; 2]; 4], stone(k * 0.9));
            m.solid.uv[from..].fill([1.0, 0.0]);
        };
        for i in 0..l as i32 {
            let z = p[1] + i as f32;
            for (x, hw, h) in [(0.05, 0.36, 0.11), (w - 0.05, 0.36, 0.11), (w * 0.62, 0.16, 0.06)] {
                slab([p[0] + x, z], [p[0] + x, z + 0.992], hw, h, 0.90 + 0.04 * ((i * 7 + x as i32) % 5) as f32);
            }
            if i % 2 == 0 {
                c.take([p[0] + w * 0.5, z + 1.0], 4.6);
            }
        }
        for i in 0..w as i32 {
            for z in [0.05, l - 0.05] {
                // 양 끝의 판석은 옆 띠의 바깥까지 이어 모서리를 메운다
                let (x0, x1) = (if i == 0 { -0.31 } else { i as f32 }, if i == w as i32 - 1 { w + 0.31 } else { i as f32 + 0.992 });
                slab([p[0] + x0, p[1] + z], [p[0] + x1, p[1] + z], 0.36, 0.115, 0.92 + 0.03 * (i % 4) as f32);
            }
        }
        // 동상을 가리지 않게 횡단보도 앞에는 가로수를 세우지 않는다
        for i in 0..5 {
            c.take([p[0] - 6.0 + i as f32 * 5.0, p[1] + l + 7.0], 5.0);
        }
    }
    let g = &c.w.glyphs;
    let black = |i: u8| signs::Ink { bg: [0; 3], ink: i, font: 3, glow: signs::DARK, seed: 0.4 };
    let south = |p: V2, y: f32| signs::Face { at: [p[0], y, p[1]], right: [1.0, 0.0], out: [0.0, 1.0] };
    for (lat, lon, id) in [(37.5709682, 126.9769505, "yi"), (37.5729184, 126.9769125, "sejong")] {
        let q = c.w.from_latlon(lat, lon);
        let Some(p) = here(c.t, q[0], q[1]) else { continue };
        let y = c.y(p) + 0.05;
        m.put(id, [p[0], y, p[1]], [1.0, 0.0]);
        for a in 0..9 {
            c.take(add(p, [(a % 3) as f32 * 5.0 - 5.0, (a / 3) as f32 * 5.0 - 5.0]), 3.4);
        }
        if id == "yi" {
            for (i, ch) in "忠武公李舜臣將軍像".chars().enumerate() {
                signs::letters(&mut m.letters, g, south(add(p, [0.0, 1.735 + i as f32 * 0.0190]), y + 10.1 - i as f32 * 0.66), 0.60, &ch.to_string(), black(11), 0.0, 1);
            }
        } else {
            signs::letters(&mut m.letters, g, south(add(p, [0.0, 5.62]), y + 2.42), 0.84, "세 종 대 왕", black(1), 0.0, 1);
        }
    }
    if let Some(p) = here(c.t, PAVILION[0], PAVILION[1]) {
        let y = c.t.buildings.iter().find(|b| b.kind == 9 && len(sub(obb(&b.pts).0, p)) < 3.0).map_or(28.0, |b| b.base);
        m.mono.append(&crate::palace::pavilion().mono.moved([p[0], y, p[1]]));
        let f = signs::Face { at: [p[0], y + 4.05, p[1] + 5.1], right: [1.0, 0.0], out: [0.0, 1.0] };
        signs::plate(&mut m.signs, g, f, 2.2, 0.80, 0.08, 0.58, "殿碑念紀", signs::Ink { bg: [24, 26, 30], ink: 5, font: 3, glow: signs::DARK, seed: 0.3 });
    }
    // 근정전: 나무가 전각을 뚫고 서지 않게 자리를 비우고 앞마당을 깐다
    for l in c.w.meta.landmarks.iter().filter(|l| l.id == 9) {
        let f = crate::landmarks::axes(l);
        let o = c.t.origin();
        let at = |a: f32, b: f32| [l.x + f.d[0] * a + f.r[0] * b - o[0], l.z + f.d[1] * a + f.r[1] * b - o[1]];
        for i in -6..=6 {
            for j in -4..=18 {
                let p = at(i as f32 * 6.0, j as f32 * 6.0);
                if p[0] > -20.0 && p[1] > -20.0 && p[0] < TILE + 20.0 && p[1] < TILE + 20.0 {
                    c.take(p, 4.6);
                }
            }
        }
        // 칸의 가운데가 이 타일 안에 든 것만 (이웃 타일과 겹치지 않게)
        crate::palace::court(&mut m.mono, &f, 34.0, 60.0, &|a, b| { let p = at(a, b); (p[0] >= -1.5 && p[1] >= -1.5 && p[0] <= TILE + 1.5 && p[1] <= TILE + 1.5).then(|| [p[0], c.y(p), p[1]]) });
    }
    for v in c.w.monuments.iter().filter_map(|m| m.valley.as_ref()) {
        let o = c.t.origin();
        let n = (len(sub(v.b, v.a)) / 5.0) as i32;
        for i in 0..=n {
            for u in [-9.0, -3.0, 3.0, 9.0] {
                let d = norm(sub(v.b, v.a));
                let p = sub(add(add(v.a, mul(d, i as f32 * 5.0)), mul(right(d), u)), o);
                if p[0] > -20.0 && p[1] > -20.0 && p[0] < TILE + 20.0 && p[1] < TILE + 20.0 {
                    c.take(p, 5.0);
                }
            }
        }
    }
    // 다른 전각들: 나무를 비우고, 앞마당과 현판을 단다
    for (l, j) in c.w.meta.landmarks.iter().filter_map(|l| Some((l, l.hall.as_ref()?))) {
        let f = j.frame();
        let o = c.t.origin();
        let at = |a: f32, b: f32| [l.x + f.d[0] * a + f.r[0] * b - o[0], l.z + f.d[1] * a + f.r[1] * b - o[1]];
        let [hw, z0, z1] = j.seat();
        let z1 = z1.max(j.court[0] + j.court[1]);
        let mid = at(0.0, 0.0);
        let far = hw.max(z1).max(-z0) * 1.42 + 20.0;
        if mid[0] < -far || mid[1] < -far || mid[0] > TILE + far || mid[1] > TILE + far {
            continue;
        }
        for i in 0..=(hw * 2.0 / 6.0) as i32 + 1 {
            for k in 0..=((z1 - z0) / 6.0) as i32 + 1 {
                let p = at((i as f32 * 6.0 - hw).min(hw), (k as f32 * 6.0 + z0).min(z1));
                if p[0] > -20.0 && p[1] > -20.0 && p[0] < TILE + 20.0 && p[1] < TILE + 20.0 {
                    c.take(p, 5.2);
                }
            }
        }
        if j.court[1] > 0.0 {
            crate::palace::court(&mut m.mono, &f, j.court[0], j.court[1], &|a, b| { let p = at(a, b); (p[0] >= -1.5 && p[1] >= -1.5 && p[0] <= TILE + 1.5 && p[1] <= TILE + 1.5).then(|| [p[0], c.y(p), p[1]]) });
        }
        if let (Some(p), false) = (here(c.t, l.x, l.z), j.sign.is_empty()) {
            let (o, h, e) = j.board();
            let n = j.sign.chars().count() as f32;
            let r = [f.r[1], -f.r[0]];
            let q = add(p, mul(f.r, o));
            let face = |dx: f32, k: f32| { let q = add(add(q, mul(r, dx)), mul(f.r, k)); signs::Face { at: [q[0], l.y + h, q[1]], right: r, out: f.r } };
            let ink = |bg: [u8; 3], i: u8| signs::Ink { bg, ink: i, font: 3, glow: signs::DARK, seed: 0.3 };
            signs::plate(&mut m.signs, g, face(0.0, 0.0), e * (n * 1.18 + 0.75), e * 1.75, 0.10, 0.1, "", ink([62, 24, 20], 0));
            signs::plate(&mut m.signs, g, face(0.0, 0.08), e * (n * 1.18 + 0.30), e * 1.30, 0.05, 0.1, "", ink([15, 11, 9], 0));
            for (i, ch) in j.sign.chars().rev().enumerate() {
                signs::letters(&mut m.letters, g, face((i as f32 - (n - 1.0) * 0.5) * e * 1.18, 0.12), e, &ch.to_string(), ink([0; 3], if matches!(l.name.as_str(), "인정전" | "중화전" | "근정문" | "흥례문") { 5 } else { 0 }), 0.0, 1);
            }
        }
    }
    // 궁궐과 도성 문의 현판 (오른쪽에서 왼쪽으로 읽는다)
    for l in c.w.meta.landmarks.iter().filter(|l| (9..=12).contains(&l.id)) {
        let Some(p) = here(c.t, l.x, l.z) else { continue };
        let (o, h) = crate::palace::plaque(l.id);
        let d = norm(sub(l.rect[1], l.rect[0]));
        let mut out = if len(sub(l.rect[1], l.rect[0])) > len(sub(l.rect[2], l.rect[1])) { right(d) } else { d };
        if dot(out, if l.id == 12 { [1.0, 0.0] } else { [0.0, 1.0] }) < 0.0 {
            out = mul(out, -1.0);
        }
        let q = add(p, mul(out, o));
        let f = |dx: f32, dy: f32, k: f32| { let r = [out[1], -out[0]]; let q = add(add(q, mul(r, dx)), mul(out, k)); signs::Face { at: [q[0], l.y + h + dy, q[1]], right: r, out } };
        let ink = |bg: [u8; 3], i: u8| signs::Ink { bg, ink: i, font: 3, glow: signs::DARK, seed: 0.3 };
        let board = |m: &mut PropMesh, w: f32, t: f32| {
            signs::plate(&mut m.signs, g, f(0.0, 0.0, 0.0), w, t, 0.10, 0.1, "", ink([62, 24, 20], 0));
            signs::plate(&mut m.signs, g, f(0.0, 0.0, 0.08), w - 0.30, t - 0.30, 0.05, 0.1, "", ink([15, 11, 9], 0));
        };
        if l.id <= 10 {
            board(m, 4.3, 1.5);
            for (i, ch) in if l.id == 9 { ["殿", "政", "勤"] } else { ["門", "化", "光"] }.iter().enumerate() {
                signs::letters(&mut m.letters, g, f(i as f32 * 1.26 - 1.26, 0.0, 0.12), 1.02, ch, signs::Ink { bg: [0; 3], ink: 5, ..ink([0; 3], 5) }, 0.0, 1);
            }
        } else {
            let t: &[(&str, f32, f32)] = if l.id == 11 { &[("崇", 0.0, 0.78), ("禮", 0.0, 0.0), ("門", 0.0, -0.78)] } else { &[("興", 0.42, 0.42), ("仁", 0.42, -0.42), ("之", -0.42, 0.42), ("門", -0.42, -0.42)] };
            board(m, if l.id == 11 { 1.15 } else { 2.0 }, if l.id == 11 { 2.7 } else { 2.0 });
            for (ch, x, y) in t {
                signs::letters(&mut m.letters, g, f(*x, *y, 0.12), 0.72, ch, ink([0; 3], 0), 0.0, 1);
            }
        }
    }
    // 건물 벽의 대형 전광판: 빛깔이 흐르는 화면 (실제 광고는 싣지 않는다)
    for (x, z, out, y, w, h) in [(4699.0f32, -4921.0f32, [-1.0f32, 0.0f32], 25.0f32, 27.0f32, 15.0f32), (4696.6, -5180.0, [-1.0, 0.0], 20.0, 27.0, 15.0), (4607.5, -4774.0, [0.0, -1.0], 20.0, 12.0, 20.0)] {
        let Some(p) = here(c.t, x, z) else { continue };
        let r = [out[1], -out[0]];
        let y = c.y(p) + y;
        let v = |a: f32, b: f32, o: f32| [p[0] + r[0] * a * w * 0.5 + out[0] * o, y + b * h, p[1] + r[1] * a * w * 0.5 + out[1] * o];
        m.block2([p[0] + out[0] * 0.25, y - 0.4, p[1] + out[1] * 0.25], r, w * 0.5 + 0.4, 0.3, h + 0.8, [0.03, 0.03, 0.032, 0.4], [0.03, 0.03, 0.032, 0.4], true);
        m.glow.quad([v(-1.0, 0.0, 0.58), v(1.0, 0.0, 0.58), v(1.0, 1.0, 0.58), v(-1.0, 1.0, 0.58)], [[0.0, h], [w, h], [w, 0.0], [0.0, 0.0]], [1.0, 1.0, 0.5, 1.0]);
    }
}
