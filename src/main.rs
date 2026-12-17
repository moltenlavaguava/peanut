// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use peanut::core::CoreService;
use peanut::service::file::util;
use peanut::service::gui::logging;
use std::fs;

fn main() {
    // setup logging
    let log_rx = logging::init();

    // create basic folder structure for program if it doesn't already exist
    fs::create_dir_all(util::track_dir_path().unwrap()).unwrap();
    fs::create_dir_all(util::data_dir_path().unwrap()).unwrap();
    fs::create_dir_all(util::album_dir_path().unwrap()).unwrap();

    let _ = CoreService::spawn(log_rx);
}
