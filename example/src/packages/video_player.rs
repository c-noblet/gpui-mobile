use std::sync::Arc;

use gpui_pocket::packages::file_selector::{self, OpenFileOptions};
use gpui_pocket::packages::video_player::VideoPlayer;
use gpui_pocket::platform_view::PlatformViewHandle;

use super::state::Held;
use crate::calls::{Call, Outcome, Spec, show};

static PLAYER: Held<VideoPlayer> = Held::new();
/// The video the user chose: the project ships none.
static FILE: Held<String> = Held::new();

pub(crate) const SPEC: Spec = Spec {
    preview: Some(preview),
    leave: Some(|| {
        if let Some(mut player) = PLAYER.lock().take() {
            // The screen is gone, nothing can show an error.
            let _ = player.dispose();
        }
    }),
    ..Spec::new(
        "video_player",
        "Video player",
        &[
            Call {
                label: "New player",
                run: create,
            },
            Call {
                label: "Choose video",
                run: choose,
            },
            Call {
                label: "Load by path",
                run: || {
                    let path = chosen()?;
                    PLAYER.with(|player| load(player.set_file_path(&path)))
                },
            },
            Call {
                label: "Load by URL",
                run: || {
                    let url = as_url(chosen()?);
                    PLAYER.with(|player| load(player.set_url(&url)))
                },
            },
            Call {
                label: "Show surface",
                run: || PLAYER.with(|player| show(player.show_surface(0., 0., 300., 200.))),
            },
            Call {
                label: "Hide surface",
                run: || PLAYER.with(|player| show(player.hide_surface())),
            },
            Call {
                label: "Play",
                run: || PLAYER.with(|player| show(player.play())),
            },
            Call {
                label: "Pause",
                run: || PLAYER.with(|player| show(player.pause())),
            },
            Call {
                label: "Seek",
                run: || PLAYER.with(|player| show(player.seek(1_000))),
            },
            Call {
                label: "Half volume",
                run: || PLAYER.with(|player| show(player.set_volume(0.5))),
            },
            Call {
                label: "Faster",
                run: || PLAYER.with(|player| show(player.set_speed(1.5))),
            },
            Call {
                label: "Loop",
                run: || PLAYER.with(|player| show(player.set_looping(true))),
            },
            Call {
                label: "Position",
                run: || PLAYER.with(|player| show(player.position())),
            },
            Call {
                label: "Duration",
                run: || PLAYER.with(|player| show(player.duration())),
            },
            Call {
                label: "Video size",
                run: || PLAYER.with(|player| show(player.video_size())),
            },
            Call {
                label: "Is playing",
                run: || PLAYER.with(|player| show(player.is_playing())),
            },
            Call {
                label: "Dispose player",
                run: || {
                    let mut player = PLAYER.lock().take().ok_or("create it first")?;
                    show(player.dispose())
                },
            },
        ],
    )
};

fn preview() -> Option<Arc<PlatformViewHandle>> {
    PLAYER
        .lock()
        .as_ref()
        .and_then(VideoPlayer::platform_view_handle)
}

fn create() -> Outcome {
    if let Some(mut player) = PLAYER.lock().take() {
        player.dispose()?;
    }
    let player = VideoPlayer::new()?;
    *PLAYER.lock() = Some(player);
    Ok("created".into())
}

fn choose() -> Outcome {
    let file = file_selector::open_file(&OpenFileOptions::default())?.ok_or("cancelled")?;
    *FILE.lock() = Some(file.path);
    Ok(file.name)
}

fn chosen() -> Result<String, String> {
    FILE.lock()
        .clone()
        .ok_or_else(|| "choose a video first".into())
}

/// The picker answers with a `content://` address on Android, a path on iOS.
fn as_url(chosen: String) -> String {
    if chosen.contains("://") {
        chosen
    } else {
        format!("file://{chosen}")
    }
}

fn load(info: Result<gpui_pocket::packages::video_player::VideoInfo, String>) -> Outcome {
    let info = info?;
    Ok(format!(
        "{} ms {}x{}",
        info.duration_ms, info.width, info.height
    ))
}
