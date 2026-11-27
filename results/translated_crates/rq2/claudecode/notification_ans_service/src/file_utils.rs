use std::path::PathBuf;

/// File utilities
/// Matching OHOS Notification::FileUtils
pub struct FileUtils;

impl FileUtils {
    /// Check if a file exists
    pub fn file_exists(path: &str) -> bool {
        std::path::Path::new(path).exists()
    }

    /// Create directory if not exists
    pub fn create_dir(path: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(path)
    }

    /// Read file contents as string
    pub fn read_file(path: &str) -> std::io::Result<String> {
        std::fs::read_to_string(path)
    }

    /// Write string to file
    pub fn write_file(path: &str, content: &str) -> std::io::Result<()> {
        std::fs::write(path, content)
    }

    /// Delete a file
    pub fn delete_file(path: &str) -> std::io::Result<()> {
        std::fs::remove_file(path)
    }

    /// Get file size
    pub fn get_file_size(path: &str) -> std::io::Result<u64> {
        std::fs::metadata(path).map(|m| m.len())
    }

    /// Get database path
    pub fn get_database_path() -> PathBuf {
        PathBuf::from("/data/service/el1/public/database/notification_service")
    }

    /// Get config path
    pub fn get_config_path() -> PathBuf {
        PathBuf::from("/system/etc/notification")
    }
}
