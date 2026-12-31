//! The luminance of the newest preview frame, and the sums behind it.

use parking_lot::Mutex;
use std::sync::Arc;

/// The luminance (Y plane) of one preview frame, as the sensor gave it.
///
/// To show it as the preview does: turn it `rotation` degrees clockwise, then flip
/// it left to right if `mirrored`.
#[derive(Clone, Debug)]
pub struct LumaFrame {
    /// Pixels in a row, before `rotation`.
    pub width: u32,
    /// Rows, before `rotation`.
    pub height: u32,
    /// Clockwise degrees that turn the frame upright on the screen: 0, 90, 180 or 270.
    pub rotation: u16,
    /// The preview shows this picture as in a mirror (front camera).
    pub mirrored: bool,
    /// Goes up by one with every frame of one camera; a gap is a frame not read.
    pub sequence: u64,
    /// `width * height` bytes, one per pixel, row after row with nothing between.
    pub data: Arc<Vec<u8>>,
}

#[derive(Default)]
#[cfg_attr(
    not(any(test, target_os = "android", target_os = "ios")),
    expect(dead_code, reason = "only the phones have a source of frames")
)]
struct Slot {
    latest: Option<LumaFrame>,
    /// The buffer of a replaced frame nobody else held.
    spare: Option<Arc<Vec<u8>>>,
    sequence: u64,
    generation: u64,
}

/// Reads the newest frame of one camera, from any thread.
///
/// Only one frame is kept: a slow reader misses frames and holds nothing back. It is
/// empty before the first frame, and again whenever the frames stop.
#[derive(Clone, Default)]
pub struct FrameReader(Arc<Mutex<Slot>>);

impl std::fmt::Debug for FrameReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FrameReader")
    }
}

impl FrameReader {
    /// The newest frame, or `None` while no frames come in.
    pub fn latest(&self) -> Option<LumaFrame> {
        self.0.lock().latest.clone()
    }
}

/// What the platform copied out of one camera image.
#[cfg(any(test, target_os = "android", target_os = "ios"))]
pub(super) struct Shot {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rotation: u16,
    pub(super) mirrored: bool,
    pub(super) data: Arc<Vec<u8>>,
}

#[cfg(any(test, target_os = "android", target_os = "ios"))]
impl FrameReader {
    /// What a source of frames passes to [`Self::publish`]; [`Self::clear`] ends it.
    pub(super) fn generation(&self) -> u64 {
        self.0.lock().generation
    }

    /// A buffer to copy the next frame into, the one of an earlier frame if it is free.
    pub(super) fn buffer(&self) -> Arc<Vec<u8>> {
        self.0.lock().spare.take().unwrap_or_default()
    }

    /// Replaces the frame there was. A frame from before the last `clear` is dropped.
    pub(super) fn publish(&self, generation: u64, shot: Shot) {
        let mut slot = self.0.lock();
        if slot.generation != generation {
            return;
        }
        slot.sequence = slot.sequence.wrapping_add(1);
        let frame = LumaFrame {
            width: shot.width,
            height: shot.height,
            rotation: shot.rotation,
            mirrored: shot.mirrored,
            sequence: slot.sequence,
            data: shot.data,
        };
        let old = slot.latest.replace(frame).map(|old| old.data);
        if let Some(mut data) = old {
            if Arc::get_mut(&mut data).is_some() {
                slot.spare = Some(data);
            }
        }
    }

    /// Forgets the frame, and refuses those still on their way.
    pub(super) fn clear(&self) {
        let mut slot = self.0.lock();
        slot.generation = slot.generation.wrapping_add(1);
        slot.latest = None;
        slot.spare = None;
    }
}

/// Where the pixels of one plane are in the buffer a camera gives.
#[cfg(any(test, target_os = "android", target_os = "ios"))]
#[derive(Clone, Copy)]
pub(super) struct Plane {
    pub(super) width: usize,
    pub(super) height: usize,
    /// Bytes from the start of a row to the start of the next.
    pub(super) row_stride: usize,
    /// Bytes from a pixel to the next one in its row.
    pub(super) pixel_stride: usize,
}

