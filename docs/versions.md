# 版本与支持范围

[0.9.0 重构记录](history/0.9.0.md#首批桌面接口约定)只保留历史设计；当前行为以[产品规范](product.md)为准，应用版本以 [Cargo.toml](../src-tauri/Cargo.toml) 为版本源。数据库和文件合同按[升版规则](product.md#131-application-versions-and-schema-changes)独立定版。

| 阶段 | 桌面应用 | 支持的根格式 | 数据库 schema | 动作内容及计划／证据合同 |
| --- | --- | --- | --- | --- |
| Phase 12 后 · 开发版 · 减少计划与记录预览 IPC 传输，原始 JSON 仅用于后端保存 | `0.9.8-dev.15` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 导出预核算完整容量、复用媒体并由桌面原子写入记录与流式 ZIP | `0.9.8-dev.14` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 放大时复用原图地址，冻结缩略图直接读取已存资源 | `0.9.8-dev.13` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按数据目录缓存未结束会话并在写事务内复核版本 | `0.9.8-dev.12` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按需加载计划页，合并列表请求并只查询摘要 | `0.9.8-dev.11` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 切页、暂停或退出前可明确保存当前训练记录或计划草稿 | `0.9.8-dev.10` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 训练状态过期后可确认并在页内重新读取 | `0.9.8-dev.9` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按成员和剂量组路径定位计划校验问题 | `0.9.8-dev.8` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按节点撤销和重做动作替换与执行设置，保留训练量和备注 | `0.9.8-dev.7` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 主要部位筛选与卡片展示使用相同口径 | `0.9.8-dev.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 导出记录只引用可用图片与附件并按身份去重 | `0.9.8-dev.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 锁定计划切换并区分写入与刷新结果 | `0.9.8-dev.4` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 区分解散动作组与删除整组，保留成员输入 | `0.9.8-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 计划差异分别显示修改前后的训练单位 | `0.9.8-dev.2` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 内置图更新后按精确版本复用已冻结的计划原图 | `0.9.8-dev.1` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 桌面正式版 · 更新 50 张动作指导图、默认启用两套普拉提计划、精简训练与计划界面并保护未保存输入 | `0.9.7` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按计划完成统一按真实输入判断丢弃确认，训练首页提示精简为确认训练内容后开始 | `0.9.7-dev.54` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 首轮验收返修（导出预览绑定与导入失败保护、未完成切换保护、开练请求锁定历史输入、首页摘要轻量提取、历史列表状态与返回定位修复及术语收尾） | `0.9.7-dev.53` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 开练前拦截未提交反馈与备注修改以防卸载丢失，支持返回处理、取消或明确放弃，共用术语收尾统一 | `0.9.7-dev.52` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 动作库按真实目标提示加入或替换指定位置，支持一键重置筛选，选择器跨页返回不误改草稿 | `0.9.7-dev.51` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 历史列表增加含暂停总用时，导出改为按需多选，修正备注收进次级操作，详情返回保留位置并回退有效记录 | `0.9.7-dev.50` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 按计划完成一键直达并突出显示，结束页显示真实完成概况，精简专注模式与训练提示并统一训练术语 | `0.9.7-dev.49` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 设置页去除目录与缩放 jargon，应用版本移入关于与更新并支持读取失败提示，更新说明分层 | `0.9.7-dev.48` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 计划详情改只读列表并可查看指导，草稿核对按需展开且明确基于上次保存，训练首页显示真实步骤数 | `0.9.7-dev.47` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 计划列表优先展示计划，版本串按需查看，导入导出合并收纳并保护未确认预览 | `0.9.7-dev.46` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 臀腹和臀腿普拉提默认可直接训练，支持删除、重新添加和复制修改 | `0.9.7-dev.45` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修复两套内置普拉提计划换图后找不到动作的问题，区分 50 个动作的新旧图文版本 | `0.9.7-dev.44` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · [50 张动作指导图](../content/image-prompts/remake-review.md)完成本轮重制，换入 32 张成图，沿用 18 张 | `0.9.7-dev.43` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 F02 死虫式示意图，从斜上方展示右臂和左腿的对侧伸展与收回 | `0.9.7-dev.42` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 F01 仰卧360°膈肌呼吸示意图，标出吸气时下肋扩张和呼气时自然回落 | `0.9.7-dev.41` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 E03 侧卧内侧抬腿示意图，分栏展示基础／顶部短停和沿垫面前移约45°的变式 | `0.9.7-dev.40` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 调整 E01 蚌式开合示意图的脚背与前掌比例，保留开膝时的脚跟接触点 | `0.9.7-dev.39` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修正 E01 蚌式开合示意图中双脚过长的问题，开膝时前掌微分 | `0.9.7-dev.38` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · E01 蚌式开合改为侧卧肘撑托头，调整屈髋幅度和腿部比例，开膝时仅脚跟相贴 | `0.9.7-dev.37` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 E01 蚌式开合示意图，标出上膝开合轨迹和双脚跟接触点 | `0.9.7-dev.36` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · D01 俯卧直腿抬腿恢复为 `0.9.7-dev.33` 的示意图，D02、D03 不变 | `0.9.7-dev.35` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 调整 D01 俯卧直腿抬腿的腿长比例，正侧视展示右踝轨迹与髋踝示意角度 | `0.9.7-dev.34` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 参照 D03 调整 D02 俯卧屈腿抬腿的腿长比例，抬右腿时左膝保持贴垫 | `0.9.7-dev.33` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 调整 D03 俯卧双腿屈腿抬腿的腿长比例，正侧视下双腿同步抬落、轮廓重叠 | `0.9.7-dev.32` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修复 A06 单腿臀桥图文更新后内容指纹不一致导致的构建失败 | `0.9.7-dev.31` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 D03 俯卧双腿屈腿抬腿示意图，标出双膝同步微抬和放回的轨迹 | `0.9.7-dev.30` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · D02 俯卧屈腿抬腿改为正侧视，准备和放回时双腿轮廓自然重叠，抬起时露出贴垫的左腿 | `0.9.7-dev.29` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修正 D02 俯卧屈腿抬腿示意图中两腿长短不一的比例问题 | `0.9.7-dev.28` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 D02 俯卧屈腿抬腿示意图，展示左膝贴垫、右大腿抬起并放回，双脚始终分开悬空 | `0.9.7-dev.27` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 D01 俯卧直腿抬腿示意图，标出右踝往返轨迹和髋踝连线相对垫面的示意角度 | `0.9.7-dev.26` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修正 C05 消防栓示意图的朝向，三幅均从右侧展示沿瑜伽垫长边跪撑 | `0.9.7-dev.25` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 参照 A01 人物体态重绘 C05 消防栓，阶段标与短注移至右侧 | `0.9.7-dev.24` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 C05 消防栓示意图，展示右腿屈膝侧抬、沿原弧收回髋下 | `0.9.7-dev.23` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · C04 斜向驴踢示意图改为三幅横排，放大人物，从左到右对照右腿跨侧往返 | `0.9.7-dev.22` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 C04 斜向驴踢示意图，展示右脚从左脚外侧向右后方抬起并沿原弧跨回 | `0.9.7-dev.21` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 C03 驴踢脉冲示意图，展示右膝从髋高小幅上抬、沿原弧回到髋高 | `0.9.7-dev.20` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · C02 驴踢示意图改用与 A、B 组一致的连体服，标出右膝后抬和回位轨迹 | `0.9.7-dev.19` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 C02 驴踢示意图，展示屈膝约 90° 后抬并沿原弧回到髋下 | `0.9.7-dev.18` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 C01 直腿后踢示意图，展示右膝离垫、抬腿和沿原路落回点地 | `0.9.7-dev.17` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 B04 卷腹并腿分腿交替伸示意图，展示并腿前伸和分腿伸出后各自屈膝回中 | `0.9.7-dev.16` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 B03 卷腹并腿左右伸示意图，标明从中间开始、屈膝回中再换向 | `0.9.7-dev.15` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 B02 卷腹踩单车示意图，三幅竖排展示双腿交替伸收 | `0.9.7-dev.14` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · B01 卷腹伸腿改为三幅竖排，方便对照上身位置和双腿伸收轨迹 | `0.9.7-dev.13` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 B01 卷腹伸腿示意图，展示双手支撑、并腿前伸和悬脚收回 | `0.9.7-dev.12` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 A07 臀桥卷腹示意图，分步展示抬臀、落髋后卷腹和肩背放回 | `0.9.7-dev.11` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 更新 A06 单腿臀桥示意图，标明抬髋与回落轨迹、顶髋对齐和支撑侧 | `0.9.7-dev.10` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 调整 A06 单腿臀桥示意图的脚踝姿态与胸部轮廓 | `0.9.7-dev.9` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修正 A06 单腿臀桥的头部着垫、悬空腿高度与顶髋对齐示意 | `0.9.7-dev.8` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 A06 单腿臀桥指导图 | `0.9.7-dev.7` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · A05 臀桥单侧踢腿示意图按右脚跟位置标注往返轨迹 | `0.9.7-dev.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 修正 A05 臀桥单侧踢腿示意图的伸收箭头 | `0.9.7-dev.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 重制 A05 臀桥单侧踢腿指导图 | `0.9.7-dev.4` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 换入 A04 臀桥腿开合新版指导图 | `0.9.7-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 换入 A01 臀桥、A02 静态臀桥及 E01 蚌式开合的新版指导图 | `0.9.7-dev.2` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发版 · 更新 A02 静态臀桥指导图，示意保持髋高及双臂举落 | `0.9.7-dev.1` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 桌面正式版 · 16:9 物理像素窗口适配、动作库返回定位、NSIS 取消整包压缩及两张动作指导图更新 | `0.9.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 开发候选 · 更新侧卧内侧抬腿对照图与宽距深蹲扭转示意图（含返修替换） | `0.9.6-dev.6` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 补记 · 从动作详情返回时保留列表分页并恢复原卡片位置与焦点 | `0.9.6-dev.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 补记 · 按物理像素设置桌面窗口并限制在当前显示器工作区内 | `0.9.6-dev.4` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 离线安装包取消整包压缩 | `0.9.6-dev.3` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 16:9 九档窗口与响应式布局 | `0.9.6-dev.2` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 工作区与文档清理 | `0.9.6-dev.1` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |
| Phase 12 后 · 首个桌面正式版 · 50 个动作与两套普拉提计划 | `0.9.5` | `training-feedback.desktop`，格式 `1` | [仅 `3`](../src-tauri/src/storage/mod.rs) | [动作内容 `pilates-1`](../content/catalog.json)；计划与证据合同均为 `1`；[动作指导 `v1`](product.md#内容审核与启用) |

`0.9.0-dev.2` 至 `0.9.5-dev.3` 均为重构开发候选，不是兼容基线；逐阶段身份由 Git 历史追溯。

[0.9.7](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7) 为当前桌面正式版，沿用前序正式版 [0.9.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6) 的桌面根格式 `1`、数据库 schema `3`、动作内容 `pilates-1` 及计划／证据合同 `1`；不迁移旧库或早期开发库，不承诺开发版兼容。更新入口只打开发布页，不执行自动安装。

### 0.9.7 Windows x64 正式版构建记录

- [正式版 v0.9.7](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7) 已设为 latest，标签对应构建源码 `c92dcdb6f58fba971a5db768401d0efe4d3dbe89`。使用[打包脚本](../packaging/build.ps1) `-Installer` 生成当前用户 NSIS 安装包，含离线 WebView2。
- `TrainingFeedback Desktop_0.9.7_x64-setup.exe`，373317078 字节，未签名，SHA-256 `fd1eb9f54ea8db35241d2aa58189e94c5f5593920ff98b731bc0ac9dbf48d48d`。GitHub [唯一公开附件](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.7/TrainingFeedback.Desktop_0.9.7_x64-setup.exe) 大小及摘要一致，下载地址 HEAD 返回 200。
- 构建目录主程序未签名，77808128 字节，SHA-256 `b2a18239fd5a11e47f8ddf4647063b6148cdabc3c0a92b40a749aeb054346ecb`。本机从 `0.9.7-dev.45` 静默覆盖安装，退出码 0，注册表和主程序版本均为 `0.9.7`。安装后主程序 SHA-256 `77d5661f6fa17544735664fdb8572807c906fa67a4cd3d924db405af8914bc7c`；逐字节比较仅 Tauri 包类型标记 `UNK` → `NSS` 三字节不同。
- 文档检查、TypeScript、Vite、Rust release 编译及 NSIS 打包通过。应用自动测试与人工测试均 0 项，未启动客户端，未进行独立安装验收、视觉验收或外部专业内容审核。未扩大公开兼容承诺。

### 0.9.7-dev.45 Windows x64 构建记录

- 预发布构建，源码 `caad4f0c439e4b319e30163f7654c0f379f11e1a`。构建输入无未提交改动。使用[打包脚本](../packaging/build.ps1)和 `-Installer` 生成当前用户安装的 NSIS 安装包，包含 WebView2 离线安装程序。
- 安装包 `TrainingFeedback Desktop_0.9.7-dev.45_x64-setup.exe`，373365234 字节，未签名。SHA-256 为 `179431f3d4cfc0bfdf59489e86b5a9a3a51d253c912ae939e1917d1fbce761ec`。
- 主程序 `training-feedback-desktop.exe`，77856256 字节，未签名。SHA-256 为 `8d379050d0c619885e21cd3e737de23e09ec1a7fee1a0913c45ea8a65af33020`。
- 相比上次预发布安装包 0.9.7-dev.43，修复两套内置普拉提计划的失效动作引用，默认补齐两套内置计划并支持移除、重新添加和复制修改。根格式 `1`、数据库 schema `3`、动作内容 `pilates-1`、动作指导 `v1` 和计划／证据合同 `1` 不变。
- `check_docs.py`（25 篇文档）、TypeScript、Vite、Rust release 编译和内置图文及计划引用构建检查通过。应用自动测试和人工测试均为 0 项，未进行独立安装验收、GUI 视觉验收或外部专业内容审核，不声明正式发布或公开兼容。
- [GitHub Release v0.9.7-dev.45](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7-dev.45) 于 2026-12-28 预发布，标签指向上述构建源码，v0.9.6 保持 latest。Release ID 为 `500725534`，唯一公开附件 [TrainingFeedback.Desktop_0.9.7-dev.45_x64-setup.exe](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.7-dev.45/TrainingFeedback.Desktop_0.9.7-dev.45_x64-setup.exe) 的 ID 为 `957912736`。公开更新说明与发布稿一致，附件大小和 SHA-256 与本地一致，下载链接的 HEAD 请求返回 HTTP 200。
- 经用户授权，用上述本地安装包在本机执行 NSIS 静默覆盖安装（`/S`，退出码 `0`），覆盖原 `0.9.7-dev.43` 安装。注册表 `DisplayVersion` 与 `D:\Program Files\TrainingFeedback Desktop\training-feedback-desktop.exe` 的 `FileVersion` 均为 `0.9.7-dev.45`，文件长度 77856256 字节；安装后未启动客户端，实际启动与界面行为未经观察。

### 0.9.7-dev.43 Windows x64 构建记录

- 预发布构建，源码 `cbb73d780c368cc727d2a09c731622909c59d2f2`。构建输入无未提交改动，未跟踪的制图工作文件和样图未纳入构建。使用[打包脚本](../packaging/build.ps1)和 `-Installer` 生成当前用户安装的 NSIS 安装包，包含 WebView2 离线安装程序。
- 安装包 `TrainingFeedback Desktop_0.9.7-dev.43_x64-setup.exe`，373221874 字节，未签名。SHA-256 为 `e2483915ad665404402c164a47777e85c4f3c753dfd9931e625c3fdee18dd010`。
- 主程序 `training-feedback-desktop.exe`，77712896 字节，未签名。SHA-256 为 `ec2d534a48ce661c6b98b074c973afd0fd81b5a60117701027c2ed5433172e97`。
- 相比上次安装包 0.9.6，50 张内置动作图均已更新。根格式 `1`、数据库 schema `3`、动作内容 `pilates-1`、动作指导 `v1` 和计划／证据合同 `1` 不变。
- 首次下载 NSIS 超时，重试后完成打包。TypeScript、Vite、Rust release 编译和内置图文构建检查通过。构建目录含 50 个动作条目和 50 张缩略图，图片路径、图片与内容指纹均与源码清单一致。
- 应用自动测试和人工测试均为 0 项。未安装或启动候选，未进行独立安装验收或外部专业内容审核，不声明正式发布或公开兼容。
- [GitHub Release v0.9.7-dev.43](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.7-dev.43) 于 2026-12-28 预发布，标签指向上述构建源码，v0.9.6 保持 latest。Release ID 为 `500344481`，唯一公开附件 [TrainingFeedback.Desktop_0.9.7-dev.43_x64-setup.exe](https://github.com/YYMichaelChen/TrainingFeedback/releases/download/v0.9.7-dev.43/TrainingFeedback.Desktop_0.9.7-dev.43_x64-setup.exe) 的 ID 为 `956161073`。公开更新说明与发布稿一致，附件大小和 SHA-256 与本地一致，下载链接的 HEAD 请求返回 HTTP 200。

### 0.9.6 Windows x64 构建记录

- 源码 `07049c19d432378901dd218c952ea70e29d74342`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6_x64-setup.exe`，378734550 字节，未签名。SHA-256：`8f8416f81bd943b3818a5e6d3c244788dbea6b4315c85bc805087cba9d087169`。
- TypeScript、Vite、Rust check/release 编译、文档链接与身份核对和 NSIS 打包通过。应用自动测试、人工测试均为 0 项；未安装或启动此构建，未进行 GUI 视觉验收、独立安装验收或外部专业内容审核。
- [GitHub Release v0.9.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6) 于 2026-12-19 发布为正式版并设为 latest，标签目标为上述构建源码。Release ID `488779877`，唯一公开附件 `TrainingFeedback.Desktop_0.9.6_x64-setup.exe`，附件 ID `904422769`；公开大小与 SHA-256 和本地一致。

### 0.9.6-dev.6 Windows x64 构建记录

- 源码 `4fe8ff713a34d0eacc27979fdef97e2d9819345d`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6-dev.6_x64-setup.exe`，378735086 字节，未签名。SHA-256：`cf1fc61b3669549603fe377858c3b733578f5964f2f2fbc3859be40a9af955cf`。
- TypeScript、Vite、Rust fmt/check/release 编译、文档链接与身份核对、内置图文哈希校验和 NSIS 打包通过。应用自动测试、人工测试均为 0 项；未安装或启动候选，未进行 GUI 视觉验收，不认证客户端行为、安装验收或公开兼容。
- [GitHub Release v0.9.6-dev.6](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6-dev.6) 于 2026-12-19 发布为预发布，标签目标为上述构建源码，不设为 latest。Release ID `488761839`，唯一公开附件 `TrainingFeedback.Desktop_0.9.6-dev.6_x64-setup.exe`，附件 ID `904361945`；公开大小与 SHA-256 和本地一致，0.9.5 保持 latest。

### 0.9.6-dev.2 Windows x64 构建记录

- 源码 `6ddbeb711de30f31b33f8ce803e1a3f6b8ff77c0`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6-dev.2_x64-setup.exe`，373691822 字节，未签名。SHA-256：`e90efb9b682cf978e507f6054b91df90d2315c9bc85099040287f24aa6f7b259`。
- TypeScript、Vite、Rust release 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未安装或启动候选，未进行 GUI 视觉验收，不认证客户端行为、安装验收或公开兼容。
- [GitHub Release v0.9.6-dev.2](https://github.com/YYMichaelChen/TrainingFeedback/releases/tag/v0.9.6-dev.2) 于 2026-12-18 发布为预发布，标签目标为上述构建源码，不设为 latest。Release ID `488080133`，唯一公开附件 `TrainingFeedback.Desktop_0.9.6-dev.2_x64-setup.exe`，附件 ID `901682088`；公开大小与 SHA-256 和本地一致，0.9.5 保持 latest。

### 0.9.6-dev.1 Windows x64 构建记录

- 源码 `87ab12561e2ebd15d83b1cd8b3b0c01ae2f3969e`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.6-dev.1_x64-setup.exe`，373683604 字节，未签名。SHA-256：`aa269b8a04fc325e74442392e4d7fd6cd07a324b1a79eeb9377e115c3c867b85`。
- 文档、TypeScript、Vite、Rust release 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未安装或启动候选，不认证客户端行为、安装验收或公开兼容。未上传 GitHub Release。

### 0.9.5 Windows x64 构建记录

- 源码 `5ced740181ba7d899bb2a4eddd6cc9a5c7c73a24`，使用[打包脚本](../packaging/build.ps1)和 `-Installer` 构建 NSIS，包含 WebView2 离线安装程序。
- 本地文件 `TrainingFeedback Desktop_0.9.5_x64-setup.exe`，373681681 字节，未签名。SHA-256：`6a9b4bc478166726bab442322ce8e316569741d6be8ca18129f8e1aa0b45732d`。
- 文档、TypeScript、Rust 编译与内置图文构建检查通过。应用自动测试、人工测试均为 0 项；未进行安装验收或专业内容审核。

## 已分发旧版

- 旧 Python 客户端最后分发版为 [v0.8.25](history/0.8.25.md)。旧客户端、早期开发记录、合同与测试样例均由 Git 历史追溯。
- 当前产品的新版本按[版本规则](product.md#13-version-retention-and-development-data-policy)维护，不把候选结果移作其他构建的证明。
