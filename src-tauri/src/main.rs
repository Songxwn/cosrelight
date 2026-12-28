// Prevents an extra console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 4 && args[1] == "--apply-update" {
        let relaunch = args.get(4).map(String::as_str).unwrap_or("");
        let code = cosrelight_lib::run_update_helper(&args[2], &args[3], relaunch);
        std::process::exit(code);
    }
    cosrelight_lib::run()
}
