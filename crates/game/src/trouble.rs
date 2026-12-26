//! 실행하지 못할 때 까닭을 창과 파일로 알려 준다.
use std::path::PathBuf;

pub fn watch() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        old(i);
        let why = i.payload().downcast_ref::<String>().cloned().or_else(|| i.payload().downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        let at = i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let log = crate::save::folder().unwrap_or_else(|| PathBuf::from("."));
        let _ = std::fs::create_dir_all(&log);
        let log = log.join("error.txt");
        let _ = std::fs::write(&log, format!("{why}\n{at}\n"));
        // 다른 스레드의 잇따른 오류로 창이 여러 번 뜨지 않게 한 번만
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tell(&format!("{}\n\n자세한 내용: {}", hint(&why), log.display())));
    }));
}
fn hint(why: &str) -> String {
    if why.contains("읽을 수 없습니다") {
        "게임 자료를 찾지 못했습니다.\n압축을 모두 푼 폴더에서 실행해 주세요. 실행 파일과 assets 폴더가 나란히 있어야 합니다.".into()
    } else if why.contains("adapter") || why.contains("GPU") || why.contains("Vulkan") {
        "그래픽 카드를 쓸 수 없습니다.\n그래픽 드라이버를 최신으로 올린 뒤 다시 실행해 주세요.".into()
    } else {
        "예상하지 못한 문제로 멈췄습니다.".into()
    }
}
#[cfg(windows)]
fn tell(s: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(h: *const core::ffi::c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (a, b) = (w(s), w("서울 오픈월드"));
    // SAFETY: 두 문자열 모두 0으로 끝나고 부르는 동안 살아 있다
    unsafe { MessageBoxW(core::ptr::null(), a.as_ptr(), b.as_ptr(), 0x10) };
}
#[cfg(not(windows))]
fn tell(s: &str) {
    eprintln!("{s}");
}

/// Windows에서는 Vulkan이 깔려 있으면 그것을 쓴다. 없으면 엔진이 알아서 고른다.
pub fn backends() -> Option<bevy::render::settings::Backends> {
    use bevy::render::settings::Backends;
    if std::env::var_os("WGPU_BACKEND").is_some() {
        return bevy::render::settings::WgpuSettings::default().backends;
    }
    let root = std::env::var_os("SystemRoot").map(PathBuf::from);
    if cfg!(windows) && root.is_some_and(|r| r.join("System32/vulkan-1.dll").exists()) { Some(Backends::VULKAN) } else { Some(Backends::all()) }
}
