//! What the app knows about a router. Drivers (EG8145V5 first) go in this folder.

#[allow(dead_code)] // Task 2 (login window) and Task 3 (Wi-Fi, devices) call it
pub mod eg8145v5;

pub struct Device {
    pub name: String,
    pub band: String,
    pub link_mbps: u32,
    pub signal_dbm: i32,
    pub online: String,
}
