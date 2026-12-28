# TrainingFeedback

Windows 离线训练记录应用。桌面版使用 Tauri 2、Rust 和 React。[下载桌面版 0.9.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6)。不接管旧 Python 客户端的数据。

开发版首次打开训练数据目录后，可在训练页直接预览臀腹或臀腿普拉提并确认开练。在计划页可复制为独立草稿，也可删除内置计划，之后从「新增计划」重新添加。删除不影响训练历史。

在动作库选择内置动作，或从「导入自定义动作」下载模板、复制 AI 改写提示词，导入一份 JSON 或 Markdown 指导和一张 PNG、JPG、JPEG 或 WebP 示意图。自定义动作可替换图文或删除，已有计划和训练保留原图文。

详情顶部的「用于计划」把动作加入草稿；计划仍需保存、预览并确认启用。训练页可开始、恢复训练，查看历史、填写次日反馈和导出证据。设置页可更换数据目录、备份和打开发布页。

**[文档首页](docs/README.md)** · [产品规范](docs/product.md) · [版本与支持范围](docs/versions.md)

## 启动桌面开发版

准备 Windows x64、Node.js 24 LTS（含 npm）、Rust stable MSVC、Visual Studio 2022 Build Tools 的 C++ 桌面工具、Windows SDK、WebView2 Runtime 和 PowerShell 7。安装后新开终端，在仓库根目录执行：

```powershell
npm.cmd --prefix web ci
npm.cmd --prefix web run desktop
```

第二条命令通过项目自带的 Tauri CLI 启动 Vite 和桌面窗口。开发服务器只监听 `127.0.0.1:1420`。单独打开浏览器不能调用桌面服务。

在程序和工作树外选择空目录新建，或打开受支持的新版开发目录。不要选择个人数据或旧版目录。下次启动尝试重开上次成功选用的目录。

[开发与静态检查命令](docs/development.md#桌面开发命令)只服务当前桌面版。旧 Python 客户端已退役，其源码由 Git 历史追溯；最近旧版分发见[发布记录](docs/history/0.8.25.md)。
