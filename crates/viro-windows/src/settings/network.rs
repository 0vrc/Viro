use viro_core::error::{Result, ViroError};
use viro_core::resource::{Hive, Reading, Value, guid, parse_guid};
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceIndexToLuid, ConvertInterfaceLuidToGuid, DNS_INTERFACE_SETTINGS,
    DNS_INTERFACE_SETTINGS_VERSION1, DNS_SETTING_NAMESERVER, FreeInterfaceDnsSettings,
    GetBestInterface, GetInterfaceDnsSettings, SetInterfaceDnsSettings,
};
use windows::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows::core::{GUID, HSTRING, PWSTR};

use crate::settings::registry;
use crate::{Context, check};

const MACHINE: Hive = Hive::LocalMachine;
const ADAPTERS: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
const INTERFACES: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";

/// The connection Windows would use to reach the internet. This looks up the
/// routing table and sends nothing.
pub fn active() -> Result<u128> {
    const PUBLIC_ADDRESS: u32 = u32::from_ne_bytes([1, 1, 1, 1]);
    let mut index = 0;
    // SAFETY: `index` receives the result.
    if unsafe { GetBestInterface(PUBLIC_ADDRESS, &mut index) } != 0 {
        return Err(ViroError::Unsupported {
            reason: "There is no active network connection".into(),
        });
    }
    let mut luid = NET_LUID_LH::default();
    let mut id = GUID::zeroed();
    // SAFETY: both outputs outlive the calls.
    unsafe {
        check(
            ConvertInterfaceIndexToLuid(index, &mut luid),
            "identify the network connection",
        )?;
        check(
            ConvertInterfaceLuidToGuid(&luid, &mut id),
            "identify the network connection",
        )?;
    }
    Ok(id.to_u128())
}

pub fn connection_key(id: &str) -> String {
    format!(r"{INTERFACES}\{{{id}}}")
}

/// The driver settings key of the adapter behind a connection.
pub fn adapter_key(id: u128) -> Result<String> {
    if let Some(adapters) = registry::open(MACHINE, ADAPTERS)? {
        for name in adapters.keys().context("list the network adapters")? {
            let key = format!(r"{ADAPTERS}\{name}");
            // Some subkeys are closed even to administrators. None is an adapter.
            let connection = registry::text(MACHINE, &key, "NetCfgInstanceId").unwrap_or(None);
            if connection.as_deref().and_then(parse_guid) == Some(id) {
                return Ok(key);
            }
        }
    }
    Err(ViroError::Unsupported {
        reason: "The active connection has no physical network adapter".into(),
    })
}

fn property_definition(key: &str, property: &str) -> String {
    format!(r"{key}\Ndi\Params\{property}")
}

/// The driver maker's default, stored beside the list of allowed values.
pub fn property_default(key: &str, property: &str) -> Result<Value> {
    registry::text(MACHINE, &property_definition(key, property), "default")?
        .map(|text| Value::Text(text.into()))
        .ok_or_else(unsupported_property)
}

pub fn read_property(key: &str, property: &str) -> Result<Reading> {
    if registry::open(MACHINE, &property_definition(key, property))?.is_none() {
        return Err(unsupported_property());
    }
    registry::read(MACHINE, key, property)
}

fn unsupported_property() -> ViroError {
    ViroError::Unsupported {
        reason: "The active network adapter does not offer this setting".into(),
    }
}

/// IPv4 servers, separated by commas. Empty when they come from the router.
pub fn read_dns(id: u128) -> Result<Reading> {
    let mut settings = DNS_INTERFACE_SETTINGS {
        Version: DNS_INTERFACE_SETTINGS_VERSION1,
        ..Default::default()
    };
    // SAFETY: the version tells Windows which structure this is.
    let error = unsafe { GetInterfaceDnsSettings(GUID::from_u128(id), &mut settings) };
    check(error, "read the DNS servers")?;
    let servers = if settings.NameServer.is_null() {
        String::new()
    } else {
        // SAFETY: Windows returned a terminated string that is freed below.
        unsafe { settings.NameServer.to_string() }.unwrap_or_default()
    };
    // SAFETY: filled by GetInterfaceDnsSettings and freed once.
    unsafe { FreeInterfaceDnsSettings(&mut settings) };
    let servers: Vec<&str> = servers
        .split([',', ' '])
        .filter(|server| !server.is_empty())
        .collect();
    Ok(Reading::Value(Value::Text(servers.join(",").into())))
}

pub fn write_dns(id: u128, servers: &str) -> Result<()> {
    let servers = HSTRING::from(servers);
    let settings = DNS_INTERFACE_SETTINGS {
        Version: DNS_INTERFACE_SETTINGS_VERSION1,
        Flags: u64::from(DNS_SETTING_NAMESERVER),
        NameServer: PWSTR(servers.as_ptr().cast_mut()),
        ..Default::default()
    };
    // SAFETY: Windows only reads the string, which outlives the call.
    let error: WIN32_ERROR =
        unsafe { SetInterfaceDnsSettings(GUID::from_u128(id), &raw const settings) };
    check(error, "change the DNS servers")
}

pub fn active_text() -> Result<String> {
    active().map(guid)
}
