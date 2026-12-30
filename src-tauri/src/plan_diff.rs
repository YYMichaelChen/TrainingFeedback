//! Prescription comparison and revision numbering, independent of persistence.
use crate::prescription::{
    Dose, ExercisePin, GroupMember, Mode, Phase, PlanAction, PlanGroup, PlanItem, Prescription,
    Side, SideSequence, Start, Unit,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
pub(crate) fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffKind {
    Added,
    Removed,
    Modified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffCategory {
    Structure,
    Dose,
    Text,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanDiffEntry {
    pub kind: DiffKind,
    pub category: DiffCategory,
    pub path: String,
    pub item_id: Option<String>,
    pub label: String,
    pub before: Value,
    pub after: Value,
    pub before_text: String,
    pub after_text: String,
    pub structural: bool,
}

// ---------------------------------------------------------------------------
// Full plan differences and AA.DD classification
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn push_change(
    out: &mut Vec<PlanDiffEntry>,
    kind: DiffKind,
    category: DiffCategory,
    path: impl Into<String>,
    item_id: Option<String>,
    label: impl Into<String>,
    before: Value,
    after: Value,
    before_text: impl Into<String>,
    after_text: impl Into<String>,
) {
    out.push(PlanDiffEntry {
        kind,
        category,
        path: path.into(),
        item_id,
        label: label.into(),
        before,
        after,
        before_text: before_text.into(),
        after_text: after_text.into(),
        structural: category == DiffCategory::Structure,
    });
}

fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Preparation => "准备",
        Phase::Main => "主训练",
        Phase::Cooldown => "放松",
    }
}

fn side_label(side: Option<Side>) -> &'static str {
    match side {
        Some(Side::Left) => "左侧",
        Some(Side::Right) => "右侧",
        None => "未指定",
    }
}

fn start_label(start: Start) -> &'static str {
    match start {
        Start::Left => "先左",
        Start::Right => "先右",
        Start::Either => "任选",
    }
}

fn unit_label(unit: Unit) -> &'static str {
    match unit {
        Unit::Reps => "次",
        Unit::Seconds => "秒",
        Unit::Minutes => "分钟",
        Unit::Breaths => "呼吸",
        Unit::Free => "自由",
    }
}

fn mode_label(mode: Mode) -> String {
    match mode {
        Mode::Whole => "整体完成".to_owned(),
        Mode::SeparateSides => "分侧完成".to_owned(),
        Mode::Alternating { per_side, start } => format!(
            "左右交替（{}，{}）",
            if per_side {
                "每侧次数"
            } else {
                "总次数"
            },
            start_label(start)
        ),
    }
}

fn sequence_label(sequence: SideSequence) -> &'static str {
    match sequence {
        SideSequence::MemberEachSide => "逐个成员完成（分侧成员每轮换侧）",
        SideSequence::SameSideThenSwitch => "每轮先同侧完成所有成员再换侧",
        SideSequence::AllRoundsThenSwitch => "先一侧完成全部轮次再换侧",
    }
}

fn dose_value_text(value: Option<f64>, unit: Unit) -> String {
    match value {
        Some(value) => format!("{} {}", format_number(value), unit_label(unit)),
        None => "未填写".to_owned(),
    }
}

fn rest_text(seconds: f64) -> String {
    format!("{} 秒", format_number(seconds))
}

fn note_text(note: &str) -> String {
    if note.trim().is_empty() {
        "（空白）".to_owned()
    } else {
        note.to_owned()
    }
}

