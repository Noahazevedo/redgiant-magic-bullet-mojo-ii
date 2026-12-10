//! Windows registry read helpers for Redgiant Magic Bullet Mojo Ii.

pub const APP_KEY: &str = "Software\\Redgiant\\Redgiant Magic Bullet Mojo Ii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Redgiant Magic Bullet Mojo Ii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Redgiant Magic Bullet Mojo Ii") },
        RegValue { name: "Version",     value: String::from("v3.2.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Redgiant Magic Bullet Mojo Ii") },
        RegValue { name: "Publisher",       value: String::from("Redgiant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Redgiant Magic Bullet Mojo Ii\\uninstall.exe\"") },
    ]
}
