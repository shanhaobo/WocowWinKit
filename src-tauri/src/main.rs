#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Internal elevated worker mode for machine-level HKLM font registration (triggered on demand via UAC).
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1].eq_ignore_ascii_case("--install-fonts") {
        let code = wocow_win_dev_settings_lib::win32_native::run_elevated_font_worker(&args[2]);
        std::process::exit(code);
    }

    wocow_win_dev_settings_lib::run()
}
