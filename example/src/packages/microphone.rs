use gpui_pocket::packages::microphone::{self, RecordingConfig};

use crate::calls::{Call, Outcome, Spec, show, value};

pub(crate) const SPEC: Spec = Spec {
    leave: Some(|| {
        if microphone::is_recording() {
            // Leaving must release the microphone; the recording is not wanted.
            let _ = microphone::stop_recording();
        }
    }),
    ..Spec::new(
        "microphone",
        "Microphone",
        &[
            Call {
                label: "Microphone available",
                run: || value(microphone::is_available()),
            },
            Call {
                label: "Start recording",
                run: || show(microphone::start_recording(&RecordingConfig::default())),
            },
            Call {
                label: "Is recording",
                run: || value(microphone::is_recording()),
            },
            Call {
                label: "Amplitude",
                run: || show(microphone::get_amplitude()),
            },
            Call {
                label: "Pause recording",
                run: || show(microphone::pause_recording()),
            },
            Call {
                label: "Resume recording",
                run: || show(microphone::resume_recording()),
            },
            Call {
                label: "Stop recording",
                run: stop,
            },
        ],
    )
};

fn stop() -> Outcome {
    let recording = microphone::stop_recording()?;
    Ok(format!(
        "{} ms at {}",
        recording.duration_ms, recording.path
    ))
}
