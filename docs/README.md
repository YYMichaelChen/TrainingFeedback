# TrainingFeedback 文档

| 文档 | 用途 |
| --- | --- |
| [产品规范](product.md) | 产品行为、数据目录、训练规则、交付与保留边界 |
| [开发流程](development.md) | 环境准备、构建命令、静态检查、验证额度与版本收尾 |
| [动作与内置计划](exercises.md) | 动作定义、图文计数和两套内置计划 |
| [版本与支持范围](versions.md) | 当前版本、数据库与合同身份、安装包构建记录 |
| [安装与验收](acceptance.md) | 安装包分发、安装边界和验收规则 |
| [内容审核](review.md) | 指导核对、外部计划建议与真实观察 |

构建安装包前直接阅读[开发流程](development.md#桌面开发命令)；程序输入为 `src-tauri/`、`web/`、`icon/` 和内置[动作清单](../content/catalog.json)、[原图](../content/images/)及[计划](../content/plans/)。[制作提示词](../content/image-prompts/README.md)与[样图](../content/image-samples/)是创作资料，沿用原引用位置，不随程序分发。

## 历史资料

[0.9.7 界面交接单](development-plan.md)保留当时的实施目标和独立验收判据，不再作为待开发清单。

[0.9.7 源码审阅与优化依据](history/0.9.7-review.md)记录基线问题、分期目标和不变边界，不代替交付证据。

[0.9.0 重构记录](history/0.9.0.md)和 [0.8.25 旧版发布记录](history/0.8.25.md)只供追溯，不决定当前行为。本机细分任务可由不入库的 `.planning/` 管理；新克隆只需跟踪文档和 Git 记录。已淘汰且无依赖的材料由 Git 历史保留，不在工作区另建归档。
