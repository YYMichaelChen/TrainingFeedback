use super::*;

fn parse_decimal(
    raw: &str,
    path: &str,
    item_id: &str,
    field: &str,
    label: &str,
    allow_blank: bool,
    issues: &mut Vec<PlanIssue>,
) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        if !allow_blank {
            issues.push(PlanIssue::error(
                "MISSING_NUMBER",
                path,
                Some(item_id.to_owned()),
                Some(field),
                format!("{label}：尚未填写，请填写有限的非负数。"),
            ));
        }
        return None;
    }
    match trimmed.parse::<f64>() {
        Ok(value) if value.is_finite() && value >= 0.0 => Some(value),
        _ => {
            issues.push(PlanIssue::error(
                "INVALID_NUMBER",
                path,
                Some(item_id.to_owned()),
                Some(field),
                format!("{label}：「{trimmed}」不是有限且非负的数字。"),
            ));
            None
        }
    }
}

fn parse_rest(
    raw: &str,
    path: &str,
    item_id: &str,
    field: &str,
    label: &str,
    issues: &mut Vec<PlanIssue>,
) -> f64 {
    parse_decimal(raw, path, item_id, field, label, false, issues).unwrap_or(0.0)
}

fn parse_round_count(raw: &str, path: &str, item_id: &str, issues: &mut Vec<PlanIssue>) -> u32 {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        issues.push(PlanIssue::error(
            "MISSING_ROUND_COUNT",
            path,
            Some(item_id.to_owned()),
            Some("roundCount"),
            "动作组轮次：尚未填写，请填写大于 0 的整数。",
        ));
        return 1;
    }
    match trimmed.parse::<u32>() {
        Ok(count) if count > 0 => count,
        _ => {
            issues.push(PlanIssue::error(
                "INVALID_ROUND_COUNT",
                path,
                Some(item_id.to_owned()),
                Some("roundCount"),
                format!("动作组轮次：「{trimmed}」必须是大于 0 的整数。"),
            ));
            1
        }
    }
}

struct CompiledActionParts {
    exercise: ExercisePin,
    mode: Mode,
    unit: Unit,
    sets: Vec<Dose>,
    first_side: Option<Side>,
    rest_between_sides_seconds: f64,
    rest_after_seconds: f64,
}

