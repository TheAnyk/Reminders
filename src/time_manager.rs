use std::sync::{Arc, RwLock};

use crate::utils::types::{self, Reminder};

pub fn get_next_unix_diff(reminders_ptr: &Arc<RwLock<Vec<Reminder>>>) -> (u32, Vec<usize>) {
    let now = chrono::Local::now();

    let reminders = reminders_ptr.read().unwrap();

    let unix_diffs: Vec<u32> = reminders.iter().map(|r| count_unix_diff(now, &r.time)).collect();
    let next_unix_diff = match unix_diffs.iter().min() {
        Some(v) => v,
        None => crate::show_error!("Reminder list is empty"),
    };

    return (
        *next_unix_diff,
        (0..reminders.len()).filter(|i| unix_diffs[*i] == *next_unix_diff).collect()
    );
}

fn count_unix_diff(now: chrono::DateTime<chrono::Local>, time: &types::Time) -> u32 {
    let now_unix = now.timestamp() as u64;

    match (
        time.start_type, // Day type
        
    ) {
        (day_type, ) if day_type == 0 /* run */ => {
            time.repeat - (now_unix - crate::utils::consts::RUN_DATETIME.timestamp() as u64) as u32 % time.repeat
        },
        _ => unreachable!(),
    }
}

//             if time.day == "*" || time.day.contains(now.weekday().num_days_from_monday().to_string().as_str()) {
//                 let move_to_next_day: bool = time.start < now_formatted && now_formatted + time.repeat > consts::FULL_DAY_S;
                
//                 if move_to_next_day {
//                     next_unix = (consts::FULL_DAY_S - now_formatted + time.start) as u64;

//                     if time.day.contains(now.weekday().num_days_from_monday().to_string().as_str()) {
//                         let days: Vec<u8> = sort_vec(&time.day.chars().map(|x: char| x as u8).collect());

//                         if days.len() == 1 {
//                             next_unix += consts::FULL_DAY_S as u64 * 6
//                         }
//                         else {
//                             let current_weekday: u8 = now.weekday() as u8;
                            
//                             match days.iter().find(|&&x| x == current_weekday) {
//                                 Some(v) => {
//                                     next_unix +=
//                                         consts::FULL_DAY_S as u64 *
//                                         convert_u8_to_weekday(days[(v+1) as usize % days.len()]).days_since(convert_u8_to_weekday(current_weekday)) as u64
//                                 },
//                                 None => unreachable!(),
//                             };
//                         }
//                     }
//                 }
//                 else {
//                     if time.start > now_formatted {
//                         next_unix = time.start as u64;
//                     }
//                     else {
//                         next_unix = ((now_formatted - time.start) % time.repeat) as u64;
//                     }
//                 }
//             }
//         },
//         other => {
//             show_error!("Unrecognized day type \"{}\"", other)
//         },
//     };
//     next_unix
// }