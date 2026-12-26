//! Windows registry read helpers for Sharepoint Sync Client.

pub const APP_KEY: &str = "Software\\Sharepoint\\Sharepoint Sync Client";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sharepoint Sync Client";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sharepoint Sync Client") },
        RegValue { name: "Version",     value: String::from("v1.8.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sharepoint Sync Client") },
        RegValue { name: "Publisher",       value: String::from("Sharepoint") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sharepoint Sync Client\\uninstall.exe\"") },
    ]
}