#[allow(clippy::too_many_arguments)]
fn compile_action_parts(
    resolve: &impl Fn(&str) -> StoreResult<ExercisePin>,
    item_id: &str,
    label: &str,
    path: &str,
    exercise_ref: Option<&str>,
    mode: Option<ExecutionMode>,
    per_side: bool,
    start: Option<Start>,
    unit: Option<Unit>,
    is_group_member: bool,
    first_side: Option<Side>,
    rest_between_raw: &str,
    rest_after_raw: &str,
    raw_sets: &[RawDose],
    issues: &mut Vec<PlanIssue>,
) -> StoreResult<Option<CompiledActionParts>> {
    let exercise = match exercise_ref.map(str::trim).filter(|r| !r.is_empty()) {
        None => {
            issues.push(PlanIssue::error(
                "MISSING_EXERCISE",
                path,
                Some(item_id.to_owned()),
                Some("exerciseRef"),
                format!("{label}：尚未选择动作。"),
            ));
            return Ok(None);
        }
        Some(reference) => match resolve(reference) {
            Ok(pin) => pin,
            Err(StoreError::Domain(message) | StoreError::NotFound(message)) => {
                issues.push(PlanIssue::error(
                    "CONTENT_INELIGIBLE",
                    format!("{path}.exerciseRef"),
                    Some(item_id.to_owned()),
                    Some("exerciseRef"),
                    format!("{label}：{message}"),
                ));
                return Ok(None);
            }
            Err(other) => return Err(other),
        },
    };

    let unit = match unit {
        Some(unit) => unit,
        None => {
            issues.push(PlanIssue::error(
                "MISSING_UNIT",
                format!("{path}.unit"),
                Some(item_id.to_owned()),
                Some("unit"),
                format!("{label} → 训练单位：尚未选择。"),
            ));
            Unit::Reps
        }
    };

    let mut resolved_first_side = None;
    let mut rest_between = 0.0;
    let resolved_mode = match mode {
        None => {
            issues.push(PlanIssue::error(
                "MISSING_MODE",
                format!("{path}.mode"),
                Some(item_id.to_owned()),
                Some("mode"),
                format!("{label} → 执行方式：尚未选择整体、分侧或左右交替。"),
            ));
            Mode::Whole
        }
        Some(ExecutionMode::Whole) => Mode::Whole,
        Some(ExecutionMode::SeparateSides) => {
            if !is_group_member {
                if first_side.is_none() {
                    issues.push(PlanIssue::error(
                        "MISSING_FIRST_SIDE",
                        format!("{path}.firstSide"),
                        Some(item_id.to_owned()),
                        Some("firstSide"),
                        format!("{label} → 先做侧：分侧完成需要明确先左或先右。"),
                    ));
                }
                resolved_first_side = first_side;
                rest_between = parse_rest(
                    rest_between_raw,
                    &format!("{path}.restBetweenSidesSeconds"),
                    item_id,
                    "restBetweenSidesSeconds",
                    &format!("{label} → 换侧休息（秒）"),
                    issues,
                );
            }
            Mode::SeparateSides
        }
        Some(ExecutionMode::Alternating) => {
            if unit != Unit::Reps {
                issues.push(PlanIssue::error(
                    "ALTERNATING_UNIT",
                    format!("{path}.unit"),
                    Some(item_id.to_owned()),
                    Some("unit"),
                    format!("{label} → 左右交替仅支持“次”作为训练单位。"),
                ));
            }
            let chosen = match start {
                Some(chosen) => chosen,
                None => {
                    issues.push(PlanIssue::error(
                        "MISSING_ALTERNATING_START",
                        format!("{path}.start"),
                        Some(item_id.to_owned()),
                        Some("start"),
                        format!("{label} → 每组先到哪一侧：尚未选择先左、先右或任选。"),
                    ));
                    Start::Either
                }
            };
            Mode::Alternating {
                per_side,
                start: chosen,
            }
        }
    };

    let rest_after = if is_group_member {
        0.0
    } else {
        parse_rest(
            rest_after_raw,
            &format!("{path}.restAfterSeconds"),
            item_id,
            "restAfterSeconds",
            &format!("{label} → 结束后休息（秒）"),
            issues,
        )
    };

    if raw_sets.is_empty() {
        issues.push(PlanIssue::error(
            "MISSING_SETS",
            format!("{path}.sets"),
            Some(item_id.to_owned()),
            Some("sets"),
            format!("{label}：至少需要一组剂量。"),
        ));
    }
    let mut sets = Vec::with_capacity(raw_sets.len());
    for (index, raw) in raw_sets.iter().enumerate() {
        let order = index + 1;
        let set_path = format!("{path}.sets[{index}]");
        let set_label = format!("{label} → 第 {order} 组");
        let value = if unit == Unit::Free && raw.value.trim().is_empty() {
            if raw.note.trim().is_empty() {
                issues.push(PlanIssue::error(
                    "MISSING_FREE_NOTE",
                    format!("{set_path}.note"),
                    Some(item_id.to_owned()),
                    Some("note"),
                    format!("{set_label}：自由计数方式缺少数值时必须填写说明。"),
                ));
            }
            None
        } else {
            parse_decimal(
                &raw.value,
                &format!("{set_path}.value"),
                item_id,
                "value",
                &format!("{set_label} 数值"),
                false,
                issues,
            )
        };
        let set_rest = if index + 1 == raw_sets.len() {
            0.0
        } else {
            parse_rest(
                &raw.rest_after_seconds,
                &format!("{set_path}.restAfterSeconds"),
                item_id,
                "restAfterSeconds",
                &format!("{set_label} 组间休息（秒）"),
                issues,
            )
        };
        sets.push(Dose {
            order: order as u32,
            value,
            note: raw.note.clone(),
            rest_after_seconds: set_rest,
        });
    }

    Ok(Some(CompiledActionParts {
        exercise,
        mode: resolved_mode,
        unit,
        sets,
        first_side: resolved_first_side,
        rest_between_sides_seconds: rest_between,
        rest_after_seconds: rest_after,
    }))
}

