use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Bounds one expanded session so untrusted round counts cannot exhaust memory.
pub const MAX_OCCURRENCES: usize = 4096;
pub const MAX_PLAN_ITEMS: usize = 256;
pub const MAX_SETS_PER_ACTION: usize = 64;

const MAX_KEY_LEN: usize = 128;
const MAX_ASSET_PATH_LEN: usize = 512;
const MAX_EXACT_REPS: f64 = (1u64 << 53) as f64;
const MAX_GROUP_MEMBERS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    Left,
    Right,
    Either,
}

impl Start {
    pub fn side(self) -> Option<Side> {
        match self {
            Self::Left => Some(Side::Left),
            Self::Right => Some(Side::Right),
            Self::Either => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Reps,
    Seconds,
    Minutes,
    Breaths,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Whole,
    SeparateSides,
    Alternating {
        #[serde(rename = "perSide")]
        per_side: bool,
        start: Start,
    },
}

impl Mode {
    pub fn per_side(self) -> bool {
        match self {
            Self::Whole => false,
            Self::SeparateSides => true,
            Self::Alternating { per_side, .. } => per_side,
        }
    }

    pub fn is_separate_sides(self) -> bool {
        matches!(self, Self::SeparateSides)
    }

    /// Planned allocation only; never infers actual left/right performance.
    pub fn alternating_allocation(
        self,
        dose: &Dose,
    ) -> Result<Option<AlternatingAllocation>, &'static str> {
        let Self::Alternating { per_side, start } = self else {
            return Ok(None);
        };
        let value = dose.value.ok_or("左右交替需要填写次数。")?;
        if !is_non_negative_finite(value) || value.fract() != 0.0 || value > MAX_EXACT_REPS {
            return Err("左右交替的次数必须是有限非负整数。");
        }
        let count = value as u64;
        let allocation = if per_side {
            AlternatingAllocation {
                total: count.checked_mul(2).ok_or("左右交替次数过大，无法计算。")?,
                left: Some(count),
                right: Some(count),
                first_side: start.side(),
            }
        } else {
            match start {
                Start::Left => AlternatingAllocation {
                    total: count,
                    left: Some(count / 2 + count % 2),
                    right: Some(count / 2),
                    first_side: Some(Side::Left),
                },
                Start::Right => AlternatingAllocation {
                    total: count,
                    left: Some(count / 2),
                    right: Some(count / 2 + count % 2),
                    first_side: Some(Side::Right),
                },
                Start::Either if count % 2 == 0 => AlternatingAllocation {
                    total: count,
                    left: Some(count / 2),
                    right: Some(count / 2),
                    first_side: None,
                },
                Start::Either => AlternatingAllocation {
                    total: count,
                    left: None,
                    right: None,
                    first_side: None,
                },
            }
        };
        Ok(Some(allocation))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Preparation,
    Main,
    Cooldown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideSequence {
    MemberEachSide,
    SameSideThenSwitch,
    AllRoundsThenSwitch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestBoundary {
    Member,
    SideSwitch,
    Round,
    ActionExit,
    GroupExit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlternatingAllocation {
    pub total: u64,
    pub left: Option<u64>,
    pub right: Option<u64>,
    pub first_side: Option<Side>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseSource {
    Bundled,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseRef {
    pub source: ExerciseSource,
    pub key: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentPin {
    pub id: String,
    pub version: u32,
    pub sha256: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartingPosition {
    Supine,
    Prone,
    SideLying,
    Quadruped,
    Seated,
    Kneeling,
    Standing,
    Mixed,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantRole {
    Base,
    Variant,
    Standalone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassificationPin {
    pub family_key: Option<String>,
    pub variant_role: VariantRole,
    pub variant_order: u32,
    pub parent_exercise: Option<ExerciseRef>,
    pub starting_position_class: StartingPosition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidanceStep {
    pub order: u32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidancePin {
    pub purpose: String,
    pub starting_position: String,
    pub steps: Vec<GuidanceStep>,
    pub breathing: String,
    pub tempo_or_pacing: String,
    pub intended_sensations: Vec<String>,
    pub common_compensations: Vec<String>,
    pub stop_criteria: Vec<String>,
    pub regressions: Vec<String>,
    pub progressions: Vec<String>,
    pub equipment: Vec<String>,
    pub applicability: String,
    pub cautions: String,
}

impl GuidancePin {
    pub fn text_complete(&self) -> bool {
        [
            &self.purpose,
            &self.starting_position,
            &self.breathing,
            &self.tempo_or_pacing,
            &self.applicability,
            &self.cautions,
        ]
        .into_iter()
        .all(|text| !text.trim().is_empty())
            && [
                &self.intended_sensations,
                &self.common_compensations,
                &self.stop_criteria,
                &self.regressions,
                &self.progressions,
            ]
            .into_iter()
            .all(|entries| {
                !entries.is_empty() && entries.iter().all(|entry| !entry.trim().is_empty())
            })
            && self.equipment.iter().all(|entry| !entry.trim().is_empty())
            && !self.steps.is_empty()
            && self
                .steps
                .iter()
                .all(|step| step.order > 0 && !step.text.trim().is_empty())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetAvailability {
    Available,
    Missing,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetPin {
    pub path: String,
    pub sha256: String,
    pub caption: String,
    pub required: bool,
    pub availability: AssetAvailability,
}

impl AssetPin {
    pub fn is_usable(&self) -> bool {
        self.availability == AssetAvailability::Available
            && is_safe_relative_asset_path(&self.path)
            && is_sha256(&self.sha256)
    }
}

/// Immutable content, guidance, classification and asset pin captured at activation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExercisePin {
    pub exercise_ref: ExerciseRef,
    pub name: String,
    pub content: ContentPin,
    pub body_areas: Vec<String>,
    pub classification: ClassificationPin,
    pub guidance: GuidancePin,
    #[serde(default)]
    pub counting: String,
    #[serde(default)]
    pub supporting: bool,
    pub assets: Vec<AssetPin>,
    pub enabled: bool,
    pub reviewed: bool,
}

impl ExercisePin {
    pub fn text_complete(&self) -> bool {
        !self.name.trim().is_empty()
            && !self.counting.trim().is_empty()
            && !self.body_areas.is_empty()
            && self.body_areas.iter().all(|area| !area.trim().is_empty())
            && self.guidance.text_complete()
    }

    pub fn images_valid(&self) -> bool {
        let mut available = 0usize;
        for asset in &self.assets {
            if asset.is_usable() {
                available += 1;
            } else if asset.required {
                return false;
            }
        }
        available > 0
    }

    /// New imports and bundled entries share the same minimum content contract.
    pub fn validate_guidance(&self, secondary_areas: &[String]) -> Result<(), &'static str> {
        if self.name.trim().is_empty() || self.name.chars().count() > 120 {
            return Err("动作名称不能为空，且不能超过 120 个字。");
        }
        if self.body_areas.is_empty()
            || self
                .body_areas
                .iter()
                .chain(secondary_areas)
                .any(|s| s.trim().is_empty())
        {
            return Err("请至少填写一个主要部位，部位列表不能包含空项。");
        }
        if !self.text_complete()
            || !self
                .guidance
                .steps
                .iter()
                .enumerate()
                .all(|(index, step)| step.order as usize == index + 1)
        {
            return Err("指导文字不完整，请按模板补全步骤、计数和其他必填项，列表不能包含空项。");
        }
        if !self.images_valid()
            || self
                .assets
                .iter()
                .any(|asset| asset.caption.trim().is_empty())
        {
            return Err("缺少有效示意图或图片说明，请检查图片和指导文件。");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dose {
    pub order: u32,
    pub value: Option<f64>,
    pub note: String,
    /// Rest after this set within the same occurrence; zero on the final set.
    pub rest_after_seconds: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanAction {
    pub id: String,
    pub order: u32,
    pub phase: Phase,
    pub exercise: ExercisePin,
    pub mode: Mode,
    pub unit: Unit,
    pub sets: Vec<Dose>,
    pub first_side: Option<Side>,
    pub rest_between_sides_seconds: f64,
    pub rest_after_seconds: f64,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupMember {
    pub id: String,
    pub order: u32,
    pub exercise: ExercisePin,
    pub mode: Mode,
    pub unit: Unit,
    /// Per-round sets, repeated once per group round and indicated side.
    pub sets: Vec<Dose>,
    pub rest_after_seconds: f64,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionTransition {
    pub from: StartingPosition,
    pub to: StartingPosition,
    pub same_class: bool,
    pub instruction: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanGroup {
    pub id: String,
    pub order: u32,
    pub name: String,
    pub phase: Phase,
    pub round_count: u32,
    pub side_sequence: SideSequence,
    pub first_side: Option<Side>,
    pub transition: String,
    pub rest_between_sides_seconds: f64,
    pub rest_between_rounds_seconds: f64,
    pub rest_after_seconds: f64,
    pub note: String,
    pub members: Vec<GroupMember>,
}

impl PlanGroup {
    pub fn requires_transition(&self) -> bool {
        let mut classes = HashSet::new();
        for member in &self.members {
            classes.insert(member.exercise.classification.starting_position_class);
        }
        classes.len() > 1
            || classes.contains(&StartingPosition::Mixed)
            || classes.contains(&StartingPosition::Unknown)
    }

    pub fn member_transition(
        &self,
        from_member_id: &str,
        to_member_id: &str,
    ) -> Result<PositionTransition, &'static str> {
        let from = self
            .members
            .iter()
            .find(|member| member.id == from_member_id)
            .ok_or("找不到组内来源成员，请重新选择。")?;
        let to = self
            .members
            .iter()
            .find(|member| member.id == to_member_id)
            .ok_or("找不到组内目标成员，请重新选择。")?;
        let needs_transition = self.requires_transition();
        Ok(PositionTransition {
            from: from.exercise.classification.starting_position_class,
            to: to.exercise.classification.starting_position_class,
            same_class: from.exercise.classification.starting_position_class
                == to.exercise.classification.starting_position_class,
            instruction: if needs_transition && !self.transition.trim().is_empty() {
                Some(self.transition.clone())
            } else {
                None
            },
        })
    }

    fn occurrence_count(&self) -> Result<usize, &'static str> {
        const OVERFLOW: &str = "展开后的训练位置过多，请减少轮次或成员数量。";
        let per_round = match self.side_sequence {
            SideSequence::MemberEachSide => {
                self.members.iter().try_fold(0usize, |total, member| {
                    let count = if member.mode.is_separate_sides() {
                        2
                    } else {
                        1
                    };
                    total.checked_add(count).ok_or(OVERFLOW)
                })?
            }
            SideSequence::SameSideThenSwitch | SideSequence::AllRoundsThenSwitch => {
                self.members.len().checked_mul(2).ok_or(OVERFLOW)?
            }
        };
        per_round
            .checked_mul(self.round_count as usize)
            .ok_or(OVERFLOW)
    }

    fn positions(&self) -> Result<Vec<(usize, u32, Option<Side>)>, &'static str> {
        let capacity = self.occurrence_count()?;
        let mut positions = Vec::with_capacity(capacity);
        let mut members: Vec<usize> = (0..self.members.len()).collect();
        members.sort_by_key(|&index| self.members[index].order);
        let rounds = 1..=self.round_count;
        match self.side_sequence {
            SideSequence::MemberEachSide => {
                for round in rounds {
                    for &member in &members {
                        if self.members[member].mode.is_separate_sides() {
                            let first = self
                                .first_side
                                .ok_or("组内包含分侧成员，请选择先做的侧别。")?;
                            positions.push((member, round, Some(first)));
                            positions.push((member, round, Some(first.opposite())));
                        } else {
                            positions.push((member, round, None));
                        }
                    }
                }
            }
            SideSequence::SameSideThenSwitch => {
                let first = self.first_side.ok_or("分侧动作组需要明确先做的侧别。")?;
                for round in rounds {
                    for side in [first, first.opposite()] {
                        for &member in &members {
                            positions.push((member, round, Some(side)));
                        }
                    }
                }
            }
            SideSequence::AllRoundsThenSwitch => {
                let first = self.first_side.ok_or("分侧动作组需要明确先做的侧别。")?;
                for side in [first, first.opposite()] {
                    for round in 1..=self.round_count {
                        for &member in &members {
                            positions.push((member, round, Some(side)));
                        }
                    }
                }
            }
        }
        Ok(positions)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlanItem {
    Action(PlanAction),
    Group(PlanGroup),
}

impl PlanItem {
    pub fn id(&self) -> &str {
        match self {
            Self::Action(action) => &action.id,
            Self::Group(group) => &group.id,
        }
    }

    pub fn order(&self) -> u32 {
        match self {
            Self::Action(action) => action.order,
            Self::Group(group) => group.order,
        }
    }

    fn occurrence_count(&self) -> Result<usize, &'static str> {
        match self {
            Self::Action(action) => Ok(if action.mode.is_separate_sides() {
                2
            } else {
                1
            }),
            Self::Group(group) => group.occurrence_count(),
        }
    }
}

/// Normalized, executable plan prescription; no Tauri or persistence dependency.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prescription {
    pub name: String,
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub rationale: String,
    pub items: Vec<PlanItem>,
}

impl Prescription {
    pub fn new(name: String, items: Vec<PlanItem>) -> Result<Self, &'static str> {
        let prescription = Self {
            name,
            purpose: String::new(),
            rationale: String::new(),
            items,
        };
        prescription.validate()?;
        Ok(prescription)
    }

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

    /// Expands standalone actions and group rounds/side sequences into uniquely
    /// positioned occurrences with one designated rest at each boundary.
    pub fn expand(&self) -> Result<Vec<Occurrence>, &'static str> {
        let total = self.validate_structure()?;
        let mut occurrences = Vec::with_capacity(total);
        let mut items: Vec<&PlanItem> = self.items.iter().collect();
        items.sort_by_key(|item| item.order());

        for item in items {
            match item {
                PlanItem::Action(action) => {
                    let mut sets = action.sets.clone();
                    sets.sort_by_key(|dose| dose.order);
                    let position = occurrences.len() as u32;
                    if let Some(first) = action.first_side {
                        occurrences.push(Occurrence {
                            position,
                            group_id: None,
                            group_name: None,
                            round: None,
                            batch_side: None,
                            action_id: action.id.clone(),
                            phase: action.phase,
                            exercise: action.exercise.clone(),
                            side: Some(first),
                            mode: action.mode,
                            sets: sets.clone(),
                            unit: action.unit,
                            note: action.note.clone(),
                            rest_after_seconds: action.rest_between_sides_seconds,
                            rest_boundary: RestBoundary::SideSwitch,
                            transition: None,
                        });
                        occurrences.push(Occurrence {
                            position: position + 1,
                            group_id: None,
                            group_name: None,
                            round: None,
                            batch_side: None,
                            action_id: action.id.clone(),
                            phase: action.phase,
                            exercise: action.exercise.clone(),
                            side: Some(first.opposite()),
                            mode: action.mode,
                            sets,
                            unit: action.unit,
                            note: action.note.clone(),
                            rest_after_seconds: action.rest_after_seconds,
                            rest_boundary: RestBoundary::ActionExit,
                            transition: None,
                        });
                    } else {
                        occurrences.push(Occurrence {
                            position,
                            group_id: None,
                            group_name: None,
                            round: None,
                            batch_side: None,
                            action_id: action.id.clone(),
                            phase: action.phase,
                            exercise: action.exercise.clone(),
                            side: None,
                            mode: action.mode,
                            sets,
                            unit: action.unit,
                            note: action.note.clone(),
                            rest_after_seconds: action.rest_after_seconds,
                            rest_boundary: RestBoundary::ActionExit,
                            transition: None,
                        });
                    }
                }
                PlanItem::Group(group) => {
                    let positions = group.positions()?;
                    // positions() orders the visits but retains the original member indices.
                    let members = &group.members;
                    let sorted_sets: Vec<Vec<Dose>> = members
                        .iter()
                        .map(|member| {
                            let mut sets = member.sets.clone();
                            sets.sort_by_key(|dose| dose.order);
                            sets
                        })
                        .collect();
                    let transition = if !group.transition.trim().is_empty() {
                        Some(group.transition.clone())
                    } else {
                        None
                    };
                    for (index, &(member_index, round, side)) in positions.iter().enumerate() {
                        let member = &members[member_index];
                        let following = positions.get(index + 1);
                        let (rest_after_seconds, rest_boundary) = match following {
                            None => (group.rest_after_seconds, RestBoundary::GroupExit),
                            Some(&(next_member, next_round, next_side)) => {
                                if group.side_sequence == SideSequence::AllRoundsThenSwitch
                                    && side != next_side
                                {
                                    (group.rest_between_sides_seconds, RestBoundary::SideSwitch)
                                } else if round != next_round {
                                    (group.rest_between_rounds_seconds, RestBoundary::Round)
                                } else if side != next_side
                                    && (group.side_sequence == SideSequence::SameSideThenSwitch
                                        || member_index == next_member)
                                {
                                    (group.rest_between_sides_seconds, RestBoundary::SideSwitch)
                                } else {
                                    (member.rest_after_seconds, RestBoundary::Member)
                                }
                            }
                        };
                        occurrences.push(Occurrence {
                            position: occurrences.len() as u32,
                            group_id: Some(group.id.clone()),
                            group_name: Some(group.name.clone()),
                            round: Some(round),
                            batch_side: if group.side_sequence == SideSequence::AllRoundsThenSwitch
                            {
                                side
                            } else {
                                None
                            },
                            action_id: member.id.clone(),
                            phase: group.phase,
                            exercise: member.exercise.clone(),
                            side,
                            mode: member.mode,
                            sets: sorted_sets[member_index].clone(),
                            unit: member.unit,
                            note: member.note.clone(),
                            rest_after_seconds,
                            rest_boundary,
                            transition: transition.clone(),
                        });
                    }
                }
            }
        }
        Ok(occurrences)
    }

    fn validate_structure(&self) -> Result<usize, &'static str> {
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
                .ok_or("展开后的训练位置过多，请减少轮次或成员数量。")?;
            match item {
                PlanItem::Action(action) => validate_standalone(action)?,
                PlanItem::Group(group) => validate_group(group, &mut item_ids)?,
            }
        }
        Ok(total_occurrences)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Occurrence {
    pub position: u32,
    pub group_id: Option<String>,
    pub group_name: Option<String>,
    pub round: Option<u32>,
    /// Round-batch side target; populated only for `all_rounds_then_switch`.
    pub batch_side: Option<Side>,
    pub action_id: String,
    pub phase: Phase,
    pub exercise: ExercisePin,
    pub side: Option<Side>,
    pub mode: Mode,
    pub sets: Vec<Dose>,
    pub unit: Unit,
    pub note: String,
    pub rest_after_seconds: f64,
    pub rest_boundary: RestBoundary,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
}

impl Occurrence {
    pub fn alternating_allocation(
        &self,
        dose: &Dose,
    ) -> Result<Option<AlternatingAllocation>, &'static str> {
        self.mode.alternating_allocation(dose)
    }

    pub fn position_transition(&self, next: &Occurrence) -> PositionTransition {
        let from = self.exercise.classification.starting_position_class;
        let to = next.exercise.classification.starting_position_class;
        let same_group = self.group_id.is_some() && self.group_id == next.group_id;
        PositionTransition {
            from,
            to,
            same_class: from == to,
            instruction: if same_group {
                next.transition.clone()
            } else {
                None
            },
        }
    }
}

impl Occurrence {
    pub(crate) fn same_round_batch(&self, other: &Self) -> bool {
        self.group_id.is_some()
            && self.group_id == other.group_id
            && self.round == other.round
            && self.batch_side == other.batch_side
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
            return Err("左右交替仅支持“次”作为剂量单位。");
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
                return Err("自由剂量的数值留空时必须填写说明。");
            }
            None => return Err("该剂量单位需要填写数值。"),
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
                return Err("独立动作不能关联动作族或上级动作。");
            }
        }
        VariantRole::Base | VariantRole::Variant => {
            if !classification
                .family_key
                .as_deref()
                .is_some_and(is_stable_key)
            {
                return Err("动作族标识无效，请检查动作分类。");
            }
            if let Some(parent) = &classification.parent_exercise {
                if classification.variant_role == VariantRole::Base || parent == &pin.exercise_ref {
                    return Err("动作族基础动作不能设置上级，且动作不能以自身为上级。");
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

fn is_non_negative_finite(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

fn is_stable_key(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=MAX_KEY_LEN).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|&byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_safe_relative_asset_path(path: &str) -> bool {
    if path.is_empty() || path.len() > MAX_ASSET_PATH_LEN || path.starts_with(['/', '\\']) {
        return false;
    }
    path.split(['/', '\\']).all(|segment| {
        !segment.is_empty() && segment != "." && segment != ".." && !segment.contains(':')
    })
}
