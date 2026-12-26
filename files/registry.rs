//! Windows registry read helpers for Foxit Pdf Editor Pro 2026.

pub const APP_KEY: &str = "Software\\Foxit\\Foxit Pdf Editor Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foxit Pdf Editor Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foxit Pdf Editor Pro 2026") },
        RegValue { name: "Version",     value: String::from("v3.9.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foxit Pdf Editor Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Foxit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foxit Pdf Editor Pro 2026\\uninstall.exe\"") },
    ]
}
