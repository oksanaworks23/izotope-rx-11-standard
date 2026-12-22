//! Windows registry read helpers for Izotope Rx 11 Standard.

pub const APP_KEY: &str = "Software\\Izotope\\Izotope Rx 11 Standard";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Izotope Rx 11 Standard";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Izotope Rx 11 Standard") },
        RegValue { name: "Version",     value: String::from("v4.4.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Izotope Rx 11 Standard") },
        RegValue { name: "Publisher",       value: String::from("Izotope") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Izotope Rx 11 Standard\\uninstall.exe\"") },
    ]
}
