//! An `AVCaptureVideoDataOutput` whose luminance is kept. Compiled, never run.

use super::super::luma::{self, FrameReader, Plane, Shot};
use crate::ios::util::nsstring;
use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use std::collections::BTreeMap;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

/// `kCVPixelFormatType_420YpCbCr8BiPlanarFullRange`.
const BIPLANAR_420: u32 = 0x3432_3066;
const READ_ONLY: u64 = 1;
/// The back and front sensors of an iPhone both stand a quarter turn from portrait.
const SENSOR: i32 = 90;

#[link(name = "CoreVideo", kind = "framework")]
extern "C" {
    static kCVPixelBufferPixelFormatTypeKey: *const AnyObject;
    fn CVPixelBufferLockBaseAddress(buffer: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferUnlockBaseAddress(buffer: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferGetBaseAddressOfPlane(buffer: *mut c_void, plane: usize) -> *const u8;
    fn CVPixelBufferGetBytesPerRowOfPlane(buffer: *mut c_void, plane: usize) -> usize;
    fn CVPixelBufferGetWidthOfPlane(buffer: *mut c_void, plane: usize) -> usize;
    fn CVPixelBufferGetHeightOfPlane(buffer: *mut c_void, plane: usize) -> usize;
}

extern "C" {
    fn CMSampleBufferGetImageBuffer(sample: *mut AnyObject) -> *mut c_void;
    fn dispatch_queue_create(label: *const c_char, attributes: *const c_void) -> *mut c_void;
    fn dispatch_release(queue: *mut c_void);
    fn dispatch_async_f(
        queue: *mut c_void,
        context: *mut c_void,
        work: Option<unsafe extern "C" fn(*mut c_void)>,
    );
    fn dispatch_sync_f(
        queue: *mut c_void,
        context: *mut c_void,
        work: unsafe extern "C" fn(*mut c_void),
    );
    static _dispatch_main_q: c_void;
}

/// How far the interface is turned from portrait; only the main thread can ask.
static DEGREES: AtomicI32 = AtomicI32::new(0);

struct Source {
    frames: FrameReader,
    max: (usize, usize),
    front: AtomicBool,
}

/// The sources by the address of their delegate.
static SOURCES: Mutex<BTreeMap<usize, Arc<Source>>> = Mutex::new(BTreeMap::new());

fn sources() -> MutexGuard<'static, BTreeMap<usize, Arc<Source>>> {
    SOURCES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The display's turn in degrees, as Android counts it. Main thread only.
pub(super) fn read_degrees() -> i32 {
    // SAFETY: `UIApplication` exists in an app, and this runs on the main thread.
    let orientation: i64 = unsafe {
        let app: *mut AnyObject = msg_send![class!(UIApplication), sharedApplication];
        msg_send![app, statusBarOrientation]
    };
    // `UIInterfaceOrientation*`: upside down, landscape right, landscape left.
    let degrees = match orientation {
        2 => 180,
        3 => 90,
        4 => 270,
        _ => 0,
    };
    DEGREES.store(degrees, Ordering::Relaxed);
    degrees
}

pub(super) fn degrees() -> i32 {
    match objc2::MainThreadMarker::new() {
        Some(_) => read_degrees(),
        None => DEGREES.load(Ordering::Relaxed),
    }
}

unsafe extern "C" fn refresh_degrees(_: *mut c_void) {
    read_degrees();
}

unsafe extern "C" fn nothing(_: *mut c_void) {}

/// The output of one session.
pub(super) struct Feed {
    output: *mut AnyObject,
    delegate: *mut AnyObject,
    queue: *mut c_void,
    source: Arc<Source>,
}

// SAFETY: the Objective-C objects are only touched under the lock of the sessions.
unsafe impl Send for Feed {}

impl Feed {
    /// Adds the output to `session`.
    ///
    /// # Safety
    /// `session` is a live `AVCaptureSession`.
    pub(super) unsafe fn open(
        session: *mut AnyObject,
        frames: &FrameReader,
        max: (usize, usize),
        front: bool,
    ) -> Option<Self> {
        let class = delegate_class()?;
        let output: *mut AnyObject = msg_send![class!(AVCaptureVideoDataOutput), alloc];
        let output: *mut AnyObject = msg_send![output, init];
        let format: *mut AnyObject =
            msg_send![class!(NSNumber), numberWithUnsignedInt: BIPLANAR_420];
        let settings: *mut AnyObject = msg_send![class!(NSDictionary),
            dictionaryWithObject: format,
            forKey: kCVPixelBufferPixelFormatTypeKey
        ];
        let _: () = msg_send![output, setVideoSettings: settings];
        let _: () = msg_send![output, setAlwaysDiscardsLateVideoFrames: true];

        let delegate: *mut AnyObject = msg_send![class, alloc];
        let delegate: *mut AnyObject = msg_send![delegate, init];
        let queue = dispatch_queue_create(c"gpui-pocket.camera.frames".as_ptr(), std::ptr::null());
        let source = Arc::new(Source {
            frames: frames.clone(),
            max,
            front: AtomicBool::new(front),
        });
        sources().insert(delegate as usize, source.clone());
        let feed = Self {
            output,
            delegate,
            queue,
            source,
        };
        let _: () =
            msg_send![output, setSampleBufferDelegate: delegate, queue: queue as *mut AnyObject];

        let can_add: bool = msg_send![session, canAddOutput: output];
        if !can_add {
            feed.close(session);
            return None;
        }
        let _: () = msg_send![session, addOutput: output];
        Some(feed)
    }

    pub(super) fn set_front(&self, front: bool) {
        self.source.front.store(front, Ordering::Relaxed);
    }

    /// Waits for the frame being copied, then forgets the newest one.
    pub(super) fn empty(&self) {
        // SAFETY: a live serial queue, and never called from a frame's callback.
        unsafe { dispatch_sync_f(self.queue, std::ptr::null_mut(), nothing) };
        self.source.frames.clear();
    }

    /// # Safety
    /// `session` is the session this output was opened on.
    pub(super) unsafe fn close(self, session: *mut AnyObject) {
        sources().remove(&(self.delegate as usize));
        let none: *mut AnyObject = std::ptr::null_mut();
        let _: () = msg_send![self.output, setSampleBufferDelegate: none, queue: none];
        let _: () = msg_send![session, removeOutput: self.output];
        self.empty();
        let _: () = msg_send![self.output, release];
        let _: () = msg_send![self.delegate, release];
        dispatch_release(self.queue);
    }
}

fn delegate_class() -> Option<&'static AnyClass> {
    static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
    *CLASS.get_or_init(|| {
        let mut class = ClassBuilder::new(c"GpuiCameraFramesDelegate", class!(NSObject))?;
        // SAFETY: the signature of `captureOutput:didOutputSampleBuffer:fromConnection:`.
        unsafe {
            class.add_method(
                sel!(captureOutput:didOutputSampleBuffer:fromConnection:),
                frame as extern "C" fn(_, _, _, _, _),
            );
        }
        Some(class.register())
    })
}

extern "C" fn frame(
    this: *mut AnyObject,
    _: Sel,
    _output: *mut AnyObject,
    sample: *mut AnyObject,
    _connection: *mut AnyObject,
) {
    let Some(source) = sources().get(&(this as usize)).cloned() else {
        return;
    };
    // SAFETY: the main queue outlives the app, and the work takes no context.
    unsafe {
        dispatch_async_f(
            std::ptr::addr_of!(_dispatch_main_q).cast_mut(),
            std::ptr::null_mut(),
            Some(refresh_degrees),
        );
    }
    let generation = source.frames.generation();
    // SAFETY: the sample buffer is live for the length of the callback.
    let buffer = unsafe { CMSampleBufferGetImageBuffer(sample) };
    if buffer.is_null() {
        return;
    }
    // SAFETY: a live pixel buffer, unlocked below.
    if unsafe { CVPixelBufferLockBaseAddress(buffer, READ_ONLY) } != 0 {
        return;
    }
    // SAFETY: the buffer is locked.
    let shot = unsafe { copy(buffer, &source) };
    // SAFETY: locked above.
    unsafe { CVPixelBufferUnlockBaseAddress(buffer, READ_ONLY) };
    if let Some(shot) = shot {
        source.frames.publish(generation, shot);
    }
}

/// # Safety
/// `buffer` is a locked bi-planar pixel buffer.
unsafe fn copy(buffer: *mut c_void, source: &Source) -> Option<Shot> {
    let address = CVPixelBufferGetBaseAddressOfPlane(buffer, 0);
    let plane = Plane {
        width: CVPixelBufferGetWidthOfPlane(buffer, 0),
        height: CVPixelBufferGetHeightOfPlane(buffer, 0),
        row_stride: CVPixelBufferGetBytesPerRowOfPlane(buffer, 0),
        pixel_stride: 1,
    };
    if address.is_null() {
        return None;
    }
    let length = plane.height.checked_mul(plane.row_stride)?;
    // SAFETY: the plane has `height` rows of `row_stride` bytes while locked.
    let bytes = unsafe { std::slice::from_raw_parts(address, length) };
    let step = luma::step_within((plane.width, plane.height), source.max);
    let mut data = source.frames.buffer();
    let (width, height) = luma::pack(bytes, plane, step, Arc::make_mut(&mut data))?;
    let front = source.front.load(Ordering::Relaxed);
    Some(Shot {
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
        rotation: luma::upright(SENSOR, DEGREES.load(Ordering::Relaxed), front),
        mirrored: front,
        data,
    })
}

/// `AVCaptureDevicePosition` 2 is the front.
pub(super) unsafe fn is_front(device: *mut AnyObject) -> bool {
    let position: i64 = msg_send![device, position];
    position == 2
}

/// `AVAuthorizationStatus` of the camera: 1 restricted, 2 denied.
pub(super) fn authorization() -> i64 {
    // SAFETY: a class method that takes a media type.
    unsafe {
        let video = nsstring("vide");
        msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: video]
    }
}
