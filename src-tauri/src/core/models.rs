use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKind {
    StatLoop,
    AobPatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Disconnected,
    Attached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainerModuleInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub hotkey: String,
    pub kind: ModuleKind,
    pub enabled: bool,
    pub patch_ready: bool,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainerSnapshot {
    pub status: ConnectionStatus,
    pub process_name: String,
    pub pid: Option<u32>,
    pub game_path: String,
    pub window_suspended: bool,
    pub overlay_active: bool,
    pub modules: Vec<TrainerModuleInfo>,
    pub last_message: Option<String>,
}
