//! The sizes, rectangles and modes the Android camera is asked for.

use super::ResolutionPreset;

/// The size closest to the preset among those the camera offers.
pub(super) fn choose_size(sizes: &[(i32, i32)], preset: ResolutionPreset) -> Option<(i32, i32)> {
    let (width, height) = match preset {
        ResolutionPreset::Low => (320, 240),
        ResolutionPreset::Medium => (640, 480),
        ResolutionPreset::High => (1280, 720),
        ResolutionPreset::VeryHigh => (1920, 1080),
        ResolutionPreset::UltraHigh => (3840, 2160),
        ResolutionPreset::Max => (i32::MAX, i32::MAX),
    };
    let distance = |size: &(i32, i32)| {
        i64::from(size.0.abs_diff(width)).saturating_add(i64::from(size.1.abs_diff(height)))
    };
    sizes.iter().copied().min_by_key(distance)
}

/// `CaptureRequest.CONTROL_AF_MODE_*`.
pub(super) const AF_OFF: i32 = 0;
pub(super) const AF_AUTO: i32 = 1;
pub(super) const AF_CONTINUOUS_VIDEO: i32 = 3;
pub(super) const AF_CONTINUOUS_PICTURE: i32 = 4;

/// The continuous focus for stills or for video among the lens's `modes` (one bit
/// each), else the closest thing it has.
pub(super) fn focus_mode(modes: u32, video: bool) -> i32 {
    let [first, second] = match video {
        true => [AF_CONTINUOUS_VIDEO, AF_CONTINUOUS_PICTURE],
        false => [AF_CONTINUOUS_PICTURE, AF_CONTINUOUS_VIDEO],
    };
    [first, second, AF_AUTO]
        .into_iter()
        .find(|mode| modes & (1 << mode) != 0)
        .unwrap_or(AF_OFF)
}

/// Where the corners of a `width` by `height` view go, from the top left and
/// clockwise, to undo a screen turned by `display` degrees: a `TextureView` only draws
/// the camera upright in the screen's natural orientation.
#[expect(clippy::cast_precision_loss, reason = "a view side is small")]
pub(super) fn turned_corners(display: i32, width: i32, height: i32) -> [f32; 8] {
    let (width, height) = (width as f32, height as f32);
    let corners = [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]];
    let quarter_turns = usize::try_from(display.rem_euclid(360) / 90).unwrap_or(0);
    let mut turned = [0.0; 8];
    // A turn of the screen to the left moves each corner to the one before it.
    let moved = corners
        .iter()
        .cycle()
        .skip(4_usize.saturating_sub(quarter_turns));
    for (slot, corner) in turned.as_chunks_mut::<2>().0.iter_mut().zip(moved) {
        *slot = *corner;
    }
    turned
}

/// The centre of the sensor that `zoom` enlarges to the whole picture, as
/// `[left, top, right, bottom]`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a part of a sensor side fits an i32"
)]
pub(super) fn crop(sensor: [i32; 4], zoom: f32) -> [i32; 4] {
    let [left, top, right, bottom] = sensor;
    let inset = |length: i32| {
        let length = f64::from(length);
        ((length - length / f64::from(zoom.max(1.0))) / 2.0) as i32
    };
    let x = inset(right.saturating_sub(left));
    let y = inset(bottom.saturating_sub(top));
    [
        left.saturating_add(x),
        top.saturating_add(y),
        right.saturating_sub(x),
        bottom.saturating_sub(y),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_offered_size_is_chosen() {
        let sizes = [(4000, 3000), (640, 480), (1280, 960), (320, 240)];
        assert_eq!(
            choose_size(&sizes, ResolutionPreset::High),
            Some((1280, 960))
        );
        assert_eq!(
            choose_size(&sizes, ResolutionPreset::Max),
            Some((4000, 3000))
        );
        assert_eq!(choose_size(&[], ResolutionPreset::Low), None);
    }

    #[test]
    fn continuous_focus_falls_back_to_what_the_lens_has() {
        let all = 1 << AF_AUTO | 1 << AF_CONTINUOUS_VIDEO | 1 << AF_CONTINUOUS_PICTURE;
        assert_eq!(focus_mode(all, false), AF_CONTINUOUS_PICTURE);
        assert_eq!(focus_mode(all, true), AF_CONTINUOUS_VIDEO);
        assert_eq!(focus_mode(1 << AF_AUTO, false), AF_AUTO);
        assert_eq!(focus_mode(1, false), AF_OFF);
    }

    #[test]
    fn a_turned_screen_turns_the_view_back() {
        let upright = [0.0, 0.0, 4.0, 0.0, 4.0, 3.0, 0.0, 3.0];
        assert_eq!(turned_corners(0, 4, 3), upright);
        // Turned a quarter to the left: the top left goes to the bottom left.
        assert_eq!(
            turned_corners(90, 4, 3),
            [0.0, 3.0, 0.0, 0.0, 4.0, 0.0, 4.0, 3.0]
        );
        assert_eq!(
            turned_corners(180, 4, 3),
            [4.0, 3.0, 0.0, 3.0, 0.0, 0.0, 4.0, 0.0]
        );
        assert_eq!(
            turned_corners(270, 4, 3),
            [4.0, 0.0, 4.0, 3.0, 0.0, 3.0, 0.0, 0.0]
        );
    }

    #[test]
    fn zoom_keeps_the_centre_of_the_sensor() {
        let sensor = [0, 0, 4000, 3000];
        assert_eq!(crop(sensor, 1.0), sensor);
        assert_eq!(crop(sensor, 2.0), [1000, 750, 3000, 2250]);
        assert_eq!(crop(sensor, 0.5), sensor);
    }
}
