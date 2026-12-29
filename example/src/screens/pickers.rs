//! GPUI's path prompts.

use std::path::PathBuf;

use gpui::{AnyView, App, Context, PathPromptOptions, Window, prelude::*};

use crate::ui;

struct Picker {
    label: &'static str,
    files: bool,
    directories: bool,
    multiple: bool,
}

const PICKERS: &[Picker] = &[
    Picker {
        label: "Pick one file",
        files: true,
        directories: false,
        multiple: false,
    },
    Picker {
        label: "Pick several files",
        files: true,
        directories: false,
        multiple: true,
    },
    Picker {
        label: "Pick a directory",
        files: false,
        directories: true,
        multiple: false,
    },
];

#[derive(Default)]
struct Pickers {
    result: String,
}

pub(super) fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Pickers::default()).into()
}

impl Pickers {
    fn pick(&mut self, picker: &Picker, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: picker.files,
            directories: picker.directories,
            multiple: picker.multiple,
            prompt: None,
        });
        let label = picker.label;
        self.result = format!("{label}: running");
        cx.notify();

        cx.spawn(async move |this, async_cx| {
            let result = match receiver.await {
                Ok(Ok(paths)) => format!("{label}: ok {}", describe(paths)),
                Ok(Err(error)) => format!("{label}: error {error}"),
                Err(error) => format!("{label}: error {error}"),
            };
            this.update(async_cx, |this, screen| this.done(result, screen))
        })
        .detach();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_new_path(std::path::Path::new("/"), Some("example.txt"));

        cx.spawn(async move |this, async_cx| {
            let result = match receiver.await {
                Ok(Ok(path)) => format!("New path: ok {path:?}"),
                Ok(Err(error)) => format!("New path: error {error}"),
                Err(error) => format!("New path: error {error}"),
            };
            this.update(async_cx, |this, screen| this.done(result, screen))
        })
        .detach();
    }

    fn done(&mut self, result: String, cx: &mut Context<Self>) {
        log::info!("{result}");
        self.result = result;
        cx.notify();
    }
}

/// The names and sizes of the picked files, which also proves they can be read.
fn describe(paths: Option<Vec<PathBuf>>) -> String {
    let Some(paths) = paths else {
        return "cancelled".into();
    };
    let files = paths.iter().map(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match std::fs::read(path) {
            Ok(bytes) => format!("{name} ({} bytes)", bytes.len()),
            Err(error) => format!("{name} (unreadable: {error})"),
        }
    });
    files.collect::<Vec<_>>().join(", ")
}

impl Render for Pickers {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = PICKERS.iter().map(|picker| {
            ui::button(picker.label)
                .on_click(cx.listener(move |this, _, _, cx| this.pick(picker, cx)))
        });

        ui::page()
            .child(ui::line("result", format!("result: {}", self.result)))
            .children(buttons)
            .child(ui::button("New path").on_click(cx.listener(|this, _, _, cx| this.save(cx))))
    }
}
