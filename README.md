# TrainingFeedback

Windows 离线训练记录应用。桌面版使用 Tauri 2、Rust 和 React。[下载桌面版 0.9.5](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.5)。不接管旧 Python 客户端的数据。

在计划页打开「内置计划 / 导入 / 导出计划文件」，可预览臀腹或臀腿普拉提计划。确认后保存为草稿，不会自动启用。

在动作库选择内置动作，或从「导入自定义动作」下载模板、复制 AI 改写提示词，导入一份 JSON 或 Markdown 指导和一张 PNG、JPG、JPEG 或 WebP 示意图。自定义动作可替换图文或删除，已有计划和训练保留原图文。

详情顶部的「用于计划」把动作加入草稿；计划仍需保存、预览并确认启用。训练页可开始、恢复训练，查看历史、填写次日反馈和导出证据。设置页可更换数据目录、备份和打开发布页。

**[桌面重构交付记录](docs/history/0.9.0/design.md)** · [文档首页](docs/README.md) · [版本与支持范围](docs/history/README.md)

## 启动桌面开发版

准备 Windows x64、Node.js 24 LTS（含 npm）、Rust stable MSVC、Visual Studio 2022 Build Tools 的 C++ 桌面工具、Windows SDK、WebView2 Runtime 和 PowerShell 7。安装后新开终端，在仓库根目录执行：

```powershell
npm.cmd --prefix web ci
npm.cmd --prefix web run desktop
```

第二条命令通过项目自带的 Tauri CLI 启动 Vite 和桌面窗口。开发服务器只监听 `127.0.0.1:1420`。单独打开浏览器不能调用桌面服务。

在程序和工作树外选择空目录新建，或打开受支持的新版开发目录。不要选择个人数据或旧版目录。下次启动尝试重开上次成功选用的目录。

[开发与静态检查命令](docs/development-workflow.md#桌面开发命令)只服务当前桌面版。旧 Python 客户端已退役，其源码由 Git 历史追溯；最近旧版分发见[发布记录](docs/history/legacy.md)。
