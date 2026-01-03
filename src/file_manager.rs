// File structure
// name,desc,{bytes}; (, will be utf-8 invalid byte)
// 11 bytes (88 bits):
// 0-17b: repeat
// 17-18b: enabled
// 18-20b: start_type
// 20-24b: (padding)
// 24-(48||88)b: start_time

use std::{fs::File, io::Read, path::PathBuf};

use crate::utils::{types::Reminder, consts};

pub fn load_from_file() -> Vec<Reminder> {

    let path = PathBuf::from_iter([dirs::data_dir().unwrap(), PathBuf::from_iter(["anyksoftware", "reminders", "reminders.store"])]);
    let mut reminders_file = match File::open(path)
    {
        Ok(v) => v,
        Err(e) => crate::show_error!("Loading reminders.store file failed: {}", e),
    };

    let mut reminders: Vec<Reminder> = vec![];

    let mut buffer: [u8; 1] = [0; 1];

    let mut current_bytes: Vec<u8> = vec![];

    let mut current_reminder = Reminder::default();
    let mut stage: u8 = 0; // 0 - name; 1 - desc; 2+n - bytes (n>=0 byte)

    let mut num_bytes_start_time: u8 = 3;
    loop
    {
        match reminders_file.read(&mut buffer)
        {
            Ok(n) => {
                if n == 0
                {
                    break;
                }
            },
            Err(e) => crate::show_error!("Reading reminders.store file failed: {}", e),
        };

        if buffer[0] == consts::FILE_REMI_FEAT_SEP_BYTE
        {
            match stage
            {
                0 => {current_reminder.name = String::from_utf8_lossy(&current_bytes).to_string();},
                1 => {current_reminder.desc = String::from_utf8_lossy(&current_bytes).to_string();},
                _ => unreachable!(),
            };

            stage += 1;
            current_bytes.clear();

            continue;
        }

        if stage <= 1
        {
            current_bytes.push(buffer[0]);
            continue;
        }

        match stage
        {
            2 => {
                current_reminder.time.repeat = current_reminder.time.repeat | ((buffer[0] as u32) << 8+1); // _*8  _*7 $1  $*7 _*1  _*8
            },
            3 => {
                current_reminder.time.repeat = current_reminder.time.repeat | ((buffer[0] as u32) << 1); // _*8  _*8  _*7 $1  $*7 _*1
            }
            4 => {
                current_reminder.time.repeat = current_reminder.time.repeat | ((buffer[0] as u32) >> 7); // _*8  _*8  _*8  _*7 $*1
                current_reminder.enabled = ((buffer[0] >> 6) & 1u8) == 1;
                current_reminder.time.start_type = (buffer[0] >> 4) & 3u8;
                if current_reminder.time.start_type == 1 // date
                {
                    num_bytes_start_time = 8;
                }
                else
                {
                    num_bytes_start_time = 3;    
                }
            }
            n => {
                current_reminder.time.start_time = (!(0xFFu64 << (num_bytes_start_time-1-(n-5))*8) & current_reminder.time.start_time) | ((buffer[0] as u64) << (num_bytes_start_time-1-(n-5))*8);

                if n-5 == num_bytes_start_time-1
                {
                    reminders.push(current_reminder);
                    current_reminder = Reminder::default();
                    stage = 0;
                    continue;
                }
            }
        }

        stage += 1;
    }    
    
    reminders
}