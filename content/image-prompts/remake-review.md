# 动作图重制清单

[动作索引](README.md) · [教练参考图](visual-v2-common.md#教练参考图) · [已重制图的取舍](visual-v2-common.md#已重制图的取舍)

以 [0.9.7-dev.42](../../docs/versions.md) 的 50 张内置成图为准。22 张已采用这轮重制风格，其中 4 张已有新样图，18 张沿用。另有 28 张仍为旧版。下表保留内置图供对照，尚未替换应用资源。

## 已重画的 4 张样图

B02、B01、B04 的样图已由用户确认通过。C03 v2.1 因服装不符退回，v2.2 待确认。这里记录的是样图取舍，不代表专业审核或应用内置图已经更新。

创作号链接到动作提示词。底图由 imagegen 重新生成，成图按新底图的关节位置叠印标注。

| 创作号 | 动作与当前内置图 | 新样图 | 新旧对照 |
| --- | --- | --- | --- |
| [B02](seated-supported.md#b02) | [卷腹踩单车](../images/23-seated-supported-bicycle.png) | [成图](../image-samples/B02-seated-supported-bicycle-visual-v2.1.png) · [底图](../image-samples/B02-seated-supported-bicycle-visual-v2.1-base.png) | 原图前掌接近裸肤色。新版保持黑纱从小腿连续到趾端，先伸右腿，末行右腿收回、左腿伸出，箭头分上下两条。 |
| [B01](seated-supported.md#b01) | [卷腹伸腿](../images/22-seated-supported-leg-extension.png) | [成图](../image-samples/B01-seated-supported-leg-extension-visual-v2.2.png) · [底图](../image-samples/B01-seated-supported-leg-extension-visual-v2.2-base.png) | 原图并腿伸出时有深色重边。新版用近远遮挡区分两腿，回程箭头指向悬空的踝部，留出双脚轮廓。 |
| [B04](seated-supported.md#b04) | [卷腹并腿分腿交替伸](../images/25-seated-supported-combination-extension.png) | [成图](../image-samples/B04-seated-supported-combination-extension-visual-v2.1.png) · [底图](../image-samples/B04-seated-supported-combination-extension-visual-v2.1-base.png) | 原图前掌短圆。新版从前上方展示脚背和趾端斜弧，保留中幅起步、向两侧分图伸腿和每次回屈的顺序。 |
| [C03](quadruped-hip.md#c03) | [驴踢脉冲](../images/31-donkey-kick-pulse.png) | [成图 v2.2](../image-samples/C03-donkey-kick-pulse-visual-v2.2.png) · [底图](../image-samples/C03-donkey-kick-pulse-visual-v2.2-base.png) | 对照全身 v5 和已通过的 B02 重新绘制。躯干为哑黑面料，袖子与双腿使用明度相近的透肤黑纱，连续包到脚尖。近侧右腿高位小幅抬落，远侧左膝与脚趾支撑。 |

## 直接沿用的 18 张

| 创作号 | 数量 | 取舍理由 |
| --- | ---: | --- |
| [A01、A02、A04–A07](glute-bridge.md) | 6 | 臀桥升降、等高和支撑脚可辨。A04 勾脚、A06 单腿悬空与斜侧特写的踝角不同，符合各自动作。仰卧胸部轮廓和纱色的差别可接受。 |
| [B03](seated-supported.md#b03) | 1 | 斜伸时脚背与脚尖方向可辨，中幅脚部因透视缩短，左右回中的路径仍清楚。 |
| [C01、C02、C04、C05](quadruped-hip.md) | 4 | 能分辨点地、勾趾支撑、跨侧和侧抬。C02 中行足底偏暗，踝跟和动作方向仍清晰。C04 从后上方看主要露出足底。 |
| [D01–D03](prone-hip.md) | 3 | 俯卧胸腹受压、屈膝时正侧面腿脚重叠均符合姿势，单腿与双腿离垫的差别可读。 |
| [E01、E03](side-support.md) | 2 | E01 脚跟接触点和前掌间隙清楚。E03 六幅人物较小，支撑脚和抬腿路径仍可辨。 |
| [F01、F02](core-control.md) | 2 | 下肋手位、对侧伸展和悬空间隙清楚。F02 远脚细节较少，保留斜俯视带来的自然缩短。 |

## 仍待重制的 28 张

这些动作已更新独立提示词。试稿只作取舍参考，不能据此把内置图记为已更新。

| 创作号 | 数量 | 下次出图重点 |
| --- | ---: | --- |
| [A03 蝴蝶臀桥](glute-bridge.md#a03) | 1 | 脚掌相贴，脚外缘和跟部触垫，膝盖开度不变。 |
| [E02 跪撑侧平板腿外展](side-support.md#e02) | 1 | 试稿的悬脚容易缩成圆团。略偏头端看清脚背和前掌，左膝支撑、上侧脚不落垫。 |
| [F03–F05](core-control.md#f03) | 3 | F03 保留头端正中三幅横排，双腿向身体两侧打开，脚背朝头端。F04 双脚踩稳，F05 双脚悬空且只有手臂拍动。 |
| [G01–G05](kneeling-support.md) | 5 | 区分脚背贴垫、勾趾和悬空。鸟狗式从肩髋核对对侧手脚，熊式保留膝下空隙。 |
| [H01–H07](squat.md) | 7 | 保持、脉冲、外展和扭转时脚位不变。H06 站起后才同步提踵。 |
| [I01–I03](lunge-calf.md) | 3 | 分清后撤与交叉落点、前脚单独提踵与双脚同步提踵。 |
| [J01–J04](hip-mobility.md) | 4 | 保留转髋时的腿脚归属、双脚掌相贴时的足外缘、4 字搭踝与半跪后脚背。 |
| [K01–K04](stretch.md) | 4 | 分清悬脚、跪坐脚背着垫、前屈时手握脚踝和扶墙时后跟压地。 |
