use super::*;

impl Session {
    pub fn feedback_areas(&self) -> Vec<String> {
        let mut areas = Vec::new();
        for occurrence in &self.occurrences {
            if occurrence.frozen.phase != Phase::Main || occurrence.frozen.exercise.supporting {
                continue;
            }
            let performed = occurrence
                .result
                .as_ref()
                .is_some_and(|result| result.outcome.was_performed());
            if !performed {
                continue;
            }
            for area in &occurrence.frozen.exercise.body_areas {
                if !areas.contains(area) {
                    areas.push(area.clone());
                }
            }
        }
        areas
    }

    pub fn can_submit_feedback(&self, today: NaiveDate) -> bool {
        self.status.is_terminal()
            && self.training_date < today
            && self.feedback.is_none()
            && !self.feedback_areas().is_empty()
    }

    /// Applies an audited note correction overlay without mutating stored facts.
    pub fn apply_note_correction(&mut self, facts: &serde_json::Value) {
        let Some(new_note) = facts.get("newNote").and_then(|v| v.as_str()) else {
            return;
        };
        match facts.get("target").and_then(|v| v.as_str()) {
            Some("overall_feedback") => {
                if let Some(feedback) = &mut self.feedback {
                    feedback.overall_note = Some(new_note.to_owned());
                }
            }
            Some("occurrence") => {
                if let Some(id) = facts.get("occurrenceId").and_then(|v| v.as_str()) {
                    let result = self
                        .occurrences
                        .iter_mut()
                        .find(|row| row.id == id)
                        .and_then(|row| row.result.as_mut());
                    if let Some(result) = result {
                        result.note = new_note.to_owned();
                    }
                }
            }
            _ => {}
        }
    }
}
impl SessionController {
    pub fn correct_note(
        &mut self,
        target: NoteTarget,
        expected_note: &str,
        new_note: &str,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        if !self.session.status.is_terminal() {
            return Err("只有已结束的会话才能修正备注。");
        }
        let facts = match target {
            NoteTarget::Occurrence(id) => {
                let occurrence = self.find_occurrence(&id)?;
                let result = occurrence
                    .result
                    .as_ref()
                    .ok_or("未记录结果的动作没有可修正的备注。")?;
                if result.note != expected_note {
                    return Err("备注已发生变化，请刷新后重试。");
                }
                json!({
                    "target": "occurrence",
                    "occurrenceId": id,
                    "oldNote": expected_note,
                    "newNote": new_note,
                })
            }
            NoteTarget::OverallFeedback => {
                let feedback = self
                    .session
                    .feedback
                    .as_ref()
                    .ok_or("该会话尚未提交次日反馈。")?;
                let old = feedback.overall_note.as_deref().unwrap_or("");
                if old != expected_note {
                    return Err("备注已发生变化，请刷新后重试。");
                }
                json!({
                    "target": "overall_feedback",
                    "oldNote": expected_note,
                    "newNote": new_note,
                })
            }
        };
        self.session.apply_note_correction(&facts);
        self.session.version += 1;
        self.push_event(SessionEventKind::NoteCorrected, now, facts);
        Ok(())
    }

    pub fn submit_feedback(
        &mut self,
        values: &[FeedbackAreaInput],
        overall_note: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<(), &'static str> {
        if !self.session.status.is_terminal() {
            return Err("训练结束后才能提交次日反馈。");
        }
        if self.session.feedback.is_some() {
            return Err("次日反馈已提交，不能重复提交。");
        }
        if self.session.training_date >= now.with_timezone(&Local).date_naive() {
            return Err("次日反馈请在训练结束后的次日填写。");
        }
        let expected = self.session.feedback_areas();
        if expected.is_empty() {
            return Err("本次训练没有需要填写次日反馈的主要部位。");
        }
        let provided = values
            .iter()
            .map(|row| row.area.as_str())
            .collect::<HashSet<_>>();
        if provided.len() != values.len()
            || provided.len() != expected.len()
            || expected
                .iter()
                .any(|area| !provided.contains(area.as_str()))
        {
            return Err("反馈部位必须与本次训练实际执行的主要部位一致。");
        }
        let feedback = NextDayFeedback {
            overall_note: overall_note.map(str::to_owned),
            submitted_at: now,
            areas: expected
                .into_iter()
                .map(|area| FeedbackArea {
                    value: values
                        .iter()
                        .find(|row| row.area == area)
                        .and_then(|row| row.value),
                    area,
                })
                .collect(),
        };
        self.session.feedback = Some(feedback.clone());
        self.session.version += 1;
        self.changes.push(SessionChange::SaveFeedback(feedback));
        Ok(())
    }
}
