use gpui_pocket::packages::sensors;

use crate::calls::{Call, Spec};

pub(crate) const SPEC: Spec = Spec::new(
    "sensors",
    "Sensors",
    &[
        Call {
            label: "Available sensors",
            run: || {
                let available = sensors::available_sensors();
                Ok(format!(
                    "accelerometer {} gyroscope {} magnetometer {} barometer {}",
                    available.accelerometer,
                    available.gyroscope,
                    available.magnetometer,
                    available.barometer
                ))
            },
        },
        Call {
            label: "Accelerometer",
            run: || Ok(xyz(sensors::accelerometer())),
        },
        Call {
            label: "Gyroscope",
            run: || Ok(xyz(sensors::gyroscope())),
        },
        Call {
            label: "Magnetometer",
            run: || Ok(xyz(sensors::magnetometer())),
        },
        Call {
            label: "Barometer",
            run: || {
                let data = sensors::barometer().map(|data| data.pressure);
                Ok(format!("{data:?}"))
            },
        },
    ],
);

fn xyz(data: Option<sensors::SensorData>) -> String {
    match data {
        Some(data) => format!("x {} y {} z {}", data.x, data.y, data.z),
        None => "None".into(),
    }
}
