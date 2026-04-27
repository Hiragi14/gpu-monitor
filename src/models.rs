use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct GpuInfo {
    pub index: u32,
    pub name: String,
    pub utilization: u32,
    pub memory_used: u32,
    pub memory_total: u32,
    pub temperature: u32,
    pub power_draw: f32,
}