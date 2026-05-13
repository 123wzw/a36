use serde::Serialize;
use std::time::Duration;
use sysinfo::{NetworkExt, NetworksExt, ProcessExt, System, SystemExt};
use tauri::Manager;

#[derive(Serialize, Clone)]
struct ProcessInfo {
    name: String,
    pid: u32,
    cpu_usage: f32,
}

#[derive(Serialize, Clone)]
struct SystemMetrics {
    cpu_usage: f32,
    memory_used: u64,
    memory_total: u64,
    memory_percentage: f32,
    network_upload: u64,
    network_download: u64,
    top_processes: Vec<ProcessInfo>,
}

fn is_valid_network_interface(name: &str) -> bool {
    let ignored_interfaces = ["lo", "lo0", "docker", "veth", "bridge", "vmnet", "utun", "awdl", "llw"];
    !ignored_interfaces.iter().any(|&prefix| name.starts_with(prefix))
}

#[tokio::main]
async fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let app_handle = app.handle();
            
            tauri::async_runtime::spawn(async move {
                let mut sys = System::new_all();
                let mut prev_upload = 0u64;
                let mut prev_download = 0u64;
                let mut first_run = true;

                loop {
                    sys.refresh_cpu();
                    sys.refresh_memory();
                    sys.refresh_processes();
                    sys.networks_mut().refresh_networks();
                    
                    let cpu_usage = sys.global_cpu_info().cpu_usage();
                    let memory_used = sys.used_memory();
                    let memory_total = sys.total_memory();
                    let memory_percentage = (memory_used as f32 / memory_total as f32) * 100.0;
                    
                    let mut total_upload = 0u64;
                    let mut total_download = 0u64;
                    
                    for (name, network) in sys.networks() {
                        if is_valid_network_interface(name) {
                            total_upload += network.total_transmitted();
                            total_download += network.total_received();
                        }
                    }
                    
                    let network_upload = if first_run {
                        0
                    } else {
                        total_upload.saturating_sub(prev_upload)
                    };
                    
                    let network_download = if first_run {
                        0
                    } else {
                        total_download.saturating_sub(prev_download)
                    };
                    
                    prev_upload = total_upload;
                    prev_download = total_download;
                    
                    let mut processes: Vec<ProcessInfo> = sys
                        .processes()
                        .iter()
                        .map(|(pid, process)| ProcessInfo {
                            name: process.name().to_string(),
                            pid: pid.as_u32(),
                            cpu_usage: process.cpu_usage(),
                        })
                        .collect();
                    
                    processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
                    processes.truncate(10);
                    
                    first_run = false;

                    let metrics = SystemMetrics {
                        cpu_usage,
                        memory_used,
                        memory_total,
                        memory_percentage,
                        network_upload,
                        network_download,
                        top_processes: processes,
                    };

                    app_handle.emit_all("system-metrics", &metrics).unwrap();
                    
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
