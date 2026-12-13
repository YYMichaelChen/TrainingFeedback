# 0.8.16 默认窗口排版修复

日期：2026-10-09（Asia/Shanghai）。用户反馈 4K、16:9、系统 225% 缩放、
默认窗口下训练按钮文字裁切及动作库卡片排版浪费宽度，随后要求提交推送并 release。

- 开始卡片保留完整按钮所需宽度，操作栏按按钮自然宽度换行；空间不足时双卡片
  上下排列。
- 图库图片下的文字居中、完整换行；移除原生重复条目内边距，均分可用列宽。
- 沿用字体相对尺寸和 Qt 系统 DPI，不修改用户文本、训练规则或数据根。

应用 `0.8.16`，schema `24`、catalog `070-illustrated-3`、contract `4` 不变。
持久规则由[产品规范 §4.1.1](https://github.com/YYMichaelChen/TrainingFeedback/blob/3ba80388800b158e49aea72045293f58626b7421/docs/development-plan.md#411-plan-editor-sizing-and-interface-scale)
拥有；[源码记录](../0.8.15/layout-follow-up-2026-10-09.md)说明具体修改，
[开发记录](development.md)保存构建及交付身份。

应用测试 0 项、人工测试 0 项，无具体启动失败风险；打包和发布不增加测试范围。
尚未观察客户端在 225% 下的实际效果，不记通过。不声明正式兼容支持、公共验收、
内容审核、W4 或个人数据转移。

稳定 `v0.8.16` 已于 2026-10-09 00:44:00（Asia/Shanghai）公开并设为 latest。
唯一 Setup 来自干净源码 `e12b5db`，精确身份见
[发布记录](github-release-2026-10-09.md)。
