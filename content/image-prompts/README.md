# 动作示意图提示词

从下表点动作名。生成预览时复制整个 `text` 块；定稿时按「成图标注：」分开，前半段给 AI 画无字底图，后半段供程序叠印文字和箭头。详见[制作流程](visual-v2-common.md#制作流程)和[统一排版](visual-v2-common.md#定稿排版)。

**创作号 = 组字母 + 组内两位序号**，例如原图 01 臀桥是 A01，原图 07 静态臀桥是 A02。下表链接前缀保留原图号，P 表示普拉提预览号（如 P01 不是原图 01）。各文件索引另列内置图文件名和对应的普拉提主训练序号。

| 创作组 | 原图号 · 动作 |
| --- | --- |
| [A 臀桥](glute-bridge.md) | [01 臀桥](glute-bridge.md#a01)、[07 静态臀桥](glute-bridge.md#a02)、[05 蝴蝶臀桥](glute-bridge.md#a03)、[26 臀桥腿开合](glute-bridge.md#a04)、[27 臀桥单侧踢腿](glute-bridge.md#a05)、[28 单腿臀桥](glute-bridge.md#a06)、[P01 臀桥卷腹](glute-bridge.md#a07) |
| [B 坐姿支撑伸腿](seated-supported.md) | [22 卷腹伸腿](seated-supported.md#b01)、[23 卷腹踩单车](seated-supported.md#b02)、[24 卷腹并腿左右伸](seated-supported.md#b03)、[25 卷腹并腿分腿交替伸](seated-supported.md#b04) |
| [C 四点支撑髋部](quadruped-hip.md) | [29 直腿后踢](quadruped-hip.md#c01)、[30 驴踢](quadruped-hip.md#c02)、[31 驴踢脉冲](quadruped-hip.md#c03)、[32 斜向驴踢](quadruped-hip.md#c04)、[33 消防栓](quadruped-hip.md#c05) |
| [D 俯卧髋伸](prone-hip.md) | [34 俯卧直腿抬腿](prone-hip.md#d01)、[35 俯卧屈腿抬腿](prone-hip.md#d02)、[36 俯卧双腿屈腿抬腿](prone-hip.md#d03) |
| [E 侧卧与侧撑](side-support.md) | [02 蚌式开合](side-support.md#e01)、[P05 跪撑侧平板腿外展](side-support.md#e02)、[P06＋08 侧卧内侧抬腿](side-support.md#e03) |
| [F 呼吸与核心控制](core-control.md) | [08 仰卧360°膈肌呼吸](core-control.md#f01)、[04 死虫式](core-control.md#f02)、[21 仰卧直腿开合](core-control.md#f03)、[P04 祈祷式卷腹](core-control.md#f04)、[P03 低船式拍臂](core-control.md#f05) |
| [G 跪姿与手撑控制](kneeling-support.md) | [06 跪姿臀冲](kneeling-support.md#g01)、[09 小幅猫牛式](kneeling-support.md#g02)、[18 鸟狗式](kneeling-support.md#g03)、[19 跪姿冲肩](kneeling-support.md#g04)、[P02 熊式收膝卷腹＋后踢](kneeling-support.md#g05) |
| [H 深蹲](squat.md) | [03 椅子深蹲](squat.md#h01)、[PA 徒手深蹲](squat.md#h02)、[PB 深蹲保持](squat.md#h03)、[PC 深蹲小幅脉冲](squat.md#h04)、[P13 深蹲保持＋外展](squat.md#h05)、[P09 相扑深蹲提踵](squat.md#h06)、[P10 宽距深蹲扭转](squat.md#h07) |
| [I 弓步与提踵](lunge-calf.md) | [P11 后撤弓步＋交叉弓步](lunge-calf.md#i01)、[P12 固定弓步前脚提踵](lunge-calf.md#i02)、[17 扶墙提踵](lunge-calf.md#i03) |
| [J 髋部活动与拉伸](hip-mobility.md) | [10 坐姿90/90髋转换](hip-mobility.md#j01)、[11 蝴蝶式](hip-mobility.md#j02)、[12 仰卧4字臀部拉伸](hip-mobility.md#j03)、[13 半跪髋屈肌拉伸](hip-mobility.md#j04) |
| [K 躯干与下肢拉伸](stretch.md) | [16 仰卧单膝抱胸](stretch.md#k01)、[20 跪姿双臂前伸拉伸](stretch.md#k02)、[14 站立体前屈（深度折叠）](stretch.md#k03)、[15 扶墙小腿拉伸](stretch.md#k04) |

A–D 先按[动作库四个动作族](../../docs/exercises.md#动作族与体位)的显示顺序排列，A07 为相关普拉提组合。其余按相近支撑方式和动作路径归组。创作号不进入图片，不改变[内置动作](../catalog.json)身份、图片路径、计划顺序或动作族。普拉提主训练序号按侧卧三连展开后计算；P06＋08 共用一张图，P07 反向 L 不采用。

## 使用样图

- [A01 臀桥样图](../image-samples/01-glute-bridge-visual-v2.2.png)是统一排版和臀部升降轨迹的基准：抬髋箭头从上一幅的低位沿右凸弧线指向抬起后的臀部，回落箭头沿原路返回，两端均避开手腕。
- [A02 静态臀桥样图](../image-samples/07-isometric-glute-bridge-visual-v2.14.png)是人物、服装和画风参考，也可对照等高保持、掌心方向和举臂弧线。不要把静态臀桥的髋高要求套到 A01 的抬落过程。
- [E01 蚌式开合样图](../image-samples/02-clamshell-visual-v2.5.png)用来对照开膝时的脚位：双脚跟全程贴合，前掌自然微分，引线指向两脚跟的接触处。
- 样图只供创作对照，不能代替[动作指导](../../docs/exercises.md)或[产品规范](../../docs/product.md)，不表示专业审核或批准替换内置图。

## 新增动作

在对应文件末尾顺延组内序号，同步文件索引和本页链接。只有现有组都不合适时才新增组字母和主题文件。保留已有创作号与原图号，不为插入变式重排旧号。按[新动作模板](visual-v2-common.md#新动作模板)写完整底图与标注要求；修改通用样式时同步各独立代码块。
