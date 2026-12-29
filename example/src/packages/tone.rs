//! A two second beep, so that sound needs no file and no network.

use gpui_pocket::packages::path_provider;

const RATE: u32 = 8_000;
const BYTES_PER_SECOND: u32 = 16_000;
/// Two seconds of 16-bit mono.
const DATA_LENGTH: u32 = 32_000;
/// Length of the whole file without its first eight bytes.
const RIFF_LENGTH: u32 = 36 + DATA_LENGTH;
/// Samples per half period of a 400 Hz square wave.
const HALF_PERIOD: u32 = 10;

/// Writes the WAV file and returns its path.
pub(super) fn path() -> Result<String, String> {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&RIFF_LENGTH.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    // Header length, PCM, one channel, rate, bytes per second, frame size, bits.
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&BYTES_PER_SECOND.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&DATA_LENGTH.to_le_bytes());
    for sample in 0..DATA_LENGTH / 2 {
        let high = (sample / HALF_PERIOD).is_multiple_of(2);
        let level: i16 = if high { 4_000 } else { -4_000 };
        wav.extend_from_slice(&level.to_le_bytes());
    }

    let directory = path_provider::temporary_directory()?;
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let file = directory.join("tone.wav");
    std::fs::write(&file, wav).map_err(|error| error.to_string())?;
    Ok(file.to_string_lossy().into_owned())
}