#[allow(clippy::too_many_arguments)]
fn diff_sets(
    out: &mut Vec<PlanDiffEntry>,
    item_id: &str,
    label: &str,
    path: &str,
    before: &[Dose],
    after: &[Dose],
    before_unit: Unit,
    after_unit: Unit,
) {
    let old_sets: BTreeMap<u32, &Dose> = before.iter().map(|s| (s.order, s)).collect();
    let new_sets: BTreeMap<u32, &Dose> = after.iter().map(|s| (s.order, s)).collect();
    for (&order, old) in &old_sets {
        if !new_sets.contains_key(&order) {
            let p = format!("{path}.sets[{}]", order - 1);
            push_change(
                out,
                DiffKind::Removed,
                DiffCategory::Dose,
                p,
                Some(item_id.to_owned()),
                format!("{label} → 第 {order} 组：已移除"),
                json!(old.value),
                Value::Null,
                dose_value_text(old.value, before_unit),
                "已移除",
            );
        }
    }
    for (&order, new) in &new_sets {
        let p = format!("{path}.sets[{}]", order - 1);
        let Some(old) = old_sets.get(&order) else {
            push_change(
                out,
                DiffKind::Added,
                DiffCategory::Dose,
                p,
                Some(item_id.to_owned()),
                format!("{label} → 第 {order} 组：已添加"),
                Value::Null,
                json!(new.value),
                "未包含",
                dose_value_text(new.value, after_unit),
            );
            continue;
        };
        if old.value != new.value {
            push_change(
                out,
                DiffKind::Modified,
                DiffCategory::Dose,
                format!("{p}.value"),
                Some(item_id.to_owned()),
                format!("{label} → 第 {order} 组数值"),
                json!(old.value),
                json!(new.value),
                dose_value_text(old.value, before_unit),
                dose_value_text(new.value, after_unit),
            );
        }
        if old.rest_after_seconds != new.rest_after_seconds {
            push_change(
                out,
                DiffKind::Modified,
                DiffCategory::Dose,
                format!("{p}.restAfterSeconds"),
                Some(item_id.to_owned()),
                format!("{label} → 第 {order} 组组间休息"),
                json!(old.rest_after_seconds),
                json!(new.rest_after_seconds),
                rest_text(old.rest_after_seconds),
                rest_text(new.rest_after_seconds),
            );
        }
        if old.note != new.note {
            push_change(
                out,
                DiffKind::Modified,
                DiffCategory::Text,
                format!("{p}.note"),
                Some(item_id.to_owned()),
                format!("{label} → 第 {order} 组备注"),
                json!(old.note),
                json!(new.note),
                note_text(&old.note),
                note_text(&new.note),
            );
        }
    }
}

