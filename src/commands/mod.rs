pub mod audio;
pub mod diagnostics;
pub mod drive;
pub mod extra;
pub mod files;
pub mod hardware;
pub mod install;
pub mod maintenance;
pub mod memwaste;
pub mod network;
pub mod remove;
pub mod repair;

// /// Re-exports domain modules under `commands::system` for clean backwards compatibility.
// pub mod system {
//     pub use super::diagnostics::check_disk;
//     pub use super::diagnostics::{check_blocked, check_errors};
//     pub use super::hardware::{check_battery, check_hardware, install_drivers};
//     pub use super::maintenance::{
//         clean_system, fix_time, show_interactive_history, show_least_used_apps, update_system,
//     };
//     pub use super::network::{reset_dns, reset_network, show_ip, show_wifi};
// }
