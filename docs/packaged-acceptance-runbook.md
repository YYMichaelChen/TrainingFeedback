# 安装包与独立验收

桌面重构尚无安装候选。以下是交付边界，不是构建授权；不执行旧客户端的打包脚本。软件验证一律遵守[产品规范 §9.1](development-plan.md#91-release-and-follow-up-boundaries)。

## 候选与分发

1. 按[开发流程](development-workflow.md)确认授权、源码提交和工作树状态，记录应用、根格式、数据库、内容、计划和证据合同版本。含未提交改动的构建仅作预览。
2. 保存候选、构建清单、文件名、大小、SHA-256、实际签名状态和已知限制。安装目录与数据隔离，构建不授权安装、迁移、删除或发现个人数据。
3. 获授权后向匹配版本的 GitHub Release 上传已识别的安装包和说明。发布后核对公共响应中的标签、资产、大小、指纹和下载地址。发布不等于正式支持或安装验收。
4. 旧客户端只识别稳定标签 `v<MAJOR>.<MINOR>.<PATCH>` 下唯一的 `TrainingFeedback-<version>-Setup.exe`。桌面安装身份、签名和更新交接须先按阶段计划确定，不能因此直接覆盖旧安装。

## 桌面版安装和更新边界

新安装为当前用户的 **TrainingFeedback Desktop**，使用独立的应用标识 `com.yymichaelchen.trainingfeedback.desktop` 和 NSIS 安装目录。安装包配置包含 WebView2 离线安装程序；生成候选时需要取得微软运行时，桌面日常训练不需要联网。旧 Inno Setup、旧更新器、旧数据库和旧安装目录均不接管。不要为新安装包沿用旧客户端会自动选取的文件名。

设置只在用户点击时打开项目发布页，不自动下载、替换或运行安装包。未确定签名密钥和受验证的更新清单前不启用应用内安装。升级前核对格式支持，处理未保存输入，暂停训练、备份独立根并退出；安装和普通卸载不以个人根为目标。恢复时打开完整备份副本，未完成副本不得接管。

## 本机验收

### 当前最小观察

默认不交付手动验收清单。只有本次改动有具体启动失败风险、且代码检查无法确认时，
最多请用户在下一次正常使用时观察一次能否打开：

1. **准备：**说明本次程序版本／位置、具体启动风险和预期正常入口；不要求重装、
   卸载、重建或切换数据目录，不要求准备大批合成材料。
2. **操作：**用户按正常方式打开一次应用。代理不点击、按键或自动操作客户端。
3. **预期：**应用进入正常主窗口；尚未配置数据目录时能显示正常选择入口。
   启动报错退出、无法进入正常入口或启动一直无响应时，反馈原始现象。
4. **反馈：**一句“能打开”或具体错误／现象即可；需要定位时再补错误原文或截图。
   不要求录屏、帧率、耗时、重复次数、统计表、页面巡检或完整训练。

普通反馈无需填写候选 hash、路径清单或证据矩阵。代理在已有材料能确定的范围内
记录构建身份；身份未知时如实说明，不把反馈自动认证为所有版本通过。
代码检查不能代替实际界面观察；没有观察不写通过。政策已取消的检查不再待补，
不阻止开发交付。已知启动失败应修复。

### 手动验收清单写法

如果确有上述一次启动观察，说明必须用简单中文写清准备、具体操作、预期、
失败判断和反馈内容。不要只给编号或术语，不给用户自行准备故障材料的任务。
命令仅在必要时给出，必须可复制并说明需要改的路径。

通过、失败、未运行仍分别对应 pass、fail、not run；取消要求不等于通过。
更换候选不触发批量重测。原安装、卸载、训练、故障、性能等完整矩阵已退出
当前本机交付门槛；历史材料只供追溯，不是待办。

## 公开支持准备（未启用）

只有用户明确声明正式兼容或扩大公开支持，且另行确定验证范围与政策后，才讨论下表。下面是独立 Windows 操作员的参考，不是本机开发任务。须使用无源码、无构建环境的独立 Windows x64 普通账户，隔离定位与合成根。首个正式版没有前序正式版；后续仅按明确选定的实际构建、清单和副本比对，保留未打开的原件。不得用重建的同名程序替代原二进制。

### 独立环境证据格式

Execute the following against the exact candidate with actual UI interaction.
Each row needs input baseline, operations, expected/observed result, logical and
resource comparison, evidence path/hash and a `pass`, `fail` or `not run` status.

| ID | Scenario and required result |
| --- | --- |
| PUB-01 | Install as an ordinary user; cancel, create a fresh Chinese/space root and try invalid/occupied paths. Built-ins load without old data; cancel leaves nothing partial. |
| PUB-02 | When required by the product compatibility boundary, install over each selected predecessor program and open copies of its root. Installer preserves data; supported startup upgrade preserves locator, text, unknowns and frozen facts without re-import. Otherwise record the row as not applicable with the governing policy state. |
| PUB-03 | Compare upgraded facts/resources, restart twice and restart Windows, then switch roots. No duplicate conversion, approval or assets; paused position and root isolation survive. |
| PUB-04 | Open interrupted supported roots; exercise access, space and backup failures, expired and future roots. Recovery is consistent; unsupported roots remain unchanged with actionable guidance. |
| PUB-05 | Import and replace custom guidance/images, then use them in plans and sessions. Invalid/missing assets block new use; valid content creates no professional-review conclusion; originals and frozen references remain. |
| PUB-06 | Browse families and edit/activate plans with groups, sides, repeated members and distinct units. Ordering and pinned prescriptions remain exact; invalid/stale input loses nothing. |
| PUB-07 | Record individual and round outcomes, partial work, retraction/cancel, pause/restart and abort/finish. Atomic actions preserve exact facts and agree with history/export. |
| PUB-08 | Delete a custom exercise and import another with the same name. Browsing, search and new selection hide the deleted entry; existing drafts, plans, sessions and frozen history retain their original references. |
| PUB-09 | Export portable evidence/images and import the current contract. JSON/Markdown/hashes agree; originals remain; imports are drafts; unsupported formats fail clearly. |
| PUB-10 | Back up an active synthetic root, try bad destinations, reopen and resume with a newer catalog. Assets and facts survive; failures leave no misleading partial backup. |
| PUB-11 | Inspect settings/library/import, then upgrade, default uninstall and reinstall. Program operations leave locator/root intact and fresh roots use current built-ins. Exercise any candidate-specific deletion option only with an isolated synthetic root, including cancel and invalid-path refusal. |
| PUB-12 | Inspect real desktop scaling at 100%, 125% and 150% on 1366×768 and 1920×1080 where available. Long Chinese text and many actual-set rows keep core controls reachable. |

Record actual alternatives for unavailable display sizes; a required scenario
remains open until evidenced. The public Setup and EXE require valid trusted
Authenticode signatures; verify them and the intended distribution artifact.
Every required row must pass for the identified candidate
before public acceptance is claimed. Missing or deferred evidence remains `not
run`; local checks, expert content review, personal use and W4 cannot stand in
for independent technical acceptance.
