//! Windows registry read helpers for Duckcapture Pro.

pub const APP_KEY: &str = "Software\\Duckcapture\\Duckcapture Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Duckcapture Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Duckcapture Pro") },
        RegValue { name: "Version",     value: String::from("v3.1.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Duckcapture Pro") },
        RegValue { name: "Publisher",       value: String::from("Duckcapture") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Duckcapture Pro\\uninstall.exe\"") },
    ]
}
