use gpui_pocket::packages::file_selector::{self, OpenFileOptions, SaveFileOptions, SelectedFile};

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "file_selector",
    "File selector",
    &[
        Call {
            label: "Open file",
            run: || {
                let file = file_selector::open_file(&OpenFileOptions::default())?;
                Ok(file.map_or_else(|| "cancelled".into(), |file| describe(&file)))
            },
        },
        Call {
            label: "Open files",
            run: || {
                let files = file_selector::open_files(&OpenFileOptions::default())?;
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
            run: || {
                let options = SaveFileOptions {
                    suggested_name: Some("example.txt".into()),
                    ..SaveFileOptions::default()
                };
                show(file_selector::get_save_path(&options))
            },
        },
        Call {
            label: "Directory path",
            run: || show(file_selector::get_directory_path(None)),
        },
    ],
);

fn describe(file: &SelectedFile) -> String {
    let read = std::fs::read(&file.path).map(|bytes| bytes.len());
    format!("{} of {read:?} bytes at {}", file.name, file.path)
}