/// Copies every `step`th pixel of every `step`th row into `out`, rows packed, and
/// returns the size of the copy. `None`, with `out` unspecified, when `source` is too
/// short for the plane. The last row only has to reach its last pixel.
#[cfg(any(test, target_os = "android", target_os = "ios"))]
pub(super) fn pack(
    source: &[u8],
    plane: Plane,
    step: usize,
    out: &mut Vec<u8>,
) -> Option<(usize, usize)> {
    let Plane {
        width,
        height,
        row_stride,
        pixel_stride,
    } = plane;
    if step == 0 || pixel_stride == 0 {
        return None;
    }
    let (columns, rows) = (width.checked_div(step)?, height.checked_div(step)?);
    let row = width
        .checked_sub(1)?
        .checked_mul(pixel_stride)?
        .checked_add(1)?;
    let needed = height
        .checked_sub(1)?
        .checked_mul(row_stride)?
        .checked_add(row)?;
    if row > row_stride || needed > source.len() || columns == 0 || rows == 0 {
        return None;
    }

    out.clear();
    out.reserve(columns.checked_mul(rows)?);
    let across = pixel_stride.checked_mul(step)?;
    for bytes in source.chunks(row_stride.checked_mul(step)?).take(rows) {
        let bytes = bytes.get(..row.min(bytes.len()))?;
        match across {
            1 => out.extend_from_slice(bytes.get(..columns)?),
            _ => out.extend(bytes.iter().step_by(across).take(columns)),
        }
    }
    (out.len() == columns.checked_mul(rows)?).then_some((columns, rows))
}

/// Clockwise degrees that turn a picture of the sensor upright on the screen.
///
/// `sensor` is the clockwise turn that does so in the screen's natural orientation,
/// `display` how far the screen is turned from it (`Surface.ROTATION_*` in degrees).
/// The picture of a front camera is turned first and mirrored after.
#[cfg(any(test, target_os = "android", target_os = "ios"))]
pub(super) fn upright(sensor: i32, display: i32, front: bool) -> u16 {
    let display = if front {
        display
    } else {
        display.saturating_neg()
    };
    let degrees = sensor.saturating_add(display).rem_euclid(360);
    u16::try_from(degrees).unwrap_or(0)
}

/// The largest of `sizes` inside `max` with the shape of `shape`; else the largest
/// inside `max`; else the smallest of all. Sides are compared long to long, so the
/// order of width and height in `max` does not matter.
#[cfg(any(test, target_os = "android"))]
pub(super) fn frame_size(
    sizes: &[(i32, i32)],
    max: (i32, i32),
    shape: (i32, i32),
) -> Option<(i32, i32)> {
    let area = |size: &(i32, i32)| i64::from(size.0).saturating_mul(i64::from(size.1));
    let fits = |size: &&(i32, i32)| {
        size.0.max(size.1) <= max.0.max(max.1) && size.0.min(size.1) <= max.0.min(max.1)
    };
    // Within 1 %: some sizes are rounded to a multiple of 16.
    let shaped = |size: &&(i32, i32)| {
        let ours = i64::from(size.0).saturating_mul(i64::from(shape.1));
        let theirs = i64::from(size.1).saturating_mul(i64::from(shape.0));
        ours.abs_diff(theirs).saturating_mul(100) <= ours.unsigned_abs()
    };
    let largest = |size: Option<&(i32, i32)>| size.copied();
    largest(
        sizes
            .iter()
            .filter(fits)
            .filter(shaped)
            .max_by_key(|s| area(s)),
    )
    .or_else(|| largest(sizes.iter().filter(fits).max_by_key(|s| area(s))))
    .or_else(|| largest(sizes.iter().min_by_key(|s| area(s))))
}

