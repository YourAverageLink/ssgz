use core::ffi::c_char;

use crate::game::file_io::DVDFileHandle;
use crate::system::button::*;
use crate::utils::menu::SimpleMenu;
use crate::utils::practice_saves::load_practice_save;
use alloc::vec;
use alloc::vec::Vec;

use super::main_menu;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PracticeSavesMenuState {
    Off,
    Main,
    Category,
}

pub struct PracticeSavesMenu {
    state:       PracticeSavesMenuState,
    cursor:      u32,
    save_cursor: u32,
    categories:  Vec<SpeedrunCategory>,
}

#[no_mangle]
#[link_section = "data"]
static mut PRACTICE_SAVES_MENU: PracticeSavesMenu = PracticeSavesMenu {
    state:       PracticeSavesMenuState::Off,
    cursor:      0,
    save_cursor: 0,
    categories: Vec::new(),
};

struct SpeedrunCategory {
    pub desc: CategoryDescription,
    pub saves: Vec<SaveDescription>,
}

// for bookkeeping in-game
#[repr(C)]
pub struct CategoryDescription {
    pub name: [c_char; 39],
    pub description: [c_char; 72],
    pub saves_count: u8,
}

#[repr(C)]
pub struct SaveDescription {
    pub name: [c_char; 40],
    pub description: [c_char; 72],
}

impl CategoryDescription {
    pub fn get_name(&self) -> &str {
        unsafe {
            core::ffi::CStr::from_ptr(self.name.as_ptr())
                .to_str()
                .unwrap_or("")
        }
    }

    pub fn get_description(&self) -> &str {
        unsafe {
            core::ffi::CStr::from_ptr(self.description.as_ptr())
                .to_str()
                .unwrap_or("")
        }
    }
}

impl SaveDescription {
    pub fn get_name(&self) -> &str {
        unsafe {
            core::ffi::CStr::from_ptr(self.name.as_ptr())
                .to_str()
                .unwrap_or("")
        }
    }

    pub fn get_description(&self) -> &str {
        unsafe {
            core::ffi::CStr::from_ptr(self.description.as_ptr())
                .to_str()
                .unwrap_or("")
        }
    }
}

impl super::Menu for PracticeSavesMenu {
    fn enable() {
        let ps_menu = unsafe { &mut PRACTICE_SAVES_MENU };
        ps_menu.state = PracticeSavesMenuState::Main;
    }

    fn disable() {
        let ps_menu = unsafe { &mut PRACTICE_SAVES_MENU };
        ps_menu.state = PracticeSavesMenuState::Off;
    }
    fn input() {
        let ps_menu = unsafe { &mut PRACTICE_SAVES_MENU };

        const SAVE_FILE: u32 = 0;
        const LOAD_FILE: u32 = 1;
        const LOAD_FILE_DIRECT: u32 = 2;
        const GIVE_ITEM: u32 = 3;
        const KILL_LINK: u32 = 4;
        const PRAC_SAVE: u32 = 5;

        match ps_menu.state {
            PracticeSavesMenuState::Off => {},
            PracticeSavesMenuState::Main => {
                if is_pressed(B) {
                    ps_menu.state = PracticeSavesMenuState::Off;
                } else if is_pressed(A) {
                    ps_menu.state = PracticeSavesMenuState::Category;
                    let category = &ps_menu.categories[ps_menu.cursor as usize];
                    if ps_menu.save_cursor >= category.desc.saves_count as u32 {
                        ps_menu.save_cursor = 0;
                    }
                }
            },
            PracticeSavesMenuState::Category => {
                if is_pressed(B) {
                    ps_menu.state = PracticeSavesMenuState::Main;
                } else if is_pressed(A) {
                    load_practice_save(ps_menu.cursor as usize, ps_menu.save_cursor as i32);
                    ps_menu.state = PracticeSavesMenuState::Off;
                    main_menu::MainMenu::disable();
                }
            },
        }
    }
    fn display() {
        let ps_menu = unsafe { &mut PRACTICE_SAVES_MENU };

        match ps_menu.state {
            PracticeSavesMenuState::Off => {},
            PracticeSavesMenuState::Main => {
                let menu = crate::reset_menu();
                menu.set_heading("Choose a Category");
                for category in &ps_menu.categories {
                    menu.add_entry(category.desc.get_name(), category.desc.get_description());
                }

                menu.set_cursor(ps_menu.cursor);
                menu.draw();
                ps_menu.cursor = menu.move_cursor();
            },
            PracticeSavesMenuState::Category => {
                let category = &ps_menu.categories[ps_menu.cursor as usize];
                let menu = crate::reset_menu();
                menu.set_heading("Choose a Practice Save");
                for (idx, save) in category.saves.iter().enumerate() {
                    let name = save.get_name();
                    let desc = save.get_description();
                    menu.add_entry_fmt(format_args!("{}: {}", idx, name), desc);
                }
                menu.set_cursor(ps_menu.save_cursor);
                menu.draw();
                ps_menu.save_cursor = menu.move_cursor();
            },
        }
    }

    fn is_active() -> bool {
        let ps_menu = unsafe { &mut PRACTICE_SAVES_MENU };
        ps_menu.state != PracticeSavesMenuState::Off
    }
}

pub fn initialize_practice_saves() {
    if let Some(header_file) = DVDFileHandle::open("/saves/categories.bin\0") {
        // read the number of categories
        let category_count: usize = header_file.read(0);
        header_file.read_iter::<CategoryDescription>(4, category_count).enumerate().for_each(|(idx, c)| {
            let num_saves = c.saves_count as usize;
            if let Some(cat_header) = DVDFileHandle::open(&format!("/saves/{idx}/header.bin\0")) {
                unsafe {
                    PRACTICE_SAVES_MENU.categories.push(SpeedrunCategory {
                        desc: c,
                        saves: cat_header.read_iter(0, num_saves).collect(),
                    });
                }
            }
        });
    }
}