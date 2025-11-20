// file_system.rs - SIMPLIFIED VERSION
use crate::models::file_info::FileInfo;
use std::fs;
use std::path::Path;
use chrono::{DateTime, Local};
use walkdir::WalkDir;
use zip::write::FileOptions;
use std::io::Write;

pub struct FileSystemService;

impl FileSystemService {
    pub fn new() -> Self {
        Self
    }

    // Global instance
    pub fn global() -> &'static Self {
        use std::sync::OnceLock;
        static INSTANCE: OnceLock<FileSystemService> = OnceLock::new();
        INSTANCE.get_or_init(|| FileSystemService::new())
    }

    // SIMPLIFIED: Only check OS permissions, no agent-level restrictions
    pub fn check_permission(&self, path: &str, operation: &str) -> bool {
        Self::check_os_permission(path, operation)
    }

    fn check_os_permission(path: &str, operation: &str) -> bool {
        let file_path = Path::new(path);

        if !file_path.exists() {
            return false;
        }

        match operation {
            "read" => {
                if file_path.is_dir() {
                    fs::read_dir(path).is_ok()
                } else {
                    fs::File::open(path).is_ok()
                }
            }
            "write" => {
                if file_path.is_dir() {
                    let temp_path = file_path.join(".rfbs_temp_check");
                    fs::File::create(&temp_path).is_ok().then(|| {
                        let _ = fs::remove_file(&temp_path);
                    }).is_some()
                } else {
                    fs::OpenOptions::new().write(true).open(path).is_ok()
                }
            }
            "execute" => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Ok(metadata) = file_path.metadata() {
                        let permissions = metadata.permissions();
                        (permissions.mode() & 0o111) != 0
                    } else {
                        false
                    }
                }
                #[cfg(not(unix))]
                {
                    if let Some(ext) = file_path.extension() {
                        let ext_str = ext.to_string_lossy().to_lowercase();
                        matches!(ext_str.as_str(), "exe" | "bat" | "cmd" | "msi")
                    } else {
                        false
                    }
                }
            }
            _ => false,
        }
    }

    // SIMPLIFIED: Remove all internal permission checks
    pub fn list_directory(&self, path: &str) -> Result<Vec<FileInfo>, String> {
        // NO permission check here - admin panel handles restrictions
        let dir_path = Path::new(path);

        if !dir_path.exists() {
            return Err(format!("Path does not exist: {}", path));
        }

        if !dir_path.is_dir() {
            return Err(format!("Path is not a directory: {}", path));
        }

        let entries = fs::read_dir(dir_path)
            .map_err(|e| format!("Failed to read directory: {}", e))?;

        let mut files = Vec::new();

        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();
                let metadata = match entry.metadata() {
                    Ok(meta) => meta,
                    Err(e) => {
                        log::warn!("Failed to get metadata for {:?}: {}", path, e);
                        continue;
                    }
                };

                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();

                let file_type = if metadata.is_dir() {
                    "Directory".to_string()
                } else {
                    path.extension()
                        .map(|ext| format!("{} File", ext.to_string_lossy().to_uppercase()))
                        .unwrap_or_else(|| "File".to_string())
                };

                let modified = metadata.modified()
                    .map(|time| {
                        let datetime: DateTime<Local> = time.into();
                        datetime.format("%Y-%m-%d %H:%M:%S").to_string()
                    })
                    .unwrap_or_else(|_| "Unknown".to_string());

                let permissions = get_permissions_string(&metadata);

                let can_read = self.check_permission(path.to_str().unwrap(), "read");
                let can_write = self.check_permission(path.to_str().unwrap(), "write");
                let can_execute = self.check_permission(path.to_str().unwrap(), "execute");

                let file_info = FileInfo {
                    name,
                    path: path.to_string_lossy().to_string(),
                    file_type,
                    size: metadata.len(),
                    modified,
                    is_directory: metadata.is_dir(),
                    permissions,
                    can_read,
                    can_write,
                    can_execute,
                };

                files.push(file_info);
            }
        }

        files.sort_by(|a, b| {
            if a.is_directory && !b.is_directory {
                std::cmp::Ordering::Less
            } else if !a.is_directory && b.is_directory {
                std::cmp::Ordering::Greater
            } else {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            }
        });

        Ok(files)
    }

    // SIMPLIFIED: Remove permission check
    pub fn download_file(&self, path: &str, compress: bool) -> Result<(Vec<u8>, String, u64), String> {
         let normalized_path = Self::normalize_path(path);

        let file_path = Path::new(&normalized_path);
        
           log::info!("📥 Download attempt: '{}' (normalized: '{}')", path, normalized_path);

        if !file_path.exists() {
            return Err(format!("File does not exist: {}", normalized_path));
        }

         if !Self::check_os_permission(&normalized_path, "read") {
        return Err(format!("OS permission denied for reading: {}", normalized_path));
    }
        // NO agent-level permission check - admin panel controls this
        if file_path.is_dir() {
            if compress {
                self.create_zip_archive(&normalized_path)
            } else {
                Err("Cannot download directory without compression".to_string())
            }
        } else {
            self.read_file_bytes(&normalized_path)
        }
    }

    // Add path normalization function
    fn normalize_path(path: &str) -> String {
        let path = path.replace('\\', "/");
        
        // Handle Windows paths like "C:Users..." to "C:/Users..."
        if path.len() > 1 && &path[1..2] == ":" && &path[2..3] != "/" {
            format!("{}:/{}", &path[0..1], &path[2..])
        } else {
            path
        }
    }

    fn read_file_bytes(&self, path: &str) -> Result<(Vec<u8>, String, u64), String> {
        match fs::read(path) {
            Ok(content) => {
                let file_name = Path::new(path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let size = content.len() as u64;
                Ok((content, file_name, size))
            }
            Err(e) => Err(format!("Failed to read file: {}", e)),
        }
    }

    fn create_zip_archive(&self, dir_path: &str) -> Result<(Vec<u8>, String, u64), String> {
        let mut zip_data = Vec::new();

        {
            let writer = std::io::Cursor::new(&mut zip_data);
            let mut zip = zip::ZipWriter::new(writer);

            let options = FileOptions::default().compression_method(zip::CompressionMethod::Stored);

            let base_path = Path::new(dir_path);
            let dir_name = base_path.file_name().unwrap_or_default().to_string_lossy().to_string();

            for entry in WalkDir::new(dir_path) {
                let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
                let path = entry.path();

                if path.is_file() {
                    // Only check OS permissions, no agent-level restrictions
                    if !self.check_permission(path.to_str().unwrap(), "read") {
                        log::warn!("Skipping file without OS read permission: {:?}", path);
                        continue;
                    }

                    let relative_path = path
                        .strip_prefix(base_path)
                        .map_err(|e| format!("Failed to get relative path: {}", e))?;

                    let zip_path = Path::new(&dir_name).join(relative_path);

                    zip.start_file(zip_path.to_string_lossy(), options)
                        .map_err(|e| format!("Failed to add file to zip: {}", e))?;

                    let file_content = fs::read(path)
                        .map_err(|e| format!("Failed to read file for zip: {}", e))?;

                    zip.write_all(&file_content)
                        .map_err(|e| format!("Failed to write file to zip: {}", e))?;
                }
            }

            zip.finish().map_err(|e| format!("Failed to finalize zip: {}", e))?;
        }

        let zip_name = format!(
            "{}.zip",
            Path::new(dir_path).file_name().unwrap_or_default().to_string_lossy()
        );
        let size = zip_data.len() as u64;

        Ok((zip_data, zip_name, size))
    }

    // SIMPLIFIED: Remove permission check
    pub fn search_files(&self, dir_path: &str, query: &str) -> Result<Vec<FileInfo>, String> {
        let path = Path::new(dir_path);

        if !path.exists() {
            return Err(format!("Path does not exist: {}", dir_path));
        }

        if !path.is_dir() {
            return Err(format!("Path is not a directory: {}", dir_path));
        }

        let mut results = Vec::new();
        search_directory(path, query, self, &mut results)?;
        Ok(results)
    }

    // SIMPLIFIED: Remove permission check
    pub fn get_file_info(&self, path: &str) -> Result<FileInfo, String> {
        let file_path = Path::new(path);

        if !file_path.exists() {
            return Err(format!("File does not exist: {}", path));
        }

        let metadata = fs::metadata(path)
            .map_err(|e| format!("Failed to get file metadata: {}", e))?;

        let name = file_path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let file_type = if metadata.is_dir() {
            "Directory".to_string()
        } else {
            file_path.extension()
                .map(|ext| format!("{} File", ext.to_string_lossy().to_uppercase()))
                .unwrap_or_else(|| "File".to_string())
        };

        let modified = metadata.modified()
            .map(|time| {
                let datetime: DateTime<Local> = time.into();
                datetime.format("%Y-%m-%d %H:%M:%S").to_string()
            })
            .unwrap_or_else(|_| "Unknown".to_string());

        let permissions = get_permissions_string(&metadata);

        let can_read = self.check_permission(path, "read");
        let can_write = self.check_permission(path, "write");
        let can_execute = self.check_permission(path, "execute");

        Ok(FileInfo {
            name,
            path: path.to_string(),
            file_type,
            size: metadata.len(),
            modified,
            is_directory: metadata.is_dir(),
            permissions,
            can_read,
            can_write,
            can_execute,
        })
    }

    pub fn get_drives() -> Vec<FileInfo> {
        #[cfg(target_os = "windows")]
        {
            let mut drives = Vec::new();
            for drive_letter in b'A'..=b'Z' {
                let drive_path = format!("{}:\\", drive_letter as char);
                let path = Path::new(&drive_path);

                if path.exists() {
                    if let Ok(metadata) = path.metadata() {
                        let modified = metadata.modified()
                            .map(|time| {
                                let datetime: DateTime<Local> = time.into();
                                datetime.format("%Y-%m-%d %H:%M:%S").to_string()
                            })
                            .unwrap_or_else(|_| "Unknown".to_string());

                        let permissions = "drwxrwxrwx".to_string();

                        let fs_service = FileSystemService::global();
                        let can_read = fs_service.check_permission(&drive_path, "read");
                        let can_write = fs_service.check_permission(&drive_path, "write");
                        let can_execute = fs_service.check_permission(&drive_path, "execute");

                        drives.push(FileInfo {
                            name: format!("Local Disk ({})", drive_letter as char),
                            path: drive_path.clone(),
                            file_type: "Drive".to_string(),
                            size: 0,
                            modified,
                            is_directory: true,
                            permissions,
                            can_read,
                            can_write,
                            can_execute,
                        });
                    }
                }
            }
            drives
        }

        #[cfg(not(target_os = "windows"))]
        {
            let mut roots = Vec::new();

            if Path::new("/").exists() {
                if let Ok(metadata) = Path::new("/").metadata() {
                    let modified = metadata.modified()
                        .map(|time| {
                            let datetime: DateTime<Local> = time.into();
                            datetime.format("%Y-%m-%d %H:%M:%S").to_string()
                        })
                        .unwrap_or_else(|_| "Unknown".to_string());

                    let permissions = "drwxr-xr-x".to_string();
                    let fs_service = FileSystemService::global();
                    let can_read = fs_service.check_permission("/", "read");
                    let can_write = fs_service.check_permission("/", "write");
                    let can_execute = fs_service.check_permission("/", "execute");

                    roots.push(FileInfo {
                        name: "Root Directory".to_string(),
                        path: "/".to_string(),
                        file_type: "Root Directory".to_string(),
                        size: 0,
                        modified,
                        is_directory: true,
                        permissions,
                        can_read,
                        can_write,
                        can_execute,
                    });
                }
            }

            roots
        }
    }
}

