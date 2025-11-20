// api/handlers.rs
use warp::{Reply, Rejection};
use crate::file_system::{self, FileSystemService};
use crate::models::file_info::{
    DirectoryRequest, DirectoryResponse, DownloadRequest, DownloadResponse,
    FileInfoRequest, PermissionRequest, SearchRequest, SearchResponse
};

pub async fn list_directory(request: DirectoryRequest) -> Result<impl Reply, Rejection> {
    log::info!("📁 Listing directory: '{}'", request.path);
    
    let file_system = FileSystemService::global();
    let response = if request.path.is_empty() || request.path == "/" || request.path == "\\" {
        DirectoryResponse {
            path: request.path,
            files: FileSystemService::get_drives(),
            success: true,
            error: None,
        }
    } else {
        match file_system.list_directory(&request.path) {
            Ok(files) => DirectoryResponse {
                path: request.path,
                files,
                success: true,
                error: None,
            },
            Err(error) => {
                log::error!("❌ Error listing directory: {}", error);
                DirectoryResponse {
                    path: request.path,
                    files: Vec::new(),
                    success: false,
                    error: Some(error),
                }
            }
        }
    };

    Ok(warp::reply::json(&response))
}

pub async fn get_file_info(request: FileInfoRequest) -> Result<impl Reply, Rejection> {
    log::info!("📄 Getting file info: '{}'", request.path);
    
    let file_system = FileSystemService::global();
    match file_system.get_file_info(&request.path) {
        Ok(file_info) => {
            let response = serde_json::json!({
                "file": file_info,
                "success": true,
                "error": null
            });
            Ok(warp::reply::json(&response))
        }
        Err(error) => {
            log::error!("❌ Error getting file info: {}", error);
            let response = serde_json::json!({
                "file": null,
                "success": false,
                "error": error
            });
            Ok(warp::reply::json(&response))
        }
    }
}

pub async fn search_files(request: SearchRequest) -> Result<impl Reply, Rejection> {
    log::info!("🔍 Searching for '{}' in '{}'", request.query, request.path);
    
    let file_system = FileSystemService::global();
    match file_system.search_files(&request.path, &request.query) {
        Ok(results) => {
            let response = SearchResponse {
                results,
                success: true,
                error: None,
            };
            Ok(warp::reply::json(&response))
        }
        Err(error) => {
            log::error!("❌ Error searching files: {}", error);
            let response = SearchResponse {
                results: Vec::new(),
                success: false,
                error: Some(error),
            };
            Ok(warp::reply::json(&response))
        }
    }
}

pub async fn get_agent_info() -> Result<impl Reply, Rejection> {
    #[cfg(target_os = "windows")]
    let os = "Windows";
    #[cfg(target_os = "linux")]
    let os = "Linux";
    #[cfg(target_os = "macos")]
    let os = "macOS";

    let hostname = match hostname::get() {
        Ok(hostname) => hostname.to_string_lossy().to_string(),
        Err(_) => "unknown".to_string(),
    };

    let info = serde_json::json!({
        "agent_id": uuid::Uuid::new_v4().to_string(),
        "os": os,
        "hostname": hostname,
        "status": "connected",
        "version": "1.0.0"
    });

    Ok(warp::reply::json(&info))
}

pub async fn download_file(request: DownloadRequest) -> Result<impl Reply, Rejection> {
    log::info!("📥 Download request: '{}' (compress: {})", request.path, request.compress);
    
    let file_system = FileSystemService::global();
    match file_system.download_file(&request.path, request.compress) {
        Ok((file_data, file_name, file_size)) => {
            log::info!("✅ Download successful: {} ({} bytes)", file_name, file_size);
            
            let response = warp::reply::with_header(
                file_data,
                "Content-Disposition",
                format!("attachment; filename=\"{}\"", file_name)
            );
            
            let response = warp::reply::with_header(
                response,
                "Content-Type",
                "application/octet-stream"
            );
            
            let response = warp::reply::with_header(
                response,
                "Content-Length",
                file_size.to_string()
            );
            
            Ok(response)
        }
        Err(_) => {
            Err(warp::reject::not_found())
        }
    }
}

pub async fn download_file_error() -> Result<impl Reply, Rejection> {
    let response = DownloadResponse {
        success: false,
        message: "Download failed".to_string(),
        file_path: None,
        file_size: None,
        error: Some("File not found or no permission".to_string()),
    };
    Ok(warp::reply::json(&response))
}

// handlers.rs - Remove the file_system::check_permission call
pub async fn check_permission(request: PermissionRequest) -> Result<impl Reply, Rejection> {
    log::info!("🔐 Permission check: '{}' for '{}'", request.operation, request.path);
    
    let file_system = FileSystemService::global();
    let has_permission = file_system.check_permission(&request.path, &request.operation);
    
    let response = serde_json::json!({
        "path": request.path,
        "operation": request.operation,
        "has_permission": has_permission,
        "success": true
    });
    
    Ok(warp::reply::json(&response))
}