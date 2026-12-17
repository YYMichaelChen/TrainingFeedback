# 桌面开发流程

[桌面重构记录](history/0.9.0/design.md)说明交付范围，[产品规范](development-plan.md)决定行为，[版本映射](history/README.md)记录实际支持范围。

## 0.9.0 重构工作树

- 在 `feature/0.9.0-rebuild` 的独立工作树实施，原目录留给 `main`。不复制其他工作树的未提交文件或 `.planning/`，不从 `main` 重建已有重构分支。
- 开工先核对分支、工作区和任务。微小改动直做；恢复用已安装 Planscope 的 `plan.py brief --git`。本地 `PLAN.md` 管当前阶段、任务、阻塞和下一步，更新后 `sync`；结构变化再做 `compact` 和 `doctor`。
- 新克隆没有本地计划时，核对远端分支、已归档阶段和实际代码，按需 `init --local`。只为在做的任务或明确版本开启计划，不按应用版本推测进度或重开已归档版本。
- `web/` 只处理展示与交互，经类型化 IPC 调用。`src-tauri/` 中桌面适配层编解码，应用层协调，领域规则不依赖 Tauri 或 SQLite，存储层独占 SQL。旧 Python 客户端已退役，不属于当前源码或构建输入。
- 每阶段完成时更新阶段表，独立提交，经授权推送同名分支。本地工作树不是备份。合并、打包、标签和 Release 分别授权。

## 桌面开发命令

按 [Windows 前置条件](../README.md#启动桌面开发版)准备环境。在仓库根使用 PowerShell 7。锁文件入库，依赖和构建输出不入库；非有意升级不重建锁文件。

| 目的 | 命令 |
| --- | --- |
| 还原前端依赖与本地 CLI | `npm.cmd --prefix web ci` |
| 启动开发窗口 | `npm.cmd --prefix web run desktop` |
| TypeScript 静态检查 | `npm.cmd --prefix web run check` |
| Rust 格式与编译检查 | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` 和 `cargo check --locked --manifest-path src-tauri/Cargo.toml` |
| 前端生产资源 | `npm.cmd --prefix web run build` |
| 本地 Windows 可执行文件，不生成安装包 | `pwsh -NoProfile -File packaging/build.ps1` |
| 仅经单独授权构建 NSIS 候选 | `pwsh -NoProfile -File packaging/build.ps1 -Installer` |

桌面编译嵌入前端资源和内置图文。应用版本取自 `src-tauri/Cargo.toml`，通过 `get_app_info` 显示。正式文档用 Phase 5 等阶段名；`P0`～`P3` 只作优先级。

## 验证一次更新

1. 先读差异，按[产品规范 §9.1](development-plan.md#91-release-and-follow-up-boundaries)说明具体启动失败因果和所选场景。无风险不跑应用测试，不做客户端自动操作。
2. 应用测试只选当前源码中与具体启动风险直接相关的检查，使用隔离合成数据。一次更新共用一个范围，记录实际结果和重跑次数；不运行完整套件，不为退役客户端保留或补跑测试。
3. 静态检查按改动选择上表命令及 `git diff --check`。文档、源码引用或身份变化执行 `python packaging/check_docs.py`（Python 3.12+）；修改 Python 时对变更文件做 Ruff 检查。静态检查不夹带功能场景。
4. 报告变更、检查数、实际结果、已知问题、版本影响和候选限制。未运行、取消要求和通过分开，不给用户追加回归清单。

## 版本轮换与交付
- 交付开发安装包前，先与上一次交付的安装包核对版本。只要应用内容有变化（包括配色、布局和图片显示），新包的应用版本就必须更高；同一目标版本递增 `dev.N`，已升版不重复递增。仅相同源码和构建配置的重复打包可沿用原号。

- 按事件区分开发、候选、GitHub 分发、正式发布和公开支持。任何组合不增加验证额度。按[版本政策](development-plan.md#131-application-versions-and-schema-changes)同次更新版本源、锁文件、支持组合及受影响的内容与合同身份。
- 只有明确要求才构建候选。按[交付手册](packaged-acceptance-runbook.md)记录准确源码、产物、哈希、签名、限制和实际结果。GitHub Release 是默认分发渠道，不是正式兼容声明。
- 轮换前盘点仍被引用的规范、样例、合同、升级入口和真实证据。旧版设计归 `docs/history/<version>/`，不在现行规范累加实施日志。删除前核对依赖，不自动处理真实用户目录或个人材料。
- 版本收尾先核实范围，将持久规则和证据归位；本地生成 `SUMMARY.md`，更新状态及关闭清单，`doctor` 后 `close <version>`。阶段完成不关闭整个版本。
