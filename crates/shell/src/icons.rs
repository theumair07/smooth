//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, wins};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// The logos of the services whose limits are shown. The files are in `res`, from the MIT-licensed set of LobeHub.
const LOGOS: [(&str, &[u8]); 2] = [("logo:claude", include_bytes!("../res/claude.png")), ("logo:codex", include_bytes!("../res/codex.png"))];
/// The key of the logo of a service, if there is one here.
pub fn logo(maker: &str) -> Option<&'static str> {
    LOGOS.iter().map(|l| l.0).find(|k| k["logo:".len()..].eq_ignore_ascii_case(maker))
}

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    if let Some(l) = LOGOS.iter().find(|l| l.0 == key) {
        return image::decode(l.1, 0).ok();
    }
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| ext == "exe" && !apps::has_icon(key)).and_then(wins::icon);
    own.or_else(|| apps::icon(key, SIZE.load(Relaxed))).or_else(|| apps::sender_icon(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn services_have_their_logos() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        for m in ["Claude", "Codex"] {
            let p = load(logo(m).unwrap(), None).unwrap();
            assert_eq!((p.w, p.h, p.bgra[3]), (96, 96, 0), "{m} has a clear corner");
        }
        assert_eq!(logo("Cursor"), None);
    }
}
