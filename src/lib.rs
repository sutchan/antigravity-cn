// src/lib.rs v2.0.0
// antigravity-cn 库入口：统一声明共享模块并导出核心 API，二进制 agcn 与集成测试复用。

pub mod asar;
pub mod asar_pack;
pub mod atomic;
pub mod audit;
pub mod baseline;
pub mod build_patch;
pub mod check_version;
pub mod cli;
pub mod errors;
pub mod fixtures;
pub mod hash;
pub mod inject_build;
pub mod inspect;
pub mod install;
pub mod js_sanity;
pub mod locale;
pub mod locale_validate;
pub mod logger;
pub mod main_literals;
pub mod manifest;
pub mod paths;
pub mod process_check;
pub mod review_lexicon;
pub mod time;
pub mod uninstall;
pub mod zip;

pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");
