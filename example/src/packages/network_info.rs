use gpui_pocket::packages::network_info;

use crate::calls::{Call, Outcome, Spec};

pub(crate) const SPEC: Spec = Spec::new(
    "network_info",
    "Network info",
    &[Call {
        label: "Network info",
        run: info,
    }],
);

fn info() -> Outcome {
    let network = network_info::get_network_info()?;
    Ok(format!(
        "name {:?} bssid {:?} ip {:?}",
        network.wifi_name, network.wifi_bssid, network.wifi_ip
    ))
}
