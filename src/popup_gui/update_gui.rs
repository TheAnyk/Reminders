use slint::ComponentHandle;

use std::{thread::sleep, time::Duration};

use crate::{time_manager::get_next_unix_diff};

pub fn update_gui(
    reminders_ptr: std::sync::Arc<std::sync::RwLock<Vec<crate::utils::types::Reminder>>>,
    popup_handler: slint::Weak<crate::utils::types::MainWindow>,
)
{
    loop
    {
        let (next_reminder_time, next_reminders_keys) = get_next_unix_diff(&reminders_ptr);

        sleep(Duration::from_secs(next_reminder_time.into()));

        let reminders = reminders_ptr.read().unwrap();

        let reminder_infos: Vec<(String, String)> = next_reminders_keys.iter().map(|i| 
            {
                match reminders.get(*i)
                {
                    Some(r) => (r.name.clone(), r.desc.clone()),
                    None => unreachable!(),
                }
            }
        ).collect();

        drop(reminders);

        let mut names = reminder_infos[0].0.clone();
        let mut descs = reminder_infos[0].1.clone();

        for (name, desc) in &reminder_infos[1..]
        {
            names += &(String::from(" & ") + name);
            descs += &(String::from(" & ") + desc);
        }

        let _ = popup_handler.upgrade_in_event_loop(move |handler|
            {
                handler.set_name(names.into());
                handler.set_desc(descs.into());

                if handler.get_pos_x() != -1 && handler.get_pos_y() != -1
                {
                    handler.window().set_position(slint::PhysicalPosition::new(handler.get_pos_x(), handler.get_pos_y()));
                }

                match slint::ComponentHandle::show(&handler)
                {
                    Ok(_) => (),
                    Err(e) => crate::show_error!("Popup window failed to show: {}", e)
                };
            }
        );
    }
}