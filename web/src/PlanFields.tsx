import { useEffect, useRef, useState, type ReactNode } from 'react';
import { ArrowDown, ArrowUp, BookOpen, Eye, Layers, Plus, Search, Trash, X } from 'lucide-react';
import { listExercises, message, type ExerciseCard } from './desktop';
import { Picture } from './Reader';
import { MODE_LABELS, PHASE_LABELS, SEQUENCE_LABELS, START_LABELS, UNIT_LABELS, alternatingExplanation, asAction, asGroup, doseKey, move, newDose, newMember, type ExecutionMode, type PlanIssue, type PlanPhase, type PlanSide, type PlanUnit, type RawDose, type RawMember, type RawPlanItem, type SideSequence, type StartSide } from './plans';

export type PickerTarget = { kind: 'action'; id: string } | { kind: 'member'; groupId: string; memberId: string };
export function Modal({ title, onClose, children, footer }: {
  title: string; onClose: () => void; children: ReactNode; footer?: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const node = ref.current;
    if (!node) return;
    node.showModal();
    return () => { if (node.open) node.close(); };
  }, []);
  return <dialog ref={ref} aria-label={title} onCancel={event => { event.preventDefault(); onClose(); }}>
    <div className="item-head">
      <h2>{title}</h2>
      <span className="spacer" />
      <button type="button" onClick={onClose}><X />关闭</button>
    </div>
    <div className="dialog-body">{children}</div>
    {footer && <div className="toolbar">{footer}</div>}
  </dialog>;
}

function Thumb({ image, name }: { image: ExerciseCard['thumbnail'] | null; name: string }) {
  if (!image) return null;
  if (image.kind === 'unavailable') {
    return <span className="thumb-fallback">{image.reason}</span>;
  }
  return <Picture image={image} alt={name} thumbnail />;
}

export function ExercisePicker({ token, title, onPick, onClose, onLibrary }: {
  token: string; title: string; onPick: (card: ExerciseCard) => void; onClose: () => void; onLibrary: () => void;
}) {
  const [query, setQuery] = useState('');
  const [cards, setCards] = useState<ExerciseCard[]>([]);
  const [cursor, setCursor] = useState<string | null>(null);
  const [nextCursor, setNextCursor] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState('');

  useEffect(() => {
    let active = true;
    setBusy(true);
    setError('');
    const timer = window.setTimeout(() => {
      listExercises({
        rootToken: token, query, area: null, cursor, limit: 20,
      }).then(page => {
        if (!active) return;
        setCards(old => cursor ? [...old, ...page.items] : page.items);
        setNextCursor(page.nextCursor);
      }).catch(reason => {
        if (active) setError(message(reason));
      }).finally(() => {
        if (active) setBusy(false);
      });
    }, cursor ? 0 : 200);
    return () => { active = false; window.clearTimeout(timer); };
  }, [token, query, cursor]);

  function search(next: string) {
    setCursor(null);
    setCards([]);
    setQuery(next);
  }

  return <Modal title={title} onClose={onClose} footer={<>
    <button type="button" onClick={onLibrary}><BookOpen />去动作库浏览或导入</button>
    <span className="muted">选择动作只会写入草稿的指定目标位置，不会自动保存或启用计划。</span>
  </>}>
    <div className="toolbar">
      <label className="grow">
        <Search />{' '}
        <input type="search" aria-label="搜索动作名称或别名" placeholder="名称或别名" value={query} onChange={event => search(event.target.value)} />
      </label>
    </div>
    {error && <p role="alert">{error}</p>}
    <div className="picker-results">
      {cards.map(card => <button type="button" className="picker-row" key={card.exerciseRef} disabled={!card.eligible} onClick={() => onPick(card)}>
        <Thumb image={card.thumbnail} name={card.name} />
        <span>
          <strong>{card.name}</strong> <span className="muted">{card.origin === 'bundled' ? '内置' : '自定义'}</span>
          <br /><span className="muted">{card.primaryAreas.join('、')} · {card.position}</span>
          {card.unavailableReason && <p className="danger">{card.unavailableReason}</p>}
        </span>
      </button>)}
      {!busy && !cards.length && !error && <p>未找到匹配动作，可调整搜索或前往动作库导入。</p>}
    </div>
    {busy && <p role="status">正在加载动作…</p>}
    {nextCursor && <button type="button" disabled={busy} onClick={() => setCursor(nextCursor)}>加载更多动作</button>}
  </Modal>;
}

