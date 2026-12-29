// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `ContactsContract`. What a contact holds never reaches a log.

use super::{Contact, EmailAddress, PhoneNumber};
use crate::android::cursor::{self, Query, Row};
use crate::android::java::{self, JavaResult};
use jni::Env;
use jni::objects::{JObject, JValue};

const CONTACTS: &str = "content://com.android.contacts/contacts";
const DATA: &str = "content://com.android.contacts/data";
const PHONES: &str = "content://com.android.contacts/data/phones";
const EMAILS: &str = "content://com.android.contacts/data/emails";
const NAME_TYPE: &str = "vnd.android.cursor.item/name";
const PHONE_CLASS: &str = "android/provider/ContactsContract$CommonDataKinds$Phone";
const EMAIL_CLASS: &str = "android/provider/ContactsContract$CommonDataKinds$Email";

/// The name Android shows for a phone or email type, such as "Mobile".
fn type_label(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    kind: &str,
    code: i64,
) -> JavaResult<String> {
    let resources = env
        .call_method(
            activity,
            jni::jni_str!("getResources"),
            jni::jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )?
        .l()?;
    let other = env.new_string("other")?;
    let class = env.find_class(jni::strings::JNIString::from(kind))?;
    let code = i32::try_from(code).map_err(|_| "unknown contact data type")?;
    let label = env
        .call_static_method(
            &class,
            jni::jni_str!("getTypeLabel"),
            jni::jni_sig!(
                "(Landroid/content/res/Resources;ILjava/lang/CharSequence;)Ljava/lang/CharSequence;"
            ),
            &[
                JValue::Object(&resources),
                JValue::Int(code),
                JValue::Object(&other),
            ],
        )?
        .l()?;
    let label = crate::android::import::string_of(env, &label, jni::jni_str!("toString"))?;
    Ok(label.unwrap_or_else(|| "other".into()))
}

/// The phone numbers or emails of a contact, with their labels.
fn entries(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    uri: &str,
    kind: &str,
    contact: &str,
) -> JavaResult<Vec<(String, String)>> {
    let query = Query {
        uri,
        columns: &["data1", "data2"],
        selection: Some("contact_id = ?"),
        arguments: &[contact],
        order: None,
    };
    cursor::rows(env, activity, &query, |env, row| {
        let value = row.text(env, 0)?.unwrap_or_default();
        let code = row.number(env, 1)?;
        Ok((value, type_label(env, activity, kind, code)?))
    })
}

/// The given and family names.
fn names(env: &mut Env<'_>, activity: &JObject<'_>, contact: &str) -> JavaResult<(String, String)> {
    let query = Query {
        uri: DATA,
        columns: &["data2", "data3"],
        selection: Some("contact_id = ? AND mimetype = ?"),
        arguments: &[contact, NAME_TYPE],
        order: None,
    };
    let rows = cursor::rows(env, activity, &query, |env, row| {
        Ok((
            row.text(env, 0)?.unwrap_or_default(),
            row.text(env, 1)?.unwrap_or_default(),
        ))
    })?;
    Ok(rows.into_iter().next().unwrap_or_default())
}

fn contact(env: &mut Env<'_>, activity: &JObject<'_>, row: &Row<'_>) -> JavaResult<Contact> {
    let id = row.text(env, 0)?.unwrap_or_default();
    let display_name = row.text(env, 1)?.unwrap_or_default();
    let (given_name, family_name) = names(env, activity, &id)?;
    let phones = entries(env, activity, PHONES, PHONE_CLASS, &id)?
        .into_iter()
        .map(|(number, label)| PhoneNumber { number, label })
        .collect();
    let emails = entries(env, activity, EMAILS, EMAIL_CLASS, &id)?
        .into_iter()
        .map(|(address, label)| EmailAddress { address, label })
        .collect();
    Ok(Contact {
        id,
        display_name,
        given_name,
        family_name,
        phones,
        emails,
    })
}

fn contacts(selection: Option<&str>, arguments: &[&str]) -> Result<Vec<Contact>, String> {
    java::call(|env, activity| {
        let query = Query {
            uri: CONTACTS,
            columns: &["_id", "display_name"],
            selection,
            arguments,
            order: Some("display_name ASC"),
        };
        cursor::rows(env, activity, &query, |env, row| {
            contact(env, activity, row)
        })
    })
}

pub(super) fn get_contacts() -> Result<Vec<Contact>, String> {
    contacts(None, &[])
}

pub(super) fn search_contacts(query: &str) -> Result<Vec<Contact>, String> {
    contacts(Some("display_name LIKE ?"), &[&format!("%{query}%")])
}

pub(super) fn get_contact(id: &str) -> Result<Option<Contact>, String> {
    Ok(contacts(Some("_id = ?"), &[id])?.into_iter().next())
}
