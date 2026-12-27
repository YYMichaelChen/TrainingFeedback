# 动作图重制清单

[动作索引](README.md) · [重制纲领](visual-v2-common.md#重制顺序) · [教练参考图](visual-v2-common.md#教练参考图) · [已重制图的取舍](visual-v2-common.md#已重制图的取舍)

以 [0.9.7-dev.42](../../docs/versions.md) 的 50 张内置成图为准。22 张已采用这轮重制风格，其中 4 张已有新样图，18 张沿用。另有 28 张仍为旧版。下表保留内置图供对照，尚未替换应用资源。

## 已重画的 4 张样图

用户已确认 B02、B01、B04 三张样图通过。**C03 v2.3 无字底图已确认，标注成图待确认。** 这里记录的是样图取舍，不代表专业审核或应用内置图已经更新。

创作号链接到动作提示词。底图由 imagegen 重新生成，成图按新底图的关节位置叠印标注。

| 创作号 | 动作与当前内置图 | 新样图 | 新旧对照 |
| --- | --- | --- | --- |
| [B02](seated-supported.md#b02) | [卷腹踩单车](../images/23-seated-supported-bicycle.png) | [成图](../image-samples/B02-seated-supported-bicycle-visual-v2.1.png) · [底图](../image-samples/B02-seated-supported-bicycle-visual-v2.1-base.png) | 原图前掌接近裸肤色。新版保持黑纱从小腿连续到趾端，先伸右腿，末行右腿收回、左腿伸出，箭头分上下两条。 |
| [B01](seated-supported.md#b01) | [卷腹伸腿](../images/22-seated-supported-leg-extension.png) | [成图](../image-samples/B01-seated-supported-leg-extension-visual-v2.2.png) · [底图](../image-samples/B01-seated-supported-leg-extension-visual-v2.2-base.png) | 原图并腿伸出时有深色重边。新版用近远遮挡区分两腿，回程箭头指向悬空的踝部，留出双脚轮廓。 |
| [B04](seated-supported.md#b04) | [卷腹并腿分腿交替伸](../images/25-seated-supported-combination-extension.png) | [成图](../image-samples/B04-seated-supported-combination-extension-visual-v2.1.png) · [底图](../image-samples/B04-seated-supported-combination-extension-visual-v2.1-base.png) | 原图前掌短圆。新版从前上方展示脚背和趾端斜弧，保留中幅起步、向两侧分图伸腿和每次回屈的顺序。 |
| [C03](quadruped-hip.md#c03) | [驴踢脉冲](../images/31-donkey-kick-pulse.png) | [成图 v2.3](../image-samples/C03-donkey-kick-pulse-visual-v2.3.png) · [底图](../image-samples/C03-donkey-kick-pulse-visual-v2.3-base.png) | 三行正侧视，远臂被近臂遮住。水平虚线标出髋高，右膝旁的短箭头从虚线向上，再沿原弧回到虚线。 |

### C03 返修

v2.1 因服装不符退回。[v2.2](../image-samples/C03-donkey-kick-pulse-visual-v2.2.png) 因“小胖脚”退回，右脚踝跟连成圆角，左脚勾趾支撑缩成短钩。该版仅附全身 v5 和 B02 底图。后续斜前试稿露出两条手臂，弃用。[C03 分镜](quadruped-hip.md#c03)固定为右侧水平正侧视。

v2.3 已按[四图顺序](visual-v2-common.md#教练参考图)附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。标注沿用用户确认的底图，按各行右髋与右膝的位置取点。短箭头向左平移，避开膝盖轮廓。

| 检查位置 | 三行都要保留 | 退回条件 |
| --- | --- | --- |
| 右侧水平正侧视 | 双手实际支撑，画面只见右臂和右手一套轮廓，垫子只见水平侧边 | 第二个肘、腕、掌缘或指尖露出，能看到垫面，或为露出远手而错开支点 |
| 右腿与左腿 | 右膝在髋高起止，中行略高。左膝和勾趾落点固定 | 两腿粘连、首尾落膝、只抬脚或髋高跟着变 |
| 足部与服装 | 右脚侧面跟掌分明，左跟离垫、趾段贴垫。哑黑躯干，袖腿同透度，细纱连续包脚 | 踝跟成团、脚背缩短、支撑脚呈短钩、脚尖裸露或服装分区改变 |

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

**[F03 仰卧直腿开合](core-control.md#f03) v2.1** 的[无字底图](../image-samples/F03-supine-straight-leg-open-close-visual-v2.1-base.png)和[标注成图](../image-samples/F03-supine-straight-leg-open-close-visual-v2.1.png)均已由用户确认通过，尚未替换内置图。底图按顺序附了面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。中幅箭头从并腿时的双踝位置向外展开，右幅沿原弧收回，箭尖避开脚踝轮廓。

**[F05 低船式拍臂](core-control.md#f05) v2.1** 的[无字底图](../image-samples/F05-low-boat-arm-pulses-visual-v2.1-base.png)和[标注成图](../image-samples/F05-low-boat-arm-pulses-visual-v2.1.png)均已由用户确认通过，尚未替换内置图。底图按顺序附了面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。三行均为水平正侧视，远侧手脚由近侧遮住。按垫边对齐腕位，第二行在腕旁画一支向下的短箭头，第三行沿原路向上，保留掌膝间隙。

**[G01 跪姿臀冲](kneeling-support.md#g01) v2.2** 的[无字底图](../image-samples/G01-kneeling-hip-thrust-visual-v2.2-base.png)已由用户确认，[标注成图](../image-samples/G01-kneeling-hip-thrust-visual-v2.2.png)待确认。v2.1 中幅近侧脚短粗，返修时依次附面容 v4、全身 v5、足部四视图 v6、悬空斜侧特写 v6 和原底图，调整了脚跟与前掌的轮廓。标注以近侧膝为圆心，中幅向左后下方画至后坐髋位，末幅沿原弧回到膝正上方，避开扶髋的手和臀跟间隙。

**[G02 小幅猫牛式](kneeling-support.md#g02) v2.2** 的[两幅底图](../image-samples/G02-small-cat-cow-visual-v2.2-base.png)和[标注成图](../image-samples/G02-small-cat-cow-visual-v2.2.png)均已由用户确认通过，尚未替换内置图。沿用 [v2.1 底图](../image-samples/G02-small-cat-cow-visual-v2.1-base.png)的前两幅，整体等比放大。按手膝和垫边对齐，第二幅箭头从中立背线向上指到微拱最高点。页脚说明吸气微展背和一拱一展计一次，中立摆位不计次。

首稿中立位与微展背过于相似，马尾贴背。v2.1 重画时依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。用户确认底图后，在[三幅成图](../image-samples/G02-small-cat-cow-visual-v2.1.png)中指出第三幅肋缘过于突出，决定只保留中立准备和呼气微拱背。两幅近侧脚背贴垫，远侧可见小腿和脚跟，前掌和趾端由近脚遮住。

**[G03 鸟狗式](kneeling-support.md#g03) v2.2** 的[无字底图](../image-samples/G03-bird-dog-visual-v2.2-base.png)和[标注成图](../image-samples/G03-bird-dog-visual-v2.2.png)均已由用户确认通过，尚未替换内置图。三次出图均依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。首稿裁到末幅垫边，第二稿末幅偏小且悬脚趾缝偏深。v2.2 首尾均为四点支撑，近侧左脚背贴垫，远侧右脚跟可见，前掌由近脚遮挡。末幅人物和垫子仍略小于首幅。中幅左掌、右膝和右脚背留在垫上，右臂前伸，左脚悬空。仅在右腕和左踝下方标出向两端伸长的水平方向。

**[G04 跪姿冲肩](kneeling-support.md#g04) v2.3** 的[无字底图](../image-samples/G04-kneeling-rock-back-push-up-visual-v2.3-base.png)和[标注成图](../image-samples/G04-kneeling-rock-back-push-up-visual-v2.3.png)均已由用户确认通过，尚未替换内置图。返修经验见[人物与垫面透视](visual-v2-common.md#人物与垫面透视)。用户指出 [v2.2 成图](../image-samples/G04-kneeling-rock-back-push-up-visual-v2.2.png)的水平垫边与人物斜侧视角不符。保留 [v2.2 底图](../image-samples/G04-kneeling-rock-back-push-up-visual-v2.2-base.png)的人物和支点，三幅共用单独生成的紫色瑜伽垫。脚端稍远，手端稍近，首幅由膝朝手的虚线与近侧长边平行。肩部箭头仍先前移再下降，推起后沿原弯线后坐，避开下巴。

v2.2 人物三次出图均依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。首稿中幅髋偏高，第二稿近侧手膝偏后。v2.2 三幅手掌和脚背位置一致，近脚背贴垫，远脚跟可见，前掌被挡住。中幅近侧膝部轮廓仍比首尾略靠后，双膝着垫，屈肘后胸下留空。

**[G05 熊式收膝卷腹＋后踢](kneeling-support.md#g05) v2.5** 的[无字底图](../image-samples/G05-bear-crunch-kickback-visual-v2.5-base.png)和[标注成图](../image-samples/G05-bear-crunch-kickback-visual-v2.5.png)按用户意见保留现版，尚未替换内置图。每次依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6，局部返修另附底图。三幅垫面左远右近，双掌和左前掌支撑，左膝下方留白。首幅双脚勾趾，第二幅近侧右膝收向右肘、右脚悬在左小腿前，第三幅右腿向后伸至接近髋高。箭头分别跟踪右膝和右脚跟。

早期试稿的支撑脚移到活动脚原位，另有一稿收膝时两脚几乎相碰。v2.5 中幅左前掌仍比首尾偏后，继续校准未改善，未采用后续试稿。返修时保持三幅垫角和双掌对齐，以首幅远侧左前掌为准，保留两脚间距及左膝下方空隙。

**[H01 椅子深蹲](squat.md#h01) v2.2** 的[无字底图](../image-samples/H01-chair-squat-visual-v2.2-base.png)和[标注成图](../image-samples/H01-chair-squat-visual-v2.2.png)均已由用户确认通过，尚未替换内置图。三次出图均依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。首稿臀部与椅面的接触不清，第二稿中幅脚位偏前。v2.2 首尾站立，中幅臀部下缘接触紫色坐面，背部离开靠背。三幅双脚的脚跟和前掌均着地，中幅近侧脚跟与椅脚的间距仍稍大。以近侧脚跟为参照，后坐箭头向左下指到臀侧，站起箭头沿原路返回，露出接触处。

**[H02 徒手深蹲](squat.md#h02) v2** 的[无字底图](../image-samples/H02-bodyweight-squat-visual-v2-base.png)和[标注成图](../image-samples/H02-bodyweight-squat-visual-v2.png)均已由用户确认通过，尚未替换内置图。出图依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。三幅独立斜铺防滑垫，近侧右脚和远侧左脚的脚跟、前掌均踩实。中幅双臂前伸，髋向后下方移动。末幅手臂垂回髋侧，回程箭头向外平移避开手腕。页脚的宽距、窄距足印并列展示，主图蹲起全程保持同一站距。

**[H03 深蹲保持](squat.md#h03) v2** 的[无字底图](../image-samples/H03-squat-hold-visual-v2-base.png)和[标注成图](../image-samples/H03-squat-hold-visual-v2.png)均已由用户确认通过，尚未替换内置图。出图依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。两幅垫面随人物斜铺，双脚全掌着垫。左幅站稳，右幅双手在胸前轻合，髋部高于膝盖。只在两幅之间画流程箭头。右幅用水平短虚线标出保持时的髋高，配无数字秒表，提示到位后计时、自然呼吸。

**[H04 深蹲小幅脉冲](squat.md#h04) v2** 的[无字底图](../image-samples/H04-squat-pulse-visual-v2-base.png)和[标注成图](../image-samples/H04-squat-pulse-visual-v2.png)均已由用户确认通过，尚未替换内置图。出图依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。三幅垫面随人物斜铺，双脚全掌踩实，双手在胸前轻合。以首幅浅蹲髋高为准，在三幅同一高度画短虚线。中幅吸气小幅下沉，末幅呼气回到原蹲位，髋旁两支短箭头只标出这段高度差。

**[H05 深蹲保持＋外展](squat.md#h05) v2.5** 的[无字底图](../image-samples/H05-squat-hold-abduction-visual-v2.5-base.png)和[标注成图](../image-samples/H05-squat-hold-abduction-visual-v2.5.png)均已由用户确认通过，尚未替换内置图。三幅正面浅蹲，垫子前沿水平，髋旁短虚线等高。首尾膝距相同，中幅双膝向外打开。两侧箭头按膝位变化绘制，略上移避开膝盖，末幅箭尖止于起始膝位上方。

用户指出 [v2.3 成图](../image-samples/H05-squat-hold-abduction-visual-v2.3.png)有点“小肥脚”。两次返修均依次附面容 v4、全身 v5、足部四视图 v6、悬空斜侧特写 v6 和 [v2.3 底图](../image-samples/H05-squat-hold-abduction-visual-v2.3-base.png)。v2.4 脚背稍长，趾缝仍偏深。选用 v2.5，三幅双脚从踝到趾根都有一段舒展的脚背，前掌较薄，趾端从内向外逐渐回收。三幅脚掌均贴垫，中幅踝距与首尾更接近。

首稿中幅脚距偏宽，v2.1 首尾膝位改善，但中幅双膝打开偏大。v2.2 重画后中幅站距差异更明显。v2.3 以 v2.1 为底图收窄中幅双脚间距，三幅的前掌内外缘都贴垫，中幅双踝间距仍略窄于首尾。

**[H06 相扑深蹲提踵](squat.md#h06) v2.2** 的[无字底图](../image-samples/H06-sumo-squat-calf-raise-visual-v2.2-base.png)和[标注成图](../image-samples/H06-sumo-squat-calf-raise-visual-v2.2.png)均已由用户确认通过，尚未替换内置图。三次出图均依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。首稿中幅近侧脚跟下的空隙不清楚，v2.1 远侧脚跟抬得偏低。v2.2 垫子沿宽站的双脚连线横铺，近侧右脚可见脚背，远侧左脚可见内侧足弓。首幅蹲位两脚跟和前掌踩实，中幅直立时两脚跟离垫，前掌和趾端仍贴垫，远侧跟下空隙略小。末幅保持直立，两跟落回垫面。以各自前掌为参照，在跟旁画提踵和落跟的短箭头，露出跟下空隙。

**[H07 宽距深蹲扭转](squat.md#h07) v2.2** 的[无字底图](../image-samples/H07-wide-squat-twist-visual-v2.2-base.png)和[标注成图](../image-samples/H07-wide-squat-twist-visual-v2.2.png)均已由用户确认通过，尚未替换内置图。三幅正面宽距浅蹲，各自垫子前沿水平。中幅正对前方，左幅向本人右转，右幅向本人左转，脸和合掌随胸口转动。三幅骨盆朝前，髋高和膝距基本一致，双脚脚背可见，脚跟和前掌贴垫。两端的短弧从各自中线向外，放在合掌下方，避开前臂。幅间不画流程箭头，页脚提示从中间开始，回中再换向。

用户指出 [v2 成图](../image-samples/H07-wide-squat-twist-visual-v2.png)又出现了“小肥脚”。原图垫面纵深浅，脚背短，趾缝较深。两次返修均依次附面容 v4、全身 v5、足部四视图 v6、悬空斜侧特写 v6 和 [v2 底图](../image-samples/H07-wide-squat-twist-visual-v2-base.png)。v2.1 脚背较长，大脚趾前缘仍偏圆。选用 v2.2，三幅都增加了脚背和垫面的纵深，前掌更薄，细纱覆住趾缝，趾端从内向外逐渐回收。

**[I01 后撤弓步＋交叉弓步](lunge-calf.md#i01) v2.19** 的[无字底图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.19-base.png)和[标注成图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.19.png)待用户确认。正面略俯看，三张垫子前沿水平。短横线标出左脚，紫点跟随右踝。中、右幅都能从左髋沿前腿看到踩实的左脚。末幅右膝部分被前腿遮住，右小腿从后方穿过，右踝和前掌露在左脚的画面右上方。页脚脚尖朝下，两条路径分别从站立右脚出发。

用户认为 [v2.16 成图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.16.png)末幅的支撑腿看起来像换了侧，要求重写提示词。v2.17 至 v2.19 每次只依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6，从空白画人物和垫子，未沿用 [v2.16 底图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.16-base.png)。v2.17 前脚趾端偏圆，v2.18 末幅后脚没有越过前脚。v2.19 先指定两脚落点，末幅两脚之间可见垫面。三幅左脚相对垫边的位置略有偏差。

用户指出 [v2.9 成图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.9.png)的人物、脚与垫子像朝着不同方向。对照[底图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.9-base.png)，正面肩胯与偏侧的前脚不协调，单转垫子无法纠正。重新从正前方略偏教练右侧看，脸、胸口、前膝和脚尖略朝画面右前方，垫子左远右近。按三幅左脚跟对齐，再看中幅右脚后撤是否沿着垫子长边。

v2.10 至 v2.15 六次出图均依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6，局部返修另附待修底图。v2.10 末幅换腿，v2.11 收回到接近正面，末幅后脚踩到垫边。v2.12 至 v2.15 调整脚背和后脚朝向，弃用右脚尖偏左的 v2.14。v2.16 沿用 v2.15 的三幅完整姿势，按左脚跟调整幅间留白，共用同一张空垫，右前掌外侧留出垫面。

按用户意见，v2.9 沿用 [v2.8 底图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.8-base.png)的人物、脚型和支点，调整[原成图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.8.png)中偏直的垫子。依次附面容 v4、全身 v5、足部四视图 v6、悬空斜侧特写 v6 和原底图，单独生成淡紫色空垫。三幅共用同一透视，远端向右上方退，前沿向右下倾斜约 10°。以固定左踝对齐，中幅正后撤与末幅交叉后撤的右前掌均在垫内。

用户指出 [v2.4 成图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.4.png)仍有“小肥脚”。[原底图](../image-samples/I01-reverse-lunge-curtsy-lunge-visual-v2.4-base.png)的前脚脚背短，后脚踝跟连成短钩。四轮返修都按顺序附面容 v4、全身 v5、足部四视图 v6、悬空斜侧特写 v6 和待修底图。v2.5 只改善了趾端。v2.6 从原底图重画足弓和后跟，v2.7 收短中、右幅前脚的投影，v2.8 再调整首幅双脚。三幅左脚跟和前掌贴垫，后两幅右脚跟抬起，脚背向左下方伸至着垫的前掌。首幅左脚仍比后两幅看起来稍短。按新踝位缩小并重排紫点。

I01 初稿至 v2.3 的四次出图均依次附面容 v4、全身 v5、足部四视图 v6 和悬空斜侧特写 v6。首稿中幅后跟被挡，v2.1 后脚贴近垫边，末幅脚背偏短。v2.2 略增机位偏角，v2.3 另附 v2.2 底图调整垫面。v2.4 以固定的左踝为准，首幅垫边向右、末幅垫边向左各调整 26 像素，保留人物和脚下接触阴影。末幅左脚尖比首幅稍靠近垫子前缘。

| 创作号 | 数量 | 下次出图重点 |
| --- | ---: | --- |
| [A03 蝴蝶臀桥](glute-bridge.md#a03) | 1 | 脚掌相贴，脚外缘和跟部触垫，膝盖开度不变。 |
| [E02 跪撑侧平板腿外展](side-support.md#e02) | 1 | 试稿的悬脚容易缩成圆团。略偏头端看清脚背和前掌，左膝支撑、上侧脚不落垫。 |
| [F03–F04](core-control.md#f03) | 2 | F03 保留头端正中三幅横排，双腿向身体两侧打开，脚背朝头端。F04 双脚踩稳。 |
| [F05 低船式拍臂](core-control.md#f05) | 1 | 旧试稿把斜视躯干和正侧视双腿混在一起。三行统一水平正侧视，近侧手脚完全遮住远侧，垫子只见水平侧边。双脚悬空，只有双臂同步轻拍，按可见腕位画一条轨迹。 |
| [G01 跪姿臀冲](kneeling-support.md#g01) | 1 | 侧前 15°，垫子与人物同向略斜。高跪、后坐、回正三幅膝位固定，脚背贴垫，后坐时臀部不压脚跟。 |
| [G02 小幅猫牛式](kneeling-support.md#g02) | 1 | 两幅竖排，侧面略偏头端，手膝固定，脚背贴垫。对照中立和微拱背线，吸气微展用页脚说明。 |
| [G03 鸟狗式](kneeling-support.md#g03) | 1 | 从人物左侧偏头端看。中幅近侧左掌撑垫、左腿向后伸，远侧右臂向前伸、右膝和脚背贴垫。收回落在原位。 |
| [G04 跪姿冲肩](kneeling-support.md#g04) | 1 | 侧前 15°，垫子随人物左远右近，长边向右下微斜。首尾髋在膝后上方，中幅前移屈肘，胸下留空。双掌、双膝和脚背不移。推起后再后坐。 |
| [G05 熊式收膝卷腹＋后踢](kneeling-support.md#g05) | 1 | 右侧偏头端低机位，垫面左远右近，双掌和左前掌固定。左膝三幅都悬空，近侧右膝收向右肘，右腿再向后伸。 |
| [H01 椅子深蹲](squat.md#h01) | 1 | 从右侧偏前看，椅面与人物朝向一致。三幅椅子和双脚固定，中幅臀部轻触坐面前部，脚跟不抬。 |
| [H02 徒手深蹲](squat.md#h02) | 1 | 三幅垫面随人物左远右近，脚跟和前掌保持原位。只在页脚并列宽距、窄距足印，蹲起途中不换站距。 |
| [H03 深蹲保持](squat.md#h03) | 1 | 站稳后进入浅蹲，保持位只标髋高和计时符号，不画升降箭头。 |
| [H04 深蹲小幅脉冲](squat.md#h04) | 1 | 首尾浅蹲等高，中幅略低。返回箭头停在起始髋高，双膝始终弯曲。 |
| [H05 深蹲保持＋外展](squat.md#h05) | 1 | 正面展示双膝外开和收回，髋高不变，脚底贴垫，收回时不夹膝。 |
| [H06 相扑深蹲提踵](squat.md#h06) | 1 | 侧前 30°，宽距外开，前掌固定。下蹲时双跟踩实，接近站直再同步抬跟，受控落跟算一次。 |
| [H07 宽距深蹲扭转](squat.md#h07) | 1 | 中幅起步，胸廓小幅转出，回中再换向。骨盆朝前，双膝顺脚尖，脚位不变。 |
| [I01 后撤弓步＋交叉弓步](lunge-calf.md#i01) | 1 | 正中略俯看，垫子近边水平。两次弓步左脚全掌固定，前腿从左髋到左脚连续可见，交叉时右小腿从后方经过。右脚正后撤、回站，再交叉后撤、回站。 |
| [I02–I03](lunge-calf.md#i02) | 2 | 分清固定弓步前脚单独提踵与扶墙双脚同步提踵。 |
| [J01–J04](hip-mobility.md) | 4 | 保留转髋时的腿脚归属、双脚掌相贴时的足外缘、4 字搭踝与半跪后脚背。 |
| [K01–K04](stretch.md) | 4 | 分清悬脚、跪坐脚背着垫、前屈时手握脚踝和扶墙时后跟压地。 |