export function issueField(issue: PlanIssue) {
  const dose = /sets\[(\d+)\]\.(\w+)$/.exec(issue.path);
  return dose ? 'sets.' + dose[1] + '.' + dose[2] : issue.field;
}
function DoseTable({ sets, unit, onChange, invalidFields, prefix }: {
  sets: RawDose[];
  unit: PlanUnit | null | undefined;
  onChange: (sets: RawDose[], structural?: boolean) => void;
  invalidFields: Set<string>;
  prefix: string;
}) {
  const firstValue = sets[0]?.value.trim() ?? '';
  function patch(index: number, next: Partial<RawDose>) {
    onChange(sets.map((dose, i) => i === index ? { ...dose, ...next } : dose));
  }
  return <div className="stack">
    <div className="sets-wrap">
      <table className="sets-table">
        <thead><tr>
          <th>组序</th><th>数值</th><th>单位</th><th>组后休息（秒）</th><th>本组备注</th><th>操作</th>
        </tr></thead>
        <tbody>
          {sets.map((dose, index) => <tr key={doseKey(dose)}>
            <td>第 {index + 1} 组</td>
            <td className="dose-value">
              <input
                aria-label={`第 ${index + 1} 组数值`}
                inputMode="decimal"
                placeholder="未填"
                value={dose.value}
                data-field={`sets.${index}.value`}
                data-invalid={invalidFields.has(`sets.${index}.value`) || invalidFields.has('sets') || undefined}
                onChange={event => patch(index, { value: event.target.value })}
              />
            </td>
            <td>{unit ? UNIT_LABELS[unit] : '未选单位'}</td>
            <td>
              {index === sets.length - 1
                ? <span className="muted" title="末组无组间休息">不适用</span>
                : <input
                    aria-label={`第 ${index + 1} 组后休息秒数`}
                    inputMode="decimal"
                    placeholder="未填"
                    value={dose.restAfterSeconds}
                    data-field={`sets.${index}.restAfterSeconds`}
                    data-invalid={invalidFields.has(`sets.${index}.restAfterSeconds`) || undefined}
                    onChange={event => patch(index, { restAfterSeconds: event.target.value })}
                  />}
            </td>
            <td className="dose-note">
              <input
                aria-label={`第 ${index + 1} 组备注`}
                placeholder="原文备注"
                data-field={`sets.${index}.note`}
                data-invalid={invalidFields.has(`sets.${index}.note`) || undefined}
                value={dose.note}
                onChange={event => patch(index, { note: event.target.value })}
              />
            </td>
            <td>
              <div className="row">
                <button type="button" aria-label={`上移第 ${index + 1} 组`} disabled={index === 0} onClick={() => onChange(move(sets, index, -1), true)}><ArrowUp /></button>
                <button type="button" aria-label={`下移第 ${index + 1} 组`} disabled={index === sets.length - 1} onClick={() => onChange(move(sets, index, 1), true)}><ArrowDown /></button>
                <button type="button" aria-label={`删除第 ${index + 1} 组`} onClick={() => onChange(sets.filter((_, i) => i !== index), true)}><Trash /></button>
              </div>
            </td>
          </tr>)}
        </tbody>
      </table>
    </div>
    <div className="row">
      <button type="button" onClick={() => onChange([...sets, newDose()], true)}><Plus />增加一组</button>
      <button type="button" onClick={() => onChange([...sets, newDose(), newDose(), newDose()], true)}><Plus />增加三组</button>
      {sets.length > 1 && firstValue && <button type="button" onClick={() => {
        if (confirm('将用第 1 组的数值覆盖其余各组数值（保留各组休息和备注）。确定覆盖？')) {
          onChange(sets.map((dose, i) => i === 0 ? dose : { ...dose, value: firstValue }));
        }
      }}>等量填充数值</button>}
      <span className="muted-small" data-field={`${prefix}.sets`}>{sets.length ? `共 ${sets.length} 组；留空表示未填，0 为明确填写。` : '尚未添加训练量组。'}</span>
    </div>
  </div>;
}