// Keep search_directory and get_permissions_string functions as they are
fn search_directory(
    dir: &Path, 
    query: &str,
    file_system_service: &FileSystemService, 
    results: &mut Vec<FileInfo>
) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory: {}", e))?;

    for entry in entries {
        if let Ok(entry) = entry {
            let path = entry.path();

            if let Some(file_name) = path.file_name() {
                let file_name_str = file_name.to_string_lossy();
                if file_name_str.to_lowercase().contains(&query.to_lowercase()) {
                    if let Ok(metadata) = entry.metadata() {
                        let file_type = if metadata.is_dir() {
                            "Directory".to_string()
                        } else {
                            path.extension()
                                .map(|ext| format!("{} File", ext.to_string_lossy().to_uppercase()))
                                .unwrap_or_else(|| "File".to_string())
                        };

                        let modified = metadata.modified()
                            .map(|time| {
                                let datetime: DateTime<Local> = time.into();
                                datetime.format("%Y-%m-%d %H:%M:%S").to_string()
                            })
                            .unwrap_or_else(|_| "Unknown".to_string());

                        let permissions = get_permissions_string(&metadata);

                        let can_read = file_system_service.check_permission(
                            path.to_str().unwrap(),
                            "read"
                        );
                        let can_write = file_system_service.check_permission(
                            path.to_str().unwrap(),
                            "write"
                        );
                        let can_execute = file_system_service.check_permission(
                            path.to_str().unwrap(),
                            "execute"
                        );

                        results.push(FileInfo {
                            name: file_name_str.to_string(),
                            path: path.to_string_lossy().to_string(),
                            file_type,
                            size: metadata.len(),
                            modified,
                            is_directory: metadata.is_dir(),
                            permissions,
                            can_read,
                            can_write,
                            can_execute,
                        });
                    }
                }
            }

            if path.is_dir() {
                let _ = search_directory(&path, query, file_system_service, results);
            }
        }
    }

    Ok(())
}

fn get_permissions_string(metadata: &fs::Metadata) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = metadata.permissions();
        let mode = permissions.mode();
        format!("{:o}", mode & 0o777)

    }

    #[cfg(not(unix))]
    {
        "rw-rw-rw-".to_string()
    }
}