# 版本与支持范围

[0.9.0 重构记录](history/0.9.0.md#首批桌面接口约定)只保留历史设计；当前行为以[产品规范](product.md)为准，应用版本以 [Cargo.toml](../src-tauri/Cargo.toml) 为版本源。数据库和文件合同按[升版规则](product.md#131-application-versions-and-schema-changes)独立定版。

| 阶段 | 桌面应用 | 支持的根格式 | 数据库 schema | 动作内容及计划／证据合同 |
| --- | --- | --- | --- | --- |
| Phase 12 后 · 桌面正式版 · 计划编辑与训练保护、文件交接及图片浏览 | `0.9.8` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 计划页面隐藏时收起新增菜单并隔离退出键 | `0.9.8-dev.26` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 图片支持滚轮缩放、双击切换与适应比例显示 | `0.9.8-dev.25` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 突出当前训练步骤的按计划完成操作 | `0.9.8-dev.24` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 窄窗口限制计划核对栏展开高度，保留正文空间 | `0.9.8-dev.23` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按草稿状态突出保存预览或首个校验问题 | `0.9.8-dev.22` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 首页待反馈标题显示当前页场次及更多提示 | `0.9.8-dev.21` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 明确升级底稿须修改处方后再导入 | `0.9.8-dev.20` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按来源列出未保存输入并允许单项保存后返回 | `0.9.8-dev.19` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 区分计划写入成功与后续列表刷新失败 | `0.9.8-dev.18` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 处理请求期间保护页面与数据目录切换 | `0.9.8-dev.17` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 仅已启用的旧版计划参与内置去重 | `0.9.8-dev.16` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 减少计划与记录预览 IPC 传输，原始 JSON 仅用于后端保存 | `0.9.8-dev.15` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 导出预核算完整容量、复用媒体并由桌面原子写入记录与流式 ZIP | `0.9.8-dev.14` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 放大时复用原图地址，冻结缩略图直接读取已存资源 | `0.9.8-dev.13` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按数据目录缓存未结束会话并在写事务内复核版本 | `0.9.8-dev.12` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按需加载计划页，合并列表请求并只查询摘要 | `0.9.8-dev.11` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 切页、暂停或退出前可明确保存当前训练记录或计划草稿 | `0.9.8-dev.10` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 训练状态过期后可确认并在页内重新读取 | `0.9.8-dev.9` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按成员和剂量组路径定位计划校验问题 | `0.9.8-dev.8` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按节点撤销和重做动作替换与执行设置，保留训练量和备注 | `0.9.8-dev.7` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 主要部位筛选与卡片展示使用相同口径 | `0.9.8-dev.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 导出记录只引用可用图片与附件并按身份去重 | `0.9.8-dev.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 锁定计划切换并区分写入与刷新结果 | `0.9.8-dev.4` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 区分解散动作组与删除整组，保留成员输入 | `0.9.8-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 计划差异分别显示修改前后的训练单位 | `0.9.8-dev.2` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 内置图更新后按精确版本复用已冻结的计划原图 | `0.9.8-dev.1` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 桌面正式版 · 更新 50 张动作指导图、默认启用两套普拉提计划、精简训练与计划界面并保护未保存输入 | `0.9.7` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 臀腹和臀腿普拉提默认可直接训练，支持删除、重新添加和复制修改 | `0.9.7-dev.45` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · [50 张动作指导图](../content/image-prompts/remake-review.md)完成本轮重制，换入 32 张成图，沿用 18 张 | `0.9.7-dev.43` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 桌面正式版 · 16:9 物理像素窗口适配、动作库返回定位、NSIS 取消整包压缩及两张动作指导图更新 | `0.9.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发候选 · 更新侧卧内侧抬腿对照图与宽距深蹲扭转示意图（含返修替换） | `0.9.6-dev.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 补记 · 从动作详情返回时保留列表分页并恢复原卡片位置与焦点 | `0.9.6-dev.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 补记 · 按物理像素设置桌面窗口并限制在当前显示器工作区内 | `0.9.6-dev.4` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 离线安装包取消整包压缩 | `0.9.6-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 16:9 九档窗口与响应式布局 | `0.9.6-dev.2` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 工作区与文档清理 | `0.9.6-dev.1` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 首个桌面正式版 · 50 个动作与两套普拉提计划 | `0.9.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |

0.9.7 开发过程：dev.1 至 dev.44 完成[重制清单](../content/image-prompts/remake-review.md)与模板引用修正；dev.45 加入默认可用计划；dev.46 至 dev.54 按[界面交接单](development-plan.md)实施并返修。0.9.7 的开发版表项只保留分发记录对应的版本；各次变更见 Git 历史，不表示按区间支持。

`0.9.0-dev.2` 至 `0.9.5-dev.3` 均为重构开发候选，不是兼容基线；逐阶段身份由 Git 历史追溯。

[0.9.8](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.8) 为当前桌面正式版，前序 0.9.7 可沿用根格式 1、schema 3 与表列合同。源码 ffad846ff25a4cd0cdc01b57c939d12ad54c5cf7，Windows x64 NSIS，含离线 WebView2。

- [TrainingFeedback.Desktop_0.9.8_x64-setup.exe](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.8/TrainingFeedback.Desktop_0.9.8_x64-setup.exe) 未签名，373420502 字节，SHA-256 1d8d09aee6b4ecdaa75d0486093d93a1d3e74788a36efff4fd588e90e683d97b，公开附件大小及摘要一致。
- 构建主程序未签名，77911552 字节，SHA-256 d9f59526aa0ef39812775702da21e942512ae7858949dc4663a4b99ad04014f7。静态检查与构建通过，未安装或运行客户端，未作独立验收。

[0.9.7](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7) 为前序桌面正式版，沿用前序正式版 [0.9.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6) 的桌面根格式 `1`、数据库 schema `3`、动作内容 `pilates-1` 及计划／证据合同 `1`；不迁移旧库或早期开发库，不承诺开发版兼容。更新入口只打开发布页，不执行自动安装。

### 0.9.7 Windows x64 正式版构建记录
- [正式版 v0.9.7](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7) 已设为 latest，标签对应构建源码 `c92dcdb6f58fba971a5db768401d0efe4d3dbe89`。使用[打包脚本](../packaging/build.ps1) `-Installer` 生成当前用户 NSIS 安装包，含离线 WebView2。
- `TrainingFeedback Desktop_0.9.7_x64-setup.exe`，373317078 字节，未签名，SHA-256 `fd1eb9f54ea8db35241d2aa58189e94c5f5593920ff98b731bc0ac9dbf48d48d`。GitHub [唯一公开附件](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.7/TrainingFeedback.Desktop_0.9.7_x64-setup.exe) 大小及摘要一致，下载地址 HEAD 返回 200。
- 构建目录主程序未签名，77808128 字节，SHA-256 `b2a18239fd5a11e47f8ddf4647063b6148cdabc3c0a92b40a749aeb054346ecb`。本机从 `0.9.7-dev.45` 静默覆盖安装，退出码 0，注册表和主程序版本均为 `0.9.7`。安装后主程序 SHA-256 `77d5661f6fa17544735664fdb8572807c906fa67a4cd3d924db405af8914bc7c`；逐字节比较仅 Tauri 包类型标记 `UNK` → `NSS` 三字节不同。
- 文档检查、TypeScript、Vite、Rust release 编译及 NSIS 打包通过。应用自动测试与人工测试均 0 项，未启动客户端，未进行独立安装验收、视觉验收或外部专业内容审核。未扩大公开兼容承诺。

### 0.9.7-dev.45 Windows x64 构建记录

- 预发布构建，源码 `caad4f0c439e4b319e30163f7654c0f379f11e1a`。构建输入无未提交改动。使用[打包脚本](../packaging/build.ps1)和 `-Installer` 生成当前用户安装的 NSIS 安装包，包含 WebView2 离线安装程序。
- 安装包 `TrainingFeedback Desktop_0.9.7-dev.45_x64-setup.exe`，373365234 字节，未签名。SHA-256 为 `179431f3d4cfc0bfdf59489e86b5a9a3a51d253c912ae939e1917d1fbce761ec`。
- 主程序 `training-feedback-desktop.exe`，77856256 字节，未签名。SHA-256 为 `8d379050d0c619885e21cd3e737de23e09ec1a7fee1a0913c45ea8a65af33020`。
- 相比上次预发布安装包 0.9.7-dev.43，修复两套内置普拉提计划的失效动作引用，默认补齐两套内置计划并支持移除、重新添加和复制修改。根格式 `1`、数据库 schema `3`、动作内容 `pilates-1`、动作指导 `v1` 和计划／证据合同 `1` 不变。
- `check_docs.py`（25 篇文档）、TypeScript、Vite、Rust release 编译和内置图文及计划引用构建检查通过。应用自动测试和人工测试均为 0 项，未进行独立安装验收、GUI 视觉验收或外部专业内容审核，不声明正式发布或公开兼容。
- [GitHub Release v0.9.7-dev.45](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7-dev.45) 于 2026-12-28 预发布，标签指向上述构建源码，v0.9.6 保持 latest。Release ID 为 `500725534`，唯一公开附件 [TrainingFeedback.Desktop_0.9.7-dev.45_x64-setup.exe](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.7-dev.45/TrainingFeedback.Desktop_0.9.7-dev.45_x64-setup.exe) 的 ID 为 `957912736`。公开更新说明与发布稿一致，附件大小和 SHA-256 与本地一致，下载链接的 HEAD 请求返回 HTTP 200。
- 经用户授权，用上述本地安装包在本机执行 NSIS 静默覆盖安装（`/S`，退出码 `0`），覆盖原 `0.9.7-dev.43` 安装。注册表 `DisplayVersion` 与 `D:\Program Files\TrainingFeedback Desktop\training-feedback-desktop.exe` 的 `FileVersion` 均为 `0.9.7-dev.45`，文件长度 77856256 字节；安装后未启动客户端，实际启动与界面行为未经观察。

### 0.9.7-dev.43 Windows x64 构建记录

- 预发布构建，源码 `cbb73d780c368cc727d2a09c731622909c59d2f2`。构建输入无未提交改动，未跟踪的制图工作文件和样图未纳入构建。使用[打包脚本](../packaging/build.ps1)和 `-Installer` 生成当前用户安装的 NSIS 安装包，包含 WebView2 离线安装程序。
- 安装包 `TrainingFeedback Desktop_0.9.7-dev.43_x64-setup.exe`，373221874 字节，未签名。SHA-256 为 `e2483915ad665404402c164a47777e85c4f3c753dfd9931e625c3fdee18dd010`。
- 主程序 `training-feedback-desktop.exe`，77712896 字节，未签名。SHA-256 为 `ec2d534a48ce661c6b98b074c973afd0fd81b5a60117701027c2ed5433172e97`。
- 相比上次安装包 0.9.6，50 张内置动作图均已更新。根格式 `1`、数据库 schema `3`、动作内容 `pilates-1`、动作指导 `v1` 和计划／证据合同 `1` 不变。
- 首次下载 NSIS 超时，重试后完成打包。TypeScript、Vite、Rust release 编译和内置图文构建检查通过。构建目录含 50 个动作条目和 50 张缩略图，图片路径、图片与内容指纹均与源码清单一致。
- 应用自动测试和人工测试均为 0 项。未安装或启动候选，未进行独立安装验收或外部专业内容审核，不声明正式发布或公开兼容。
- [GitHub Release v0.9.7-dev.43](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7-dev.43) 于 2026-12-28 预发布，标签指向上述构建源码，v0.9.6 保持 latest。Release ID 为 `500344481`，唯一公开附件 [TrainingFeedback.Desktop_0.9.7-dev.43_x64-setup.exe](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.7-dev.43/TrainingFeedback.Desktop_0.9.7-dev.43_x64-setup.exe) 的 ID 为 `956161073`。公开更新说明与发布稿一致，附件大小和 SHA-256 与本地一致，下载链接的 HEAD 请求返回 HTTP 200。

### 0.9.6 Windows x64 构建记录

- 源码 `07049c19d432378901dd218c952ea70e29d74342`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6_x64-setup.exe`，378734550 字节，未签名。SHA-256：`8f8416f81bd943b3818a5e6d3c244788dbea6b4315c85bc805087cba9d087169`。
- TypeScript、Vite、Rust check/release 编译、文档链接与身份核对和 NSIS 打包通过。应用自动测试、人工测试均为 0 项；未安装或启动此构建，未进行 GUI 视觉验收、独立安装验收或外部专业内容审核。
- [GitHub Release v0.9.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6) 于 2026-12-19 发布为正式版并设为 latest，标签目标为上述构建源码。Release ID `488779877`，唯一公开附件 `TrainingFeedback.Desktop_0.9.6_x64-setup.exe`，附件 ID `904422769`；公开大小与 SHA-256 和本地一致。

### 0.9.6-dev.6 Windows x64 构建记录

- 源码 `4fe8ff713a34d0eacc27979fdef97e2d9819345d`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6-dev.6_x64-setup.exe`，378735086 字节，未签名。SHA-256：`cf1fc61b3669549603fe377858c3b733578f5964f2f2fbc3859be40a9af955cf`。
- TypeScript、Vite、Rust fmt/check/release 编译、文档链接与身份核对、内置图文哈希校验和 NSIS 打包通过。应用自动测试、人工测试均为 0 项；未安装或启动候选，未进行 GUI 视觉验收，不认证客户端行为、安装验收或公开兼容。
- [GitHub Release v0.9.6-dev.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6-dev.6) 于 2026-12-19 发布为预发布，标签目标为上述构建源码，不设为 latest。Release ID `488761839`，唯一公开附件 `TrainingFeedback.Desktop_0.9.6-dev.6_x64-setup.exe`，附件 ID `904361945`；公开大小与 SHA-256 和本地一致，0.9.5 保持 latest。

### 0.9.6-dev.2 Windows x64 构建记录

- 源码 `6ddbeb711de30f31b33f8ce803e1a3f6b8ff77c0`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6-dev.2_x64-setup.exe`，373691822 字节，未签名。SHA-256：`e90efb9b682cf978e507f6054b91df90d2315c9bc85099040287f24aa6f7b259`。
- TypeScript、Vite、Rust release 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未安装或启动候选，未进行 GUI 视觉验收，不认证客户端行为、安装验收或公开兼容。
- [GitHub Release v0.9.6-dev.2](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6-dev.2) 于 2026-12-18 发布为预发布，标签目标为上述构建源码，不设为 latest。Release ID `488080133`，唯一公开附件 `TrainingFeedback.Desktop_0.9.6-dev.2_x64-setup.exe`，附件 ID `901682088`；公开大小与 SHA-256 和本地一致，0.9.5 保持 latest。

### 0.9.6-dev.1 Windows x64 构建记录

- 源码 `87ab12561e2ebd15d83b1cd8b3b0c01ae2f3969e`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6-dev.1_x64-setup.exe`，373683604 字节，未签名。SHA-256：`aa269b8a04fc325e74442392e4d7fd6cd07a324b1a79eeb9377e115c3c867b85`。
- 文档、TypeScript、Vite、Rust release 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未安装或启动候选，不认证客户端行为、安装验收或公开兼容。未上传 GitHub Release。

### 0.9.5 Windows x64 构建记录

- 源码 `5ced740181ba7d899bb2a4eddd6cc9a5c7c73a24`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.5_x64-setup.exe`，373681681 字节，未签名。SHA-256：`6a9b4bc478166726bab442322ce8e316569741d6be8ca18129f8e1aa0b45732d`。
- 文档、TypeScript、Rust 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未进行安装验收或专业内容审核。

## 已分发旧版

- 旧 Python 客户端最后分发版为 [v0.8.25](history/0.8.25.md)。旧客户端、早期开发记录、合同与测试样例均由 Git 历史追溯。
- 当前产品的新版本按[版本规则](product.md#13-version-retention-and-development-data-policy)维护，不把候选结果移作其他构建的证明。
