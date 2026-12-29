use gpui_pocket::packages::media_session;

use super::state::Held;
use crate::calls::{Call, Spec, show, value};

const DURATION_MS: u64 = 120_000;

static LAST_ACTION: Held<String> = Held::new();

pub(crate) const SPEC: Spec = Spec {
    leave: Some(|| {
        let _ = media_session::release();
    }),
    ..Spec::new(
        "media_session",
        "Media session",
        &[
            Call {
                label: "Init session",
                run: || {
                    media_session::set_action_handler(|action| {
                        *LAST_ACTION.lock() = Some(format!("{action:?}"));
                    });
                    media_session::set_seek_handler(|position| {
                        *LAST_ACTION.lock() = Some(format!("seek {position}"));
                    });
                    show(media_session::init())
                },
            },
            Call {
                label: "Set metadata",
                run: || {
                    let result =
                        media_session::set_metadata("Example title", "Example artist", DURATION_MS);
                    show(result)
                },
            },
            Call {
                label: "Say playing",
                run: || show(media_session::set_playback_state(true, 0, 1.)),
            },
            Call {
                label: "Say paused",
                run: || show(media_session::set_playback_state(false, 0, 1.)),
            },
            Call {
                label: "Last action",
                run: || value(LAST_ACTION.lock().clone()),
            },
            Call {
                label: "Release session",
                run: || show(media_session::release()),
            },
        ],
    )
};
