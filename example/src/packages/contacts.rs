use gpui_pocket::packages::contacts::{self, Contact};

use super::device_info::emulator_only;
use crate::calls::{Call, Outcome, Spec};

pub(crate) const SPEC: Spec = Spec::new(
    "contacts",
    "Contacts",
    &[
        Call {
            label: "All contacts",
            run: || {
                emulator_only()?;
                Ok(names(&contacts::get_contacts()?))
            },
        },
        Call {
            label: "Search Ada",
            run: || {
                emulator_only()?;
                Ok(names(&contacts::search_contacts("Ada")?))
            },
        },
        Call {
            label: "First contact",
            run: first,
        },
    ],
);

fn names(contacts: &[Contact]) -> String {
    let names: Vec<&str> = contacts
        .iter()
        .map(|contact| contact.display_name.as_str())
        .collect();
    format!("{} contacts: {}", contacts.len(), names.join(", "))
}

fn first() -> Outcome {
    emulator_only()?;
    let all = contacts::get_contacts()?;
    let first = all.first().ok_or("no contact")?;
    let contact = contacts::get_contact(&first.id)?.ok_or("contact not found")?;
    let phones = contact.phones.iter().map(|phone| phone.number.as_str());
    let emails = contact.emails.iter().map(|email| email.address.as_str());
    Ok(format!(
        "{} phones [{}] emails [{}]",
        contact.display_name,
        phones.collect::<Vec<_>>().join(", "),
        emails.collect::<Vec<_>>().join(", ")
    ))
}
