use gluer::metadata;
use serde::Serialize;
use sysinfo::{Components, System};

use crate::util::bytes_to_gb;

/// Describes the system status of the underlaying server.
#[metadata]
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    /// CPU load in percent times the number of CPUs.
    load: f64,
    /// Current memory consumption.
    memory_used: f32,
    /// Total memory installed on the system.
    memory_total: f32,
    /// CPU temperature.
    temperature: f32,
}

impl Status {
    /// Load the current system status using `sysinfo` crate.
    pub fn request() -> Self {
        // Get system information
        let mut sys = System::new_all();
        sys.refresh_all();

        // Fill the status struct with the relevant information
        let load = System::load_average().one;
        let memory_used = bytes_to_gb(sys.used_memory());
        let memory_total = bytes_to_gb(sys.total_memory());
        let components = Components::new_with_refreshed_list();
        let temperature = components
            .iter()
            .map(|c| c.temperature().unwrap_or_default())
            .sum::<f32>()
            / components.len() as f32;

        Self {
            load,
            memory_used,
            memory_total,
            temperature,
        }
    }
}
