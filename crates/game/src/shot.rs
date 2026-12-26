//! 자동 촬영: 정해진 장면을 차례로 그려 파일로 남긴다 (검수와 회귀 확인용).
//! `seoul --shots 목록.json 결과폴더`
use crate::{sky::*, stream::*};
use bevy::{
    math::DVec3,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct Shot {
    pub name: String,
    pub x: f64,
    pub z: f64,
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
}
impl Default for Shot {
    fn default() -> Self {
        Shot { name: "shot".into(), x: 0.0, z: 0.0, agl: 1.7, yaw: 0.0, pitch: 0.0, fov: 60.0, hour: 14.0, weather: Weather::Clear, season: 1, frames: 10 }
    }
}
#[derive(Resource)]
pub struct Shots {
    pub list: Vec<Shot>,
    pub dir: String,
    i: usize,
    f: u32,
    t: std::time::Instant,
}
pub fn parse(args: &[String]) -> Option<Shots> {
    let i = args.iter().position(|a| a == "--shots")?;
    let list = serde_json::from_str(&std::fs::read_to_string(&args[i + 1]).unwrap()).unwrap();
    let list: Vec<Shot> = list;
    for q in &list {
        let _ = std::fs::remove_file(format!("{}/{}.png", args[i + 2], q.name));
    }
    Some(Shots { list, dir: args[i + 2].clone(), i: 0, f: 0, t: std::time::Instant::now() })
}
#[derive(Component)]
pub struct ShotCam;

pub fn setup(mut commands: Commands, mut me: ResMut<Assets<Mesh>>, mut ma: ResMut<Assets<StandardMaterial>>) {
    if std::env::var("SEOUL_CUBE").is_ok() {
        for i in 0..6 {
            commands.spawn((Mesh3d(me.add(Cuboid::new(20.0, 20.0, 20.0))), MeshMaterial3d(ma.add(Color::srgb(0.8, 0.1 * i as f32, 0.1))), Transform::from_xyz(-300.0 + i as f32 * 40.0 - 100.0, 160.0, 500.0)));
        }
    }
    commands.spawn((ShotCam, bevy::camera::visibility::RenderLayers::layer(7), Camera3d::default(), Projection::Perspective(PerspectiveProjection { near: 0.1, far: 300_000.0, ..default() }), Transform::default(), view()));
}
#[allow(clippy::too_many_arguments)]
pub fn run(mut commands: Commands, mut s: ResMut<Shots>, map: Res<Map>, mut eye: ResMut<Eye>, mut c: ResMut<Climate>, mut st: ResMut<Stream>, origin: Res<Origin>, mut cam: Query<(&mut Transform, &mut Projection, &mut bevy::camera::visibility::RenderLayers), With<ShotCam>>, mut exit: MessageWriter<AppExit>, vis: Query<&ViewVisibility, With<Mesh3d>>, root: Query<&GlobalTransform, With<TileRoot>>) {
    if s.i >= s.list.len() {
        s.f += 1;
        if s.f > 4 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let q = s.list[s.i].clone();
    let p = DVec3::new(q.x, map.0.height(q.x as f32, q.z as f32) as f64 + q.agl, q.z);
    if let Ok(q) = std::env::var("SEOUL_Q") {
        st.quality = q.parse().unwrap();
    }
    *eye = Eye { pos: p, vel: Vec3::ZERO };
    if s.f == 0 {
        (c.hour, c.weather, c.season, c.flow) = (q.hour, q.weather, q.season, 0.0);
        c.settle();
        st.ready = false;
    }
    for (mut t, mut pr, mut ca) in &mut cam {
        // 타일이 모두 준비될 때까지는 그리지 않아 촬영 시간을 아낀다
        *ca = bevy::camera::visibility::RenderLayers::layer(if st.ready && st.pending == 0 && s.f > 1 { 0 } else { 7 });
        t.translation = origin.local(p);
        t.rotation = Quat::from_euler(EulerRot::YXZ, -q.yaw.to_radians(), q.pitch.to_radians(), 0.0);
        if let Projection::Perspective(p) = &mut *pr {
            p.fov = q.fov.to_radians();
        }
    }
    s.f += 1;
    if s.f == 1 {
        s.t = std::time::Instant::now();
    }
    if st.pending > 0 {
        s.f = s.f.min(2);
        return;
    }
    if s.f == 4 {
        println!("{}: 타일 준비 {:.1}초", q.name, s.t.elapsed().as_secs_f32());
        s.t = std::time::Instant::now();
    }
    if s.f == q.frames + 3 {
        println!("보이는 메시 {} / {}, 타일 {} 예 {:?} 카메라 {:?}", vis.iter().filter(|v| v.get()).count(), vis.iter().count(), root.iter().count(), root.iter().next().map(|t| t.translation()), cam.iter().next().map(|c| c.0.translation));
        println!("{}: {:.1}초, 프레임당 {:.2}초", q.name, s.t.elapsed().as_secs_f32(), s.t.elapsed().as_secs_f32() / q.frames as f32);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{}.png", s.dir, q.name)));
    }
    // 파일이 실제로 써질 때까지 기다린다
    if s.f >= q.frames + 6 && std::path::Path::new(&format!("{}/{}.png", s.dir, q.name)).exists() {
        s.i += 1;
        s.f = 0;
    }
}