fn diff_exercise(
    out: &mut Vec<PlanDiffEntry>,
    item_id: &str,
    label: &str,
    path: &str,
    before: &ExercisePin,
    after: &ExercisePin,
) {
    if before.content.sha256 != after.content.sha256 || before.exercise_ref != after.exercise_ref {
        push_change(
            out,
            DiffKind::Modified,
            DiffCategory::Structure,
            format!("{path}.exerciseRef"),
            Some(item_id.to_owned()),
            format!("{label} → 动作版本"),
            json!(before.content.sha256),
            json!(after.content.sha256),
            format!("{}（第 {} 版）", before.name, before.content.version),
            format!("{}（第 {} 版）", after.name, after.content.version),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn diff_mode_and_unit(
    out: &mut Vec<PlanDiffEntry>,
    item_id: &str,
    label: &str,
    path: &str,
    before_mode: Mode,
    after_mode: Mode,
    before_unit: Unit,
    after_unit: Unit,
) {
    if before_mode != after_mode {
        push_change(
            out,
            DiffKind::Modified,
            DiffCategory::Structure,
            format!("{path}.mode"),
            Some(item_id.to_owned()),
            format!("{label} → 执行方式"),
            json!(mode_label(before_mode)),
            json!(mode_label(after_mode)),
            mode_label(before_mode),
            mode_label(after_mode),
        );
    }
    if before_unit != after_unit {
        push_change(
            out,
            DiffKind::Modified,
            DiffCategory::Dose,
            format!("{path}.unit"),
            Some(item_id.to_owned()),
            format!("{label} → 训练单位"),
            json!(unit_label(before_unit)),
            json!(unit_label(after_unit)),
            unit_label(before_unit),
            unit_label(after_unit),
        );
    }
}

fn action_label(order: u32, action: &PlanAction) -> String {
    format!("第 {order} 个动作「{}」", action.exercise.name)
}

fn group_label(order: u32, group: &PlanGroup) -> String {
    format!("第 {order} 个动作组「{}」", group.name)
}

fn member_label(group_label: &str, order: u32, member: &GroupMember) -> String {
    format!(
        "{group_label} → 第 {order} 个成员「{}」",
        member.exercise.name
    )
}

pub(crate) fn diff_prescriptions(
    before: Option<&Prescription>,
    after: &Prescription,
) -> Vec<PlanDiffEntry> {
    let mut out = Vec::new();
    let Some(before) = before else {
        for (index, item) in after.items.iter().enumerate() {
            let order = (index + 1) as u32;
            let label = match item {
                PlanItem::Action(action) => action_label(order, action),
                PlanItem::Group(group) => group_label(order, group),
            };
            push_change(
                &mut out,
                DiffKind::Added,
                DiffCategory::Structure,
                format!("items[{index}]"),
                Some(item.id().to_owned()),
                format!("{label}：已添加"),
                Value::Null,
                json!(label),
                "未包含",
                &label,
            );
            if let PlanItem::Group(group) = item {
                for (m_index, member) in group.members.iter().enumerate() {
                    let m_label = member_label(&label, (m_index + 1) as u32, member);
                    push_change(
                        &mut out,
                        DiffKind::Added,
                        DiffCategory::Structure,
                        format!("items[{index}].members[{m_index}]"),
                        Some(member.id.clone()),
                        format!("{m_label}：已添加"),
                        Value::Null,
                        json!(m_label),
                        "未包含",
                        m_label,
                    );
                }
            }
        }
        return out;
    };

    if before.name != after.name {
        push_change(
            &mut out,
            DiffKind::Modified,
            DiffCategory::Text,
            "name",
            None,
            "计划名称",
            json!(before.name),
            json!(after.name),
            note_text(&before.name),
            note_text(&after.name),
        );
    }
    if before.purpose != after.purpose {
        push_change(
            &mut out,
            DiffKind::Modified,
            DiffCategory::Text,
            "purpose",
            None,
            "计划目的",
            json!(before.purpose),
            json!(after.purpose),
            note_text(&before.purpose),
            note_text(&after.purpose),
        );
    }

    let old_items: BTreeMap<&str, &PlanItem> = before.items.iter().map(|i| (i.id(), i)).collect();
    let new_items: BTreeMap<&str, &PlanItem> = after.items.iter().map(|i| (i.id(), i)).collect();
    let old_positions: HashMap<&str, usize> = before
        .items
        .iter()
        .enumerate()
        .map(|(idx, item)| (item.id(), idx))
        .collect();
    let new_positions: HashMap<&str, usize> = after
        .items
        .iter()
        .enumerate()
        .map(|(idx, item)| (item.id(), idx))
        .collect();

    for (id, old) in &old_items {
        if !new_items.contains_key(id) {
            let label = match old {
                PlanItem::Action(a) => action_label(old.order(), a),
                PlanItem::Group(g) => group_label(old.order(), g),
            };
            push_change(
                &mut out,
                DiffKind::Removed,
                DiffCategory::Structure,
                format!("items[{}]", old_positions[id]),
                Some((*id).to_owned()),
                format!("{label}：已移除"),
                json!(label),
                Value::Null,
                label,
                "已移除",
            );
        }
    }
    for (id, new) in &new_items {
        let new_idx = new_positions[id];
        let new_order = (new_idx + 1) as u32;
        let new_label = match new {
            PlanItem::Action(a) => action_label(new_order, a),
            PlanItem::Group(a) => group_label(new_order, a),
        };
        let Some(old) = old_items.get(id) else {
            push_change(
                &mut out,
                DiffKind::Added,
                DiffCategory::Structure,
                format!("items[{new_idx}]"),
                Some((*id).to_owned()),
                format!("{new_label}：已添加"),
                Value::Null,
                json!(new_label),
                "未包含",
                &new_label,
            );
            if let PlanItem::Group(group) = new {
                for (m_index, member) in group.members.iter().enumerate() {
                    let m_label = member_label(&new_label, (m_index + 1) as u32, member);
                    push_change(
                        &mut out,
                        DiffKind::Added,
                        DiffCategory::Structure,
                        format!("items[{new_idx}].members[{m_index}]"),
                        Some(member.id.clone()),
                        format!("{m_label}：已添加"),
                        Value::Null,
                        json!(m_label),
                        "未包含",
                        m_label,
                    );
                }
            }
            continue;
        };
        let old_label = match old {
            PlanItem::Action(a) => action_label(old.order(), a),
            PlanItem::Group(g) => group_label(old.order(), g),
        };
        let old_idx = old_positions[id];
        let path = format!("items[{new_idx}]");
        if old_idx != new_idx {
            push_change(
                &mut out,
                DiffKind::Modified,
                DiffCategory::Structure,
                format!("{path}.order"),
                Some((*id).to_owned()),
                format!("{old_label} → 顺序"),
                json!(old_idx + 1),
                json!(new_idx + 1),
                format!("第 {} 位", old_idx + 1),
                format!("第 {} 位", new_idx + 1),
            );
        }
        match (old, new) {
            (PlanItem::Action(old_a), PlanItem::Action(new_a)) => {
                if old_a.phase != new_a.phase {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Structure,
                        format!("{path}.phase"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 阶段"),
                        json!(phase_label(old_a.phase)),
                        json!(phase_label(new_a.phase)),
                        phase_label(old_a.phase),
                        phase_label(new_a.phase),
                    );
                }
                diff_exercise(
                    &mut out,
                    id,
                    &old_label,
                    &path,
                    &old_a.exercise,
                    &new_a.exercise,
                );
                diff_mode_and_unit(
                    &mut out, id, &old_label, &path, old_a.mode, new_a.mode, old_a.unit, new_a.unit,
                );
                if old_a.first_side != new_a.first_side {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Structure,
                        format!("{path}.firstSide"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 先做侧"),
                        json!(side_label(old_a.first_side)),
                        json!(side_label(new_a.first_side)),
                        side_label(old_a.first_side),
                        side_label(new_a.first_side),
                    );
                }
                diff_sets(
                    &mut out,
                    id,
                    &old_label,
                    &path,
                    &old_a.sets,
                    &new_a.sets,
                    old_a.unit,
                    new_a.unit,
                );
                if old_a.rest_between_sides_seconds != new_a.rest_between_sides_seconds {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Dose,
                        format!("{path}.restBetweenSidesSeconds"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 换侧休息"),
                        json!(old_a.rest_between_sides_seconds),
                        json!(new_a.rest_between_sides_seconds),
                        rest_text(old_a.rest_between_sides_seconds),
                        rest_text(new_a.rest_between_sides_seconds),
                    );
                }
                if old_a.rest_after_seconds != new_a.rest_after_seconds {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Dose,
                        format!("{path}.restAfterSeconds"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 动作后休息"),
                        json!(old_a.rest_after_seconds),
                        json!(new_a.rest_after_seconds),
                        rest_text(old_a.rest_after_seconds),
                        rest_text(new_a.rest_after_seconds),
                    );
                }
                if old_a.note != new_a.note {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Text,
                        format!("{path}.note"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 备注"),
                        json!(old_a.note),
                        json!(new_a.note),
                        note_text(&old_a.note),
                        note_text(&new_a.note),
                    );
                }
            }
            (PlanItem::Group(old_g), PlanItem::Group(new_g)) => {
                if old_g.name != new_g.name {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Text,
                        format!("{path}.name"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 组名称"),
                        json!(old_g.name),
                        json!(new_g.name),
                        note_text(&old_g.name),
                        note_text(&new_g.name),
                    );
                }
                if old_g.phase != new_g.phase {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Structure,
                        format!("{path}.phase"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 阶段"),
                        json!(phase_label(old_g.phase)),
                        json!(phase_label(new_g.phase)),
                        phase_label(old_g.phase),
                        phase_label(new_g.phase),
                    );
                }
                if old_g.round_count != new_g.round_count {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Structure,
                        format!("{path}.roundCount"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 轮次"),
                        json!(old_g.round_count),
                        json!(new_g.round_count),
                        format!("{} 轮", old_g.round_count),
                        format!("{} 轮", new_g.round_count),
                    );
                }
                if old_g.side_sequence != new_g.side_sequence {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Structure,
                        format!("{path}.sideSequence"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 组内执行顺序"),
                        json!(sequence_label(old_g.side_sequence)),
                        json!(sequence_label(new_g.side_sequence)),
                        sequence_label(old_g.side_sequence),
                        sequence_label(new_g.side_sequence),
                    );
                }
                if old_g.first_side != new_g.first_side {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Structure,
                        format!("{path}.firstSide"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 组先做侧"),
                        json!(side_label(old_g.first_side)),
                        json!(side_label(new_g.first_side)),
                        side_label(old_g.first_side),
                        side_label(new_g.first_side),
                    );
                }
                if old_g.transition != new_g.transition {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Text,
                        format!("{path}.transition"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 过渡说明"),
                        json!(old_g.transition),
                        json!(new_g.transition),
                        note_text(&old_g.transition),
                        note_text(&new_g.transition),
                    );
                }
                for (field, old_rest, new_rest, rest_label) in [
                    (
                        "restBetweenSidesSeconds",
                        old_g.rest_between_sides_seconds,
                        new_g.rest_between_sides_seconds,
                        "换侧休息",
                    ),
                    (
                        "restBetweenRoundsSeconds",
                        old_g.rest_between_rounds_seconds,
                        new_g.rest_between_rounds_seconds,
                        "轮间休息",
                    ),
                    (
                        "restAfterSeconds",
                        old_g.rest_after_seconds,
                        new_g.rest_after_seconds,
                        "组结束休息",
                    ),
                ] {
                    if old_rest != new_rest {
                        push_change(
                            &mut out,
                            DiffKind::Modified,
                            DiffCategory::Dose,
                            format!("{path}.{field}"),
                            Some((*id).to_owned()),
                            format!("{old_label} → {rest_label}"),
                            json!(old_rest),
                            json!(new_rest),
                            rest_text(old_rest),
                            rest_text(new_rest),
                        );
                    }
                }
                if old_g.note != new_g.note {
                    push_change(
                        &mut out,
                        DiffKind::Modified,
                        DiffCategory::Text,
                        format!("{path}.note"),
                        Some((*id).to_owned()),
                        format!("{old_label} → 组备注"),
                        json!(old_g.note),
                        json!(new_g.note),
                        note_text(&old_g.note),
                        note_text(&new_g.note),
                    );
                }
                diff_members(
                    &mut out,
                    id,
                    &old_label,
                    &new_label,
                    &path,
                    &old_g.members,
                    &new_g.members,
                );
            }
            _ => {
                push_change(
                    &mut out,
                    DiffKind::Modified,
                    DiffCategory::Structure,
                    path,
                    Some((*id).to_owned()),
                    format!("{old_label} → 节点类型"),
                    json!(old_label),
                    json!(new_label),
                    old_label,
                    new_label,
                );
            }
        }
    }
    out
}

fn diff_members(
    out: &mut Vec<PlanDiffEntry>,
    _group_id: &str,
    old_group_label: &str,
    new_group_label: &str,
    group_path: &str,
    before: &[GroupMember],
    after: &[GroupMember],
) {
    let old_map: BTreeMap<&str, &GroupMember> = before.iter().map(|m| (m.id.as_str(), m)).collect();
    let new_map: BTreeMap<&str, &GroupMember> = after.iter().map(|m| (m.id.as_str(), m)).collect();
    let old_pos: HashMap<&str, usize> = before
        .iter()
        .enumerate()
        .map(|(i, m)| (m.id.as_str(), i))
        .collect();
    let new_pos: HashMap<&str, usize> = after
        .iter()
        .enumerate()
        .map(|(i, m)| (m.id.as_str(), i))
        .collect();

    for (id, old) in &old_map {
        if !new_map.contains_key(id) {
            let label = member_label(old_group_label, old.order, old);
            push_change(
                out,
                DiffKind::Removed,
                DiffCategory::Structure,
                format!("{group_path}.members[{}]", old_pos[id]),
                Some((*id).to_owned()),
                format!("{label}：已移除"),
                json!(label),
                Value::Null,
                label,
                "已移除",
            );
        }
    }
    for (id, new) in &new_map {
        let new_idx = new_pos[id];
        let label = member_label(new_group_label, (new_idx + 1) as u32, new);
        let path = format!("{group_path}.members[{new_idx}]");
        let Some(old) = old_map.get(id) else {
            push_change(
                out,
                DiffKind::Added,
                DiffCategory::Structure,
                path,
                Some((*id).to_owned()),
                format!("{label}：已添加"),
                Value::Null,
                json!(label),
                "未包含",
                label,
            );
            continue;
        };
        let old_label = member_label(old_group_label, old.order, old);
        if old_pos[id] != new_idx {
            push_change(
                out,
                DiffKind::Modified,
                DiffCategory::Structure,
                format!("{path}.order"),
                Some((*id).to_owned()),
                format!("{old_label} → 成员顺序"),
                json!(old_pos[id] + 1),
                json!(new_idx + 1),
                format!("第 {} 位", old_pos[id] + 1),
                format!("第 {} 位", new_idx + 1),
            );
        }
        diff_exercise(out, id, &old_label, &path, &old.exercise, &new.exercise);
        diff_mode_and_unit(
            out, id, &old_label, &path, old.mode, new.mode, old.unit, new.unit,
        );
        diff_sets(
            out, id, &old_label, &path, &old.sets, &new.sets, old.unit, new.unit,
        );
        if old.rest_after_seconds != new.rest_after_seconds {
            push_change(
                out,
                DiffKind::Modified,
                DiffCategory::Dose,
                format!("{path}.restAfterSeconds"),
                Some((*id).to_owned()),
                format!("{old_label} → 组内动作间休息"),
                json!(old.rest_after_seconds),
                json!(new.rest_after_seconds),
                rest_text(old.rest_after_seconds),
                rest_text(new.rest_after_seconds),
            );
        }
        if old.note != new.note {
            push_change(
                out,
                DiffKind::Modified,
                DiffCategory::Text,
                format!("{path}.note"),
                Some((*id).to_owned()),
                format!("{old_label} → 成员备注"),
                json!(old.note),
                json!(new.note),
                note_text(&old.note),
                note_text(&new.note),
            );
        }
    }
}

pub(crate) fn version_string(base: u32, structural: u32, dose: u32) -> String {
    format!("plan-{base:03}.{structural:02}.{dose:02}")
}

pub(crate) fn next_upgrade_parts(
    source_structural: u32,
    source_dose: u32,
    changes: &[PlanDiffEntry],
) -> Option<(u32, u32)> {
    if changes.is_empty() {
        None
    } else if changes.iter().any(|change| change.structural) {
        Some((source_structural + 1, 0))
    } else {
        Some((source_structural, source_dose + 1))
    }
}
