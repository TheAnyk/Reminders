#[derive(Default)]
pub struct Reminder {
    pub name: String,
    pub desc: String,
    pub enabled: bool,
    pub time: Time,
    pub active: bool,
}

#[derive(Default)]
pub struct Time {
    pub start_type: u8,

    pub weekday: u8,

    pub start_time: u64,

    pub repeat: u32,
}

slint::slint! {
    export { MainWindow } from "src/popup_gui/msgbox.slint";
}