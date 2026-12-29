// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `CalendarContract`. Event content never reaches a log.

use super::{Calendar, CalendarEvent};
use crate::android::cursor::{self, Query, parse_uri};
use crate::android::java::{self, JavaResult};
use jni::Env;
use jni::objects::{JObject, JValue};

const CALENDARS: &str = "content://com.android.calendar/calendars";
const EVENTS: &str = "content://com.android.calendar/events";
/// `CalendarContract.Calendars.CAL_ACCESS_CONTRIBUTOR`.
const CONTRIBUTOR: i64 = 500;

pub(super) fn get_calendars() -> Result<Vec<Calendar>, String> {
    java::call(|env, activity| {
        let query = Query {
            uri: CALENDARS,
            columns: &[
                "_id",
                "calendar_displayName",
                "calendar_access_level",
                "calendar_color",
            ],
            selection: None,
            arguments: &[],
            order: None,
        };
        cursor::rows(env, activity, &query, |env, row| {
            Ok(Calendar {
                id: row.text(env, 0)?.unwrap_or_default(),
                name: row.text(env, 1)?.unwrap_or_default(),
                is_read_only: row.number(env, 2)? < CONTRIBUTOR,
                color: argb(row.number(env, 3)?),
            })
        })
    })
}

/// A Java `int` color as its bits.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "keeps the 32 bits"
)]
fn argb(color: i64) -> u32 {
    color as u32
}

pub(super) fn get_events(
    calendar_id: &str,
    start_ms: i64,
    end_ms: i64,
) -> Result<Vec<CalendarEvent>, String> {
    let (start, end) = (start_ms.to_string(), end_ms.to_string());
    java::call(|env, activity| {
        let query = Query {
            uri: EVENTS,
            columns: &[
                "_id",
                "title",
                "description",
                "eventLocation",
                "dtstart",
                "dtend",
                "allDay",
                "calendar_id",
            ],
            selection: Some("calendar_id = ? AND dtstart >= ? AND dtstart <= ?"),
            arguments: &[calendar_id, &start, &end],
            order: Some("dtstart ASC"),
        };
        cursor::rows(env, activity, &query, |env, row| {
            Ok(CalendarEvent {
                id: row.text(env, 0)?.unwrap_or_default(),
                title: row.text(env, 1)?.unwrap_or_default(),
                description: row.text(env, 2)?.unwrap_or_default(),
                location: row.text(env, 3)?.unwrap_or_default(),
                start_ms: row.number(env, 4)?,
                end_ms: row.number(env, 5)?,
                all_day: row.number(env, 6)? != 0,
                calendar_id: row.text(env, 7)?.unwrap_or_default(),
            })
        })
    })
}

fn row_id(id: &str) -> Result<i64, String> {
    id.parse().map_err(|_| "not an id of this device".into())
}

fn put_text(env: &mut Env<'_>, values: &JObject<'_>, key: &str, value: &str) -> JavaResult<()> {
    let key = env.new_string(key)?;
    let value = env.new_string(value)?;
    env.call_method(
        values,
        jni::jni_str!("put"),
        jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
        &[JValue::Object(&key), JValue::Object(&value)],
    )?;
    Ok(())
}

fn put_long(env: &mut Env<'_>, values: &JObject<'_>, key: &str, value: i64) -> JavaResult<()> {
    let key = env.new_string(key)?;
    let value = env.new_object(
        jni::jni_str!("java/lang/Long"),
        jni::jni_sig!("(J)V"),
        &[JValue::Long(value)],
    )?;
    env.call_method(
        values,
        jni::jni_str!("put"),
        jni::jni_sig!("(Ljava/lang/String;Ljava/lang/Long;)V"),
        &[JValue::Object(&key), JValue::Object(&value)],
    )?;
    Ok(())
}

fn time_zone(env: &mut Env<'_>) -> JavaResult<String> {
    let zone = env
        .call_static_method(
            jni::jni_str!("java/util/TimeZone"),
            jni::jni_str!("getDefault"),
            jni::jni_sig!("()Ljava/util/TimeZone;"),
            &[],
        )?
        .l()?;
    let id = crate::android::import::string_of(env, &zone, jni::jni_str!("getID"))?;
    Ok(id.ok_or("the device has no time zone")?)
}

pub(super) fn create_event(event: &CalendarEvent) -> Result<String, String> {
    let calendar_id = row_id(&event.calendar_id)?;
    java::call(|env, activity| {
        let values = env.new_object(
            jni::jni_str!("android/content/ContentValues"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        put_long(env, &values, "calendar_id", calendar_id)?;
        put_text(env, &values, "title", &event.title)?;
        put_text(env, &values, "description", &event.description)?;
        put_text(env, &values, "eventLocation", &event.location)?;
        put_long(env, &values, "dtstart", event.start_ms)?;
        put_long(env, &values, "dtend", event.end_ms)?;
        put_long(env, &values, "allDay", i64::from(event.all_day))?;
        let zone = time_zone(env)?;
        put_text(env, &values, "eventTimezone", &zone)?;

        let resolver = cursor::resolver(env, activity)?;
        let events = parse_uri(env, EVENTS)?;
        let uri = env
            .call_method(
                &resolver,
                jni::jni_str!("insert"),
                jni::jni_sig!(
                    "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;"
                ),
                &[JValue::Object(&events), JValue::Object(&values)],
            )?
            .l()?;
        if uri.is_null() {
            return Err("Failed to create event".into());
        }
        let id = crate::android::import::string_of(env, &uri, jni::jni_str!("getLastPathSegment"))?;
        Ok(id.ok_or("Failed to create event: no id returned")?)
    })
}

pub(super) fn delete_event(event_id: &str) -> Result<bool, String> {
    let uri = format!("{EVENTS}/{}", row_id(event_id)?);
    java::call(|env, activity| {
        let resolver = cursor::resolver(env, activity)?;
        let uri = parse_uri(env, &uri)?;
        let none = JObject::null();
        let rows = env
            .call_method(
                &resolver,
                jni::jni_str!("delete"),
                jni::jni_sig!("(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I"),
                &[
                    JValue::Object(&uri),
                    JValue::Object(&none),
                    JValue::Object(&none),
                ],
            )?
            .i()?;
        Ok(rows > 0)
    })
}
