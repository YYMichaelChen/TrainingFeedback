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
            && validation::is_safe_relative_asset_path(&self.path)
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
        const OVERFLOW: &str = "展开后的训练步骤过多，请减少轮次或成员数量。";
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

#[path = "prescription/expansion.rs"]
mod expansion;
#[path = "prescription/validation.rs"]
mod validation;
fn is_non_negative_finite(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

pub(crate) fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
