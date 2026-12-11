//! Windows registry read helpers for Uad 1176 Classic Limiter.

pub const APP_KEY: &str = "Software\\Uad\\Uad 1176 Classic Limiter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Uad 1176 Classic Limiter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Uad 1176 Classic Limiter") },
        RegValue { name: "Version",     value: String::from("v3.0.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Uad 1176 Classic Limiter") },
        RegValue { name: "Publisher",       value: String::from("Uad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Uad 1176 Classic Limiter\\uninstall.exe\"") },
    ]
}
