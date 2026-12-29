// src/atomic.rs v2.0.0
// 原子写入与回滚支持：独占创建临时文件 → fsync → 重命名替换 → 父目录 fsync；失败不破坏目标文件。

#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_name_for(target: &Path) -> PathBuf {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let base = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    parent.join(format!(
        ".{base}.agcn-tmp-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

fn sync_dir(dir: &Path) {
    // Windows 不支持以普通目录句柄 fsync，忽略失败；Unix 上同步父目录保证重命名落盘
    #[cfg(unix)]
    if let Ok(handle) = File::open(dir) {
        let _ = handle.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

pub fn atomic_write_file(target: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut last_err = None;
    for _ in 0..8 {
        let tmp = temp_name_for(target);
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                last_err = Some(err);
                continue;
            }
            Err(err) => return Err(err),
        };
        let result = (|| -> io::Result<()> {
            file.write_all(data)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, target)?;
            if let Some(dir) = target.parent() {
                sync_dir(dir);
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        return result;
    }
    Err(last_err.unwrap_or_else(|| io::Error::other("无法创建临时文件")))
}

pub fn remove_file_if_exists(file_path: &Path) {
    let _ = fs::remove_file(file_path);
}

pub fn read_file_if_exists(file_path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(file_path) {
        Ok(data) => Ok(Some(data)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}
