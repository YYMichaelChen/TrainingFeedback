# TrainingFeedback

> **0.9.0 重构分支**：[产品边界](docs/development-plan.md#090-重构适用规则) · [阶段与接口](docs/releases/0.9.0/design.md) · [工作树流程](docs/development-workflow.md#090-重构工作树)。
> 当前桌面开发版可新建和打开独立的开发数据目录，不读取旧版数据。以下两套工程独立运行。

## 0.9.0 桌面工程 Phase 4

在 Windows x64 上准备 Node.js 24 LTS（含 npm）、Rust stable MSVC、Visual Studio 2022 Build Tools 的 C++ 桌面工具、Windows SDK 和 WebView2 Runtime。安装后新开 PowerShell 7，从重构工作树根目录执行：

```powershell
npm.cmd --prefix web ci
npm.cmd --prefix web run desktop
```

第二条命令由本地 Tauri CLI 启动 Vite 和桌面窗口，不需要单独安装全局 CLI。开发服务器只监听 `127.0.0.1:1420`；如果端口已被占用，先关闭自己的旧开发进程。单独在浏览器打开不是桌面客户端，不会模拟 Rust 数据。

首次使用请在程序和工作树之外选择已有空目录新建，或直接打开[受支持的新版目录](docs/history/README.md#090-重构分支未分发)。下次启动尝试重开上次成功使用的目录。不要选择个人数据或旧版目录。当前没有计划编辑或训练操作界面。

桌面版已内置 36 组动作图文和查询接口，尚未提供动作库页面。[静态检查和本地编译命令](docs/development-workflow.md#桌面开发命令)不依赖旧 Python 客户端。

## 保留的 0.8.25 基线

TrainingFeedback is a new local-first PySide6 training desktop application. It
is intentionally independent from the existing `Exercises@home` application,
database, Streamlit UI, wardrobe data, and submission format.

## Current status

- Application: `0.8.25`
- Database schema: `26`
- Development target: [`0.9.0`](docs/releases/0.9.0/design.md) (rebuild branch only)
- Latest GitHub distribution: [`v0.8.25`](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.8.25)
- Version and candidate status: [`docs/history/README.md`](docs/history/README.md)

## Run

```powershell
python -m venv .venv
.venv\Scripts\pip install -e .
training-feedback
```

## Develop

当前开发遵循 [最小验证政策](docs/development-plan.md#91-release-and-follow-up-boundaries)：
每次更新仅检查可能导致应用打不开的具体风险，最多 3 项，通常 0～1 项；
无此风险时为 0 项。人工测试默认 0 项，其它问题随使用反馈解决。

Install development dependencies as needed:

```powershell
.venv\Scripts\pip install -e .[dev]
```

Do not run bare pytest, default regression profiles or full version suites.
When a concrete startup risk exists, select only the relevant node IDs under
one stable update scope, following [test instructions](tests/README.md).
The test plugin rejects execution without explicit node IDs and enforces the shared
three-case maximum; retained larger historical profile capacities are not permission
to execute more cases.
Documentation-only work uses link/consistency and diff checks, with no app tests.

See the [development workflow](docs/development-workflow.md) for the short
decision, verification and delivery procedure.

## Project layout

- `src/training_feedback/domain/` — pure business rules and value objects (no
  Qt, no SQL).
- `src/training_feedback/application/` — use-case services coordinating domain
  workflows and repositories.
- `src/training_feedback/data/` — SQLite repositories, supported migrations,
  data-root lifecycle, backup/recovery, bundled catalog source and current
  export/import file handling. SQL is only allowed here.
- `src/training_feedback/ui/` — PySide6 pages and dialogs (no SQL).
- `src/training_feedback/app.py` / `bootstrap.py` / `main.py` — composition
  root, startup coordination, and the Qt entry point.
- `tests/` — pytest suite; always uses temporary databases.

## Package and install

Windows installation packages are distributed through this repository's
[GitHub Releases](https://github.com/YYMichaelChen/TrainingFeedback/releases).
Download the Setup executable for the required version and run it to install or
update. The application also checks the latest stable Release after opening and
can download, verify and hand its Setup to the installer after the client exits.

The Windows build first produces a PyInstaller directory layout. The verified
build environment and pinned toolchain are recorded in
`packaging/requirements-build.txt`; with those installed, run:

```powershell
pwsh -File packaging/build.ps1
```

For a normal Windows installation package, install Inno Setup 6 on the build
machine and run:

```powershell
pwsh -File packaging/build.ps1 -Installer
```

The optional `-ISCC 'C:\Path\to\ISCC.exe'` parameter selects an explicit Inno
Setup compiler. The result is
`dist/installer/TrainingFeedback-<version>-Setup.exe`. Distribute that single
Setup.exe to users; they do not need Python, the repository, or PyInstaller. An
adjacent `*.build-manifest.json` records the Setup.exe hash and the complete
payload manifest for release verification.

Record the actual Authenticode status of each Setup.exe. An unsigned local build
may show an unknown-publisher warning; public distribution requires a trusted
signature under the packaged-acceptance runbook.

The build interpreter resolves to `-Python <path>` when given, then
`.venv\Scripts\python.exe` (standard venv), then `.venv\python.exe` (Conda
layout). The build verifies both pinned packaging dependencies and the
declared Python/PySide6 baseline, isolates binary discovery from unrelated
developer-tool `PATH` entries, and writes
`dist/TrainingFeedback.build-manifest.json` with versions, source revision,
and artifact hashes.

The entry point is `dist/TrainingFeedback/TrainingFeedback.exe`; move or copy
the whole `dist/TrainingFeedback/` directory together. User data always lives
in the separately chosen data root, never in the program directory.

The Setup.exe uses a stable application identity and installs per-user by
default to `%LocalAppData%\Programs\TrainingFeedback`. Running a newer Setup.exe
over the existing installation performs a standard in-place upgrade: it closes
the running app when needed, replaces only the program payload, and keeps the
Start Menu shortcut. Uninstall removes the installed program and shortcuts, but
does not remove the locator or the selected data root. The data root therefore
survives upgrades and uninstalls and can be selected again after reinstalling.

The installer is intentionally not a source-code updater. The release flow is:
build a new Setup.exe, attach it to the matching GitHub Release, then run it on
the user's machine.

Building an installer does not trigger a manual acceptance checklist. Any
permitted startup check uses an isolated temporary profile and synthetic root;
see the [packaged acceptance runbook](docs/packaged-acceptance-runbook.md).
Build manifests identify the exact source revision and payload. Independent
Windows acceptance begins only on an explicit public-release request; external
content review, W4 and personal-data transition have separate gates in the
[product specification](docs/development-plan.md#9-delivery-gates).

## Documentation

Use the [documentation index](docs/README.md) to find the authoritative product
specification, procedures, release design, current identity map and historical
evidence. Active release tasks, when Planscope is initialized locally, are in
`.planning/INDEX.md` and its linked PLAN. A fresh clone does not need
`.planning/` to use the tracked project documentation.
