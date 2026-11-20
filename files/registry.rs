//! Windows registry read helpers for Ease Us Video Editor 2.

pub const APP_KEY: &str = "Software\\Ease\\Ease Us Video Editor 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ease Us Video Editor 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ease Us Video Editor 2") },
        RegValue { name: "Version",     value: String::from("v1.0.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ease Us Video Editor 2") },
        RegValue { name: "Publisher",       value: String::from("Ease") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ease Us Video Editor 2\\uninstall.exe\"") },
    ]
}
