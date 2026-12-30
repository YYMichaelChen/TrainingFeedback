use super::*;

impl Prescription {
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
}
