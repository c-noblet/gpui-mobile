use gpui_pocket::packages::audio::{AudioPlayer, LoopMode};

use super::state::Held;
use super::tone;
use crate::calls::{Call, Outcome, Spec, show};

static PLAYER: Held<AudioPlayer> = Held::new();

pub(crate) const SPEC: Spec = Spec {
    leave: Some(|| drop(PLAYER.lock().take())),
    ..Spec::new(
        "audio",
        "Audio",
        &[
            Call {
                label: "New player",
                run: create,
            },
            Call {
                label: "Load tone by path",
                run: || {
                    let path = tone::path()?;
                    PLAYER.with(|player| show(player.set_file_path(&path)))
                },
            },
            Call {
                label: "Load tone by URL",
                run: || {
                    let url = format!("file://{}", tone::path()?);
                    PLAYER.with(|player| show(player.set_url(&url)))
                },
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
                label: "Stop",
                run: || PLAYER.with(|player| show(player.stop())),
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
                run: || PLAYER.with(|player| show(player.set_loop_mode(LoopMode::One))),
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
                label: "State",
                run: || PLAYER.with(|player| show(player.state())),
            },
            Call {
                label: "Is playing",
                run: || PLAYER.with(|player| show(player.is_playing())),
            },
            Call {
                label: "Drop player",
                run: || {
                    PLAYER.lock().take().ok_or("create it first")?;
                    Ok("dropped".into())
                },
            },
        ],
    )
};

fn create() -> Outcome {
    let player = AudioPlayer::new()?;
    *PLAYER.lock() = Some(player);
    Ok("created".into())
}
