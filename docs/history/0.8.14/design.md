# 0.8.14 计划界面与本机缩放

日期：2026-10-08（Asia/Shanghai）。用户要求计划编辑界面改用相对尺寸、
响应三栏布局和本机缩放，随后明确授权“提交推送并release”。

应用补丁版本 `0.8.14`；schema `24`、catalog `070-illustrated-3`、
plan/evidence contract `4` 不变，不新增迁移或兼容承诺。

- 单一字体相对单位，Qt 处理系统 DPI，80%–200% 本机缩放与快捷键立即生效。
- 计划弹窗按自身宽度切换三栏、指导抽屉、顶部动作胶囊；头部与底部操作固定。
- 基本信息折叠、多行文本可拉高、参数自动换列；组次表使用比例列宽、行删除、
  原始备注与局部滚动；指导、完整图注和常驻锚点独立显示。
- 原保存确认、事务、动作组、未知数值和用户原文语义保留。

原生对应关系见[设计映射](../designs/plan-interface-scaling.md)，
持久规则见[产品规范 §4.1.1](https://github.com/YYMichaelChen/TrainingFeedback/blob/3ba80388800b158e49aea72045293f58626b7421/docs/development-plan.md#411-plan-editor-sizing-and-interface-scale)。
实际源文件与已执行验证在[最初源码记录](../0.8.13/plan-interface-2026-10-08.md)。
本版本提交、构建和分发身份见[开发记录](development.md)。

沿用同一次更新累计 1 项隔离启动构造检查、人工测试 0 项，不新增功能或安装验收。
未观察的 DPI、布局、拖拽、缩放及客户端安装/更新行为不记通过。
GitHub 分发不声明正式兼容支持、公共验收、内容审核、W4 或个人数据转移。

稳定 `v0.8.14` 已于 2026-10-08 19:00:47（Asia/Shanghai）发布并设为 latest。
唯一 Setup 来自干净源码 `b09b611`；附件与标签身份见
[发布记录](github-release-2026-10-08.md)。
