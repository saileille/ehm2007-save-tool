use std::{fs::File, io::Write, sync::Mutex};

use tauri::{AppHandle, Manager as _};
use tauri_plugin_dialog::DialogExt as _;

use crate::{data::Data, filters::FilterSettings, init::load_bin, views};

#[tauri::command]
/// Get the players in the save.
pub fn fetch_players(handle: AppHandle, headers: Vec<String>, filter_settings: FilterSettings) -> Vec<views::player::Player> {
    let mutex = handle.state::<Mutex<Data>>();
    let data = mutex.lock().unwrap();

    // Update the filter settings.
    let old_filter_settings = handle.try_state::<Mutex<FilterSettings>>().unwrap();
    *old_filter_settings.lock().unwrap() = filter_settings.clone();

    let mut counter = 0;
    let players: Vec<views::player::Player> = data.staff.iter()
        .filter_map(|(_, person)| {
            let player = person.player_data(&data);
            if player.is_none() {
                return None;
            }

            let player = player.unwrap();
            if !person.check_player_filters(&data, &filter_settings) {
                return None
            }

            let row = person.create_player_view(player, &data, &headers, counter);
            counter += 1;
            return Some(row);
        })
        .collect();

    return players;
}

#[tauri::command]
/// Get the possible ingame dates.
pub fn get_ingame_date(handle: AppHandle) -> [String; 2] {
    let data = handle.state::<Mutex<Data>>();

    let date_range = &data.lock().unwrap().date_range;
    let dates = [
        date_range[0].to_year_month_day(),
        date_range[1].to_year_month_day(),
    ];

    return [
        format!("{}.{}.{}", dates[0].2, dates[0].1, dates[0].0),
        format!("{}.{}.{}", dates[1].2, dates[1].1, dates[1].0),
    ];
}

#[tauri::command]
/// Load a save file. Return false if user cancelled.
pub fn load_save(handle: AppHandle) -> bool {
    let filepath = match handle
        .dialog()
        .file()
        // .set_directory()
        .add_filter("EHM Save Files", &["sav"])
        .blocking_pick_file()
    {
        Some(p) => p,
        None => return false,
    };

    let data = load_bin(filepath.as_path().unwrap());
    let old_data = handle.try_state::<Mutex<Data>>();
    if old_data.is_none() {
        handle.manage(Mutex::new(data));
    }
    else {
        let old_data = old_data.unwrap();
        *old_data.lock().unwrap() = data;
    }

    return true;
}

#[tauri::command]
/// Get all nations and their IDs.
pub fn get_nations(handle: AppHandle) -> Vec<(i32, String)> {
    let data = handle.state::<Mutex<Data>>();

    let mut nations: Vec<(i32, String)> = data.lock().unwrap().nations.iter().map(|(id, nation)| (*id, nation.name())).collect();
    nations.sort_by(|a, b| a.1.cmp(&b.1));

    nations.push((-1, "N/A".to_string()));
    return nations;
}

#[tauri::command]
/// Get all clubs and their IDs.
pub fn get_clubs(handle: AppHandle) -> Vec<(i32, String)> {
    let data = handle.state::<Mutex<Data>>();

    let mut clubs: Vec<(i32, String)> = data.lock().unwrap().clubs.iter().map(|(id, club)| (*id, club.name().unwrap())).collect();
    clubs.sort_by(|a, b| a.1.cmp(&b.1));

    clubs.push((-1, "No Club".to_string()));
    return clubs;
}

#[tauri::command]
/// Get all competitions and their IDs.
pub fn get_comps(handle: AppHandle) -> Vec<(i32, String)> {
    let data = handle.state::<Mutex<Data>>();

    let mut comps: Vec<(i32, String)> = data.lock().unwrap().competitions.iter().map(|(id, comp)| (*id, comp.name())).collect();
    comps.sort_by(|a, b| a.1.cmp(&b.1));

    comps.push((-1, "No Competition".to_string()));
    return comps;
}

#[tauri::command]
/// Export the players to a CSV file.
pub fn export_to_csv(handle: AppHandle, headers: Vec<String>, players: Vec<Vec<String>>) {
    let filepath = match handle
        .dialog()
        .file()
        // .set_directory()
        .add_filter("csv", &["csv"])
        .blocking_save_file()
    {
        Some(p) => p,
        None => return,
    };

    let mut string = Vec::new();
    string.push(headers.join("\t"));

    for player in players {
        string.push(player.join("\t"));
    }

    let mut file = File::create(filepath.as_path().unwrap()).unwrap();
    file.write_all(string.join("\n").as_bytes()).unwrap();
}

#[tauri::command]
/// Load the current filter settings or create them if they do not exist.
pub fn load_filter_settings(handle: AppHandle) -> FilterSettings {
    let filter_settings = handle.try_state::<Mutex<FilterSettings>>();
    if filter_settings.is_none() {
        let new_filter_settings = FilterSettings::new();
        handle.manage(Mutex::new(new_filter_settings.clone()));
        return new_filter_settings;
    }

    let filter_settings = filter_settings.unwrap();
    let filter_settings = filter_settings.lock();
    let filter_settings = filter_settings.unwrap();
    let filter_settings = filter_settings.clone();

    return filter_settings;
}