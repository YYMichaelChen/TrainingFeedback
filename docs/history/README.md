# 版本与支持范围

## 桌面正式版与重构历史

[Phase 1–12 重构接口记录](0.9.0/design.md#首批桌面接口约定)保留阶段设计；当前行为以[产品规范](../development-plan.md)为准，应用版本以 [Cargo.toml](../../src-tauri/Cargo.toml) 为版本源。0.9.0 是重构计划名；数据库和文件合同按[升版规则](../development-plan.md#131-application-versions-and-schema-changes)独立定版。

| 阶段 | 桌面应用 | 支持的根格式 | 数据库 schema | 动作内容及计划／证据合同 |
| --- | --- | --- | --- | --- |
| Phase 12 后 · 首个桌面正式版 · 50 个动作与两套普拉提计划 | `0.9.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](../development-plan.md#内容审核与启用) |
| Phase 12 后 · 莫奈、Nebula 与刻晴主题、固定 4:3 窗口、动作库布局与缩略图 | `0.9.5-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](../development-plan.md#内容审核与启用) |
| Phase 12 后 · 计划模板与另存为 | `0.9.5-dev.2` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](../development-plan.md#内容审核与启用) |
| Phase 12 后 · 动作库简化 | `0.9.5-dev.1` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](../development-plan.md#内容审核与启用) |
| Phase 12 | `0.9.4-dev.12` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；计划与证据合同均为 `1` |
| Phase 11 | `0.9.4-dev.11` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；计划与证据合同均为 `1` |
| Phase 10 | `0.9.4-dev.10` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；计划与证据合同均为 `1` |
| Phase 9 | `0.9.3-dev.9` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；外部合同未接入 |
| Phase 8 | `0.9.3-dev.8` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；外部合同未接入 |
| Phase 7 | `0.9.3-dev.7` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；外部合同未接入 |
| Phase 6 | `0.9.2-dev.6` | `training-feedback.desktop`，格式 `1` | [仅 `2`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；外部合同未接入 |
| Phase 5 | `0.9.1-dev.5` | `training-feedback.desktop`，格式 `1` | [仅 `1`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；外部合同未接入 |
| Phase 4 | `0.9.1-dev.4` | `training-feedback.desktop`，格式 `1` | [仅 `1`](../../src-tauri/src/storage/mod.rs) | [动作内容 `070-illustrated-3`](../../content/catalog.json)；外部合同未接入 |
| Phase 3 | `0.9.1-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `1`](../../src-tauri/src/storage/mod.rs) | 均未接入 |
| Phase 2 | `0.9.0-dev.2` | 无 | 无 | 均未接入 |

[0.9.5](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.5) 为桌面正式版基线，仅接管格式 1、schema 3 的桌面根，不迁移旧库或早期开发库，不承诺开发版兼容。更新入口只打开发布页，不执行自动安装。

### 0.9.5 Windows x64 构建记录

- 源码 `5ced740181ba7d899bb2a4eddd6cc9a5c7c73a24`，使用[打包脚本](../../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.5_x64-setup.exe`，373681681 字节，未签名。SHA-256：`6a9b4bc478166726bab442322ce8e316569741d6be8ca18129f8e1aa0b45732d`。
- 文档、TypeScript、Rust 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未进行安装验收或专业内容审核。

## 已分发旧版

- 旧 Python 客户端最后分发版为 [v0.8.25](0.8.25/github-release-2026-10-20.md)。
- [旧版发布入口](legacy.md)只保留最近分发身份；旧客户端、早期开发记录、历史设计、合同与测试样例均由 Git 历史追溯。
- 当前产品的新版本按[版本规则](../development-plan.md#13-version-retention-and-development-data-policy)维护，不把候选结果移作其他构建的证明。
