// src/build_patch_source.rs v2.0.4
// 源码分发文件收集：仓库白名单文件与源码目录遍历（跳过 .tmp/node_modules/target）。

use std::fs;
use std::path::Path;

const SOURCE_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "LICENSE",
    "CHANGELOG.md",
    "VERSION",
    "PROMPT.md",
    "vercel.json",
];
const SOURCE_DIRS: &[&str] = &[
    "src",
    "runtime",
    "locales",
    "manifests",
    "tests",
    "docs",
    ".github",
    ".githooks",
    "scripts",
    "landing",
];

fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == ".tmp" || name == "node_modules" || name == "target" {
            continue;
        }
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let path = entry.path();
        if path.is_dir() {
            walk(&path, &rel, out);
        } else if path.is_file() {
            out.push(rel);
        }
    }
}

pub fn collect_source_paths(root: &Path) -> Vec<String> {
    let mut files: Vec<String> = SOURCE_FILES.iter().map(|s| s.to_string()).collect();
    for dir in SOURCE_DIRS {
        walk(&root.join(dir), dir, &mut files);
    }
    files.retain(|rel| root.join(rel).is_file());
    files.sort();
    files
}