interface DoseOwner {
  exerciseRef?: string | null;
  exerciseName?: string;
  mode?: ExecutionMode | null;
  perSide?: boolean;
  start?: StartSide | '' | null;
  unit?: PlanUnit | null;
  firstSide?: PlanSide | '' | null;
  restBetweenSidesSeconds?: string;
  restAfterSeconds: string;
  note: string;
  sets: RawDose[];
}

function ActionFields({ value, thumb, standalone, invalidFields, onPatch, onSets, onPick, onInspect }: {
  value: DoseOwner;
  standalone: boolean;
  invalidFields: Set<string>;
  thumb: ExerciseCard['thumbnail'] | null;
  onPatch: (patch: Partial<DoseOwner>) => void;
  onSets: (sets: RawDose[], structural?: boolean) => void;
  onPick: () => void;
  onInspect: (exerciseRef: string) => void;
}) {
  const mode = value.mode ?? null;
  const perSide = value.perSide ?? false;
  const invalid = (field: string) => invalidFields.has(field) || undefined;
  return <div className="stack">
    <div className="row">
      <div className="exercise-chip grow">
        <Thumb image={thumb} name={value.exerciseName ?? ''} />
        <span className="meta">
          <strong>{value.exerciseRef ? (value.exerciseName || '已选动作') : '尚未选择动作'}</strong>
          {!value.exerciseRef && <span className="muted">请选择动作库中的动作，或稍后再补。</span>}
        </span>
      </div>
      <button type="button" data-field="exerciseRef" onClick={onPick}><Search />{value.exerciseRef ? '更换动作' : '选择动作'}</button>
      {value.exerciseRef && <>
        <button type="button" onClick={() => onInspect(value.exerciseRef!)}><Eye />查看指导</button>
        <button type="button" onClick={() => onPatch({ exerciseRef: null, exerciseName: '' })}>清除</button>
      </>}
    </div>

    <div className="fields">
      <label className="field">
        <span>执行方式（启用前必填）</span>
        <select
          value={mode ?? ''}
          data-field="mode"
          data-invalid={invalid('executionMode') ?? invalid('mode')}
          onChange={event => {
            const next = event.target.value as ExecutionMode | '';
            if (!next) onPatch({ mode: null });
            else if (next === 'whole') onPatch({ mode: next, perSide: false, start: null });
            else if (next === 'separate_sides') onPatch({ mode: next, perSide: true });
            else onPatch({ mode: next });
          }}
        >
          <option value="">请选择</option>
          {(Object.keys(MODE_LABELS) as ExecutionMode[]).map(key => <option key={key} value={key}>{MODE_LABELS[key]}</option>)}
        </select>
      </label>
      <label className="field">
        <span>训练单位（启用前必填）</span>
        <select
          value={value.unit ?? ''}
          data-field="unit"
          data-invalid={invalid('unit')}
          onChange={event => onPatch({ unit: (event.target.value || null) as PlanUnit | null })}
        >
          <option value="">请选择</option>
          {(Object.keys(UNIT_LABELS) as PlanUnit[]).map(key => <option key={key} value={key}>{UNIT_LABELS[key]}</option>)}
        </select>
      </label>
      <label className="field">
        <span>计数方式</span>
        {mode === 'alternating'
          ? <select
              value={perSide ? 'side' : 'total'}
              data-field="perSide"
              onChange={event => onPatch({ perSide: event.target.value === 'side' })}
            >
              <option value="total">总次数</option>
              <option value="side">每侧次数</option>
            </select>
          : <input value={mode === 'whole' ? '总量' : mode === 'separate_sides' ? '每侧' : '由执行方式决定'} disabled />}
      </label>
      {mode === 'alternating' && <label className="field">
        <span>每组先到哪一侧</span>
        <select
          value={value.start ?? ''}
          data-field="start"
          data-invalid={invalid('start')}
          onChange={event => onPatch({ start: (event.target.value || null) as StartSide | null })}
        >
          <option value="">尚未选择</option>
          {(Object.keys(START_LABELS) as StartSide[]).map(key => <option key={key} value={key}>{START_LABELS[key]}</option>)}
        </select>
      </label>}
      {standalone && mode === 'separate_sides' && <label className="field">
        <span>先做哪一侧</span>
        <select
          value={value.firstSide ?? ''}
          data-field="firstSide"
          data-invalid={invalid('firstSide')}
          onChange={event => onPatch({ firstSide: (event.target.value || null) as PlanSide | null })}
        >
          <option value="">尚未选择</option>
          <option value="left">左侧</option>
          <option value="right">右侧</option>
        </select>
      </label>}
      {standalone && mode === 'separate_sides' && <label className="field">
        <span>换侧休息（秒）</span>
        <input
          inputMode="decimal"
          placeholder="未填"
          value={value.restBetweenSidesSeconds ?? ''}
          data-field="restBetweenSidesSeconds"
          data-invalid={invalid('restBetweenSidesSeconds')}
          onChange={event => onPatch({ restBetweenSidesSeconds: event.target.value })}
        />
      </label>}
      <label className="field">
        <span>{standalone ? '动作后休息（秒）' : '组内动作间休息（秒）'}</span>
        <input
          inputMode="decimal"
          placeholder="未填"
          value={value.restAfterSeconds}
          data-field="restAfterSeconds"
          data-invalid={invalid('restAfterSeconds')}
          onChange={event => onPatch({ restAfterSeconds: event.target.value })}
        />
      </label>
    </div>

    {mode === 'alternating' && <>
      {value.sets[0]?.value.trim() && !/^\d+$/.test(value.sets[0].value.trim()) && <p className="danger">交替次数需为非负整数，请修正当前输入。</p>}
      <details className="rule-details"><summary>交替计数规则说明</summary><p className="alt-hint">{alternatingExplanation(value.sets[0]?.value ?? '', perSide, value.start)}</p></details>
    </>}
    {mode === 'separate_sides' && !standalone && <p className="muted-small">分侧先做侧与换侧休息由所在动作组统一设置。</p>}

    <DoseTable sets={value.sets} unit={value.unit} onChange={onSets} invalidFields={invalidFields} prefix="action" />
    <label className="field">
      <span>{standalone ? '动作备注' : '成员备注'}</span>
      <textarea
        rows={2}
        placeholder="保留原文备注"
        value={value.note}
        onChange={event => onPatch({ note: event.target.value })}
      />
    </label>
  </div>;
}

