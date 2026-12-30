import { useCallback, useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import {
  ArrowDown, ArrowLeft, ArrowUp, BookOpen, Check, ChevronDown, Copy, Eye, History, Info, Layers, Plus,
  Redo2, Save, Search, Trash, Undo2, X,
} from 'lucide-react';
import { getExercise, listExercises, message, type ExerciseCard, type ExerciseDetail } from './desktop';
import { useDirty } from './dirty';
import { Guidance, Picture } from './Reader';
import {
  BOUNDARY_LABELS, DIFF_CATEGORY_LABELS, DIFF_KIND_LABELS, MODE_LABELS, PHASE_LABELS,
  SEQUENCE_LABELS, SIDE_LABELS, START_LABELS, STATUS_LABELS, UNIT_LABELS,
  PlanHistory, activatePlan, alternatingExplanation, asAction, asGroup, copyPlan,
  createPlan, discardPlan, doseKey, emptyDraft, formatTimestamp, getPlan, listPlans,
  setBuiltinPlan,
  move, newAction, newDose, newGroup, newMember, previewPlan,
  savePlan, upgradePlan, listPlanRevisions,
  type ExecutionMode, type PlanDiffEntry, type PlanEditorData, type PlanIssue,
  type PlanListItem, type PlanOccurrence, type PlanPhase, type PlanPreview,
  type PlanSide, type PlanUnit, type RawDose, type RawMember, type RawPlanDraft,
  type RawPlanItem, type SideSequence, type StartSide, type BuiltinPlan,
  type LibrarySelection, type LibraryTarget,
} from './plans';
import './plans.css';

type PickerTarget = { kind: 'action'; id: string } | { kind: 'member'; groupId: string; memberId: string };
type InspectorTab = 'check' | 'diff' | 'preview';

const INSPECTOR_TABS: Array<{ id: InspectorTab; label: string }> = [
  { id: 'check', label: '草稿检查' },
  { id: 'diff', label: '当前变更差异' },
  { id: 'preview', label: '执行预览' },
];

interface PlansProps {
  token: string;
  selection: LibrarySelection | null;
  consume: () => void;
  openLibraryTarget: (target: LibraryTarget) => void;
  onEditorDraftChange?: (info: { key: string; label: string } | null) => void;
  exchange?: (props: {
    reload: () => Promise<void>;
    plans: PlanListItem[];
    builtins: BuiltinPlan[];
  }) => ReactNode;
}

function Modal({ title, onClose, children, footer }: {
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

function ExercisePicker({ token, title, onPick, onClose, onLibrary }: {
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

function issueField(issue: PlanIssue) {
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

function isStructuralEdit(patch: Partial<RawPlanItem>) {
  return ['exerciseRef', 'mode', 'phase', 'sideSequence', 'firstSide', 'perSide', 'start', 'unit'].some(key => key in patch);
}

function ItemCard({ item, index, count, issues, onPatch, onRemove, onMove, onDissolve, onPick, onInspect, getThumb }: {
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

function ReadOnlyItem({ item, index, onInspect }: {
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

export function Plans({ token, selection, consume, openLibraryTarget, onEditorDraftChange, exchange }: PlansProps) {
  const [plans, setPlans] = useState<PlanListItem[]>([]);
  const [builtins, setBuiltins] = useState<BuiltinPlan[]>([]);
  const [createOpen, setCreateOpen] = useState(false);
  const [builtinBusy, setBuiltinBusy] = useState(false);
  const createMenuRef = useRef<HTMLDivElement>(null);
  const [active, setActive] = useState<PlanEditorData | null>(null);
  const [draft, setDraft] = useState<RawPlanDraft>(emptyDraft);
  const [dirty, setDirty] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [picker, setPicker] = useState<PickerTarget | null>(null);
  const [preview, setPreview] = useState<PlanPreview | null>(null);
  const [detail, setDetail] = useState<ExerciseDetail | null>(null);
  const [revisions, setRevisions] = useState<{ planName: string; items: PlanListItem[] } | null>(null);
  const [inspectorTab, setInspectorTab] = useState<InspectorTab>('check');
  const inspectorTabRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const historyRef = useRef(new PlanHistory());
  const handledSelection = useRef<LibrarySelection | null>(null);
  const thumbsRef = useRef(new Map<string, ExerciseCard['thumbnail']>());
  const draftSessionRef = useRef(0);
  const [draftSession, setDraftSession] = useState(0);
  const savedDraftJsonRef = useRef<string>('');
  useDirty(dirty || busy || builtinBusy, dirty && !busy && !builtinBusy ? {
    label: '保存计划草稿', run: async () => Boolean(await saveCurrent()),
  } : undefined);

  const refreshList = useCallback(async () => {
    const { plans: rows, builtins: defaults } = await listPlans(token);
    setPlans(rows);
    setBuiltins(defaults);
  }, [token]);

  const applyEditor = useCallback((data: PlanEditorData) => {
    draftSessionRef.current += 1;
    setDraftSession(draftSessionRef.current);
    setActive(data);
    setInspectorTab(data.issues.some(issue => issue.severity === 'error') ? 'check' : 'preview');
    const restored = structuredClone(data.draft);
    for (const item of restored.items) {
      for (const owner of item.kind === 'group' ? item.members ?? [] : [item]) {
        for (const dose of owner.sets ?? []) dose.id ||= newDose().id!;
      }
    }
    setDraft(restored);
    savedDraftJsonRef.current = JSON.stringify(restored);
    setDirty(false);
    historyRef.current.clear();
    setRevisions(null);
  }, []);

  const openLocalDraft = useCallback((items: RawPlanItem[] = [], messageText = '已创建本地草稿，保存后才会写入数据目录。') => {
    const local: PlanEditorData = {
      summary: {
        revisionId: '',
        planId: '',
        status: 'draft',
        draftKind: 'new',
        name: '',
        displayName: '未命名草稿',
        baseNumber: null,
        planCode: null,
        versionLabel: '尚未保存',
        activeRevisionId: null,
        activePlanCode: null,
        isComplete: false,
        issueCount: 0,
        occurrenceCount: 0,
        isBuiltin: false,
        editVersion: 0,
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
        activatedAt: null,
      },
      draft: { ...emptyDraft(), items },
      activeRevisionId: null,
      versionLabel: '尚未保存',
      issues: [],
      diff: [],
      occurrences: [],
      originalFileName: null,
    };
    applyEditor(local);
    setDirty(true);
    setNotice(messageText);
  }, [applyEditor]);

  const initializing = useRef(true);
  const switching = useRef(false);
  async function switchEditor(request: () => Promise<PlanEditorData>, notice = '') {
    if (busy || switching.current) return;
    switching.current = true;
    const session = draftSessionRef.current;
    setBusy(true);
    setError('');
    try {
      const data = await request();
      if (session !== draftSessionRef.current) return;
      applyEditor(data);
      setNotice(notice);
    } catch (reason) {
      setError(message(reason));
    } finally {
      switching.current = false;
      setBusy(false);
    }
  }

  useEffect(() => {
    let live = true;
    setBusy(true);
    setError('');
    draftSessionRef.current += 1;
    setDraftSession(draftSessionRef.current);
    setActive(null);
    setDraft(emptyDraft());
    setDirty(false);
    setDetail(null);
    setPreview(null);
    setCreateOpen(false);
    historyRef.current.clear();
    listPlans(token)
      .then(({ plans, builtins }) => { if (live) { setPlans(plans); setBuiltins(builtins); } })
      .catch(reason => { if (live) setError(message(reason)); })
      .finally(() => { if (live) { initializing.current = false; setBusy(false); } });
    return () => { live = false; };
  }, [token]);

  useEffect(() => {
    if (!createOpen) return;
    function onPointerDown(event: PointerEvent) {
      if (createMenuRef.current && !createMenuRef.current.contains(event.target as Node)) setCreateOpen(false);
    }
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === 'Escape') setCreateOpen(false);
    }
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKeyDown);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('keydown', onKeyDown);
    };
  }, [createOpen]);

  function addBuiltin(item: BuiltinPlan) {
    if (item.added || builtinBusy) return;
    setBuiltinBusy(true);
    setError('');
    setNotice('');
    setCreateOpen(false);
    void setBuiltinPlan(token, item.key, null)
      .then(refreshList)
      .then(() => setNotice(`已添加内置计划「${item.name}」。`))
      .catch(reason => setError(message(reason)))
      .finally(() => setBuiltinBusy(false));
  }

  function removeBuiltin(item: BuiltinPlan) {
    if (!item.revisionId || builtinBusy) return;
    if (!confirm(`确定移除计划「${item.name}」？移除后不再出现在计划列表和训练中，但已有训练记录与历史版本会保留；之后可随时通过「新增计划」重新添加。`)) return;
    const revisionId = item.revisionId;
    setBuiltinBusy(true);
    setError('');
    setNotice('');
    void setBuiltinPlan(token, item.key, revisionId)
      .then(refreshList)
      .then(() => {
        if (active?.summary.revisionId === revisionId && !dirty) {
          setActive(null);
          setDetail(null);
          setPreview(null);
        }
        setNotice(`已移除计划「${item.name}」，历史记录已保留。`);
      })
      .catch(reason => setError(message(reason)))
      .finally(() => setBuiltinBusy(false));
  }

  function closeMenu(event: ReactMouseEvent<HTMLElement>) {
    event.currentTarget.closest('details')?.removeAttribute('open');
  }

  async function showRevisions(planId: string, planName: string) {
    setError('');
    try {
      setRevisions({ planName, items: await listPlanRevisions(token, planId) });
    } catch (reason) {
      setError(message(reason));
    }
  }

  function revisionsPanel() {
    if (!revisions) return null;
    return <section className="panel stack revisions-panel">
      <div className="row">
        <h3>版本记录 · {revisions.planName || '未命名计划'}</h3>
        <span className="spacer" />
        <button type="button" onClick={() => setRevisions(null)}>收起</button>
      </div>
      {revisions.items.map(revision => <p key={revision.revisionId} className="muted-small">
        {revision.versionLabel} · {STATUS_LABELS[revision.status]} · {formatTimestamp(revision.activatedAt ?? revision.updatedAt ?? revision.createdAt)}
      </p>)}
    </section>;
  }

  function removableBuiltin(revisionId: string): BuiltinPlan | undefined {
    return builtins.find(item => item.revisionId === revisionId);
  }

  const activeDraftKey = active && active.summary.status === 'draft' ? `${active.summary.revisionId || 'local'}:${draftSession}` : null;

  useEffect(() => {
    onEditorDraftChange?.(activeDraftKey ? {
      key: activeDraftKey,
      label: draft.name.trim() || active?.summary.displayName || '未命名草稿',
    } : null);
  }, [activeDraftKey, draft.name, active?.summary.displayName, onEditorDraftChange]);

  useEffect(() => {
    if (busy || initializing.current || !selection || handledSelection.current === selection) return;
    handledSelection.current = selection;
    const { card, mode, target } = selection;
    const picked = { exerciseRef: card.exerciseRef, exerciseName: card.name };
    thumbsRef.current.set(card.exerciseRef, card.thumbnail);

    if (mode === 'new-plan') {
      consume();
      if (dirty && active?.summary.status === 'draft'
          && !confirm('新建计划并加入会离开当前有未保存修改的草稿，未保存输入不会写入。确定继续？')) {
        setNotice('已取消新建计划，原草稿保持不变。');
        return;
      }
      openLocalDraft([newAction(picked)], `已新建本地草稿并加入「${card.name}」，尚未保存或启用计划。`);
      return;
    }

    if (!active || active.summary.status !== 'draft' || !activeDraftKey) {
      consume();
      setError('目标草稿已关闭或已切换为只读计划，未追加或覆盖任何内容。');
      return;
    }
    if (mode === 'append-draft') {
      consume();
      updateDraft(current => ({ ...current, items: [...current.items, newAction(picked)] }), true);
      setNotice(`已将「${card.name}」追加到当前草稿末尾（尚未保存或启用）。`);
      return;
    }

    if ('draftKey' in target && target.draftKey !== activeDraftKey) {
      consume();
      setError('原目标草稿已切换，未自动追加或覆盖当前输入；请在动作库重新选择目标。');
      return;
    }
    if (target.kind === 'replace-action') {
      const item = draft.items.find(entry => entry.id === target.itemId);
      consume();
      if (!item || item.kind !== 'action') {
        setError('原目标动作已不存在，未替换或追加内容；请重新发起选择。');
        return;
      }
      patchItem(target.itemId, picked);
      setNotice(`已将「${card.name}」设置到原目标动作位置，其他输入保持不变（草稿尚未保存或启用）。`);
    } else if (target.kind === 'replace-member') {
      const group = draft.items.find(entry => entry.id === target.groupId);
      const member = group?.kind === 'group' ? (group.members ?? []).find(m => m.id === target.memberId) : undefined;
      consume();
      if (group?.kind !== 'group' || !member) {
        setError('原目标成员或动作组已不存在，未替换或追加内容。');
        return;
      }
      patchItem(target.groupId, { members: (group.members ?? []).map(m => m.id === target.memberId ? { ...m, ...picked } : m) }, true);
      setNotice(`已将组成员替换为「${card.name}」（未保存，其他输入保持不变）。`);
    } else if (target.kind === 'group-add') {
      const group = draft.items.find(entry => entry.id === target.groupId);
      consume();
      if (group?.kind !== 'group') {
        setError('原动作组已不存在，未添加成员。');
        return;
      }
      patchItem(target.groupId, { members: [...(group.members ?? []), newMember(picked)] }, true);
      setNotice(`已将「${card.name}」加入目标动作组末尾（尚未保存或启用）。`);
    } else {
      consume();
      updateDraft(current => ({ ...current, items: [...current.items, newAction(picked)] }), true);
      setNotice(`已将「${card.name}」追加到草稿末尾（尚未保存或启用）。`);
    }
  }, [busy, selection, active, activeDraftKey, draft, dirty, consume, openLocalDraft]);

  function guardDirty(action: () => void) {
    if (dirty && !confirm('当前计划有未保存的修改。确定放弃这些修改并继续？取消可返回先保存草稿。')) return;
    action();
  }

  function updateDraft(recipe: (current: RawPlanDraft) => RawPlanDraft, structural = false) {
    const next = recipe(draft);
    if (structural) historyRef.current.record(draft, next);
    applyDraft(next);
  }

  function applyDraft(next: RawPlanDraft | null) {
    if (!next) return;
    setDraft(next);
    setDirty(JSON.stringify(next) !== savedDraftJsonRef.current);
    setPreview(null);
  }

  function patchItem(itemId: string, patch: Partial<RawPlanItem>, structural = isStructuralEdit(patch)) {
    updateDraft(current => ({
      ...current,
      items: current.items.map(item => item.id === itemId ? { ...item, ...patch } : item),
    }), structural);
  }

  function undo() { applyDraft(historyRef.current.undo(draft)); }
  function redo() { applyDraft(historyRef.current.redo(draft)); }

  async function saveCurrent(): Promise<PlanEditorData | null> {
    if (!active) return null;
    setBusy(true);
    setError('');
    try {
      const {revisionId, editVersion} = active.summary;
      const data = revisionId ? await savePlan(token, revisionId, editVersion, draft) : await createPlan(token, draft);
      applyEditor(data);
      const pending = data.issues.filter(issue => issue.severity === 'error').length;
      setNotice(pending ? `草稿已保存，还有 ${pending} 处需要解决的问题。` : '草稿已保存，可预览并启用。');
      await refreshList().catch(reason => setError('草稿已保存，列表刷新失败：' + message(reason)));
      return data;
    } catch (reason) {
      setError(`保存失败（当前检查与差异仍是上次保存的内容）：${message(reason)}`);
      return null;
    } finally {
      setBusy(false);
    }
  }

  async function openPreview() {
    let current = active;
    setError('');
    if (!current) return;
    if (dirty || !current.summary.revisionId) {
      if (!confirm('预览需要基于已保存的草稿。是否先保存当前修改并继续预览？取消可返回继续编辑。')) return;
      const saved = await saveCurrent();
      if (!saved) return;
      current = saved;
    }
    setBusy(true);
    try {
      setPreview(await previewPlan(token, current.summary.revisionId, current.summary.editVersion));
    } catch (reason) {
      setError(message(reason));
    } finally {
      setBusy(false);
    }
  }

  function discardEdits() {
    if (!active) return;
    if (!active.summary.revisionId) {
      if (dirty && !confirm('确定放弃这份尚未保存的草稿并返回计划列表？')) return;
      setActive(null);
      setDirty(false);
      setDetail(null);
      void refreshList().catch(reason => setError(message(reason)));
      return;
    }
    if (dirty && !confirm('确定放弃未保存的修改，恢复到上次保存的草稿？')) return;
    void switchEditor(() => getPlan(token, active.summary.revisionId), '已恢复到上次保存的草稿。');
  }

  async function confirmActivate() {
    if (dirty || !preview || !active || active.summary.status !== 'draft'
        || preview.revisionId !== active.summary.revisionId || preview.editVersion !== active.summary.editVersion) {
      setError('草稿有未保存修改或已发生变化，请先保存并重新预览后再启用。');
      setPreview(null);
      return;
    }
    setBusy(true);
    setError('');
    try {
      const summary = await activatePlan(token, active.summary.revisionId, active.summary.editVersion, preview.previewToken);
      setPreview(null);
      setNotice(`计划「${summary.displayName}」已启用。`);
      await Promise.all([getPlan(token, summary.revisionId).then(applyEditor), refreshList()])
        .catch(reason => setError('计划已启用，刷新失败，请返回列表重新打开：' + message(reason)));
    } catch (reason) {
      setError(message(reason));
    } finally {
      setBusy(false);
    }
  }

  function onInspectorTabKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number) {
    const last = INSPECTOR_TABS.length - 1;
    const next = event.key === 'ArrowRight' ? (index + 1) % INSPECTOR_TABS.length
      : event.key === 'ArrowLeft' ? (index - 1 + INSPECTOR_TABS.length) % INSPECTOR_TABS.length
      : event.key === 'Home' ? 0
      : event.key === 'End' ? last
      : null;
    if (next === null) return;
    event.preventDefault();
    setInspectorTab(INSPECTOR_TABS[next]!.id);
    inspectorTabRefs.current[next]?.focus();
  }

  function focusIssue(issue: PlanIssue) {
    setPreview(null);
    window.requestAnimationFrame(() => {
      const root = issue.itemId
        ? document.querySelector(`[data-node-id="${CSS.escape(issue.itemId)}"]`)
        : null;
      const scope: ParentNode = root ?? document.querySelector('.editor-main') ?? document;
      const field = issueField(issue) ?? '';
      const target = (field ? scope.querySelector(`[data-field="${CSS.escape(field)}"]`) : null)
        ?? (field ? scope.querySelector(`[data-field^="${CSS.escape(field)}."]`) : null)
        ?? scope.querySelector('input:not([disabled]), textarea, select, button')
        ?? root;
      target?.scrollIntoView({ behavior: 'smooth', block: 'center' });
      if (target instanceof HTMLElement) target.focus({ preventScroll: true });
    });
  }

  function pickExercise(card: ExerciseCard) {
    const target = picker;
    setPicker(null);
    if (!target) return;
    const picked = { exerciseRef: card.exerciseRef, exerciseName: card.name };
    thumbsRef.current.set(card.exerciseRef, card.thumbnail);
    if (target.kind === 'action') {
      patchItem(target.id, picked);
    } else if (!target.memberId) {
      patchItem(target.groupId, { members: [...(draft.items.find(item => item.id === target.groupId)?.members ?? []), newMember(picked)] }, true);
    } else {
      const group = draft.items.find(item => item.id === target.groupId);
      patchItem(target.groupId, {
        members: (group?.members ?? []).map(member => member.id === target.memberId ? { ...member, ...picked } : member),
      });
    }
    setNotice(`已选择「${card.name}」，请完善训练量后保存草稿。`);
  }

  async function inspectExercise(exerciseRef: string) {
    setError('');
    try {
      setDetail(await getExercise(token, exerciseRef));
    } catch (reason) {
      setError(message(reason));
    }
  }

  const isDraft = active?.summary.status === 'draft';
  const blockingCount = active?.issues.filter(issue => issue.severity === 'error').length ?? 0;
  const planIssues = draft.name.trim() ? [] : [{ field: 'name', message: '计划名称尚未填写（可保存草稿，启用前必填）。' }];

  const listContent = (
    <section className="panel stack">
      <div className="toolbar">
        <p className="grow muted">内置计划可直接开练，复制后可修改。自编或导入的草稿需要预览确认后启用。</p>
        <div className="plan-create" ref={createMenuRef}>
          <button type="button" className="primary" aria-expanded={createOpen} aria-haspopup="menu" disabled={busy || builtinBusy} onClick={() => setCreateOpen(open => !open)}>
            <Plus />新增计划<ChevronDown />
          </button>
          {createOpen && <div className="plan-create-menu" role="menu" aria-label="新增计划">
            <button type="button" role="menuitem" onClick={() => { setCreateOpen(false); guardDirty(() => openLocalDraft()); }}>
              <Plus />新建空白计划
            </button>
            <div className="plan-create-divider" role="separator" />
            <p className="plan-create-label muted-small">重新添加内置普拉提计划</p>
            {builtins.map(item => <button
              type="button"
              role="menuitem"
              key={item.key}
              disabled={item.added || builtinBusy}
              onClick={() => addBuiltin(item)}
            >
              <span className="plan-create-name">{item.name}</span>
              <span className={item.added ? 'muted' : ''}>{item.added ? '已添加' : '添加'}</span>
            </button>)}
            {!builtins.length && <p className="muted-small">内置计划信息读取中或暂不可用。</p>}
          </div>}
        </div>
      </div>
      {busy && <p role="status">正在读取计划…</p>}
      <div className="plan-grid">
        {plans.map(plan => <article className="panel plan-card" key={plan.revisionId}>
          <div className="plan-card-head">
            <div className="row">
              <span className="badge" data-status={plan.status}>{STATUS_LABELS[plan.status]}</span>
              {plan.isBuiltin && <span className="badge">内置</span>}
              {plan.draftKind === 'upgrade' && <span className="badge" data-status="draft">升级草稿</span>}
              {plan.issueCount > 0 && <span className="badge" data-issue>{plan.issueCount} 处待完善</span>}
            </div>
          </div>
          <h3>{plan.displayName || '未命名草稿'}</h3>
          <div className="plan-card-meta">
            <p className="muted-small">{plan.occurrenceCount} 个训练步骤{!plan.isBuiltin ? ` · 更新于 ${formatTimestamp(plan.updatedAt)}` : ''}</p>
          </div>
          <div className="row plan-card-actions">
            <button type="button" className="primary" disabled={busy} onClick={() => void switchEditor(() => getPlan(token, plan.revisionId))}>
              {plan.status === 'draft' ? '继续编辑' : '查看详情'}
            </button>
            {plan.status === 'active' && !plan.isBuiltin && <button type="button" title="修改计划会生成独立草稿，启用前原计划不变。" disabled={busy} onClick={() => void switchEditor(() => upgradePlan(token, plan.planId))}>
              修改计划
            </button>}
            {plan.status === 'draft' && plan.activeRevisionId && <button type="button" disabled={busy} onClick={() => void switchEditor(() => getPlan(token, plan.activeRevisionId!))}>查看详情（已启用计划）</button>}
            <button type="button" disabled={busy} onClick={() => void switchEditor(() => copyPlan(token, plan.revisionId), '已复制为独立草稿，可继续编辑。')}>
              <Copy />复制并编辑
            </button>
            <details className="more-menu">
              <summary className="more-menu-summary">更多</summary>
              <div className="more-menu-panel">
                <button type="button" onClick={event => { closeMenu(event); void showRevisions(plan.planId, plan.displayName); }}><History />版本记录</button>
                {removableBuiltin(plan.revisionId) && <button type="button" className="danger" disabled={busy || builtinBusy} onClick={event => { closeMenu(event); removeBuiltin(removableBuiltin(plan.revisionId)!); }}><Trash />移除计划</button>}
                {plan.status === 'draft' && <button type="button" className="danger" disabled={busy} onClick={event => {
                  closeMenu(event);
                  if (!confirm(`确定删除草稿「${plan.displayName}」？此操作不可撤销。`)) return;
                  void discardPlan(token, plan.revisionId, plan.editVersion).then(() => { setNotice('草稿已删除。'); return refreshList(); }).catch(reason => setError(message(reason)));
                }}><Trash />删除草稿</button>}
              </div>
            </details>
          </div>
        </article>)}
      </div>
      {!busy && !plans.length && <p className="muted">还没有计划。点击「新增计划」添加内置计划、新建空白计划，或使用下方「导入／导出」。</p>}
      {revisionsPanel()}
    </section>
  );

  return <div className="plans">
    {error && <p role="alert">{error}</p>}
    {notice && <p role="status">{notice}</p>}
    {active ? <>
    <section className="panel editor-summary" aria-label="当前计划摘要">
      <div className="editor-summary-bar">
        <button type="button" disabled={busy} onClick={() => guardDirty(() => { setActive(null); setDirty(false); setDetail(null); void refreshList().catch(reason => setError(message(reason))); })}><ArrowLeft />返回计划列表</button>
        <div className="row editor-summary-badges">
          <span className="badge" data-status={active.summary.status}>{STATUS_LABELS[active.summary.status]}</span>
          {active.summary.draftKind === 'upgrade' && <span className="badge" data-status="draft">升级草稿</span>}
          {dirty && <span className="badge" data-issue>有未保存修改</span>}
        </div>
        <span className="spacer" />
        {active.summary.status === 'active' && <div className="row editor-summary-actions">
          {!active.summary.isBuiltin && <button type="button" title="修改计划会生成独立草稿，启用前原计划不变。" disabled={busy} onClick={() => void switchEditor(() => upgradePlan(token, active.summary.planId), '已进入修改草稿，启用前原计划不变。')}>修改计划</button>}
          <button type="button" disabled={busy} onClick={() => guardDirty(() => { void switchEditor(() => copyPlan(token, active.summary.revisionId), '已复制为独立草稿，可继续编辑。'); })}><Copy />复制并编辑</button>
          <details className="more-menu">
            <summary className="more-menu-summary">更多</summary>
            <div className="more-menu-panel">
              <button type="button" onClick={event => { closeMenu(event); void showRevisions(active.summary.planId, active.summary.displayName); }}><History />版本记录</button>
              {removableBuiltin(active.summary.revisionId) && <button type="button" className="danger" disabled={busy || dirty || builtinBusy} onClick={event => { closeMenu(event); removeBuiltin(removableBuiltin(active.summary.revisionId)!); }}><Trash />移除计划</button>}
            </div>
          </details>
        </div>}
      </div>
      <div className="editor-summary-info">
        <h2>{draft.name.trim() || active.summary.displayName || '未命名草稿'}</h2>
        {active.originalFileName && <p className="muted">来自导入：{active.originalFileName}</p>}
        {active.summary.status === 'active' && !active.summary.isBuiltin && <p className="muted-small">通过「修改计划」编辑时会生成独立草稿，启用前原计划不变。</p>}
        <details className="version-details">
          <summary>编号与记录详情</summary>
          <p className="muted-small">版本标识：{active.versionLabel || '未分配'}{active.summary.activePlanCode ? ` · 当前已启用计划编号：${active.summary.activePlanCode}` : ''}</p>
        </details>
      </div>
    </section>

    {isDraft ? <>
      <div className="editor-layout">
        <div className="editor-main" inert={busy}>
          <section className="panel stack">
            <div className="fields">
              <label className="field span-all">
                <span>计划名称（启用前必填）</span>
                <input
                  value={draft.name}
                  placeholder="未命名草稿"
                  data-field="name"
                  data-invalid={planIssues.length > 0 || undefined}
                  onChange={event => updateDraft(current => ({ ...current, name: event.target.value }))}
                />
              </label>
              <label className="field">
                <span>训练目标</span>
                <textarea rows={2} value={draft.purpose} onChange={event => updateDraft(current => ({ ...current, purpose: event.target.value }))} />
              </label>
              <label className="field">
                <span>编排或修改理由</span>
                <textarea rows={2} value={draft.rationale} onChange={event => updateDraft(current => ({ ...current, rationale: event.target.value }))} />
              </label>
            </div>
            {active.issues.filter(issue => !issue.itemId).map(issue => <p key={issue.code + issue.path} className={issue.severity === 'error' ? 'danger' : 'muted'}>{issue.message}</p>)}
          </section>

          <fieldset disabled={busy} className="stack">
          {draft.items.map((item, index) => <ItemCard
            key={item.id}
            item={item}
            index={index}
            count={draft.items.length}
            issues={active.issues}
            onPatch={(patch, structural) => patchItem(item.id, patch, structural)}
            onRemove={() => updateDraft(current => ({ ...current, items: current.items.filter(entry => entry.id !== item.id) }), true)}
            onMove={delta => updateDraft(current => ({ ...current, items: move(current.items, index, delta) }), true)}
            onDissolve={remaining => updateDraft(current => ({
              ...current,
              items: current.items.flatMap(entry => {
                if (entry.id !== item.id || entry.kind !== 'group') return [entry];
                return remaining.map((member, i): RawPlanItem => ({
                  ...member, kind: 'action', phase: entry.phase ?? null,
                  firstSide: member.mode === 'separate_sides' ? entry.firstSide ?? null : null,
                  restBetweenSidesSeconds: member.mode === 'separate_sides' ? entry.restBetweenSidesSeconds ?? '' : '',
                  restAfterSeconds: i === remaining.length - 1 ? entry.restAfterSeconds ?? '' : member.restAfterSeconds,
                }));
              }),
            }), true)}
            onPick={setPicker}
            onInspect={ref => void inspectExercise(ref)}
            getThumb={ref => ref ? thumbsRef.current.get(ref) ?? null : null}
          />)}
          </fieldset>
          <section className="panel row">
            <button type="button" onClick={() => updateDraft(current => ({ ...current, items: [...current.items, newAction()] }), true)}><Plus />添加独立动作</button>
            <button type="button" onClick={() => updateDraft(current => ({ ...current, items: [...current.items, newGroup()] }), true)}><Layers />添加动作组</button>
            <button type="button" onClick={() => { if (activeDraftKey) openLibraryTarget({ kind: 'append', draftKey: activeDraftKey, label: `追加到草稿「${draft.name.trim() || active.summary.displayName || '未命名草稿'}」末尾` }); }}><BookOpen />从动作库选择（追加到末尾）</button>
          </section>
        </div>

        <aside className="editor-aside">
          <details className="panel inspector-disclosure">
            <summary>草稿核对（检查、差异与预览）{blockingCount > 0 && !dirty ? ` · ${blockingCount} 处需解决` : ''}</summary>
            <div className="stack inspector-panel">
              {dirty
                ? <p className="inspector-stale-note" role="status">以下检查、差异和预览基于上次保存（{formatTimestamp(active.summary.updatedAt)}），不包含未保存修改；保存草稿后更新。</p>
                : <p className="muted-small">以下检查、差异和预览基于已保存草稿（{formatTimestamp(active.summary.updatedAt)}）。</p>}
              <div className="inspector-tabs" role="tablist" aria-label="草稿检查、当前变更差异与执行预览">
                {INSPECTOR_TABS.map((tab, index) => {
                  const count = tab.id === 'check' ? blockingCount : tab.id === 'diff' ? active.diff.length : active.occurrences.length;
                  const selected = inspectorTab === tab.id;
                  return <button
                    key={tab.id}
                    ref={node => { inspectorTabRefs.current[index] = node; }}
                    type="button"
                    role="tab"
                    id={`inspector-tab-${tab.id}`}
                    aria-controls={`inspector-panel-${tab.id}`}
                    aria-selected={selected}
                    tabIndex={selected ? 0 : -1}
                    onClick={() => setInspectorTab(tab.id)}
                    onKeyDown={event => onInspectorTabKeyDown(event, index)}
                  >
                    {tab.label}
                    {tab.id === 'check' && blockingCount > 0
                      ? <span className="tab-count" data-severity="error">{blockingCount}</span>
                      : count > 0 && <span className="tab-count">{count}</span>}
                  </button>;
                })}
              </div>

              <div className="stack inspector-body" role="tabpanel" id="inspector-panel-check" aria-labelledby="inspector-tab-check" tabIndex={0} hidden={inspectorTab !== 'check'}>
                {blockingCount > 0
                  ? <p className="inspector-status" data-severity="error">{blockingCount} 处需要解决的问题，点击问题可定位到对应字段。</p>
                  : active.summary.isComplete && !dirty && <p className="inspector-status"><Info />已保存草稿结构完整。</p>}
                {active.issues.length ? <div className="issue-list">
                  {active.issues.map((issue, index) => <button type="button" className="issue-button" data-severity={issue.severity} key={`${issue.code}-${index}`} onClick={() => focusIssue(issue)}>
                    <strong>{issue.severity === 'error' ? '需解决' : '提示'}</strong>
                    <span>{issue.message}</span>
                  </button>)}
                </div> : <p className="muted">上次保存暂无待完善项。</p>}
              </div>

              <div className="stack inspector-body" role="tabpanel" id="inspector-panel-diff" aria-labelledby="inspector-tab-diff" tabIndex={0} hidden={inspectorTab !== 'diff'}>
                <DiffList diff={active.diff} />
              </div>

              <div className="stack inspector-body" role="tabpanel" id="inspector-panel-preview" aria-labelledby="inspector-tab-preview" tabIndex={0} hidden={inspectorTab !== 'preview'}>
                <OccurrenceList occurrences={active.occurrences} />
              </div>
            </div>
          </details>
          {revisionsPanel()}
        </aside>
      </div>

      <div className="action-bar">
        <button type="button" className="primary" disabled={busy || !dirty} onClick={() => void saveCurrent()}><Save />保存草稿</button>
        <button type="button" disabled={busy || !historyRef.current.canUndo} onClick={undo}><Undo2 />撤销</button>
        <button type="button" disabled={busy || !historyRef.current.canRedo} onClick={redo}><Redo2 />重做</button>
        <button type="button" disabled={busy} onClick={discardEdits}>{active.summary.revisionId ? '放弃修改' : '放弃草稿'}</button>
        <span className="spacer" />
        {dirty && <span className="muted-small">有未保存修改，预览与启用前需先保存</span>}
        <button type="button" disabled={busy} onClick={() => void openPreview()}><Check />预览并启用</button>
      </div>
    </> : <div className="read-only-plan stack" inert={busy}>
      <section className="panel stack read-only-basics">
        <div><h3>训练目标</h3><p className="read-only-text">{draft.purpose.trim() || '未填写'}</p></div>
        {draft.rationale.trim() && <div><h3>编排说明</h3><p className="read-only-text">{draft.rationale}</p></div>}
        <p className="muted-small">共 {draft.items.length} 个计划项目；按下方顺序与展开后的轮次、侧别执行。</p>
      </section>
      <div className="stack">
        {draft.items.map((item, index) => <ReadOnlyItem key={item.id} item={item} index={index} onInspect={ref => void inspectExercise(ref)} />)}
      </div>
      {!draft.items.length && <p className="panel muted">此计划没有训练项目。</p>}
      {revisionsPanel()}
    </div>}

    {detail && <Modal title={`动作指导：${detail.name}`} onClose={() => setDetail(null)}>
      <Guidance detail={detail} showName={false} />
    </Modal>}

    {picker && <ExercisePicker
      token={token}
      title={picker.kind === 'member' ? '为动作组选择成员动作' : '为独立动作选择动作'}
      onPick={pickExercise}
      onClose={() => setPicker(null)}
      onLibrary={() => {
        const current = picker;
        setPicker(null);
        if (!current || !activeDraftKey) return;
        if (current.kind === 'action') {
          const item = draft.items.find(entry => entry.id === current.id);
          const name = item && item.kind === 'action' && item.exerciseName ? `「${item.exerciseName}」` : '所选独立动作';
          openLibraryTarget({ kind: 'replace-action', draftKey: activeDraftKey, itemId: current.id, label: `设置动作 ${name} 的图文` });
        } else if (current.memberId) {
          const group = draft.items.find(entry => entry.id === current.groupId);
          const member = group?.kind === 'group' ? (group.members ?? []).find(m => m.id === current.memberId) : undefined;
          openLibraryTarget({ kind: 'replace-member', draftKey: activeDraftKey, groupId: current.groupId, memberId: current.memberId, label: `替换组成员${member?.exerciseName ? `「${member.exerciseName}」` : ''}的动作` });
        } else {
          const group = draft.items.find(entry => entry.id === current.groupId);
          const groupName = group && group.kind === 'group' && group.name?.trim() ? group.name : '目标动作组';
          openLibraryTarget({ kind: 'group-add', draftKey: activeDraftKey, groupId: current.groupId, label: `加入动作组「${groupName}」末尾` });
        }
      }}
    />}

    {preview && <Modal
      title={`启用预览：${preview.name}`}
      onClose={() => setPreview(null)}
      footer={<>
        <button type="button" onClick={() => setPreview(null)}>返回修改</button>
        <span className="spacer" />
        <button type="button" className="primary" disabled={busy || dirty || !preview.canActivate} onClick={() => void confirmActivate()}><Check />确认启用</button>
      </>}
    >
      <p>{preview.canActivate ? '核对以下差异与展开步骤后可启用；确认后替代当前已启用计划，旧记录保留。' : '尚有需要解决的问题，解决后才能启用。'}</p>
      <details className="version-details"><summary>编号详情</summary><p className="muted-small">目标编号：{preview.planCode || '首次完整保存时分配编号'}</p></details>
      {preview.issues.length > 0 && <section className="stack">
        <h3>问题清单</h3>
        <div className="issue-list">
          {preview.issues.map((issue, index) => <button type="button" className="issue-button" data-severity={issue.severity} key={`${issue.code}-${index}`} onClick={() => focusIssue(issue)}>
            <strong>{issue.severity === 'error' ? '需解决' : '提示'}</strong><span>{issue.message}</span>
          </button>)}
        </div>
      </section>}
      <section className="stack">
        <h3>完整差异</h3>
        <DiffList diff={preview.diff} />
      </section>
      <section className="stack">
        <h3>展开预览</h3>
        <details><summary>查看全部 {preview.occurrences.length} 个训练步骤</summary><OccurrenceList occurrences={preview.occurrences} /></details>
      </section>
    </Modal>}
    </> : listContent}
    <div hidden={!!active}>{exchange?.({ reload: refreshList, plans, builtins })}</div>
  </div>;
}

