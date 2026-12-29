// src/install_rollback.rs v2.0.1
// 安装写入与失败回滚：备份/asar/清单三步写入 + 哈希校验，任一步失败按独立步骤回滚。

use crate::errors::{io_failed, verify_failed, PatchError};
use crate::hash::{sha256_buffer, sha256_file};
use crate::install::{AtomicWriteFn, RemoveFn};
use crate::logger::Logger;
use crate::manifest::{write_manifest_atomic, Manifest};
use crate::paths::{DataPaths, InstallPaths};
use serde_json::{json, Value};
use std::path::Path;

pub(crate) struct WriteContext<'a> {
    pub(crate) install_paths: &'a InstallPaths,
    pub(crate) data_paths: &'a DataPaths,
    pub(crate) atomic_write: &'a AtomicWriteFn<'a>,
    pub(crate) remove_if_exists: &'a RemoveFn<'a>,
}

impl WriteContext<'_> {
    fn write(&self, target: &Path, data: &[u8]) -> Result<(), PatchError> {
        (self.atomic_write)(target, data)
            .map_err(|err| io_failed(format!("写入失败（{}）：{err}", target.display())))
    }
}

pub(crate) fn run_rollback(
    ctx: &WriteContext,
    original: &[u8],
    old_backup: Option<&[u8]>,
    old_manifest: Option<&[u8]>,
    logger: &Logger,
) -> Vec<Value> {
    // 每个回滚步骤独立执行：前一步失败不阻断后续步骤，失败明细由调用方返回
    let mut failures: Vec<Value> = Vec::new();
    let mut attempt = |name: &str, run: &dyn Fn() -> Result<(), PatchError>| {
        if let Err(err) = run() {
            failures.push(json!({ "step": name, "error": err.message }));
            logger.error(
                "rollback",
                &format!("回滚步骤失败：{name}"),
                Some(&json!({ "step": name, "error": err.message })),
            );
        }
    };
    attempt("backup", &|| match old_backup {
        Some(data) => ctx.write(&ctx.data_paths.backup_file, data),
        None => (ctx.remove_if_exists)(&ctx.data_paths.backup_file)
            .map_err(|msg| PatchError::new(crate::errors::ExitCode::Internal, msg)),
    });
    attempt("asar", &|| {
        ctx.write(&ctx.install_paths.asar_path, original)
    });
    attempt("manifest", &|| match old_manifest {
        Some(data) => ctx.write(&ctx.data_paths.manifest_file, data),
        None => (ctx.remove_if_exists)(&ctx.data_paths.manifest_file)
            .map_err(|msg| PatchError::new(crate::errors::ExitCode::Internal, msg)),
    });
    failures
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn write_with_rollback(
    ctx: &WriteContext,
    asar_buffer: &[u8],
    patched_buffer: &[u8],
    manifest: &Manifest,
    old_backup: Option<&[u8]>,
    old_manifest: Option<&[u8]>,
    logger: &Logger,
) -> Result<Manifest, PatchError> {
    let result = (|| -> Result<Manifest, PatchError> {
        ctx.write(&ctx.data_paths.backup_file, asar_buffer)?;
        let backup_hash = sha256_file(&ctx.data_paths.backup_file)
            .map_err(|err| io_failed(format!("无法校验备份哈希：{err}")))?;
        if backup_hash != sha256_buffer(asar_buffer) {
            return Err(verify_failed("备份哈希校验失败"));
        }
        ctx.write(&ctx.install_paths.asar_path, patched_buffer)?;
        let patched_hash = sha256_file(&ctx.install_paths.asar_path)
            .map_err(|err| io_failed(format!("无法校验补丁后哈希：{err}")))?;
        if patched_hash != sha256_buffer(patched_buffer) {
            return Err(verify_failed("补丁后哈希校验失败"));
        }
        let final_manifest = Manifest {
            backup_sha256: backup_hash,
            patched_sha256: patched_hash,
            ..manifest.clone()
        };
        write_manifest_atomic(&ctx.data_paths.manifest_file, &final_manifest)?;
        Ok(final_manifest)
    })();
    match result {
        Ok(final_manifest) => Ok(final_manifest),
        Err(err) => {
            let failures = run_rollback(ctx, asar_buffer, old_backup, old_manifest, logger);
            if !failures.is_empty() {
                logger.error(
                    "rollback",
                    "回滚步骤存在失败，请检查备份与权限",
                    Some(&json!({ "failures": failures })),
                );
            }
            Err(err)
        }
    }
}
