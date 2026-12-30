use super::*;

impl Prescription {
    pub fn validate(&self) -> Result<(), &'static str> {
        self.validate_structure().map(|_| ())
    }

    /// Additional gates required before plan activation or starting a new session.
    /// External review status is disclosed separately and never blocks activation.
    pub fn validate_for_activation(&self) -> Result<(), &'static str> {
        self.validate()?;
        for item in &self.items {
            match item {
                PlanItem::Action(action) => validate_eligible_exercise(&action.exercise)?,
                PlanItem::Group(group) => {
                    if group.requires_transition() && group.transition.trim().is_empty() {
                        return Err(
                            "动作组成员的起始体位不同或为混合、未知体位，请填写过渡说明后再激活。",
                        );
                    }
                    for member in &group.members {
                        validate_eligible_exercise(&member.exercise)?;
                    }
                }
            }
        }
        Ok(())
    }
    pub(super) fn validate_structure(&self) -> Result<usize, &'static str> {
        if self.name.trim().is_empty() {
            return Err("请填写计划名称。");
        }
        if self.items.is_empty() {
            return Err("计划至少需要一个动作或动作组。");
        }
        if self.items.len() > MAX_PLAN_ITEMS {
            return Err("计划中的动作和动作组数量超过上限，请拆分计划。");
        }

        let mut item_ids = HashSet::new();
        let mut item_orders = HashSet::new();
        let mut total_occurrences = 0usize;
        for item in &self.items {
            if !is_stable_key(item.id()) || !item_ids.insert(item.id()) {
                return Err("动作或动作组标识无效或重复，请重新添加该节点。");
            }
            if item.order() == 0 || !item_orders.insert(item.order()) {
                return Err("动作或动作组的排序必须为正整数且不能重复。");
            }
            total_occurrences = total_occurrences
                .checked_add(item.occurrence_count()?)
                .filter(|&count| count <= MAX_OCCURRENCES)
                .ok_or("展开后的训练步骤过多，请减少轮次或成员数量。")?;
            match item {
                PlanItem::Action(action) => validate_standalone(action)?,
                PlanItem::Group(group) => validate_group(group, &mut item_ids)?,
            }
        }
        Ok(total_occurrences)
    }
}
fn validate_standalone(action: &PlanAction) -> Result<(), &'static str> {
    validate_action_parts(
        &action.id,
        action.order,
        &action.exercise,
        action.mode,
        action.unit,
        &action.sets,
    )?;
    if action.mode.is_separate_sides() {
        if action.first_side.is_none() {
            return Err("分侧动作需要明确先做的侧别。");
        }
        validate_rest(action.rest_between_sides_seconds)?;
    } else if action.first_side.is_some() || action.rest_between_sides_seconds != 0.0 {
        return Err("整体或交替动作不适用先做侧与换侧休息，请清除侧序并将换侧休息设为 0。");
    }
    validate_rest(action.rest_after_seconds)
}

fn validate_group<'a>(
    group: &'a PlanGroup,
    item_ids: &mut HashSet<&'a str>,
) -> Result<(), &'static str> {
    if group.name.trim().is_empty() {
        return Err("请填写动作组名称。");
    }
    if group.members.len() < 2 {
        return Err("动作组至少需要两个成员动作；如只剩一个成员，请解散动作组。");
    }
    if group.members.len() > MAX_GROUP_MEMBERS {
        return Err("动作组成员数量超过上限，请拆分动作组。");
    }
    if group.round_count == 0 {
        return Err("动作组轮次必须是大于 0 的整数。");
    }
    if group.side_sequence != SideSequence::MemberEachSide
        && !group
            .members
            .iter()
            .all(|member| member.mode.is_separate_sides())
    {
        return Err(
            "每轮同侧或先一侧全部轮次要求所有成员均为分侧完成，请调整成员模式或改用逐个成员完成。",
        );
    }

    let has_separate = group
        .members
        .iter()
        .any(|member| member.mode.is_separate_sides());
    if has_separate {
        if group.first_side.is_none() {
            return Err("组内包含分侧成员，请选择先做的侧别。");
        }
        validate_rest(group.rest_between_sides_seconds)?;
    } else if group.first_side.is_some() || group.rest_between_sides_seconds != 0.0 {
        return Err("组内没有分侧成员，不能设置先做侧或换侧休息。");
    }

    validate_rest(group.rest_between_rounds_seconds)?;
    if group.round_count == 1 && group.rest_between_rounds_seconds != 0.0 {
        return Err("单轮动作组不适用轮间休息，请设为 0。");
    }
    validate_rest(group.rest_after_seconds)?;

    let mut member_orders = HashSet::new();
    for member in &group.members {
        validate_rest(member.rest_after_seconds)?;
        if !is_stable_key(&member.id) || !item_ids.insert(member.id.as_str()) {
            return Err("组内成员标识无效或重复，请重新添加该成员。");
        }
        if member.order == 0 || !member_orders.insert(member.order) {
            return Err("组内成员的排序必须为正整数且不能重复。");
        }
        validate_action_parts(
            &member.id,
            member.order,
            &member.exercise,
            member.mode,
            member.unit,
            &member.sets,
        )?;
    }
    let last_order = group
        .members
        .iter()
        .map(|member| member.order)
        .max()
        .unwrap_or_default();
    if group
        .members
        .iter()
        .filter(|member| member.order == last_order)
        .any(|member| member.rest_after_seconds != 0.0)
    {
        return Err("组内最后一名成员的休息由换侧、轮间或组结束边界决定，请将成员休息设为 0。");
    }
    Ok(())
}

