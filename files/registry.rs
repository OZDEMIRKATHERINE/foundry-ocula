//! Windows registry read helpers for Foundry Ocula.

pub const APP_KEY: &str = "Software\\Foundry\\Foundry Ocula";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foundry Ocula";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foundry Ocula") },
        RegValue { name: "Version",     value: String::from("v1.5.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foundry Ocula") },
        RegValue { name: "Publisher",       value: String::from("Foundry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foundry Ocula\\uninstall.exe\"") },
    ]
}
