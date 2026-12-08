#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|a| a == "--mcp") {
        august_md_lib::run_mcp();
        return;
    }
    august_md_lib::run();
}