pub(super) fn compile_draft(
    resolve: &impl Fn(&str) -> StoreResult<ExercisePin>,
    draft: &RawPlanDraft,
    check_eligibility: bool,
) -> StoreResult<(Option<Prescription>, Vec<PlanIssue>)> {
    let mut issues = Vec::new();
    if draft.format_version != DRAFT_FORMAT_VERSION {
        return Err(StoreError::Domain("草稿内部格式版本不受支持，请升级应用。"));
    }
    if draft.items.is_empty() {
        issues.push(PlanIssue::error(
            "MISSING_ITEMS",
            "items",
            None,
            Some("items"),
            "计划至少需要一个动作或动作组。",
        ));
    }
    let mut seen_ids = HashSet::new();
    let mut items = Vec::with_capacity(draft.items.len());

    for (index, raw_item) in draft.items.iter().enumerate() {
        let order = (index + 1) as u32;
        let path = format!("items[{index}]");
        let item_id = raw_item.id();
        if !is_stable_key(item_id) || !seen_ids.insert(item_id.to_owned()) {
            return Err(StoreError::Domain(
                "草稿节点标识无效或重复，请重新添加该节点。",
            ));
        }
        match raw_item {
            RawPlanItem::Action(raw) => {
                let phase = match raw.phase {
                    Some(phase) => phase,
                    None => {
                        issues.push(PlanIssue::error(
                            "MISSING_PHASE",
                            format!("{path}.phase"),
                            Some(item_id.to_owned()),
                            Some("phase"),
                            format!("第 {order} 个动作：尚未选择阶段（准备、主训练或放松）。"),
                        ));
                        Phase::Main
                    }
                };
                let label = format!(
                    "第 {order} 个动作「{}」",
                    if raw.exercise_name.trim().is_empty() {
                        "未命名"
                    } else {
                        raw.exercise_name.trim()
                    }
                );
                if let Some(parts) = compile_action_parts(
                    resolve,
                    item_id,
                    &label,
                    &path,
                    raw.exercise_ref.as_deref(),
                    raw.mode,
                    raw.per_side,
                    raw.start,
                    raw.unit,
                    false,
                    raw.first_side,
                    &raw.rest_between_sides_seconds,
                    &raw.rest_after_seconds,
                    &raw.sets,
                    &mut issues,
                )? {
                    items.push(PlanItem::Action(PlanAction {
                        id: item_id.to_owned(),
                        order,
                        phase,
                        exercise: parts.exercise,
                        mode: parts.mode,
                        unit: parts.unit,
                        sets: parts.sets,
                        first_side: parts.first_side,
                        rest_between_sides_seconds: parts.rest_between_sides_seconds,
                        rest_after_seconds: parts.rest_after_seconds,
                        note: raw.note.clone(),
                    }));
                }
            }
            RawPlanItem::Group(raw) => {
                let phase = match raw.phase {
                    Some(phase) => phase,
                    None => {
                        issues.push(PlanIssue::error(
                            "MISSING_PHASE",
                            format!("{path}.phase"),
                            Some(item_id.to_owned()),
                            Some("phase"),
                            format!("第 {order} 个动作组：尚未选择阶段。"),
                        ));
                        Phase::Main
                    }
                };
                if raw.name.trim().is_empty() {
                    issues.push(PlanIssue::error(
                        "MISSING_GROUP_NAME",
                        format!("{path}.name"),
                        Some(item_id.to_owned()),
                        Some("name"),
                        format!("第 {order} 个动作组：请填写动作组名称。"),
                    ));
                }
                if raw.members.len() < 2 {
                    issues.push(PlanIssue::error(
                        "GROUP_TOO_SMALL",
                        format!("{path}.members"),
                        Some(item_id.to_owned()),
                        Some("members"),
                        format!("第 {order} 个动作组「{}」：至少需要两个成员动作；只剩一个时请解散动作组。", raw.name.trim()),
                    ));
                }
                let round_count = parse_round_count(
                    &raw.round_count,
                    &format!("{path}.roundCount"),
                    item_id,
                    &mut issues,
                );
                let side_sequence = match raw.side_sequence {
                    Some(sequence) => sequence,
                    None => {
                        issues.push(PlanIssue::error(
                            "MISSING_SIDE_SEQUENCE",
                            format!("{path}.sideSequence"),
                            Some(item_id.to_owned()),
                            Some("sideSequence"),
                            format!(
                                "第 {order} 个动作组「{}」：尚未选择组内执行顺序。",
                                raw.name.trim()
                            ),
                        ));
                        SideSequence::MemberEachSide
                    }
                };
                let has_separate = raw
                    .members
                    .iter()
                    .any(|m| m.mode == Some(ExecutionMode::SeparateSides));
                let mut group_first_side = None;
                let mut rest_between_sides = 0.0;
                if has_separate {
                    if raw.first_side.is_none() {
                        issues.push(PlanIssue::error(
                            "MISSING_GROUP_FIRST_SIDE",
                            format!("{path}.firstSide"),
                            Some(item_id.to_owned()),
                            Some("firstSide"),
                            format!(
                                "第 {order} 个动作组「{}」：组内包含分侧成员，请选择先做的侧别。",
                                raw.name.trim()
                            ),
                        ));
                    }
                    group_first_side = raw.first_side;
                    rest_between_sides = parse_rest(
                        &raw.rest_between_sides_seconds,
                        &format!("{path}.restBetweenSidesSeconds"),
                        item_id,
                        "restBetweenSidesSeconds",
                        &format!("第 {order} 个动作组 → 换侧休息（秒）"),
                        &mut issues,
                    );
                }
                let rest_between_rounds =
                    if round_count == 1 && raw.rest_between_rounds_seconds.trim().is_empty() {
                        0.0
                    } else {
                        parse_rest(
                            &raw.rest_between_rounds_seconds,
                            &format!("{path}.restBetweenRoundsSeconds"),
                            item_id,
                            "restBetweenRoundsSeconds",
                            &format!("第 {order} 个动作组 → 轮间休息（秒）"),
                            &mut issues,
                        )
                    };
                if round_count == 1 && rest_between_rounds != 0.0 {
                    issues.push(PlanIssue::error(
                        "SINGLE_ROUND_REST",
                        format!("{path}.restBetweenRoundsSeconds"),
                        Some(item_id.to_owned()),
                        Some("restBetweenRoundsSeconds"),
                        format!(
                            "第 {order} 个动作组「{}」：单轮动作组不适用轮间休息，请设为 0。",
                            raw.name.trim()
                        ),
                    ));
                }
                let rest_after = parse_rest(
                    &raw.rest_after_seconds,
                    &format!("{path}.restAfterSeconds"),
                    item_id,
                    "restAfterSeconds",
                    &format!("第 {order} 个动作组 → 组结束休息（秒）"),
                    &mut issues,
                );

                let mut members = Vec::with_capacity(raw.members.len());
                let member_count = raw.members.len();
                for (m_index, member) in raw.members.iter().enumerate() {
                    let m_path = format!("{path}.members[{m_index}]");
                    if !is_stable_key(&member.id) || !seen_ids.insert(member.id.clone()) {
                        return Err(StoreError::Domain(
                            "组内成员标识无效或重复，请重新添加该成员。",
                        ));
                    }
                    let m_label = format!(
                        "第 {order} 个动作组「{}」→ 第 {} 个成员「{}」",
                        if raw.name.trim().is_empty() {
                            "未命名"
                        } else {
                            raw.name.trim()
                        },
                        m_index + 1,
                        if member.exercise_name.trim().is_empty() {
                            "未命名"
                        } else {
                            member.exercise_name.trim()
                        }
                    );
                    let is_last_member = m_index + 1 == member_count;
                    let member_rest =
                        if is_last_member && member.rest_after_seconds.trim().is_empty() {
                            0.0
                        } else {
                            parse_rest(
                                &member.rest_after_seconds,
                                &format!("{m_path}.restAfterSeconds"),
                                &member.id,
                                "restAfterSeconds",
                                &format!("{m_label} → 组内动作间休息（秒）"),
                                &mut issues,
                            )
                        };
                    if let Some(parts) = compile_action_parts(
                        resolve,
                        &member.id,
                        &m_label,
                        &m_path,
                        member.exercise_ref.as_deref(),
                        member.mode,
                        member.per_side,
                        member.start,
                        member.unit,
                        true,
                        None,
                        "",
                        &member.rest_after_seconds,
                        &member.sets,
                        &mut issues,
                    )? {
                        if is_last_member && member_rest != 0.0 {
                            issues.push(PlanIssue::error(
                                "LAST_MEMBER_REST",
                                format!("{m_path}.restAfterSeconds"),
                                Some(member.id.clone()),
                                Some("restAfterSeconds"),
                                format!("{m_label}：最后一名成员的休息由换侧、轮间或组结束边界决定，请设为 0。"),
                            ));
                        }
                        members.push(GroupMember {
                            id: member.id.clone(),
                            order: (m_index + 1) as u32,
                            exercise: parts.exercise,
                            mode: parts.mode,
                            unit: parts.unit,
                            sets: parts.sets,
                            rest_after_seconds: member_rest,
                            note: member.note.clone(),
                        });
                    }
                }
                let group = PlanGroup {
                    id: item_id.to_owned(),
                    order,
                    name: raw.name.clone(),
                    phase,
                    round_count,
                    side_sequence,
                    first_side: group_first_side,
                    transition: raw.transition.clone(),
                    rest_between_sides_seconds: rest_between_sides,
                    rest_between_rounds_seconds: rest_between_rounds,
                    rest_after_seconds: rest_after,
                    note: raw.note.clone(),
                    members,
                };
                if group.requires_transition() && raw.transition.trim().is_empty() {
                    issues.push(PlanIssue::error(
                        "MISSING_TRANSITION",
                        format!("{path}.transition"),
                        Some(item_id.to_owned()),
                        Some("transition"),
                        format!("第 {order} 个动作组「{}」：成员起始体位不同或为混合、未知体位，请填写过渡说明。", raw.name.trim()),
                    ));
                }
                items.push(PlanItem::Group(group));
            }
        }
    }

    if issues
        .iter()
        .any(|issue| issue.severity == IssueSeverity::Error)
    {
        return Ok((None, issues));
    }
    let prescription = Prescription {
        name: draft.name.clone(),
        purpose: draft.purpose.clone(),
        rationale: draft.rationale.clone(),
        items,
    };
    if let Err(message) = prescription.validate() {
        issues.push(PlanIssue::error("DOMAIN_RULE", "plan", None, None, message));
        return Ok((None, issues));
    }
    let occurrences = prescription.expand()?;
    for occurrence in &occurrences {
        for set in &occurrence.sets {
            if let Err(message) = occurrence.alternating_allocation(set) {
                issues.push(PlanIssue::error(
                    "ALTERNATING_ALLOCATION",
                    format!("items[{}]", occurrence.position),
                    Some(occurrence.action_id.clone()),
                    Some("sets"),
                    message,
                ));
            }
        }
    }
    if issues
        .iter()
        .any(|issue| issue.severity == IssueSeverity::Error)
    {
        return Ok((None, issues));
    }

    if check_eligibility {
        if let Err(message) = prescription.validate_for_activation() {
            issues.push(PlanIssue::error(
                "ACTIVATION_RULE",
                "plan",
                None,
                None,
                message,
            ));
        }
    }
    Ok((Some(prescription), issues))
}