fn validate_action_parts(
    id: &str,
    order: u32,
    exercise: &ExercisePin,
    mode: Mode,
    unit: Unit,
    sets: &[Dose],
) -> Result<(), &'static str> {
    if !is_stable_key(id) || order == 0 {
        return Err("动作标识或排序无效，请重新添加该动作。");
    }
    validate_exercise_pin(exercise)?;
    if sets.is_empty() {
        return Err("每个动作至少需要一组剂量。");
    }
    if sets.len() > MAX_SETS_PER_ACTION {
        return Err("单个动作的剂量组数过多，请减少后再保存。");
    }
    if let Mode::Alternating { .. } = mode {
        if unit != Unit::Reps {
            return Err("左右交替仅支持“次”作为训练单位。");
        }
    }
    let mut orders = HashSet::new();
    let mut last_order = 0;
    for dose in sets {
        if dose.order == 0 || !orders.insert(dose.order) {
            return Err("剂量组的排序必须为正整数且不能重复。");
        }
        last_order = last_order.max(dose.order);
        validate_rest(dose.rest_after_seconds)?;
        match dose.value {
            Some(value) if is_non_negative_finite(value) => {
                if let Mode::Alternating { .. } = mode {
                    if value.fract() != 0.0 || value > MAX_EXACT_REPS {
                        return Err("左右交替的次数必须是有限非负整数。");
                    }
                }
            }
            Some(_) => return Err("剂量数值必须是有限且非负的数字。"),
            None if unit == Unit::Free && !dose.note.trim().is_empty() => {}
            None if unit == Unit::Free => {
                return Err("自由计数方式的数值留空时必须填写说明。");
            }
            None => return Err("该训练单位需要填写数值。"),
        }
    }
    if sets
        .iter()
        .filter(|dose| dose.order == last_order)
        .any(|dose| dose.rest_after_seconds != 0.0)
    {
        return Err("最后一个剂量组不单独设置组间休息，请设为 0 并使用边界休息。");
    }
    Ok(())
}

fn validate_exercise_pin(pin: &ExercisePin) -> Result<(), &'static str> {
    if !is_stable_key(&pin.exercise_ref.key) || pin.name.trim().is_empty() {
        return Err("动作引用或名称无效，请重新选择动作。");
    }
    if !is_stable_key(&pin.content.id)
        || pin.content.version == 0
        || !is_sha256(&pin.content.sha256)
    {
        return Err("动作内容版本或哈希无效，请重新选择动作内容。");
    }
    if !pin.body_areas.iter().all(|area| !area.trim().is_empty()) {
        return Err("动作部位快照不能为空文本。");
    }
    let classification = &pin.classification;
    if classification.variant_order == 0 {
        return Err("动作变式排序必须为正整数。");
    }
    match classification.variant_role {
        VariantRole::Standalone => {
            if classification.family_key.is_some() || classification.parent_exercise.is_some() {
                return Err("独立动作不能关联动作系列或上级动作。");
            }
        }
        VariantRole::Base | VariantRole::Variant => {
            if !classification
                .family_key
                .as_deref()
                .is_some_and(is_stable_key)
            {
                return Err("动作系列标识无效，请检查动作分类。");
            }
            if let Some(parent) = &classification.parent_exercise {
                if classification.variant_role == VariantRole::Base || parent == &pin.exercise_ref {
                    return Err("动作系列的基础动作不能设置上级，且动作不能以自身为上级。");
                }
            }
        }
    }
    let mut step_orders = HashSet::new();
    for step in &pin.guidance.steps {
        if step.order == 0 || !step_orders.insert(step.order) {
            return Err("动作指导步骤的排序必须为正整数且不能重复。");
        }
    }
    for asset in &pin.assets {
        if asset.availability == AssetAvailability::Available && !asset.is_usable() {
            return Err("动作示意图引用无效，请检查相对路径与 SHA-256 哈希。");
        }
    }
    Ok(())
}

fn validate_eligible_exercise(exercise: &ExercisePin) -> Result<(), &'static str> {
    if !exercise.enabled {
        return Err("计划包含不可用的动作，请从动作库重新选择。");
    }
    if !exercise.text_complete() {
        return Err("计划包含指导文字不完整的动作，请补全指导内容后再激活。");
    }
    if !exercise.images_valid() {
        return Err("计划包含缺少有效必需示意图的动作，请修复图片后再激活。");
    }
    Ok(())
}

fn validate_rest(seconds: f64) -> Result<(), &'static str> {
    if is_non_negative_finite(seconds) {
        Ok(())
    } else {
        Err("休息时间必须是有限且非负的数字。")
    }
}

fn is_stable_key(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=MAX_KEY_LEN).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|&byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

pub(super) fn is_safe_relative_asset_path(path: &str) -> bool {
    if path.is_empty() || path.len() > MAX_ASSET_PATH_LEN || path.starts_with(['/', '\\']) {
        return false;
    }
    path.split(['/', '\\']).all(|segment| {
        !segment.is_empty() && segment != "." && segment != ".." && !segment.contains(':')
    })
}
