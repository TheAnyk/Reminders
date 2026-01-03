pub const FULL_DAY_S: u32 = 3600*24;

lazy_static::lazy_static! {
    pub static ref RUN_DATETIME: chrono::DateTime<chrono::Local> = chrono::Local::now();
}

pub const FILE_REMI_FEAT_SEP_BYTE: u8 = 0xF8;
// pub const FILE_REMI_START_BYTE: u8 = 0xF9;