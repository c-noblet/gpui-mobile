// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `MediaPlayer`. Every Java exception comes back as the call's error.

use super::{LoopMode, PlayerState};
use crate::android::media_player::Players;

static PLAYERS: Players = Players::new();

pub(super) fn create() -> Result<u32, String> {
    PLAYERS.create()
}

/// Loads a path or an address and returns the duration when there is one.
pub(super) fn set_url(id: u32, url: &str) -> Result<Option<u64>, String> {
    let player = PLAYERS.get(id)?;
    player.load(url)?;
    Ok(Some(player.duration()?).filter(|&duration| duration > 0))
}

pub(super) fn play(id: u32) -> Result<(), String> {
    PLAYERS.get(id)?.play()
}

pub(super) fn pause(id: u32) -> Result<(), String> {
    PLAYERS.get(id)?.pause()
}

pub(super) fn stop(id: u32) -> Result<(), String> {
    PLAYERS.get(id)?.stop()
}

pub(super) fn seek(id: u32, position_ms: u64) -> Result<(), String> {
    PLAYERS.get(id)?.seek(position_ms)
}

pub(super) fn set_volume(id: u32, volume: f32) -> Result<(), String> {
    PLAYERS.get(id)?.set_volume(volume)
}

pub(super) fn set_speed(id: u32, speed: f32) -> Result<(), String> {
    PLAYERS.get(id)?.set_speed(speed)
}

pub(super) fn set_loop_mode(id: u32, mode: LoopMode) -> Result<(), String> {
    let looping = match mode {
        LoopMode::Off => false,
        LoopMode::One | LoopMode::All => true,
    };
    PLAYERS.get(id)?.set_looping(looping)
}

pub(super) fn get_position(id: u32) -> Result<u64, String> {
    PLAYERS.get(id)?.position()
}

pub(super) fn get_duration(id: u32) -> Result<u64, String> {
    PLAYERS.get(id)?.duration()
}

pub(super) fn is_playing(id: u32) -> Result<bool, String> {
    PLAYERS.get(id)?.is_playing()
}

pub(super) fn get_state(id: u32) -> Result<PlayerState, String> {
    let playing = is_playing(id)?;
    let position = get_position(id)?;
    let duration = get_duration(id)?;

    Ok(if playing {
        PlayerState::Playing
    } else if duration > 0 && position >= duration {
        PlayerState::Completed
    } else if position > 0 {
        PlayerState::Paused
    } else {
        PlayerState::Ready
    })
}

pub(super) fn dispose(id: u32) -> Result<(), String> {
    PLAYERS.dispose(id)
}
