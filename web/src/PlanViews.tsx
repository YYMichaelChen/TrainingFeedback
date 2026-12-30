import { Eye } from 'lucide-react';
import { BOUNDARY_LABELS, DIFF_CATEGORY_LABELS, DIFF_KIND_LABELS, MODE_LABELS, PHASE_LABELS, SEQUENCE_LABELS, SIDE_LABELS, START_LABELS, UNIT_LABELS, asGroup, doseKey, type ExecutionMode, type PlanDiffEntry, type PlanOccurrence, type PlanUnit, type RawDose, type RawMember, type RawPlanItem } from './plans';

function positiveSeconds(text?: string) {
  if (text === undefined || text.trim() === '') return false;
  const value = Number(text);
  return Number.isFinite(value) && value > 0;
}

function ReadOnlySets({ sets, unit }: { sets: RawDose[]; unit?: PlanUnit | null | undefined }) {
  return <div className="sets-wrap">
    <table className="sets-table read-only-sets">
      <thead><tr><th>组序</th><th>计划训练量</th><th>组间休息</th><th>本组备注</th></tr></thead>
      <tbody>{sets.map((dose, index) => <tr key={doseKey(dose)}>
        <td>第 {index + 1} 组</td>
        <td>{dose.value.trim() !== '' ? `${dose.value} ${unit ? UNIT_LABELS[unit] : ''}` : '未填'}</td>
        <td>{index === sets.length - 1 ? '末组不加' : dose.restAfterSeconds.trim() !== '' ? `${dose.restAfterSeconds} 秒` : '未填'}</td>
        <td className="read-only-note">{dose.note || '—'}</td>
      </tr>)}</tbody>
    </table>
  </div>;
}

function ReadOnlyOwner({ value, standalone, onInspect }: {
  value: RawMember | RawPlanItem;
  standalone: boolean;
  onInspect: (exerciseRef: string) => void;
}) {
  const mode = value.mode ?? null;
  const perSide = value.perSide ?? false;
  const rest = value.restAfterSeconds ?? '';
  return <div className="stack read-only-body">
    <p className="muted-small">
      {mode ? MODE_LABELS[mode] : '未设执行方式'}
      {value.unit ? ` · ${UNIT_LABELS[value.unit]}` : ''}
      {mode === 'alternating' ? ` · ${perSide ? '按每侧计数' : '按总量计数'} · 起始侧：${value.start ? START_LABELS[value.start] : '未设'}` : ''}
      {standalone && 'firstSide' in value && value.firstSide ? ` · 先做${SIDE_LABELS[value.firstSide]}` : ''}
    </p>
    <ReadOnlySets sets={value.sets ?? []} unit={value.unit} />
    {positiveSeconds(rest) && <p className="muted-small">{standalone ? '动作后休息' : '组内动作间休息'} {rest} 秒</p>}
    {standalone && 'restBetweenSidesSeconds' in value && positiveSeconds(value.restBetweenSidesSeconds) && <p className="muted-small">换侧休息 {value.restBetweenSidesSeconds} 秒</p>}
    {value.note?.trim() && <p className="prescription-note">备注：{value.note}</p>}
    {value.exerciseRef && <div><button type="button" onClick={() => onInspect(value.exerciseRef!)}><Eye />查看动作指导</button></div>}
  </div>;
}

