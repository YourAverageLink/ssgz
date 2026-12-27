// (from save_file.rs)
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(unused)]
#![allow(clippy::upper_case_acronyms)]

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Vec3f {
    x: f32,
    y: f32,
    z: f32,
}

use core::ffi::{c_char, c_int, c_short, c_uchar, c_uint, c_ushort};
use core::mem::size_of;
use std::{
    fs::{self, create_dir_all},
    path::{Path, PathBuf},
};

use anyhow::{Context, bail};
use serde::Deserialize;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SaveFile {
    pub field_0x0: [u8; 8usize],
    pub savedTimeHi: c_int,
    pub savedTimeLo: c_int,
    pub pos_t1: Vec3f,
    pub pos_t2: Vec3f,
    pub pos_t3: Vec3f,
    pub beaconPositions: [[Vec3f; 5usize]; 32usize],
    pub beedleShopPathSegment: c_int,
    pub beedleShopPathSegFrac: f32,
    pub field_0x7bc: [u8; 4usize],
    pub pouch_items: [c_int; 8usize],
    pub item_check_items: [c_int; 60usize],
    pub file_area_index: c_int,
    pub file_hero_name: [c_ushort; 8usize],
    pub storyFlags: [c_ushort; 128usize],
    pub item_flags: [c_ushort; 64usize],
    pub dungeon_flags: [[c_ushort; 22usize]; 8usize],
    pub field_0xbc4: [u8; 3744usize],
    pub scene_flags: [c_ushort; 208usize],
    pub field_0x1c04: [u8; 3680usize],
    pub tboxFlags: u8,
    pub field_0x2a65: [u8; 1279usize],
    pub enemyKillCounters: [c_ushort; 100usize],
    pub field8733_0x302c: [c_ushort; 100usize],
    pub temp_flags: [c_ushort; 4usize],
    pub zone_flags: [c_ushort; 252usize],
    pub field_0x32f4: [u8; 8192usize],
    pub airPotionTimer: c_short,
    pub airPotionPlusTimer: c_short,
    pub staminaPotionTimer: c_short,
    pub staminaPotionPlusTimer: c_short,
    pub guardianPotionTimer: c_short,
    pub guardianPotionPlusTimer: c_short,
    pub field_0x5300: [u8; 2usize],
    pub health_capacity: c_ushort,
    pub unusedHeartRelated: u16,
    pub current_health: c_ushort,
    pub load_room_t1: u16,
    pub field_0x530a: [u8; 2usize],
    pub room_load_t3: c_short,
    pub angle_t1: c_short,
    pub angle_t2: c_short,
    pub angle_t3: c_short,
    pub beedleShopRotation: c_short,
    pub field_0x5316: [u8; 2usize],
    pub sceneflag_index: c_short,
    pub field_0x531a: [u8; 2usize],
    pub area_t1: [c_char; 32usize],
    pub area_t2: [c_char; 32usize],
    pub area_t3: [c_char; 32usize],
    pub placedBeaconFlags: [u8; 32usize],
    pub skykeep_puzzle: [u8; 9usize],
    pub forced_layer_t1: u8,
    pub forced_layer_t2: u8,
    pub forced_layer_t3: u8,
    pub entrance_t1: u8,
    pub entrance_t1_load_flag: u8,
    pub entrance_t2: u8,
    pub entrance_t3: u8,
    pub field_0x53ac: [u8; 1usize],
    pub new_file: u8,
    pub equipped_b_item: u8,
    pub field_0x53af: [u8; 1usize],
    pub lastUsedPouchItemSlot: u8,
    pub shield_pouch_slot: u8,
    pub selectedDowsingSlot: DowsingSlotIndex,
    pub night_t1: u8,
    pub night_t3: u8,
    pub field_0x53b5: [u8; 7usize],
    pub checksum: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SkipFlags {
    pub data: [u16; 16usize],
    pub crc: u32,
}

#[repr(C, align(32))]
#[derive(Copy, Clone)]
pub struct SkipData {
    pub skipData: [SkipFlags; 3usize],
    pub unk: [u8; 20], //128 - 108
}

#[repr(C, align(32))]
#[derive(Copy, Clone)]
pub struct SavedSaveFiles {
    pub regionCode: [u8; 4usize],
    pub unk1: [u8; 0x18], // 0x1c - 0x04
    pub m_0x1C: u32,
    pub saveFiles: [SaveFile; 3usize],
    pub skipData: SkipData,
}

#[repr(u8)] // bindgen got this wrong
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub enum DowsingSlotIndex {
    STORY_EVENT_DOWSING = 0,
    RUPEE_DOWSING = 1,
    QUEST_DOWSING = 2,
    CRYSTAL_DOWSING = 3,
    HEART_DOWSING = 4,
    CUBE_DOWSING = 5,
    LOOK = 6,
    TREASURE_DOWSING = 7,
    NO_DOWSING = 8,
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

#[derive(Deserialize)]
struct CategoryCsvRow {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Description")]
    description: String,
    #[serde(rename = "Base Folder Path")]
    base_folder_path: String,
}

#[derive(Deserialize)]
struct SaveCsvRow {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Description")]
    description: String,
}

struct CustomSave {
    name: String,
    description: String,
    path: PathBuf,
}

pub fn pack_practice_saves(source_root: &Path, target_root: &Path) -> anyhow::Result<()> {
    let categories_path = source_root.join("categories.csv");
    let category_rows = csv::Reader::from_path(&categories_path)
        .with_context(|| format!("Failed to open {}", categories_path.display()))?
        .deserialize()
        .collect::<Result<Vec<CategoryCsvRow>, _>>()
        .with_context(|| format!("Failed to parse {}", categories_path.display()))?;

    let custom_saves = discover_custom_saves(source_root)?;

    let category_count = u32::try_from(category_rows.len() + usize::from(!custom_saves.is_empty()))
        .context("Too many practice save categories")?;
    let mut categories_bin = category_count.to_be_bytes().to_vec();

    create_dir_all(target_root)?;
    for (category_index, category) in category_rows.iter().enumerate() {
        let category_source = source_root.join("saves").join(&category.base_folder_path);
        let save_csv_path = category_source.join("saves.csv");
        let save_rows = csv::Reader::from_path(&save_csv_path)
            .with_context(|| format!("Failed to open {}", save_csv_path.display()))?
            .deserialize()
            .collect::<Result<Vec<SaveCsvRow>, _>>()
            .with_context(|| format!("Failed to parse {}", save_csv_path.display()))?;

        let saves_count = u8::try_from(save_rows.len())
            .with_context(|| format!("Too many saves in {}", category.name))?;
        categories_bin.extend(category_description_bytes(
            &category.name,
            &category.description,
            saves_count,
        ));

        let category_target = target_root.join(category_index.to_string());
        create_dir_all(&category_target)?;

        let mut header_bin = Vec::with_capacity(save_rows.len() * size_of::<SaveDescription>());
        let mut saves_bin = Vec::with_capacity(save_rows.len() * size_of::<SavedSaveFiles>());
        for save in &save_rows {
            header_bin.extend(save_description_bytes(&save.name, &save.description));

            let save_path = category_source.join(&save.name).join("wiiking2.sav");
            let save_bytes = fs::read(&save_path)
                .with_context(|| format!("Failed to read {}", save_path.display()))?;
            if save_bytes.len() != size_of::<SavedSaveFiles>() {
                bail!(
                    "{} has {} bytes; expected {}",
                    save_path.display(),
                    save_bytes.len(),
                    size_of::<SavedSaveFiles>()
                );
            }
            saves_bin.extend(save_bytes);
        }

        fs::write(category_target.join("header.bin"), header_bin)?;
        fs::write(category_target.join("saves.sav"), saves_bin)?;
    }

    if !custom_saves.is_empty() {
        let category_index = category_rows.len();
        categories_bin.extend(category_description_bytes(
            "Custom Saves",
            "User-added custom practice save files.",
            u8::try_from(custom_saves.len()).context("Too many custom saves")?,
        ));

        let category_target = target_root.join(category_index.to_string());
        create_dir_all(&category_target)?;

        let mut header_bin = Vec::with_capacity(custom_saves.len() * size_of::<SaveDescription>());
        let mut saves_bin = Vec::with_capacity(custom_saves.len() * size_of::<SavedSaveFiles>());
        for save in &custom_saves {
            header_bin.extend(save_description_bytes(&save.name, &save.description));

            let save_path = save.path.join("wiiking2.sav");
            let save_bytes = fs::read(&save_path)
                .with_context(|| format!("Failed to read {}", save_path.display()))?;
            if save_bytes.len() != size_of::<SavedSaveFiles>() {
                bail!(
                    "{} has {} bytes; expected {}",
                    save_path.display(),
                    save_bytes.len(),
                    size_of::<SavedSaveFiles>()
                );
            }
            saves_bin.extend(save_bytes);
        }

        fs::write(category_target.join("header.bin"), header_bin)?;
        fs::write(category_target.join("saves.sav"), saves_bin)?;
    }

    fs::write(target_root.join("categories.bin"), categories_bin)?;
    Ok(())
}

fn discover_custom_saves(source_root: &Path) -> anyhow::Result<Vec<CustomSave>> {
    let custom_root = source_root.join("custom");
    if !custom_root.exists() {
        return Ok(Vec::new());
    }

    let mut custom_saves = Vec::new();
    for entry in fs::read_dir(&custom_root)
        .with_context(|| format!("Failed to read {}", custom_root.display()))?
    {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let save_path = entry.path();
        if !save_path.join("wiiking2.sav").is_file() {
            continue;
        }

        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("Custom save folder name is not valid UTF-8"))?;
        let description_path = save_path.join("description.txt");
        let description = if description_path.is_file() {
            fs::read_to_string(&description_path)
                .with_context(|| format!("Failed to read {}", description_path.display()))?
                .trim_end_matches(['\r', '\n'])
                .to_owned()
        } else {
            String::new()
        };

        custom_saves.push(CustomSave {
            name,
            description,
            path: save_path,
        });
    }

    custom_saves.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(custom_saves)
}

fn category_description_bytes(name: &str, description: &str, saves_count: u8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(size_of::<CategoryDescription>());
    bytes.extend(c_string_bytes(name, 39, "category name"));
    bytes.extend(c_string_bytes(description, 72, "category description"));
    bytes.push(saves_count);
    bytes
}

fn save_description_bytes(name: &str, description: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(size_of::<SaveDescription>());
    bytes.extend(c_string_bytes(name, 40, "save name"));
    bytes.extend(c_string_bytes(description, 72, "save description"));
    bytes
}

fn c_string_bytes(value: &str, buffer_size: usize, field_name: &str) -> Vec<u8> {
    let max_length = buffer_size - 1;
    let value_bytes = value.as_bytes();
    if value_bytes.len() > max_length {
        eprintln!("Warning: {field_name} {value:?} was truncated to {max_length} bytes");
    }

    let mut bytes = vec![0; buffer_size];
    let copied_length = value_bytes.len().min(max_length);
    bytes[..copied_length].copy_from_slice(&value_bytes[..copied_length]);
    bytes
}
