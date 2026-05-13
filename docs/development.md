# 本地开发指南

## 前置依赖

- **macOS 13+**（目标平台同时也是开发平台）
- **Xcode Command Line Tools**：`xcode-select --install`
- **Rust stable** 1.75+：`rustup install stable`
- **Node 20+**（前端）
- **Tauri CLI**：`cargo install tauri-cli --version "^2.0"`

## 克隆 & 首次初始化

```bash
git clone git@github.com:junhey/tool-helper.git
cd tool-helper

# Rust workspace 编译检查
cargo check --workspace

# 一次性初始化 Tauri 配置（首次）
# ⚠️ 这一步尚未在仓库里跑过，首个开发者跑完后 commit 生成的 tauri.conf.json
cargo tauri init
```

## 日常开发

```bash
# 启动开发模式（热重载）
cargo tauri dev

# Rust 侧单元测试
cargo test --workspace

# Lint
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

## 权限授权（首次开发 / 新签名）

开发时 App 的 codesign 身份会频繁变，macOS 会要求反复授权：

1. **屏幕录制（Snap 模块需要）**：系统设置 → 隐私与安全性 → 屏幕录制 → 勾选 `tool-helper`
2. **辅助功能（Finder+ "退出 App" 动作需要）**：系统设置 → 隐私与安全性 → 辅助功能 → 勾选 `tool-helper`
3. **输入监控（全局快捷键需要）**：系统设置 → 隐私与安全性 → 输入监控 → 勾选 `tool-helper`

> 每次重编/换签名后，可能需要在上述列表中 **删除 → 重新添加**。

## 发布打包（本地）

```bash
# 生成未签名 DMG（快速本地试装）
cargo tauri build --bundles dmg

# 带签名 + 公证需要 Apple Developer ID 证书 + 环境变量
export APPLE_SIGNING_IDENTITY="Developer ID Application: Your Name (TEAMID)"
export APPLE_ID="your@apple.id"
export APPLE_PASSWORD="app-specific-password"
export APPLE_TEAM_ID="TEAMID"
cargo tauri build --bundles dmg
```

## 模块开发（内置三件套以外新加）

1. 在 `crates/` 下 `cargo new --lib module-xxx`
2. 在 `Cargo.toml` 的 `[workspace].members` 加一项
3. 实现 `tool_helper_core::Module` trait
4. 用 `register_module!(|| Box::new(YourModule::new()));` 编译期注册
5. 在 `crates/tool-helper-app/Cargo.toml` 的 `[dependencies]` 里加依赖（触发 `inventory` 收集）

设计细节见 [SPEC.md](../SPEC.md) §5。

## 目录约定

```
crates/tool-helper-app      ← Tauri 主程序（入口、模块编排）
crates/tool-helper-core     ← Module trait、ModuleContext、inventory 登记
crates/module-*             ← 三个内置模块
apps/ui                     ← 前端（主窗口 / 设置 / 模块管理 UI）
scripts                     ← 打包/签名脚本
docs                        ← 架构与开发文档
```

## 常见问题

- **`cargo check` 报 `tauri` 找不到**：这是预期，主程序里 Tauri 依赖被临时注释，等 `cargo tauri init` 后启用。
- **全局快捷键首次注册失败**：到"输入监控"授权，重启 App。
- **钉屏浮窗切到全屏 App 消失**：确认 `collectionBehavior` 已包含 `.canJoinAllSpaces`（objc2 手动调，见 `module-snap`）。
