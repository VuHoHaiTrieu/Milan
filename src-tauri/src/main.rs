// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    if milan_lib::scratchpad::run_if_requested() {
        return;
    }
    milan_lib::run()
}
