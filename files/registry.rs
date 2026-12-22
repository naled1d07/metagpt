//! Windows registry read helpers for Metagpt.

pub const APP_KEY: &str = "Software\\Metagpt\\Metagpt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Metagpt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Metagpt") },
        RegValue { name: "Version",     value: String::from("v2.3.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Metagpt") },
        RegValue { name: "Publisher",       value: String::from("Metagpt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Metagpt\\uninstall.exe\"") },
    ]
}
