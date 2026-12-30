//! 자동 촬영: 정해진 장면을 실제 놀이 그대로 잠깐 돌린 뒤 화면을 파일로 남긴다 (검수와 회귀 확인용).
//! `seoul --shots 목록.json 결과폴더`
use crate::{input::*, mapview::Nav, player::*, save::Save, sky::*, stream::*, ui::*};
use bevy::{
    camera::visibility::RenderLayers,
    math::DVec3,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct Shot {
    pub name: String,
    pub x: f64,
    pub z: f64,
    /// 동네 번호가 있으면 그 자리
    pub place: Option<usize>,
    /// free=자유 카메라, walk, car, plane, runway, title, stay=앞 장면에서 이어서
    pub mode: String,
    pub kind: usize,
    pub who: usize,
    pub first: bool,
    /// 땅에서의 높이
    pub agl: f64,
    /// 나침반 방향(도)
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    pub hour: f32,
    pub weather: Weather,
    pub season: usize,
    pub frames: u32,
    /// 찍기 전에 돌릴 시간(초)
    pub secs: f32,
    pub stick: [f32; 2],
    pub throttle: f32,
    pub brake: f32,
    pub run: bool,
    /// 마지막에 둘러볼 방향(도)
    pub look: [f32; 2],
    /// 자동 주행 목적지
    pub to: Option<[f32; 2]>,
    pub screen: String,
    pub sel: usize,
    pub hud: bool,
    pub text: f32,
    pub sight: u8,
    pub sit: bool,
    pub pad: bool,
    /// 바다에서 잰 높이 (역 안 장면)
    pub y: Option<f64>,
    /// "노선:선로:역:닿은 뒤 초": 그 열차가 있는 때로 시계를 맞춘다. 칸 번호를 덧붙이면 그 칸에 탄다
    pub train: String,
}
impl Default for Shot {
    fn default() -> Self {
        Shot {
            name: "shot".into(), x: 0.0, z: 0.0, place: None, mode: "free".into(), kind: 0, who: 7, first: false, agl: 1.7, yaw: 0.0, pitch: 0.0, fov: 60.0, hour: 14.0, weather: Weather::Clear, season: 1, frames: 10,
            secs: 0.0, stick: [0.0; 2], throttle: 0.0, brake: 0.0, run: false, look: [0.0; 2], to: None, screen: String::new(), sel: 0, hud: true, text: 1.0, sight: 0, sit: false, pad: false, y: None, train: String::new(),
        }
    }
}
#[derive(Resource)]
pub struct Shots {
    pub list: Vec<Shot>,
    pub dir: String,
    i: usize,
    /// 이 장면에서 지난 놀이 시간
    t: f32,
    stage: u8,
    f: u32,
    clock: std::time::Instant,
}
pub fn parse(args: &[String]) -> Option<Shots> {
    let i = args.iter().position(|a| a == "--shots")?;
    let list: Vec<Shot> = serde_json::from_str(&std::fs::read_to_string(&args[i + 1]).unwrap()).unwrap();
    for q in &list {
        let _ = std::fs::remove_file(format!("{}/{}.png", args[i + 2], q.name));
    }
    Some(Shots { list, dir: args[i + 2].clone(), i: 0, t: 0.0, stage: 0, f: 0, clock: std::time::Instant::now() })
}
const STEP: f32 = 1.0 / 30.0;
fn screen(s: &str) -> Screen {
    match s {
        "title" => Screen::Title,
        "pause" => Screen::Pause,
        "world" => Screen::World,
        "who" => Screen::Who,
        "settings" => Screen::Settings,
        "places" => Screen::Places,
        "switch" => Screen::Switch,
        "map" | "metro" => Screen::Map,
        "photo" => Screen::Photo,
        _ => Screen::Play,
    }
}
pub fn setup(mut time: ResMut<TimeUpdateStrategy>) {
    *time = TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(STEP));
}

