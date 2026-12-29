use std::time::{SystemTime, UNIX_EPOCH};

use gpui_pocket::packages::calendar::{self, Calendar, CalendarEvent};

use super::device_info::emulator_only;
use super::state::Held;
use crate::calls::{Call, Outcome, Spec, show};

const HOUR_MS: i64 = 3_600_000;
const WEEK_MS: i64 = 7 * 24 * HOUR_MS;
const TITLE: &str = "gpui-pocket example event";

static CREATED: Held<String> = Held::new();

pub(crate) const SPEC: Spec = Spec::new(
    "calendar",
    "Calendar",
    &[
        Call {
            label: "Calendars",
            run: || {
                emulator_only()?;
                let names = calendar::get_calendars()?
                    .into_iter()
                    .map(|calendar| calendar.name);
                Ok(names.collect::<Vec<_>>().join(", "))
            },
        },
        Call {
            label: "Events",
            run: events,
        },
        Call {
            label: "Create event",
            run: create,
        },
        Call {
            label: "Delete event",
            run: || {
                emulator_only()?;
                CREATED.with(|id| show(calendar::delete_event(id)))
            },
        },
    ],
);

fn writable() -> Result<Calendar, String> {
    let calendars = calendar::get_calendars()?;
    calendars
        .into_iter()
        .find(|calendar| !calendar.is_read_only)
        .ok_or_else(|| "no writable calendar".into())
}

fn now_ms() -> Result<i64, String> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let since = since.map_err(|error| error.to_string())?;
    i64::try_from(since.as_millis()).map_err(|error| error.to_string())
}

fn events() -> Outcome {
    emulator_only()?;
    let now = now_ms()?;
    let events = calendar::get_events(
        &writable()?.id,
        now.saturating_sub(WEEK_MS),
        now.saturating_add(WEEK_MS),
    )?;
    let titles: Vec<&str> = events.iter().map(|event| event.title.as_str()).collect();
    Ok(format!("{} events: {}", events.len(), titles.join(", ")))
}

fn create() -> Outcome {
    emulator_only()?;
    let start_ms = now_ms()?.saturating_add(HOUR_MS);
    let id = calendar::create_event(&CalendarEvent {
        id: String::new(),
        title: TITLE.into(),
        description: "made up".into(),
        location: "nowhere".into(),
        start_ms,
        end_ms: start_ms.saturating_add(HOUR_MS),
        all_day: false,
        calendar_id: writable()?.id,
    })?;
    *CREATED.lock() = Some(id.clone());
    Ok(id)
}
