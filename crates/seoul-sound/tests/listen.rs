//! 장면마다 소리를 뽑아 크기, 튐, 치우침을 잰다. `OUT=폴더`를 주면 들을 수 있는 파일로도 남긴다.
use seoul_sound::*;
const SR: usize = 48000;
fn wav(name: &str, d: &[[f32; 2]]) {
    let Ok(dir) = std::env::var("OUT") else { return };
    let mut b = vec![];
    let n = (d.len() * 4) as u32;
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend((SR as u32).to_le_bytes());
    b.extend((SR as u32 * 4).to_le_bytes());
    b.extend(4u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for s in d {
        for v in s {
            b.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    std::fs::write(format!("{dir}/{name}.wav"), b).unwrap();
}
fn base() -> Params {
    Params { volume: 1.0, game: 1.0, ..Default::default() }
}
type Scene = (&'static str, f32, fn(f32, &Shared) -> Params);
fn drive(t: f32, k: usize, top: f32, inside: f32) -> Params {
    // 단수를 올리며 달린다
    let x = (t / 9.0).min(1.0) * 3.999;
    let red = [6200.0, 7600.0, 5600.0][k];
    let rpm = if t < 1.0 { 800.0 } else if t < 10.0 { 1700.0 + (red - 1900.0) * (x.fract()) } else { 1500.0 + (12.0 - t).max(0.0) * 900.0 };
    let v = top * ((t - 1.0) / 9.0).clamp(0.0, 1.0);
    Params { motor: k, run: 1.0, rpm, load: if (1.0..10.0).contains(&t) { 1.0 } else { 0.0 }, roll: v, air: v, inside, city: 0.3, ..base() }
}
/// 열차의 빠르기와 가속: 6초에 떠나 18 m/s까지 올랐다가 멈춘다
fn train(t: f32) -> (f32, f32) {
    let up = ((t - 6.0) * 0.92).clamp(0.0, 18.0);
    let down = ((44.0 - t) * 0.92).clamp(0.0, 18.0);
    let v = up.min(down);
    (v, if v <= 0.0 || v >= 18.0 { 0.0 } else if up < down { 0.92 } else { -0.92 })
}
const LIST: [Scene; 20] = [
    ("열차 안", 46.0, |t, s| { if (t * 100.0) as i32 == 80 { s.hit(Hit::Chime(1.0)) } let (v, a) = train(t); Params { aboard: 1.0, hall: 0.3, train: 1.0, train_v: v, train_a: a, crowd: 0.1, ..base() } }),
    ("승강장", 30.0, |t, s| { if (t * 100.0) as i32 == 100 { s.hit(Hit::Arrive(0.9)) } if (t * 100.0) as i32 == 100 { s.hit(Hit::Beep) } let left = (24.0 - t).max(0.0); let v = (left * 0.92).min(18.0); let x = 0.5 * left * left * 0.92; Params { hall: 1.0, tunnel: 0.75, crowd: 0.3, train: (5.0 / (x - 7.0).max(5.0)).powf(0.75), train_v: v, train_a: if v > 0.0 && v < 18.0 { -0.92 } else { 0.0 }, train_pan: 0.4, ..base() } }),
    ("종로 가게 앞", 14.0, |t, s| { if (t * 100.0) as i32 == 300 { s.hit(Hit::Air(0.8, -0.4)) } if (t * 100.0) as i32 == 700 { s.hit(Hit::Bell(0.8, 0.5)) } Params { shop: 0.8, shop_pan: 0.4, fan: 0.6, crowd: 0.5, city: 0.6, ..base() } }),
    ("배달 오토바이", 6.0, |t, _| { let x: f32 = (t - 3.0) * 13.0; let d = x.hypot(4.0); let mut p = Params { city: 0.2, ..base() }; p.pass[0] = Pass { id: 9, gain: (6.0 / (d + 2.0)).min(1.0), pan: x / d, shift: 1.0 - 13.0 * x / d / 340.0, speed: 13.0, bike: 1.0, ..Default::default() }; p }),
    ("승용차 밖", 12.0, |t, _| drive(t, 0, 30.0, 0.0)),
    ("승용차 안", 12.0, |t, _| drive(t, 0, 30.0, 1.0)),
    ("스포츠카 밖", 12.0, |t, _| drive(t, 1, 45.0, 0.0)),
    ("택시 안", 12.0, |t, _| drive(t, 2, 28.0, 1.0)),
    ("비행기 밖", 10.0, |t, _| Params { motor: 3, run: 1.0, rpm: 700.0 + 2000.0 * (t / 4.0).min(1.0), load: (t / 4.0).min(1.0), air: 6.0 * t, ..base() }),
    ("비행기 안", 8.0, |t, _| Params { motor: 3, run: 1.0, rpm: 2400.0, load: 0.7, air: 55.0, inside: 1.0, stall: (t > 5.0) as i32 as f32, ..base() }),
    ("미끄럼", 6.0, |t, s| { if (t * 100.0) as i32 == 300 { s.hit(Hit::Bump(8.0)) } Params { motor: 1, run: 1.0, rpm: 4000.0, load: 0.4, roll: 18.0, air: 18.0, skid: (t % 2.0 < 1.2) as i32 as f32, wet: (t > 4.0) as i32 as f32, ..base() } }),
    ("비 오는 거리", 8.0, |_, _| Params { rain: 1.0, city: 0.6, wind: 0.3, crowd: 0.3, ..base() }),
    ("비 오는 차 안", 8.0, |_, _| Params { rain: 1.0, city: 0.6, inside: 1.0, motor: 0, run: 1.0, rpm: 800.0, ..base() }),
    ("홍대 저녁", 10.0, |t, s| { if (t * 100.0) as i32 % 52 == 0 { s.hit(Hit::Step(1.5, 1)) } Params { crowd: 1.0, city: 0.8, walk: (t > 4.0) as i32 as f32, walk_kind: 0.0, ..base() } }),
    ("여름 공원", 14.0, |t, s| { if (t * 100.0) as i32 % 36 == 0 { s.hit(Hit::Step(3.4, 2)) } Params { cicada: 0.9, birds: 0.8, wind: 0.4, city: 0.3, river: 0.8, ..base() } }),
    ("횡단보도 뻐꾸기", 5.0, |_, _| Params { walk: 1.0, walk_kind: 1.0, city: 0.5, ..base() }),
    ("지하철", 34.0, |_, _| Params { subway: 1.0, city: 0.4, ..base() }),
    ("지나가는 차", 8.0, |t, _| { let x: f32 = (t % 4.0 - 2.0) * 16.0; let d = x.hypot(4.0); let mut p = Params { city: 0.3, ..base() }; p.pass[0] = Pass { id: 1 + (t / 4.0) as u32, gain: (5.0 / d).min(1.0), pan: x / d, shift: 1.0 - 16.0 * x / d / 340.0, speed: 16.0, big: (t > 4.0) as i32 as f32, horn: 0.0, bike: 0.0 }; p.jet = Pass { gain: 0.1, shift: 1.0, ..Default::default() }; p }),
    ("음악", 60.0, |_, _| Params { music: 1.0, ..base() }),
    ("단추", 7.0, |t, s| { let i = (t * 100.0) as i32; if i % 100 == 0 { s.hit([Hit::Click, Hit::Ok, Hit::Shutter, Hit::Door, Hit::Touch(2.0), Hit::Crash, Hit::Blink(true)][(i / 100) as usize % 7]) } Params { horn: ((6.0..6.6).contains(&t)) as i32 as f32, ..base() } }),
];
#[test]
fn listen() {
    let jobs: Vec<_> = LIST.iter().map(|&(name, secs, f)| std::thread::spawn(move || {
        let link = Shared::default();
        let mut s = Synth::new(SR as f32, link.clone());
        let mut d = vec![];
        let c = std::time::Instant::now();
        for i in 0..(secs * 100.0) as usize {
            link.set(f(i as f32 / 100.0, &link));
            for _ in 0..SR / 100 {
                d.push(s.next());
            }
        }
        let cost = c.elapsed().as_secs_f32() / secs;
        wav(name, &d);
        let body = &d[SR / 2..];
        let peak = body.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
        let rms = (body.iter().flatten().map(|v| v * v).sum::<f32>() / body.len() as f32 / 2.0).sqrt();
        let mean = body.iter().flatten().sum::<f32>() / body.len() as f32 / 2.0;
        // 한 표본 사이에 크게 뛰면 딱 소리가 난다
        let jump = body.windows(2).map(|w| (w[1][0] - w[0][0]).abs()).fold(0.0f32, f32::max);
        println!("{name}: 최대 {peak:.2} 평균 {:.1} dB 튐 {jump:.2} 치우침 {mean:.4} 계산 {:.1}%", 20.0 * rms.log10(), cost * 100.0);
        (name, peak, rms, mean, jump)
    })).collect();
    for j in jobs {
        let (name, peak, rms, mean, jump) = j.join().unwrap();
        assert!(peak <= 1.0 && rms > 0.003 && rms < 0.4, "{name}: 크기 {peak} {rms}");
        assert!(mean.abs() < 0.01 && jump < 0.8, "{name}: 치우침 {mean} 튐 {jump}");
    }
}
#[test]
fn quiet_when_nothing_happens() {
    let link = Shared::default();
    let mut s = Synth::new(44100.0, link.clone());
    link.set(base());
    assert!((0..44100).all(|_| s.next()[0].abs() < 1e-3));
}
