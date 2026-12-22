//! Windows registry read helpers for Unsloth.

pub const APP_KEY: &str = "Software\\Unsloth\\Unsloth";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unsloth";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unsloth") },
        RegValue { name: "Version",     value: String::from("v4.0.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unsloth") },
        RegValue { name: "Publisher",       value: String::from("Unsloth") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unsloth\\uninstall.exe\"") },
    ]
}
