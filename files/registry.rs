//! Windows registry read helpers for Monodraw Pro.

pub const APP_KEY: &str = "Software\\Monodraw\\Monodraw Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Monodraw Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Monodraw Pro") },
        RegValue { name: "Version",     value: String::from("v4.9.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Monodraw Pro") },
        RegValue { name: "Publisher",       value: String::from("Monodraw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Monodraw Pro\\uninstall.exe\"") },
    ]
}
