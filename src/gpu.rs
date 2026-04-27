use std::process::Command;

use crate::models::GpuInfo;

pub fn get_gpu_info() -> Vec<GpuInfo> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=index,name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .expect("failed to execute nvidia-smi");

    let stdout = String::from_utf8_lossy(&output.stdout);

    stdout
        .lines()
        .filter_map(parse_gpu_line)
        .collect()
}

fn parse_gpu_line(line: &str) -> Option<GpuInfo> {
    let cols: Vec<&str> = line.split(',').map(|s| s.trim()).collect();

    if cols.len() != 7 {
        return None;
    }

    Some(GpuInfo {
        index: cols[0].parse().ok()?,
        name: cols[1].to_string(),
        utilization: cols[2].parse().ok()?,
        memory_used: cols[3].parse().ok()?,
        memory_total: cols[4].parse().ok()?,
        temperature: cols[5].parse().ok()?,
        power_draw: cols[6].parse().ok()?,
    })
}