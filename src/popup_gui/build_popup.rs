use slint::ComponentHandle;

use std::{sync::{Arc, RwLock}, thread};

use crate::{popup_gui::update_gui, utils::types::{MainWindow, Reminder}};

pub fn build_popup(reminders_ptr: Arc<RwLock<Vec<Reminder>>>) -> thread::JoinHandle<()>
{
    let thread_handle = thread::Builder::new().name(String::from("ui")).spawn(move || {
        let popup = MainWindow::new().unwrap();

        popup.set_pos_x(-1);
        popup.set_pos_y(-1);

        let popup_handler= popup.as_weak();
        popup.window().on_close_requested(move || {
            let _ = popup_handler.upgrade_in_event_loop(|handler| {
                if handler.get_pos_x() != -1 && handler.get_pos_y() != -1
                {
                    return;
                }

                let size = handler.window().position();
                handler.set_pos_x(size.x);
                handler.set_pos_y(size.y);
            });
            slint::CloseRequestResponse::HideWindow
        });

        let popup_handler= popup.as_weak();
        thread::Builder::new().name(String::from("ui_updater")).spawn(move || {
            update_gui(reminders_ptr, popup_handler);
        }).unwrap();

        match slint::run_event_loop_until_quit()
        {
            Ok(_) => (),
            Err(e) => crate::show_error!("Popup window failed to initialize: {}", e)
        };
    }).unwrap();
    thread_handle
}