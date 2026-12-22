//! Windows registry read helpers for Soundtoys Little Radiator.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys Little Radiator";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys Little Radiator";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys Little Radiator") },
        RegValue { name: "Version",     value: String::from("v1.8.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys Little Radiator") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys Little Radiator\\uninstall.exe\"") },
    ]
}
