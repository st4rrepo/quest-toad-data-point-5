//! Windows registry read helpers for Quest Toad Data Point 5.

pub const APP_KEY: &str = "Software\\Quest\\Quest Toad Data Point 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quest Toad Data Point 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quest Toad Data Point 5") },
        RegValue { name: "Version",     value: String::from("v3.0.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quest Toad Data Point 5") },
        RegValue { name: "Publisher",       value: String::from("Quest") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quest Toad Data Point 5\\uninstall.exe\"") },
    ]
}
