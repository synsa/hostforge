use std::fs::OpenOptions;
use std::path::PathBuf;

pub fn hosts_file_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let windir = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        PathBuf::from(windir).join("System32\\drivers\\etc\\hosts")
    }
    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from("/etc/hosts")
    }
}

pub fn is_writable() -> bool {
    let path = hosts_file_path();
    OpenOptions::new().write(true).open(&path).is_ok()
}
