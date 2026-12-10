//! Windows registry read helpers for Grafana.

pub const APP_KEY: &str = "Software\\Grafana\\Grafana";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Grafana";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Grafana") },
        RegValue { name: "Version",     value: String::from("v3.2.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Grafana") },
        RegValue { name: "Publisher",       value: String::from("Grafana") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Grafana\\uninstall.exe\"") },
    ]
}
