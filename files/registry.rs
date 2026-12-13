//! Windows registry read helpers for Vdmx.

pub const APP_KEY: &str = "Software\\Vdmx\\Vdmx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vdmx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vdmx") },
        RegValue { name: "Version",     value: String::from("v3.0.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vdmx") },
        RegValue { name: "Publisher",       value: String::from("Vdmx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vdmx\\uninstall.exe\"") },
    ]
}
