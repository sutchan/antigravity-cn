// src/main.rs v2.0.0
// 薄入口：把命令行参数交给 CLI 分发并透传退出码。

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = antigravity_cn::cli::run(&args);
    std::process::exit(code);
}
