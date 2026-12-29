// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `SensorManager` for what the device has, the NDK's `ASensorManager` for readings.

use super::{BarometerData, SensorAvailability, SensorData};
use crate::android::java::{self, JavaResult, system_service};
use jni::Env;
use jni::objects::{JObject, JValue};
use std::ffi::CString;
use std::time::{Duration, Instant};

// `Sensor.TYPE_*`, the same numbers in the NDK.
const TYPE_ACCELEROMETER: i32 = 1;
const TYPE_MAGNETIC_FIELD: i32 = 2;
const TYPE_GYROSCOPE: i32 = 4;
const TYPE_PRESSURE: i32 = 6;

/// Time between events while a reading is awaited.
const RATE_MICROSECONDS: i32 = 20_000;
/// The longest a reading is awaited.
const TIMEOUT: Duration = Duration::from_secs(1);

fn has_sensor(env: &mut Env<'_>, manager: &JObject<'_>, kind: i32) -> JavaResult<bool> {
    let sensor = env
        .call_method(
            manager,
            jni::jni_str!("getDefaultSensor"),
            jni::jni_sig!("(I)Landroid/hardware/Sensor;"),
            &[JValue::Int(kind)],
        )?
        .l()?;
    Ok(!sensor.is_null())
}

pub(super) fn available_sensors() -> SensorAvailability {
    java::call(|env, activity| {
        let manager = system_service(env, activity, "sensor")?;
        Ok(SensorAvailability {
            accelerometer: has_sensor(env, &manager, TYPE_ACCELEROMETER)?,
            gyroscope: has_sensor(env, &manager, TYPE_GYROSCOPE)?,
            magnetometer: has_sensor(env, &manager, TYPE_MAGNETIC_FIELD)?,
            barometer: has_sensor(env, &manager, TYPE_PRESSURE)?,
        })
    })
    .unwrap_or_else(|error| {
        log::warn!("sensors: {error}");
        SensorAvailability::default()
    })
}

/// The first event of a sensor. On a thread of its own, whose looper receives
/// nothing else: polling GPUI's would take the Activity's events.
fn read(kind: i32) -> Option<[f32; 3]> {
    let package = java::call(java::package_name).ok()?;
    let package = CString::new(package).ok()?;
    let reader = std::thread::Builder::new()
        .name("gpui-sensor".into())
        .spawn(move || first_event(&package, kind));
    reader.ok()?.join().ok()?
}

fn first_event(package: &CString, kind: i32) -> Option<[f32; 3]> {
    // SAFETY: the calls follow sensor.h: the queue lives on this thread's looper and
    // is destroyed before the thread ends, and `event` is written before it is read.
    unsafe {
        let manager = ndk_sys::ASensorManager_getInstanceForPackage(package.as_ptr());
        if manager.is_null() {
            return None;
        }
        let sensor = ndk_sys::ASensorManager_getDefaultSensor(manager, kind);
        if sensor.is_null() {
            return None;
        }
        let looper = ndk_sys::ALooper_prepare(0);
        let queue = ndk_sys::ASensorManager_createEventQueue(
            manager,
            looper,
            0,
            None,
            std::ptr::null_mut(),
        );
        if queue.is_null() {
            return None;
        }
        let mut reading = None;
        if ndk_sys::ASensorEventQueue_enableSensor(queue, sensor) >= 0 {
            ndk_sys::ASensorEventQueue_setEventRate(queue, sensor, RATE_MICROSECONDS);
            let started = Instant::now();
            while reading.is_none() && started.elapsed() < TIMEOUT {
                ndk_sys::ALooper_pollOnce(
                    100,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
                let mut event = std::mem::zeroed::<ndk_sys::ASensorEvent>();
                if ndk_sys::ASensorEventQueue_getEvents(queue, &raw mut event, 1) == 1 {
                    let [x, y, z, ..] = event.__bindgen_anon_1.__bindgen_anon_1.data;
                    reading = Some([x, y, z]);
                }
            }
            ndk_sys::ASensorEventQueue_disableSensor(queue, sensor);
        }
        ndk_sys::ASensorManager_destroyEventQueue(manager, queue);
        reading
    }
}

fn three_axes(kind: i32) -> Option<SensorData> {
    read(kind).map(|[x, y, z]| SensorData {
        x: x.into(),
        y: y.into(),
        z: z.into(),
    })
}

pub(super) fn accelerometer() -> Option<SensorData> {
    three_axes(TYPE_ACCELEROMETER)
}

pub(super) fn gyroscope() -> Option<SensorData> {
    three_axes(TYPE_GYROSCOPE)
}

pub(super) fn magnetometer() -> Option<SensorData> {
    three_axes(TYPE_MAGNETIC_FIELD)
}

pub(super) fn barometer() -> Option<BarometerData> {
    read(TYPE_PRESSURE).map(|[pressure, _, _]| BarometerData {
        pressure: pressure.into(),
    })
}
