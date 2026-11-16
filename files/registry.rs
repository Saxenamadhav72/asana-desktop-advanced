//! Windows registry read helpers for Asana Desktop Advanced.

pub const APP_KEY: &str = "Software\\Asana\\Asana Desktop Advanced";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Asana Desktop Advanced";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Asana Desktop Advanced") },
        RegValue { name: "Version",     value: String::from("v2.7.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Asana Desktop Advanced") },
        RegValue { name: "Publisher",       value: String::from("Asana") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Asana Desktop Advanced\\uninstall.exe\"") },
    ]
}
