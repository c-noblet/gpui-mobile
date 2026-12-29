//! The sizes and rectangles the Android camera is asked for.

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
    fn zoom_keeps_the_centre_of_the_sensor() {
        let sensor = [0, 0, 4000, 3000];
        assert_eq!(crop(sensor, 1.0), sensor);
        assert_eq!(crop(sensor, 2.0), [1000, 750, 3000, 2250]);
        assert_eq!(crop(sensor, 0.5), sensor);
    }
}
