//! What the frames of the camera screen are worth, and the luminance drawn by GPUI,
//! which unlike the native preview can have anything over it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{AnyView, App, Context, RenderImage, Window, div, img, prelude::*, px, rgb};
use gpui_pocket::packages::camera::{self, LumaFrame};

use super::camera::CAMERA;
use crate::ui;

/// The largest frame asked for.
pub(super) const LARGEST: (u32, u32) = (1280, 720);
const REFRESH: Duration = Duration::from_millis(200);
/// How often the frames per second are worked out.
const RATE_OVER: Duration = Duration::from_secs(2);
/// Every second pixel is plenty for a picture this small on the screen.
const STEP: usize = 2;
const PICTURE_HEIGHT: f32 = 240.;

struct Frames {
    line: String,
    picture: Option<Arc<RenderImage>>,
    shape: f32,
    /// The sequence number and time the current rate is counted from.
    since: Option<(u64, Instant)>,
    rate: f64,
    seen: u64,
}

pub(super) fn view(cx: &mut App) -> AnyView {
    cx.new(|cx: &mut Context<Frames>| {
        cx.spawn(async move |this, later| {
            loop {
                later.background_executor().timer(REFRESH).await;
                if this.update(later, Frames::refresh).is_err() {
                    break;
                }
            }
        })
        .detach();
        Frames {
            line: "frames: none".into(),
            picture: None,
            shape: 1.,
            since: None,
            rate: 0.,
            seen: 0,
        }
    })
    .into()
}

impl Frames {
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let reader = CAMERA.peek(|handle| Some(camera::frames(handle)));
        let frame = reader.and_then(|reader| reader.latest());
        let Some(frame) = frame else {
            if self.since.take().is_some() || self.picture.is_some() {
                log::info!("frames: none");
                self.line = "frames: none".into();
                self.replace(None, cx);
            }
            return;
        };
        if frame.sequence == self.seen {
            return;
        }
        self.seen = frame.sequence;
        let now = Instant::now();
        let (first, started) = *self.since.get_or_insert((frame.sequence, now));
        let elapsed = now.duration_since(started);
        let measured = elapsed >= RATE_OVER;
        if measured {
            #[expect(clippy::cast_precision_loss, reason = "a few frames")]
            let count = frame.sequence.wrapping_sub(first) as f64;
            self.rate = count / elapsed.as_secs_f64();
            self.since = Some((frame.sequence, now));
        }
        self.line = describe(&frame, self.rate);
        if measured {
            log::info!("{} #{}", self.line, frame.sequence);
        }
        if let Some((picture, width, height)) = upright(&frame) {
            #[expect(clippy::cast_precision_loss, reason = "a camera side")]
            let shape = width as f32 / height.max(1) as f32;
            self.shape = shape;
            self.replace(Some(picture), cx);
        }
    }

    fn replace(&mut self, picture: Option<Arc<RenderImage>>, cx: &mut Context<Self>) {
        if let Some(old) = std::mem::replace(&mut self.picture, picture) {
            cx.drop_image(old, None);
        }
        cx.notify();
    }
}

fn describe(frame: &LumaFrame, rate: f64) -> String {
    let sum: u64 = frame.data.iter().map(|&value| u64::from(value)).sum();
    let count = u64::try_from(frame.data.len()).unwrap_or(u64::MAX);
    let mean = sum.checked_div(count).unwrap_or(0);
    format!(
        "frames: {}x{} rotation {} mirrored {} {rate:.1} fps mean {mean}",
        frame.width, frame.height, frame.rotation, frame.mirrored
    )
}

/// The frame as the preview shows it: turned by `rotation`, then mirrored.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "indexes inside a picture whose size is that of the data"
)]
fn upright(frame: &LumaFrame) -> Option<(Arc<RenderImage>, u32, u32)> {
    let width = usize::try_from(frame.width).ok()?;
    let height = usize::try_from(frame.height).ok()?;
    let (across, down) = match frame.rotation {
        90 | 270 => (height / STEP, width / STEP),
        _ => (width / STEP, height / STEP),
    };

    let mut pixels = Vec::with_capacity(across * down * 4);
    for y in 0..down {
        for x in 0..across {
            let x = if frame.mirrored { across - 1 - x } else { x };
            let (x, y) = (x * STEP, y * STEP);
            let (column, row) = match frame.rotation {
                90 => (y, height - 1 - x),
                180 => (width - 1 - x, height - 1 - y),
                270 => (width - 1 - y, x),
                _ => (x, y),
            };
            let value = *frame.data.get(row * width + column)?;
            pixels.extend_from_slice(&[value, value, value, u8::MAX]);
        }
    }

    let across = u32::try_from(across).ok()?;
    let down = u32::try_from(down).ok()?;
    let picture = image::RgbaImage::from_raw(across, down, pixels)?;
    let picture = RenderImage::new(vec![image::Frame::new(picture)]);
    Some((Arc::new(picture), across, down))
}

impl Render for Frames {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let width = PICTURE_HEIGHT * self.shape;
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_2()
            .child(ui::line("frames", self.line.clone()))
            .children(self.picture.clone().map(|picture| {
                div()
                    .relative()
                    .w(px(width))
                    .h(px(PICTURE_HEIGHT))
                    .child(img(picture).size_full())
                    // A viewfinder, which the native preview cannot have over it.
                    .child(
                        div()
                            .absolute()
                            .left(px(width / 4.))
                            .top(px(PICTURE_HEIGHT / 4.))
                            .w(px(width / 2.))
                            .h(px(PICTURE_HEIGHT / 2.))
                            .border_2()
                            .border_color(rgb(0x00ff_cc00)),
                    )
            }))
    }
}