/// 장면을 준비하고, 돌리고, 찍는다.
#[allow(clippy::too_many_arguments)]
pub fn run(mut commands: Commands, (mut rail, scale): (ResMut<crate::metro::Rail>, Res<crate::upscale::Scale>), mut s: ResMut<Shots>, map: Res<Map>, mut c: ResMut<Climate>, mut st: ResMut<Stream>, mut script: ResMut<Script>, mut p: ResMut<Player>, mut ui: ResMut<Ui>, mut nav: ResMut<Nav>, mut save: ResMut<Save>, mut layer: Query<(&mut RenderLayers, &mut Camera), With<Cam>>, mut exit: MessageWriter<AppExit>, mut cs: ResMut<CamState>, #[cfg(feature = "gauge")] (mut gauge, all): (Option<ResMut<crate::gauge::Gauge>>, Query<Entity>)) {
    if s.i >= s.list.len() {
        s.f += 1;
        if s.f > 4 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let q = s.list[s.i].clone();
    if let Ok(q) = std::env::var("SEOUL_Q") {
        st.quality = q.parse().unwrap();
    }
    let mut hide = true;
    let mut ctl = Ctl { pad: q.pad, ..default() };
    match s.stage {
        0 => {
            s.clock = std::time::Instant::now();
            (s.t, s.f, s.stage) = (0.0, 0, 1);
            (c.hour, c.weather, c.season, c.flow) = (q.hour, q.weather, q.season, 0.0);
            c.settle();
            save.opts.hud = q.hud && q.mode != "free";
            (save.opts.text, save.opts.sight) = (q.text, q.sight);
            let (mut x, mut z, mut yaw) = (q.x, q.z, q.yaw);
            if let Some(i) = q.place {
                let a = PLACES[i];
                let v = map.0.from_latlon(a.2, a.3);
                (x, z, yaw) = (v[0] as f64, v[1] as f64, a.4);
            }
            rail.ride = None;
            let go = |mode| Some(Go::Place { x, z, yaw: Some(yaw.to_radians()), mode });
            p.first = q.first;
            if q.mode != "stay" {
                (p.who, p.kind) = (q.who, q.kind);
                p.car = seoul_sim::car::Car::new(spec(q.kind), p.car.pos, 0.0);
                p.go = match q.mode.as_str() {
                    "car" => go(Mode::Car),
                    "plane" => {
                        let y = map.0.height(x as f32, z as f32) as f64 + q.agl.max(80.0);
                        Some(Go::Air { pos: DVec3::new(x, y, z), yaw: yaw.to_radians() })
                    }
                    "runway" => Some(runway_near(&map.0, x as f32, z as f32)),
                    _ if q.y.is_some() => Some(Go::Deep { pos: DVec3::new(x, q.y.unwrap(), z), yaw: yaw.to_radians(), pitch: q.pitch.to_radians() }),
                    _ => q.place.map(|i| visit(i, &map.0, Mode::Walk)).or(go(Mode::Walk)),
                };
                st.ready = false;
            }
            ui.screen = if q.mode == "title" { Screen::Title } else { Screen::Play };
            ui.started = true;
            nav.clear();
            (p.route, p.driver, p.pilot) = (None, None, None);
            if q.mode == "title" {
                ui.scene(q.sel);
                p.go = None;
            }
        }
        1 => {
            // 자리를 옮기고 타일이 모두 준비될 때까지
            s.f += 1;
            if p.go.is_none() && st.ready && st.pending == 0 && s.f > 8 {
                println!("{}: 준비 {:.1}초", q.name, s.clock.elapsed().as_secs_f32());
                s.clock = std::time::Instant::now();
                (s.stage, s.f) = (2, 0);
                if !q.train.is_empty() {
                    crate::metro::stage(&mut rail, &mut c, &mut p, &q.train);
                }
                if let Some(to) = q.to {
                    nav.set(to, "목적지".into());
                    nav.auto = p.mode == Mode::Car;
                }
                if q.sit {
                    ctl.sit = true;
                }
            }
        }
        2 => {
            // 놀이를 돌린다
            s.t += STEP;
            (ctl.stick, ctl.throttle, ctl.brake, ctl.run) = (Vec2::from(q.stick), q.throttle, q.brake, q.run);
            ctl.up = q.throttle > 0.5;
            if s.t >= q.secs {
                println!("{}: {:.0}초 놀이를 {:.1}초에", q.name, q.secs, s.clock.elapsed().as_secs_f32());
                s.clock = std::time::Instant::now();
                (s.stage, s.f) = (3, 0);
                if !q.screen.is_empty() {
                    ui.show(screen(&q.screen), &p, &cs, &map);
                    ui.sel = q.sel;
                }
                if p.mode == Mode::Walk {
                    cs.yaw += q.look[0].to_radians();
                    cs.pitch += q.look[1].to_radians();
                } else if q.look != [0.0; 2] {
                    ctl.look = Vec2::new(q.look[0].to_radians(), -q.look[1].to_radians());
                }
            }
        }
        3 => {
            hide = s.f < 1;
            s.f += 1;
            ctl.enter = q.screen == "metro" && s.f == 3;
            (ctl.stick, ctl.throttle, ctl.run) = (Vec2::from(q.stick), q.throttle, q.run);
            #[cfg(feature = "gauge")]
            if let Some(g) = &mut gauge {
                if s.f == 6 {
                    g.start();
                } else if s.f == q.frames {
                    g.stop(&q.name, format!("엔티티 {}, 타일 {}", all.iter().count(), st.slots.len()));
                    s.i += 1;
                    (s.stage, s.f) = (0, 0);
                }
            }
            #[cfg(feature = "gauge")]
            if gauge.is_some() {
                p.veil = 0.0;
                script.0 = Some(ctl);
                for (mut l, mut cam) in &mut layer {
                    cam.is_active = true;
                    *l = RenderLayers::layer(0);
                }
                return;
            }
            if s.f == q.frames {
                println!("{}: 프레임당 {:.2}초 (해상도 {:.2}, 그래픽 {:.0} ms) {:?} {:.0} km/h", q.name, s.clock.elapsed().as_secs_f32() / q.frames as f32, scale.now, scale.gpu, p.pos().round(), p.vel().length() * 3.6);
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{}.png", s.dir, q.name)));
            }
            // 파일이 실제로 써질 때까지 기다린다
            if s.f >= q.frames + 3 && std::path::Path::new(&format!("{}/{}.png", s.dir, q.name)).exists() {
                s.i += 1;
                (s.stage, s.f) = (0, 0);
            }
        }
        _ => {}
    }
    if s.stage >= 2 {
        p.veil = 0.0;
    }
    script.0 = Some(ctl);
    // 돌리기만 하는 동안에는 그리지 않아 시간을 아낀다
    for (mut l, mut cam) in &mut layer {
        let on = !hide || s.stage < 2;
        if cam.is_active != on {
            cam.is_active = on;
        }
        let want = RenderLayers::layer(if hide { 7 } else { 0 });
        if *l != want {
            *l = want;
        }
    }
}
/// 자유 카메라 장면에서는 놀이 카메라 대신 정해진 자리에 선다.
pub fn aim(s: Res<Shots>, map: Res<Map>, mut cs: ResMut<CamState>, mut eye: ResMut<Eye>, mut p: ResMut<Player>) {
    let Some(q) = s.list.get(s.i) else { return };
    if q.mode != "free" || s.stage == 0 || p.go.is_some() {
        return;
    }
    p.ghost = true;
    let (mut x, mut z) = (q.x, q.z);
    if let Some(i) = q.place {
        let v = map.0.from_latlon(PLACES[i].2, PLACES[i].3);
        (x, z) = (v[0] as f64, v[1] as f64);
    }
    cs.pos = DVec3::new(x, q.y.unwrap_or_else(|| map.0.height(x as f32, z as f32) as f64 + q.agl), z);
    cs.rot = Quat::from_euler(EulerRot::YXZ, -q.yaw.to_radians(), q.pitch.to_radians(), 0.0);
    cs.fov = q.fov;
    *eye = Eye { pos: cs.pos, vel: Vec3::ZERO };
}
