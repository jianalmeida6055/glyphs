//! Windows registry read helpers for Glyphs.

pub const APP_KEY: &str = "Software\\Glyphs\\Glyphs";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Glyphs";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Glyphs") },
        RegValue { name: "Version",     value: String::from("v3.4.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Glyphs") },
        RegValue { name: "Publisher",       value: String::from("Glyphs") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Glyphs\\uninstall.exe\"") },
    ]
}
