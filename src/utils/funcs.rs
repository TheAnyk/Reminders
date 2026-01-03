#[macro_export]
macro_rules! show_error
{
    ($($arg:tt)*) => {
        panic!($($arg)*)
    }
}


pub fn time_to_day_unix(hour: u32, minute: u32, second: u32) -> u32 { hour*3600+minute*60+second }


pub fn convert_u8_to_weekday(day: u8) -> chrono::Weekday
{
    match chrono::Weekday::try_from(day as u8) {
        Ok(v) => v,
        Err(e) => show_error!("Error converting from char to weekday: {}", e)
    }
}