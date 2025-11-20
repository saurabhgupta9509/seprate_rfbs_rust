use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub file_type: String,
    pub size: u64,
    pub modified: String,
    pub is_directory: bool,
    pub permissions: String,
    pub can_read: bool,
    pub can_write: bool,
    pub can_execute: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminConfigRequest {
    pub config: AgentConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminConfigResponse {
    pub success: bool,
    pub message: String,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentConfig {
    pub agent_id: String,
    pub permissions: AgentPermissions,
    pub restrictions: AgentRestrictions,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentPermissions {
    pub can_browse: bool,
    pub can_download: bool,
    pub can_upload: bool,
    pub can_delete: bool,
    pub can_execute: bool,
    pub allowed_paths: Vec<String>,
    pub blocked_paths: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentRestrictions {
    pub max_file_size: u64,
    pub allowed_file_types: Vec<String>,
    pub blocked_file_types: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectoryRequest {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectoryResponse {
    pub path: String,
    pub files: Vec<FileInfo>,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileInfoRequest {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchRequest {
    pub path: String,
    pub query: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<FileInfo>,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub path: String,
    pub compress: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DownloadResponse {
    pub success: bool,
    pub message: String,
    pub file_path: Option<String>,
    pub file_size: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PermissionRequest {
    pub path: String,
    pub operation: String,
}