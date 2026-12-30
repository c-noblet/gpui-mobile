use gpui_pocket::packages::file_selector::{self, OpenFileOptions, SaveFileOptions, SelectedFile};

use crate::calls::{Call, Spec, show};

const ONE_MIB: u64 = 1024 * 1024;
const TEXT: &[u8] = b"saved by the gpui-pocket example\n";

pub(crate) const SPEC: Spec = {
    let mut spec = Spec::new("file_selector", "File selector", CALLS);
    spec.news = Some(news);
    spec
};

const CALLS: &[Call] = &[
    Call {
        label: "Save text",
        run: || show(file_selector::save_file(&suggested(), TEXT)),
    },
    Call {
        label: "Open file",
        run: || {
            let file = file_selector::open_file(&limited())?;
            Ok(file.map_or_else(|| "cancelled".into(), |file| describe(&file)))
        },
    },
    Call {
        label: "Open files",
        run: || {
            let files = file_selector::open_files(&limited())?;
            let names = files.iter().map(describe);
            Ok(format!(
                "{}: {}",
                files.len(),
                names.collect::<Vec<_>>().join(", ")
            ))
        },
    },
    Call {
        label: "Save path",
        run: || show(file_selector::get_save_path(&suggested())),
    },
    Call {
        label: "Directory path",
        run: || show(file_selector::get_directory_path(None)),
    },
];

fn limited() -> OpenFileOptions {
    OpenFileOptions {
        max_bytes: Some(ONE_MIB),
        ..OpenFileOptions::default()
    }
}

fn suggested() -> SaveFileOptions {
    SaveFileOptions {
        suggested_name: Some("example.txt".into()),
        ..SaveFileOptions::default()
    }
}

/// What became of the calls an earlier process could not answer.
fn news() -> Option<String> {
    let lost = file_selector::take_lost_request().then(|| "a request was lost".to_string());
    match file_selector::take_recovered_saves() {
        Ok(saves) if saves.is_empty() => lost,
        Ok(saves) => Some(format!("recovered saves: {saves:?}")),
        Err(error) => Some(format!("recovered saves: error {error}")),
    }
}

fn describe(file: &SelectedFile) -> String {
    let read = std::fs::read(&file.path).map(|bytes| bytes.len());
    format!("{} of {read:?} bytes at {}", file.name, file.path)
}
