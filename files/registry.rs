//! Windows registry read helpers for Vizrt Viz Engine.

pub const APP_KEY: &str = "Software\\Vizrt\\Vizrt Viz Engine";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vizrt Viz Engine";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vizrt Viz Engine") },
        RegValue { name: "Version",     value: String::from("v1.4.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vizrt Viz Engine") },
        RegValue { name: "Publisher",       value: String::from("Vizrt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vizrt Viz Engine\\uninstall.exe\"") },
    ]
}
