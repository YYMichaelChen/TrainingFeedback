# 内置动作与计划

[桌面清单](../content/catalog.json)保留原始指导、别名、分类、部位、内容和图片指纹。以下定义用于核对内容，不是个人处方或专业审核。导入、选用与冻结见[产品规范](product.md#内容审核与启用)。


## 内置普拉提计划

[臀腹普拉提](../content/plans/glute-core.json)和[臀腿普拉提](../content/plans/glute-legs.json)默认可在训练页预览并确认开练。要调整内容，先在计划页复制为独立草稿。删除后可从「新增计划」重新添加。

侧卧内侧抬腿的基础、短停和前移共用一份指导；每侧依次 10、8、8 次。宽窄距徒手深蹲共用动作，保持按秒计，小幅脉冲按往返计。后撤与交叉弓步都完成并回站才算一次，按后撤腿换侧。

更新内置图文时，保留动作键，递增该动作的图文版本号，并按动作键同步两套模板中的内容指纹。构建时核对独立动作和组内成员的引用及名称，不改写用户已保存的计划或训练记录。

## 动作与计量

共 40 个主动作、10 个辅助动作、4 个动作族及 32 个独立动作。原图随程序嵌入；启用计划时按图文身份在数据目录冻结去重副本。新版不含旧内置图时，已有引用只使用与该图文版本准确绑定、校验通过的冻结图。新选择以当前动作库为准。图文格式合格不等于专业审核。

基线来源：[名称与原图映射](https://github.com/YYMichaelChen/TrainingFeedback/blob/v0.8.25/src/training_feedback/data/seed/images.py) · [指导原文](https://github.com/YYMichaelChen/TrainingFeedback/blob/v0.8.25/src/training_feedback/data/seed/catalog.py) · [动作族及体位](https://github.com/YYMichaelChen/TrainingFeedback/blob/v0.8.25/src/training_feedback/data/seed/families.py)。

按[示意图创作号](../content/image-prompts/README.md)核对起姿、路径、计量和侧别。**图片仅作参考，文字指导优先**；图示一侧不设为处方先做侧。

重画或返修指导图时，按[重制纲领](../content/image-prompts/visual-v2-common.md#重制顺序)准备教练参考、绘制底图和标注。各版样图取舍见[重制清单](../content/image-prompts/remake-review.md)。

| 创作号 | 保留的解释与差异 |
| --- | --- |
| A01–A06 | A01 以内置指导为准：抬起、顶部保持 3 秒、回落算一次。A02 图标“进阶版”不另建动作，举臂配合呼吸，按保持秒数计。A03 膝保持打开；A04 保持髋高和脚跟位置；A05 按活动腿计，A06 按支撑腿计。 |
| B01–B04 | B01 并腿前伸再回收计一次；B02 按踩车腿计；B03 按伸腿方向计且先回中；B04 两段均回屈才计一次。 |
| C01–C05 | 区分直腿点地往返、屈膝驴踢、高位小幅脉冲、跨侧斜向往返与消防栓侧抬。C03 不计进入高位或最后放回。 |
| D01–D03 | D01、D02 分别按活动腿计，不替换四点支撑变式。D03 双腿同步小幅抬放只计总次数，不换侧。 |
| E01 | 蚌式开合按上侧腿计。 |
| F01–F03 | F01 按完整吸呼计，F02 按伸出腿计，F03 仰卧举腿开合与坐姿支撑分开。 |
| G01–G04 | G01 始末为高跪；G02 按拱背与展开一轮计；G03 按伸出腿计；G04 包含一次屈肘俯卧撑和后坐返回。 |
| H01 | 轻触椅面再站起。 |
| I03 | 双脚提踵同步计一次。 |
| J01–J04 | J01 图从左姿展示，实际从中间位到达目标侧才计，回中不计；J02 静态保持；J03 按交叉腿计时；J04 按跪地腿计。 |
| K01–K04 | K01 按抱起腿计；K02 是跪坐保持，不沿用旧键字面体位；K03 图示前屈深度不是要求；K04 按后腿计。 |

- “基础臀桥”和“常规臀桥”都是臀桥；“蛙式臀桥”是蝴蝶臀桥。别名用于检索，不能合并不同变式或继承审核。
- 四点支撑直腿后踢与俯卧直腿抬腿不是同一动作。体位分类仅供筛选，不保证器械、支撑点和衔接相同。
- 完整指导包括目的、主次部位、起姿、顺序步骤、呼吸、节奏、感受、代偿、停止标准、进退阶、器械、适用范围、注意事项与图片。未使用器械可留空。按[清单原图](../content/images/)和文字共同核对，原图有歧义时不自行改写技术细节。

## 主训练动作

| 名称 | 别名 | 动作定义 | 主要部位 | 次要部位 | 计量参考 |
| --- | --- | --- | --- | --- | --- |
| 臀桥 | 常规臀桥、基础臀桥 | Glute strength | 臀部 | 大腿后侧、核心 | reps |
| 蚌式开合 |  | Hip-abduction strength | 臀部 | 髋部、核心 | reps per side |
| 椅子深蹲 |  | Squat pattern | 大腿前侧、臀部 | 核心 | reps |
| 死虫式 |  | Anterior core control | 核心 | 髋部 | reps per side |
| 蝴蝶臀桥 | 蛙式臀桥 | Glute bridge variation | 臀部 | 大腿内侧、核心 | reps |
| 跪姿臀冲 |  | Hip-extension strength | 臀部、核心 | 大腿前侧 | reps |
| 静态臀桥 |  | Isometric hip extension with arm raises and breathing | 臀部、核心 | 大腿后侧 | seconds |
| 扶墙提踵 | 提踵、双脚提踵 | Bilateral calf strength | 小腿 | 踝部 | reps |
| 鸟狗式 |  | Contralateral limb movement with trunk control | 核心 | 背部、臀部、肩部 | reps per side |
| 跪姿冲肩 | 跪姿直臂冲肩（旧名，仅用于查找） | Rock back, move forward into one knee push-up, then return | 肩部 | 核心、胸部 | reps |
| 仰卧直腿开合 |  | Supine straight-leg open and close while legs are raised | 大腿内侧 | 髋部、核心 | reps |
| 卷腹伸腿 |  | Hand-supported seated lean-back with paired forward leg extension | 核心 | 髋部、大腿前侧 | reps |
| 卷腹踩单车 | 卷腹伸腿变式1 | Hand-supported seated bicycle leg movement | 核心 | 髋部、大腿前侧 | reps per side |
| 卷腹并腿左右伸 | 卷腹伸腿变式2 | Hand-supported seated paired leg extension alternately left/right | 核心 | 髋部、大腿内侧 | reps per side (direction) |
| 卷腹并腿分腿交替伸 | 卷腹伸腿变式3 | Hand-supported seated paired forward extension then split-leg extension | 核心 | 髋部、大腿内侧、大腿前侧 | reps |
| 臀桥腿开合 |  | Bridge hold with stationary grounded heels and knees opening/closing | 臀部 | 大腿后侧、核心 | reps |
| 臀桥单侧踢腿 |  | Bridge hold with one leg extending upward and returning | 臀部 | 大腿后侧、核心、髋部 | reps per moving side |
| 单腿臀桥 |  | Single supporting leg raises/lowers the pelvis, other leg stays raised | 臀部 | 大腿后侧、核心 | reps per supporting side |
| 直腿后踢 |  | Quadruped near-straight-leg hip extension | 臀部 | 大腿后侧、核心、肩部 | reps per side |
| 驴踢 |  | Quadruped hip extension with knee bent about 90 degrees | 臀部 | 大腿后侧、核心、肩部 | reps per side |
| 驴踢脉冲 |  | Small controlled bent-knee hip-extension repetitions near the top | 臀部 | 大腿后侧、核心、肩部 | reps per side (each pulse) |
| 斜向驴踢 |  | Soft-knee diagonal extension from across the supporting leg to own rear side | 臀部 | 髋部、大腿后侧、核心 | reps per side |
| 消防栓 |  | Quadruped bent-knee lateral leg raise | 臀部 | 髋部、核心、肩部 | reps per side |
| 俯卧直腿抬腿 |  | Prone unilateral near-straight-leg hip extension | 臀部 | 大腿后侧、核心 | reps per side |
| 俯卧屈腿抬腿 |  | Prone unilateral hip extension with knees bent about 90 degrees | 臀部 | 大腿后侧、核心 | reps per side |
| 俯卧双腿屈腿抬腿 |  | Prone simultaneous bilateral bent-knee hip extension | 臀部 | 大腿后侧、核心 | reps |
| 臀桥卷腹 |  | 练习臀部、腹部的发力与控制。 | 臀部、腹部 |  | 肩背放回后算一次。 |
| 熊式收膝卷腹＋后踢 |  | 练习腹部、臀部的发力与控制。 | 腹部、臀部 |  | 收回熊式计活动侧一次，换侧先落膝。 |
| 低船式拍臂 |  | 练习腹部的发力与控制。 | 腹部 |  | 双臂回弹算一次，结束先落脚。 |
| 祈祷式卷腹 |  | 练习腹部的发力与控制。 | 腹部 |  | 缓慢放回肩背算一次。 |
| 跪撑侧平板腿外展 |  | 练习臀部、核心的发力与控制。 | 臀部、核心 |  | 回到身体延长线计上侧一次，放髋后换侧。 |
| 侧卧内侧抬腿 |  | 练习大腿内侧的发力与控制。 | 大腿内侧 |  | 沿原路放下计下侧一次，前移角度不是抬腿高度。 |
| 相扑深蹲提踵 |  | 练习臀部、小腿的发力与控制。 | 臀部、小腿 |  | 脚跟受控落地算一次。 |
| 宽距深蹲扭转 |  | 练习核心、大腿前侧的发力与控制。 | 核心、大腿前侧 |  | 回中计转出侧一次，再换方向。 |
| 后撤弓步＋交叉弓步 |  | 练习臀部、大腿前侧的发力与控制。 | 臀部、大腿前侧 |  | 再次回站计右侧一个组合，按后撤腿换侧。 |
| 固定弓步前脚提踵 |  | 练习小腿、大腿前侧的发力与控制。 | 小腿、大腿前侧 |  | 前脚跟落地计前侧一次。 |
| 徒手深蹲 |  | 练习臀部、大腿前侧的发力与控制。 | 臀部、大腿前侧 |  | 伸髋站稳算一次，蹲起期间不换站距。 |
| 深蹲保持 |  | 练习大腿前侧、臀部的发力与控制。 | 大腿前侧、臀部 |  | 稳定后按秒计时，结束后平稳起身。 |
| 深蹲小幅脉冲 |  | 练习大腿前侧、臀部的发力与控制。 | 大腿前侧、臀部 |  | 回到原蹲位算一次，不站直。 |
| 深蹲保持＋外展 |  | 练习臀部、大腿外侧的发力与控制。 | 臀部、大腿外侧 |  | 回到脚尖方向算一次，不内扣。 |

## 辅助动作

辅助动作默认不产生酸痛问题。

| 名称 | 用途 | 主要部位 | 次要部位 | 阶段 | 默认提问 |
| --- | --- | --- | --- | --- | --- |
| 仰卧360°膈肌呼吸 | Breathing and trunk preparation/recovery | 核心 | 胸廓 | preparation or cooldown | no |
| 小幅猫牛式 | Spinal mobility and trunk control | 背部 | 核心、颈部 | preparation | no |
| 坐姿90/90髋转换 | Hip rotation mobility | 髋部 | 臀部、大腿内侧 | preparation | no |
| 蝴蝶式 | Inner-thigh and hip cooldown | 大腿内侧 | 髋部 | cooldown | no |
| 仰卧4字臀部拉伸 | Glute stretch | 臀部 | 髋部 | cooldown | no |
| 半跪髋屈肌拉伸 | Front-hip stretch | 髋前侧 | 大腿前侧、核心 | cooldown | no |
| 站立体前屈 | Deep forward fold with individually adapted range | 大腿后侧 | 臀部、背部 | cooldown | no |
| 扶墙小腿拉伸 | Calf cooldown | 小腿 | 踝部 | cooldown | no |
| 仰卧单膝抱胸 | Low-back and hip cooldown | 背部 | 臀部、髋部 | cooldown | no |
| 跪姿双臂前伸拉伸 | Arms-forward child's pose with hips resting toward heels | 背部 | 肩部 | cooldown | no |

## 动作族与体位

| 动作族 | 基础动作 | 成员显示顺序 | 起始体位 |
| --- | --- | --- | --- |
| `family.glute-bridge` / 臀桥动作族 | 臀桥（基础臀桥） | 臀桥、静态臀桥、蝴蝶臀桥（蛙式臀桥）、臀桥腿开合、臀桥单侧踢腿、单腿臀桥 | `supine` |
| `family.seated-supported-core` / 坐姿支撑伸腿动作族 | 卷腹伸腿 | 卷腹伸腿、卷腹踩单车、卷腹并腿左右伸、卷腹并腿分腿交替伸 | `seated` |
| `family.quadruped-hip` / 四点支撑髋部动作族 | 无统一基础动作 | 直腿后踢、驴踢、驴踢脉冲、斜向驴踢、消防栓 | `quadruped` |
| `family.prone-hip-extension` / 俯卧髋伸动作族 | 俯卧直腿抬腿 | 俯卧直腿抬腿、俯卧屈腿抬腿、俯卧双腿屈腿抬腿 | `prone` |

四个动作族包含 18 个动作，其余 32 个独立动作按以下体位分类：

| 起始体位 | 独立动作 |
| --- | --- |
| `side_lying` | 蚌式开合、跪撑侧平板腿外展、侧卧内侧抬腿 |
| `standing` | 椅子深蹲、站立体前屈、扶墙小腿拉伸、扶墙提踵、相扑深蹲提踵、宽距深蹲扭转、后撤弓步＋交叉弓步、固定弓步前脚提踵、徒手深蹲、深蹲保持、深蹲小幅脉冲、深蹲保持＋外展 |
| `supine` | 死虫式、仰卧360°膈肌呼吸、仰卧4字臀部拉伸、仰卧单膝抱胸、仰卧直腿开合、臀桥卷腹、祈祷式卷腹 |
| `kneeling` | 跪姿臀冲、半跪髋屈肌拉伸、跪姿冲肩、跪姿双臂前伸拉伸 |
| `quadruped` | 小幅猫牛式、鸟狗式、熊式收膝卷腹＋后踢 |
| `seated` | 坐姿90/90髋转换、蝴蝶式、低船式拍臂 |

## 初始计划提案

“臀腿与核心基础”仅保留为讨论用示例，不在新根预置。剂量不是建议或用户事实；个人使用前需重新确定完整处方，按正常流程预览并明确启用。

| 顺序 | 阶段 | 动作 | 示例剂量 | 示例休息 |
| --- | --- | --- | --- | --- |
| 1 | preparation | 仰卧360°膈肌呼吸 | 2 sets x 5 breaths | 30 s |
| 2 | preparation | 小幅猫牛式 | 1 set x 6 reps | 30 s |
| 3 | preparation | 坐姿90/90髋转换 | 2 sets x 6 reps per side | 30 s |
| 4 | main | 臀桥 | 12 / 12 / 10 reps | 60 s |
| 5 | main | 蚌式开合 | 2 sets x 12 reps per side | 45 s |
| 6 | main | 椅子深蹲 | 2 sets x 10 reps | 60 s |
| 7 | main | 死虫式 | 2 sets x 8 reps per side | 45 s |
| 8 | main | 静态臀桥 | 2 sets x 20 seconds | 45 s |
| 9 | cooldown | 蝴蝶式 | 2 sets x 30 seconds | 20 s |
| 10 | cooldown | 半跪髋屈肌拉伸 | 2 sets x 30 seconds per side | 20 s |
| 11 | cooldown | 站立体前屈 | 2 sets x 20 seconds | 20 s |
| 12 | cooldown | 扶墙小腿拉伸 | 2 sets x 20 seconds per side | 20 s |
| 13 | cooldown | 仰卧单膝抱胸 | 2 sets x 20 seconds per side | 20 s |

[历次指导修订、来源与图注更正](https://github.com/YYMichaelChen/TrainingFeedback/blob/3ba80388800b158e49aea72045293f58626b7421/docs/initial-exercises-and-plan.md) · [图片制作提示](../content/image-prompts/README.md)