function OrderButtons({ index, count, onMove, label }: {
  index: number; count: number; onMove: (delta: number) => void; label: string;
}) {
  return <>
    <button type="button" aria-label={`上移${label}`} title="上移" disabled={index === 0} onClick={() => onMove(-1)}><ArrowUp /></button>
    <button type="button" aria-label={`下移${label}`} title="下移" disabled={index === count - 1} onClick={() => onMove(1)}><ArrowDown /></button>
  </>;
}

export function isStructuralEdit(patch: Partial<RawPlanItem>) {
  return ['exerciseRef', 'mode', 'phase', 'sideSequence', 'firstSide', 'perSide', 'start', 'unit'].some(key => key in patch);
}

export function ItemCard({ item, index, count, issues, onPatch, onRemove, onMove, onDissolve, onPick, onInspect, getThumb }: {
  item: RawPlanItem;
  index: number;
  count: number;
  issues: PlanIssue[];
  onPatch: (patch: Partial<RawPlanItem>, structural?: boolean) => void;
  onRemove: () => void;
  onMove: (delta: number) => void;
  onDissolve: (remaining: RawMember[]) => void;
  onPick: (target: PickerTarget) => void;
  onInspect: (exerciseRef: string) => void;
  getThumb: (exerciseRef?: string | null) => ExerciseCard['thumbnail'] | null;
}) {
  const myIssues = issues.filter(issue => issue.itemId === item.id || (!issue.itemId && issue.path.startsWith(`items.${index}.`)));
  const invalidFields = new Set(myIssues.map(issueField).filter((field): field is string => Boolean(field)));

  if (item.kind === 'action') {
    const action = asAction(item);
    return <section className="panel item-card" data-node-id={item.id} data-phase={action.phase ?? ''}>
      <div className="item-head">
        <span className="badge">{index + 1}</span>
        <h2>独立动作</h2>
        <select
          aria-label="训练阶段"
          value={action.phase ?? ''}
          data-field="phase"
          data-invalid={invalidFields.has('phase') || undefined}
          onChange={event => onPatch({ phase: (event.target.value || null) as PlanPhase | null })}
        >
          <option value="">未选阶段</option>
          {(Object.keys(PHASE_LABELS) as PlanPhase[]).map(key => <option key={key} value={key}>{PHASE_LABELS[key]}</option>)}
        </select>
        <span className="spacer" />
        <OrderButtons index={index} count={count} onMove={onMove} label="动作" />
        <button type="button" onClick={onRemove}><Trash />移除</button>
      </div>
      {myIssues.length > 0 && <p className="danger">{myIssues.map(issue => issue.message).join('；')}</p>}
      <ActionFields
        standalone
        value={action}
        thumb={getThumb(action.exerciseRef)}
        invalidFields={invalidFields}
        onPatch={patch => onPatch(patch)}
        onSets={(sets, structural) => onPatch({ sets }, structural)}
        onPick={() => onPick({ kind: 'action', id: item.id })}
        onInspect={onInspect}
      />
    </section>;
  }

  const group = asGroup(item);
  const members = group.members;
  const sequence = group.sideSequence ?? 'member_each_side';
  const needsFirstSide = sequence !== 'member_each_side' || members.some(member => member.mode === 'separate_sides');
  const mixedSequenceConflict = sequence !== 'member_each_side' && members.some(member => member.mode !== 'separate_sides');

  function patchMember(memberId: string, patch: Partial<RawMember>, structural = isStructuralEdit(patch)) {
    onPatch({
      members: members.map(member => member.id === memberId ? { ...member, ...patch } : member),
    }, structural);
  }

  function removeMember(memberId: string) {
    if (members.length <= 2) {
      if (!confirm('动作组至少需要两名成员。移除后将解散该组并把剩余成员转为独立动作，组名、组备注、过渡、轮次和组间设置不再适用。请重新核对侧别和休息。确定继续？取消可保留组。')) return;
      const remaining = members.find(member => member.id !== memberId);
      if (remaining) onDissolve([remaining]);
      return;
    }
    onPatch({ members: members.filter(member => member.id !== memberId) }, true);
  }

  return <section className="panel item-card" data-node-id={item.id} data-phase={group.phase ?? ''}>
    <div className="item-head">
      <span className="badge">{index + 1}</span>
      <Layers />
      <input
        aria-label="动作组名称"
        placeholder="未命名动作组"
        value={group.name}
        data-field="name"
        data-invalid={invalidFields.has('name') || undefined}
        onChange={event => onPatch({ name: event.target.value })}
      />
      <select
        aria-label="动作组阶段"
        value={group.phase ?? ''}
        data-field="phase"
        data-invalid={invalidFields.has('phase') || undefined}
        onChange={event => onPatch({ phase: (event.target.value || null) as PlanPhase | null })}
      >
        <option value="">未选阶段</option>
        {(Object.keys(PHASE_LABELS) as PlanPhase[]).map(key => <option key={key} value={key}>{PHASE_LABELS[key]}</option>)}
      </select>
      <span className="spacer" />
      <OrderButtons index={index} count={count} onMove={onMove} label="动作组" />
      <button type="button" disabled={!members.length} onClick={() => {
        if (confirm('解散后按当前顺序保留每个成员一次，转为独立动作。组名、组备注、过渡、轮次和组内侧序不再适用。请重新核对侧别和休息。确定解散？')) onDissolve(members);
      }}>解散组</button>
      <button type="button" onClick={() => {
        if (confirm('确定删除整个动作组及其所有成员？保存前可撤销。')) onRemove();
      }}><Trash />删除整组</button>
    </div>
    {myIssues.length > 0 && <p className="danger">{myIssues.map(issue => issue.message).join('；')}</p>}
    {mixedSequenceConflict && <p className="danger">同侧顺序仅允许组内全部为“分侧完成”成员；请调整成员执行方式或改用“逐个成员完成”。</p>}

    <div className="fields">
      <label className="field">
        <span>组内顺序</span>
        <select
          value={sequence}
          data-field="sideSequence"
          data-invalid={invalidFields.has('sideSequence') || undefined}
          onChange={event => onPatch({ sideSequence: event.target.value as SideSequence })}
        >
          {(Object.keys(SEQUENCE_LABELS) as SideSequence[]).map(key => <option key={key} value={key}>{SEQUENCE_LABELS[key]}</option>)}
        </select>
      </label>
      <label className="field">
        <span>轮数（启用前必填）</span>
        <input
          inputMode="numeric"
          placeholder="正整数"
          value={group.roundCount}
          data-field="roundCount"
          data-invalid={invalidFields.has('roundCount') || undefined}
          onChange={event => onPatch({ roundCount: event.target.value })}
        />
      </label>
      {needsFirstSide && <label className="field">
        <span>先做哪一侧</span>
        <select
          value={group.firstSide ?? ''}
          data-field="firstSide"
          data-invalid={invalidFields.has('firstSide') || undefined}
          onChange={event => onPatch({ firstSide: (event.target.value || null) as PlanSide | null })}
        >
          <option value="">尚未选择</option>
          <option value="left">左侧</option>
          <option value="right">右侧</option>
        </select>
      </label>}
      {needsFirstSide && <label className="field">
        <span>换侧休息（秒）</span>
        <input
          inputMode="decimal"
          placeholder="未填"
          value={group.restBetweenSidesSeconds}
          data-field="restBetweenSidesSeconds"
          data-invalid={invalidFields.has('restBetweenSidesSeconds') || undefined}
          onChange={event => onPatch({ restBetweenSidesSeconds: event.target.value })}
        />
      </label>}
      <label className="field">
        <span>轮间休息（秒，末轮不加）</span>
        <input
          inputMode="decimal"
          placeholder="未填"
          value={group.restBetweenRoundsSeconds}
          data-field="restBetweenRoundsSeconds"
          data-invalid={invalidFields.has('restBetweenRoundsSeconds') || undefined}
          onChange={event => onPatch({ restBetweenRoundsSeconds: event.target.value })}
        />
      </label>
      <label className="field">
        <span>动作组后休息（秒）</span>
        <input
          inputMode="decimal"
          placeholder="未填"
          value={group.restAfterSeconds}
          data-field="restAfterSeconds"
          data-invalid={invalidFields.has('restAfterSeconds') || undefined}
          onChange={event => onPatch({ restAfterSeconds: event.target.value })}
        />
      </label>
    </div>
    <label className="field">
      <span>体位过渡说明</span>
      <small className="muted-small">成员起始体位不同、为混合或未知体位时启用前必填；请说明组内体位如何过渡。</small>
      <textarea
        rows={2}
        placeholder="说明组内体位如何过渡"
        value={group.transition}
        data-field="transition"
        data-invalid={invalidFields.has('transition') || undefined}
        onChange={event => onPatch({ transition: event.target.value })}
      />
    </label>

    <div className="stack">
      {members.map((member, memberIndex) => <section className="member-card" key={member.id} data-node-id={member.id}>
        <div className="item-head">
          <h3>成员 {memberIndex + 1}：{member.exerciseName || '未选择动作'}</h3>
          <span className="spacer" />
          <OrderButtons index={memberIndex} count={members.length} label="成员" onMove={delta => onPatch({ members: move(members, memberIndex, delta) }, true)} />
          <button type="button" onClick={() => removeMember(member.id)}><Trash />移除成员</button>
        </div>
        {issues.filter(issue => issue.itemId === member.id).map(issue => <p className="danger" key={issue.code + issue.path}>{issue.message}</p>)}
        <ActionFields
          standalone={false}
          value={member}
          thumb={getThumb(member.exerciseRef)}
          invalidFields={new Set(issues.filter(issue => issue.itemId === member.id).map(issueField).filter((field): field is string => Boolean(field)))}
          onPatch={patch => patchMember(member.id, patch)}
          onSets={(sets, structural) => patchMember(member.id, { sets }, structural)}
          onPick={() => onPick({ kind: 'member', groupId: item.id, memberId: member.id })}
          onInspect={onInspect}
        />
        {members.length === 2 && memberIndex === 0 && <p className="muted-small">提示：组内仅剩两名成员，移除任意一名会解散动作组。</p>}
        <span hidden data-field={`member.${member.id}`} />
      </section>)}
    </div>
    <div className="row">
      <button type="button" onClick={() => onPatch({ members: [...members, newMember()] }, true)}><Plus />添加成员</button>
      <button type="button" onClick={() => onPick({ kind: 'member', groupId: item.id, memberId: '' })}><Search />选动作加入组</button>
    </div>
    <label className="field">
      <span>动作组备注</span>
      <textarea rows={2} placeholder="保留原文备注" value={group.note} onChange={event => onPatch({ note: event.target.value })} />
    </label>
  </section>;
}
