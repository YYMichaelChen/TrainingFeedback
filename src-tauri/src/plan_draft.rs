//! Editable values retain the user's exact text until compilation.
use crate::prescription::{Phase, Side, SideSequence, Start, Unit};
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub const DRAFT_FORMAT_VERSION: u32 = 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanRevisionStatus {
    Draft,
    Active,
    Superseded,
}

pub(crate) fn default_format_version() -> u32 {
    DRAFT_FORMAT_VERSION
}

fn empty_text() -> String {
    String::new()
}

fn deserialize_number_text<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum TextOrNumber {
        Text(String),
        Number(serde_json::Number),
    }

    match Option::<TextOrNumber>::deserialize(deserializer)? {
        Some(TextOrNumber::Text(text)) => Ok(text),
        Some(TextOrNumber::Number(number)) => Ok(number.to_string()),
        None => Ok(String::new()),
    }
}

fn deserialize_optional_enum<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    match Option::<Value>::deserialize(deserializer)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
        Some(value) => T::deserialize(value)
            .map(Some)
            .map_err(serde::de::Error::custom),
    }
}

// ---------------------------------------------------------------------------
// Raw editable draft document (numbers stay verbatim strings)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawPlanDraft {
    #[serde(default = "default_format_version")]
    pub format_version: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub rationale: String,
    #[serde(default)]
    pub items: Vec<RawPlanItem>,
}

impl Default for RawPlanDraft {
    fn default() -> Self {
        Self {
            format_version: DRAFT_FORMAT_VERSION,
            name: String::new(),
            purpose: String::new(),
            rationale: String::new(),
            items: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Whole,
    SeparateSides,
    Alternating,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RawPlanItem {
    Action(RawAction),
    Group(RawGroup),
}

impl RawPlanItem {
    pub fn id(&self) -> &str {
        match self {
            Self::Action(action) => &action.id,
            Self::Group(group) => &group.id,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RawAction {
    pub id: String,
    #[serde(default)]
    pub exercise_ref: Option<String>,
    #[serde(default)]
    pub exercise_name: String,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub phase: Option<Phase>,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub mode: Option<ExecutionMode>,
    #[serde(default)]
    pub per_side: bool,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub start: Option<Start>,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub unit: Option<Unit>,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub first_side: Option<Side>,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_between_sides_seconds: String,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_after_seconds: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub sets: Vec<RawDose>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RawGroup {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub phase: Option<Phase>,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub round_count: String,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub side_sequence: Option<SideSequence>,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub first_side: Option<Side>,
    #[serde(default)]
    pub transition: String,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_between_sides_seconds: String,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_between_rounds_seconds: String,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_after_seconds: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub members: Vec<RawMember>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RawMember {
    pub id: String,
    #[serde(default)]
    pub exercise_ref: Option<String>,
    #[serde(default)]
    pub exercise_name: String,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub mode: Option<ExecutionMode>,
    #[serde(default)]
    pub per_side: bool,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub start: Option<Start>,
    #[serde(default, deserialize_with = "deserialize_optional_enum")]
    pub unit: Option<Unit>,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_after_seconds: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub sets: Vec<RawDose>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RawDose {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub order: Option<u32>,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub value: String,
    #[serde(default)]
    pub note: String,
    #[serde(default = "empty_text", deserialize_with = "deserialize_number_text")]
    pub rest_after_seconds: String,
}
