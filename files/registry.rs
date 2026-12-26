//! Windows registry read helpers for Lightstream Studio Pro.

pub const APP_KEY: &str = "Software\\Lightstream\\Lightstream Studio Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lightstream Studio Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lightstream Studio Pro") },
        RegValue { name: "Version",     value: String::from("v1.3.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lightstream Studio Pro") },
        RegValue { name: "Publisher",       value: String::from("Lightstream") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lightstream Studio Pro\\uninstall.exe\"") },
    ]
}
