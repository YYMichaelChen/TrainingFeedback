import { useCallback, useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import { ArrowLeft, BookOpen, Check, ChevronDown, Copy, History, Info, Layers, Plus, Redo2, Save, Trash, Undo2 } from 'lucide-react';
import { getExercise, message, type ExerciseCard, type ExerciseDetail } from './desktop';
import { useDirty } from './dirty';
import { Guidance } from './Reader';
import { STATUS_LABELS, PlanHistory, activatePlan, copyPlan, createPlan, discardPlan, emptyDraft, formatTimestamp, getPlan, listPlans, setBuiltinPlan, move, newAction, newDose, newGroup, newMember, previewPlan, savePlan, upgradePlan, listPlanRevisions, type PlanEditorData, type PlanIssue, type PlanListItem, type PlanPreview, type RawPlanDraft, type RawPlanItem, type BuiltinPlan, type LibrarySelection, type LibraryTarget } from './plans';
import { Modal, ExercisePicker, ItemCard, issueField, isStructuralEdit, type PickerTarget } from './PlanFields';
import { ReadOnlyItem, DiffList, OccurrenceList } from './PlanViews';
import './plans.css';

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

