use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEventKind {
    Started,
    Navigated,
    ResultRecorded,
    RoundCompleted,
    ResultRetracted,
    Paused,
    Resumed,
    Finished,
    Aborted,
    NoteCorrected,
}

impl SessionEventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Navigated => "navigated",
            Self::ResultRecorded => "result_recorded",
            Self::RoundCompleted => "round_completed",
            Self::ResultRetracted => "result_retracted",
            Self::Paused => "paused",
            Self::Resumed => "resumed",
            Self::Finished => "finished",
            Self::Aborted => "aborted",
            Self::NoteCorrected => "note_corrected",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, &'static str> {
        match value {
            "started" => Ok(Self::Started),
            "navigated" => Ok(Self::Navigated),
            "result_recorded" => Ok(Self::ResultRecorded),
            "round_completed" => Ok(Self::RoundCompleted),
            "result_retracted" => Ok(Self::ResultRetracted),
            "paused" => Ok(Self::Paused),
            "resumed" => Ok(Self::Resumed),
            "finished" => Ok(Self::Finished),
            "aborted" => Ok(Self::Aborted),
            "note_corrected" => Ok(Self::NoteCorrected),
            _ => Err("训练审计事件无法识别，请重新打开应用。"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionEvent {
    pub id: String,
    pub kind: SessionEventKind,
    pub occurred_at: DateTime<Utc>,
    pub facts: serde_json::Value,
}
impl SessionController {
    pub(super) fn push_event(
        &mut self,
        kind: SessionEventKind,
        occurred_at: DateTime<Utc>,
        facts: serde_json::Value,
    ) {
        let event = SessionEvent {
            id: Uuid::new_v4().to_string(),
            kind,
            occurred_at,
            facts,
        };
        self.session.events.push(event.clone());
        self.changes.push(SessionChange::AppendEvent(event));
    }
}
