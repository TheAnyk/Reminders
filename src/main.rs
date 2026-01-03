mod utils;
mod popup_gui;
mod file_manager;
mod time_manager;

/* TODO:
 - scheduler
 - popup gui
*/

use std::sync::{Arc, RwLock};

use crate::{file_manager::load_from_file, popup_gui::build_popup};

fn main()
{
    let reminders_ptr = Arc::new(RwLock::new(load_from_file()));

    let popup_thread_handle = build_popup(Arc::clone(&reminders_ptr));
    let _ = popup_thread_handle.join();
}