/// The smallest whole step that brings `size` inside `max`, long side to long side.
#[cfg(any(test, target_os = "ios"))]
pub(super) fn step_within(size: (usize, usize), max: (usize, usize)) -> usize {
    let steps = |length: usize, limit: usize| length.div_ceil(limit.max(1));
    steps(size.0.max(size.1), max.0.max(max.1))
        .max(steps(size.0.min(size.1), max.0.min(max.1)))
        .max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane(width: usize, height: usize, row_stride: usize, pixel_stride: usize) -> Plane {
        Plane {
            width,
            height,
            row_stride,
            pixel_stride,
        }
    }

    #[test]
    fn a_plane_is_packed_without_its_padding() {
        let mut out = Vec::new();
        // The last row stops at its last pixel.
        let source = [1, 2, 3, 0, 0, 4, 5, 6];
        assert_eq!(pack(&source, plane(3, 2, 5, 1), 1, &mut out), Some((3, 2)));
        assert_eq!(out, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn a_pixel_stride_is_skipped() {
        let mut out = vec![9; 40];
        let source = [1, 0, 2, 0, 0, 0, 3, 0, 4];
        assert_eq!(pack(&source, plane(2, 2, 6, 2), 1, &mut out), Some((2, 2)));
        assert_eq!(out, [1, 2, 3, 4]);
    }

    #[test]
    fn a_step_keeps_every_nth_pixel_and_row() {
        let source: Vec<u8> = (0..16).collect();
        let mut out = Vec::new();
        assert_eq!(pack(&source, plane(4, 4, 4, 1), 2, &mut out), Some((2, 2)));
        assert_eq!(out, [0, 2, 8, 10]);
    }

    #[test]
    fn a_plane_that_does_not_fit_is_refused() {
        let mut out = Vec::new();
        for wrong in [
            plane(3, 2, 5, 1),
            plane(0, 2, 5, 1),
            plane(3, 0, 5, 1),
            plane(3, 1, 2, 1),
            plane(3, 1, 3, 0),
            plane(usize::MAX, 2, usize::MAX, 2),
        ] {
            assert_eq!(pack(&[0; 7], wrong, 1, &mut out), None);
        }
        assert_eq!(pack(&[0; 7], plane(3, 1, 3, 1), 0, &mut out), None);
    }

    #[test]
    fn the_rotation_follows_sensor_screen_and_lens() {
        for sensor in [0, 90, 180, 270] {
            for display in [0, 90, 180, 270] {
                let back = (sensor + 360 - display) % 360;
                let front = (sensor + display) % 360;
                assert_eq!(i32::from(upright(sensor, display, false)), back);
                assert_eq!(i32::from(upright(sensor, display, true)), front);
            }
        }
        // A usual phone: back sensor at 90, front at 270, turned to the left.
        assert_eq!(upright(90, 90, false), 0);
        assert_eq!(upright(270, 90, true), 0);
    }

    #[test]
    fn the_frame_size_stays_inside_the_maximum_and_keeps_the_shape() {
        let sizes = [
            (1920, 1080),
            (1280, 960),
            (1280, 720),
            (960, 720),
            (640, 480),
        ];
        let pick = |max, shape| frame_size(&sizes, max, shape);
        assert_eq!(pick((1280, 720), (640, 480)), Some((960, 720)));
        assert_eq!(pick((720, 1280), (1280, 720)), Some((1280, 720)));
        // No square size: the largest that fits.
        assert_eq!(pick((1280, 720), (1, 1)), Some((1280, 720)));
        // Nothing fits: the smallest there is.
        assert_eq!(pick((100, 100), (4, 3)), Some((640, 480)));
        assert_eq!(frame_size(&[], (100, 100), (4, 3)), None);
    }

    #[test]
    fn the_step_brings_a_size_inside_the_maximum() {
        assert_eq!(step_within((1920, 1080), (1280, 720)), 2);
        assert_eq!(step_within((1280, 720), (720, 1280)), 1);
        assert_eq!(step_within((4032, 3024), (960, 720)), 5);
        assert_eq!(step_within((10, 10), (0, 0)), 10);
    }

    fn shot(reader: &FrameReader, value: u8) -> Shot {
        let mut data = reader.buffer();
        let bytes = Arc::make_mut(&mut data);
        bytes.clear();
        bytes.push(value);
        Shot {
            width: 1,
            height: 1,
            rotation: 0,
            mirrored: false,
            data,
        }
    }

    fn publish(reader: &FrameReader, value: u8) {
        let next = shot(reader, value);
        reader.publish(reader.generation(), next);
    }

    #[test]
    fn the_newest_frame_wins_and_buffers_are_used_again() {
        let reader = FrameReader::default();
        assert!(reader.latest().is_none());
        publish(&reader, 1);
        let first = reader.latest().map(|frame| frame.data.as_ptr());
        publish(&reader, 2);
        publish(&reader, 3);

        let latest = reader.latest();
        assert_eq!(latest.as_ref().map(|frame| frame.sequence), Some(3));
        assert_eq!(
            latest.as_ref().map(|frame| frame.data.to_vec()),
            Some(vec![3])
        );
        // The third frame went into the buffer of the first.
        assert_eq!(latest.map(|frame| frame.data.as_ptr()), first);
    }

    #[test]
    fn a_frame_a_reader_holds_is_never_written_over() {
        let reader = FrameReader::default();
        publish(&reader, 1);
        let held = reader.latest();
        publish(&reader, 2);
        publish(&reader, 3);
        assert_eq!(held.map(|frame| frame.data.to_vec()), Some(vec![1]));
    }

    #[test]
    fn a_stop_leaves_no_frame_and_refuses_late_ones() {
        let reader = FrameReader::default();
        publish(&reader, 1);
        let generation = reader.generation();
        let late = shot(&reader, 2);
        reader.clear();
        reader.publish(generation, late);
        assert!(reader.latest().is_none());

        publish(&reader, 3);
        assert_eq!(reader.latest().map(|frame| frame.sequence), Some(2));
    }
}
