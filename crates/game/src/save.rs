//! 이어 하기와 설정. 사용자 폴더에 작은 JSON 하나로 남긴다.
use crate::{input::Sense, player::*, sky::*, stream::*};
use bevy::{prelude::*, window::{MonitorSelection, PrimaryWindow, WindowMode}};
use seoul_sim::Assist;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Opts {
    pub text: f32,
    /// 색각 보정: 0 끔, 1 적색약, 2 녹색약, 3 청색약
    pub sight: u8,
    pub shake: bool,
    /// 움직이는 것이 셔터처럼 번진다
    pub blur: bool,
    pub volume: f32,
    pub mouse: f32,
    pub pad: f32,
    pub invert: bool,
    pub quality: u8,
    /// 그리는 해상도(%). 0이면 그래픽 카드에 맞춰 스스로 고른다
    pub scale: u8,
    /// 레이 트레이싱 반사 (다음 실행부터)
    pub rays: bool,
    pub full: bool,
    pub hud: bool,
}
impl Default for Opts {
    fn default() -> Self {
        Opts { text: 1.0, sight: 0, shake: true, blur: true, volume: 0.8, mouse: 1.0, pad: 1.0, invert: false, quality: 1, scale: 0, rays: false, full: true, hud: true }
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Last {
    pub mode: Mode,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
}
#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Save {
    pub opts: Opts,
    pub assist: Assist,
    pub who: usize,
    pub kind: usize,
    pub first: bool,
    pub last: Option<Last>,
    pub hour: Option<f32>,
    pub season: usize,
    pub weather: Weather,
    pub flow: Option<f32>,
    /// 이미 보여 준 도움말
    pub seen: Vec<String>,
    #[serde(skip)]
    pub off: bool,
}
pub fn folder() -> Option<PathBuf> {
    let v = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if cfg!(windows) { v("APPDATA").map(|p| p.join("SeoulOpenWorld")) } else { v("XDG_DATA_HOME").or_else(|| v("HOME").map(|h| h.join(".local/share"))).map(|p| p.join("seoul-open-world")) }
}
pub fn pictures() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(|h| PathBuf::from(h).join("Pictures").join("Seoul Open World"))
}
impl Save {
    pub fn load() -> Save {
        folder().and_then(|f| std::fs::read(f.join("save.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    /// 쓰다가 꺼져도 망가지지 않게 새 파일로 쓴 뒤 바꿔 끼운다.
    pub fn store(&self) {
        let (Some(f), false) = (folder(), self.off) else { return };
        let _ = std::fs::create_dir_all(&f);
        if let Ok(b) = serde_json::to_vec_pretty(self) && std::fs::write(f.join("save.tmp"), b).is_ok() {
            let _ = std::fs::rename(f.join("save.tmp"), f.join("save.json"));
        }
    }
    pub fn take(&mut self, p: &Player, c: &Climate) {
        let q = p.pos();
        self.last = Some(Last { mode: p.mode, x: q.x, y: q.y, z: q.z, yaw: p.yaw() });
        (self.assist, self.who, self.kind, self.first) = (p.assist, p.who, p.kind, p.first);
        (self.hour, self.season, self.weather, self.flow) = (Some(c.hour), c.season, c.weather, Some(c.flow));
    }
}

pub struct SavePlugin;
impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, restore).add_systems(Update, (apply.run_if(resource_changed::<Save>), keep));
    }
}
fn restore(save: Res<Save>, mut p: ResMut<Player>, mut c: ResMut<Climate>) {
    (p.assist, p.who, p.first) = (save.assist, save.who, save.first);
    p.kind = save.kind.min(CARS.len() - 1);
    p.car.spec = spec(p.kind);
    if let Some(h) = save.hour {
        (c.hour, c.season, c.weather) = (h, save.season.min(3), save.weather);
        c.settle();
    }
    if let Some(f) = save.flow {
        c.flow = f;
    }
}
/// 설정을 게임에 적용한다.
#[allow(clippy::too_many_arguments)]
fn apply(save: Res<Save>, mut sense: ResMut<Sense>, mut cam: ResMut<CamState>, mut st: ResMut<Stream>, mut vol: ResMut<bevy::audio::GlobalVolume>, mut win: Query<&mut Window, With<PrimaryWindow>>, mut shadow: ResMut<bevy::light::DirectionalLightShadowMap>, mut commands: Commands, cams: Query<Entity, With<Cam>>, lens: Query<Entity, With<crate::upscale::Lens>>, mut scale: ResMut<crate::upscale::Scale>) {
    let o = &save.opts;
    (sense.mouse, sense.pad, sense.invert) = (o.mouse, o.pad, o.invert);
    cam.noshake = !o.shake;
    vol.volume = bevy::audio::Volume::Linear(1.0);
    let q = [0.55, 0.85, 1.15][o.quality.min(2) as usize];
    if std::env::var("SEOUL_Q").is_err() && st.quality != q {
        st.quality = q;
    }
    let size = [1024, 2048, 4096][o.quality.min(2) as usize];
    if shadow.size != size && !save.off {
        shadow.size = size;
    }
    // 광선 반사는 그린 그림을 그대로 읽으므로 해상도를 너무 낮추지 않는다
    let least = if crate::rays::on() { 0.67 } else { 0.0 };
    let r = match o.scale {
        0 => [[0.5, 0.77], [0.5, 1.0], [0.67, 1.0]][o.quality.min(2) as usize].map(|v: f32| v.max(least)),
        v => [(v as f32 / 100.0).clamp(0.4, 1.0); 2],
    };
    if scale.range != r && !scale.held && !save.off {
        scale.range = r;
        // 처음에는 조금 낮게 잡고 여유가 있으면 올린다
        scale.now = if o.scale == 0 { r[0].max(0.75).min(r[1]) } else { r[0] };
    }
    for e in &lens {
        commands.entity(e).insert(crate::ui::Sight::new(o.sight));
    }
    for e in &cams {
        let mut c = commands.entity(e);
        if o.quality == 0 {
            c.remove::<(bevy::pbr::ScreenSpaceAmbientOcclusion, bevy::pbr::ContactShadows, bevy::light::VolumetricFog)>();
        } else {
            // 물건이 바닥에 닿은 자리의 가는 그늘까지
            let k = if o.quality == 1 { 8 } else { 16 };
            c.insert((bevy::pbr::ScreenSpaceAmbientOcclusion::default(), bevy::pbr::ContactShadows { linear_steps: k, thickness: 0.12, length: 0.35 }));
            c.insert(bevy::light::VolumetricFog { ambient_intensity: 0.0, jitter: 8.0, step_count: if o.quality == 1 { 20 } else { 36 }, ..default() });
            if crate::gfx::fx() >> 4 & 1 == 0 {
                c.remove::<bevy::pbr::ContactShadows>();
            }
        }
    }
    if let Ok(mut w) = win.single_mut() && !save.off {
        let m = if o.full { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
        if w.mode != m {
            w.mode = m;
        }
    }
}
/// 30초마다, 그리고 창을 닫을 때 자리를 남긴다.
fn keep(time: Res<Time<Real>>, mut t: Local<f32>, mut save: ResMut<Save>, p: Res<Player>, c: Res<Climate>, ui: Res<crate::ui::Ui>, exit: MessageReader<AppExit>) {
    *t += time.delta_secs();
    if (*t > 30.0 || !exit.is_empty()) && ui.started && p.go.is_none() {
        *t = 0.0;
        let s = save.bypass_change_detection();
        s.take(&p, &c);
        s.store();
    }
}
