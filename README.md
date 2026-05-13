# tool-helper

> macOS 模块化效率工具盒。把剪贴板、截图钉屏、聚焦搜索这些日常碎片操作收进一个共享快捷键体系、共享设置、共享数据沙箱的壳里。

**状态**：🚧 v0.1 MVP 开发中

[![CI](https://github.com/junhey/tool-helper/actions/workflows/ci.yml/badge.svg)](https://github.com/junhey/tool-helper/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-blue)

## 模块

| 模块 | 功能 | 默认快捷键 | 对标 |
|---|---|---|---|
| **Clipboard** | 剪贴板历史（文本 + 小 PNG，敏感字段排除，SQLCipher 加密） | `⌥⌘V` | Clipy / Maccy |
| **Snap** | 区域截图 → 跨 Space 钉屏浮窗 | `⌃⌥A` 截图 / `F3` 钉屏 | Snipaste |
| **Finder+** | 应用启动器 + mdfind 文件搜索 + 系统动作 | `⌥Space` | Raycast / Alfred |

## 技术栈

- **Tauri v2** (Rust 后端 + Web 前端)
- **macOS 13+ only**
- 原生层：objc2 + screencapturekit-rs
- 存储：SQLCipher（Keychain 派生密钥）
- 分发：Apple Developer ID 签名 + Notarization + DMG

## 文档

- [SPEC.md](SPEC.md) — 完整需求规格
- [docs/architecture.md](docs/architecture.md) — 架构图与设计决策
- [docs/development.md](docs/development.md) — 本地开发指南
- [NOTICE](NOTICE) — 第三方引用声明

## 快速开始（开发）

```bash
# 前置：Rust 1.75+、Node 20+、Xcode CLT
git clone git@github.com:junhey/tool-helper.git
cd tool-helper

# 安装前端依赖（apps/ui 待初始化）
cd apps/ui && npm install && cd ../..

# 开发模式运行
cargo tauri dev
```

## License

MIT — 见 [LICENSE](LICENSE)。
