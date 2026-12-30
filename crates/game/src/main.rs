#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod atlas;
mod audio;
mod beacon;
mod bounce;
mod dash;
#[cfg(feature = "gauge")]
mod gauge;
mod gfx;
mod grass;
mod input;
mod lens;
mod lod;
mod mapview;
mod metro;
mod models;
mod people;
mod player;
mod rays;
mod riders;
mod save;
mod shot;
mod clouds;
mod sky;
mod shops;
mod stream;
mod town;
mod trouble;
mod ui;
mod upscale;

use bevy::{log::LogPlugin, math::DVec3, prelude::*, window::WindowResolution};
use seoul_world::{World, collide::Colliders};
use std::sync::Arc;

fn main() {
    trouble::watch();
    let args: Vec<String> = std::env::args().collect();
    let dir = gfx::assets_dir();
    let world = Arc::new(World::load(&dir.join("world")).unwrap_or_else(|e| panic!("지도 자료를 읽을 수 없습니다: {e}")));
    if let Some(i) = args.iter().position(|a| a == "--bake-map") {
        atlas::bake(&world, std::path::Path::new(&args[i + 1]));
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--draw-map") {
        let v: Vec<f32> = args[i + 1].split(',').map(|v| v.parse().unwrap()).collect();
        atlas::draw(&world, v[0], v[1], v[2], 512).save_png(&args[i + 2]).unwrap();
        return;
    }
    let shots = shot::parse(&args);
    let size = args.iter().position(|a| a == "--size").map(|i| args[i + 1].split('x').map(|v| v.parse::<u32>().unwrap()).collect::<Vec<_>>());
    let mut resolution = WindowResolution::new(1600, 900);
    if let Some(s) = &size {
        resolution = WindowResolution::new(s[0], s[1]).with_scale_factor_override(1.0);
    }
    let mut pools = bevy::app::TaskPoolOptions::default();
    pools.async_compute.percent = 0.5;
    pools.async_compute.max_threads = 6;
    pools.async_compute.min_threads = 2;
    let log = LogPlugin { filter: "warn,seoul=info,wgpu_hal=error,naga=warn".into(), ..default() };
    #[cfg(feature = "gauge")]
    let log = if gauge::file().is_some() { LogPlugin { filter: "info,wgpu_hal=error,naga=warn".into(), custom_layer: gauge::layer, ..log } } else { log };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(Window { title: "서울 오픈월드".into(), resolution, ..default() }), ..default() })
            .set(AssetPlugin { file_path: dir.to_string_lossy().into_owned(), ..default() })
            .set(bevy::render::RenderPlugin { synchronous_pipeline_compilation: shots.is_some(), render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(bevy::render::settings::WgpuSettings { backends: trouble::backends(), ..default() })), ..default() })
            .set(bevy::app::TaskPoolPlugin { task_pool_options: pools })
            .set(log),
    );
    #[cfg(feature = "gauge")]
    app.add_plugins(gauge::GaugePlugin);
    let mut save = save::Save::load();
    if shots.is_some() {
        save = save::Save { off: true, ..Default::default() };
    }
    app.insert_resource(save);
    app.insert_resource(stream::Map(world.clone()))
        .insert_resource(player::new_player(&world))
        .insert_resource(stream::Col(Colliders::new(world)))
        .insert_resource(stream::Eye { pos: DVec3::new(0.0, 60.0, 0.0), vel: Vec3::ZERO })
        .add_plugins(((gfx::GfxPlugin, bounce::BouncePlugin, lens::LensPlugin, upscale::UpscalePlugin, grass::GrassPlugin, lod::LodPlugin), models::ModelsPlugin, people::PeoplePlugin, (sky::SkyPlugin, clouds::CloudPlugin), stream::StreamPlugin, input::InputPlugin, player::PlayerPlugin, dash::DashPlugin, town::TownPlugin, ui::UiPlugin, mapview::MapPlugin, save::SavePlugin, audio::SoundPlugin, beacon::BeaconPlugin, (metro::MetroPlugin, riders::RidersPlugin)));
    // 레이 트레이싱은 장면 가속 구조를 처음부터 쌓아야 해서 켤 때만 올린다
    let rays = std::env::var("SEOUL_RT").map_or(app.world().resource::<save::Save>().opts.rays, |v| v == "1");
    app.add_systems(PreStartup, rays::probe);
    if rays {
        app.add_plugins(rays::RaysPlugin);
    }
    if let Some(s) = shots {
        app.insert_resource(s).add_systems(Startup, shot::setup).add_systems(PreUpdate, shot::run.after(bevy::input::InputSystems).before(input::read)).add_systems(Update, shot::aim.after(player::Drive).after(ui::Steering));
    }
    app.add_systems(Startup, move |mut c: Commands| { let mut c = c.spawn((player::Cam, bevy::camera::visibility::RenderLayers::layer(0), Camera3d::default(), Projection::Perspective(PerspectiveProjection { near: 0.06, far: 300_000.0, ..default() }), Transform::default(), sky::view())); if rays { c.insert(rays::Traced); } });
    app.add_systems(Startup, |mut c: Commands| { c.spawn(sky::finish()); });
    app.run();
}
