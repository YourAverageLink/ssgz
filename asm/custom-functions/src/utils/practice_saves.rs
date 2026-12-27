use crate::game::file_io::{self, DVDFileHandle};
use crate::game::file_manager::{self, get_saved_save_files, get_skip_dat, initialize_write_save};
use crate::game::reloader::{self, soft_reset};
use crate::game::save_file::{SavedSaveFiles, SkipData};
use crate::system::printf;
use alloc::vec;
use core::ffi::{c_char, c_void};
use core::mem::size_of;
// #[repr(C)]
// pub struct DVD_Command {
// pub vtable:           u32,
// pub next:             *mut c_void, // actually dvd_command*
// pub status:           u8,
// pub mount_direction:  u8,
// pub compression_type: u8,
// }
//
// #[repr(C)]
// pub struct DVD_ToMainRam_Normal {
// pub base_command:       DVD_Command,
// to main ram base members
// pub data_ptr:           *mut c_void,
// pub amount_read:        i32,
// pub file_size:          u32,
// pub heap:               *mut Heap,
// own members
// pub compression_type_2: u8,
// pub entry_num:          i32,
// }
//
// #[repr(C)]
// pub struct Loader {
// pub vtable:  u32,
// pub size:    u32,
// pub command: *mut DVD_ToMainRam_Normal,
// pub heap:    *mut Heap,
// pub buffer:  *mut c_void,
// }
//
// impl DVD_ToMainRam_Normal {
// fn get_base_ptr(&mut self) -> *mut DVD_Command {
// (&mut self.base_command) as *mut DVD_Command
// }
// }

#[no_mangle]
pub fn load_practice_save(category: usize, save: i32) {
    let sav_path = format!("/saves/{category}/saves.sav\0");
    // let skip_path = format!("{dir}/skip.dat\0");
    if let Some(file) = DVDFileHandle::open(&sav_path) {
        let save_buf = get_saved_save_files();
        file.read_from_array(save_buf, save, 0);
        unsafe {
            // printf("Successfully loaded wiiking2.sav!\n\0".as_ptr() as *const i8);
            let skip_buf = get_skip_dat();
            *skip_buf = (*save_buf).skipData;
        }
        initialize_write_save();
        if !reloader::is_on_title_screen() {
            file_manager::start_saved_file_maybe();
        }
    }
}

pub fn load_save_from_path(path: &str) {
    if let Some(file) = DVDFileHandle::open(path) {
        let save_buf = get_saved_save_files();
        file.read_into_ptr(save_buf, 0);
        unsafe {
            // printf("Successfully loaded wiiking2.sav!\n\0".as_ptr() as *const i8);
            let skip_buf = get_skip_dat();
            *skip_buf = (*save_buf).skipData;
        }
        initialize_write_save();
        if !reloader::is_on_title_screen() {
            file_manager::start_saved_file_maybe();
        }
    }
}