export function ReadOnlyItem({ item, index, onInspect }: {
  item: RawPlanItem; index: number; onInspect: (exerciseRef: string) => void;
}) {
  const phaseText = item.phase ? PHASE_LABELS[item.phase] : '未标阶段';
  if (item.kind === 'action') {
    return <section className="panel item-card read-only-card">
      <div className="item-head">
        <span className="badge">{index + 1}</span>
        <span className="badge">{phaseText}</span>
        <h3>{item.exerciseName || '未命名动作'}</h3>
      </div>
      <ReadOnlyOwner value={item} standalone onInspect={onInspect} />
    </section>;
  }
  const group = asGroup(item);
  return <section className="panel item-card read-only-card">
    <div className="item-head">
      <span className="badge">{index + 1}</span>
      <span className="badge">{phaseText}</span>
      <h3>{group.name.trim() || '未命名动作组'}</h3>
    </div>
    <p className="muted-small">
      {SEQUENCE_LABELS[group.sideSequence ?? 'member_each_side']} · {group.roundCount || '未填'} 轮
      {group.firstSide ? ` · 先做${SIDE_LABELS[group.firstSide]}` : ''}
    </p>
    <div className="stack">
      {group.members.map((member, memberIndex) => <section className="member-card stack read-only-member" key={member.id}>
        <div className="item-head">
          <strong className="member-heading">成员 {memberIndex + 1}：{member.exerciseName || '未命名成员'}</strong>
        </div>
        <ReadOnlyOwner value={member} standalone={false} onInspect={onInspect} />
      </section>)}
    </div>
    {positiveSeconds(group.restBetweenSidesSeconds) && <p className="muted-small">换侧休息 {group.restBetweenSidesSeconds} 秒</p>}
    {positiveSeconds(group.restBetweenRoundsSeconds) && <p className="muted-small">轮间休息 {group.restBetweenRoundsSeconds} 秒（末轮不加）</p>}
    {positiveSeconds(group.restAfterSeconds) && <p className="muted-small">动作组后休息 {group.restAfterSeconds} 秒</p>}
    {group.transition.trim() && <p className="prescription-note">过渡：{group.transition}</p>}
    {group.note.trim() && <p className="prescription-note">动作组备注：{group.note}</p>}
  </section>;
}

export function DiffList({ diff }: { diff: PlanDiffEntry[] }) {
  if (!diff.length) return <p className="muted">与启用版本相比没有差异；仅修改理由不会形成新版本。</p>;
  return <div className="diff-list">
    {diff.map((entry, index) => <article className="diff-row" key={`${entry.path}-${index}`}>
      <div className="diff-head">
        <span className="badge" data-kind={entry.kind}>{DIFF_KIND_LABELS[entry.kind]} · {DIFF_CATEGORY_LABELS[entry.category]}</span>
        <strong>{entry.label}</strong>
      </div>
      <div className="diff-before"><span className="muted-small">变更前</span><p>{entry.beforeText || '（无）'}</p></div>
      <div className="diff-after"><span className="muted-small">变更后</span><p>{entry.afterText || '（无）'}</p></div>
    </article>)}
  </div>;
}

export function OccurrenceList({ occurrences }: { occurrences: PlanOccurrence[] }) {
  if (!occurrences.length) return <p className="muted">完善训练内容后可查看展开的训练步骤。</p>;
  return <div className="stack">
    <p className="muted">按当前计划设置展开为 {occurrences.length} 个训练步骤（按轮次与左右侧计）；实际执行仍由训练页确认。</p>
    {occurrences.map(step => {
      const alternating = typeof step.mode === 'object' ? step.mode.alternating : null;
      return <article className="occurrence" key={`${step.position}-${step.actionId}`}>
        <div className="row">
          <strong>{step.position + 1}. {step.exerciseName}</strong>
          {step.side && <span className="badge">{SIDE_LABELS[step.side]}</span>}
          <span className="muted">
            {PHASE_LABELS[step.phase]}{step.groupName ? ` · ${step.groupName}` : ''}{step.round ? ` · 第 ${step.round} 轮` : ''}
            {' · '}{alternating ? `左右交替（${alternating.perSide ? '每侧' : '总量'}，${START_LABELS[alternating.start]}）` : MODE_LABELS[step.mode as ExecutionMode]}
          </span>
        </div>
        {step.sets.map(dose => <p key={dose.order} className="muted-small">
          第 {dose.order} 组：{dose.value ?? '未填'} {UNIT_LABELS[step.unit]}{dose.note ? ` · ${dose.note}` : ''}
          {dose.restAfterSeconds > 0 ? ` · 组间休息 ${dose.restAfterSeconds} 秒` : ''}
        </p>)}
        {(step.restAfterSeconds > 0 || step.note) && <p className="muted-small">
          {step.restAfterSeconds > 0 ? `${BOUNDARY_LABELS[step.restBoundary]} ${step.restAfterSeconds} 秒` : ''}{step.restAfterSeconds > 0 && step.note ? ' · ' : ''}{step.note ? `备注：${step.note}` : ''}
        </p>}
        {step.transition && <p className="muted-small">过渡：{step.transition}</p>}
      </article>;
    })}
  </div>;
}
