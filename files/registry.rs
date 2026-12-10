//! Windows registry read helpers for Vilabs Ravenscroft 275.

pub const APP_KEY: &str = "Software\\Vilabs\\Vilabs Ravenscroft 275";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vilabs Ravenscroft 275";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vilabs Ravenscroft 275") },
        RegValue { name: "Version",     value: String::from("v3.6.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vilabs Ravenscroft 275") },
        RegValue { name: "Publisher",       value: String::from("Vilabs") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vilabs Ravenscroft 275\\uninstall.exe\"") },
    ]
}
