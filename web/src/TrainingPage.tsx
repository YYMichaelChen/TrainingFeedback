import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Check, Pause, Play } from 'lucide-react';
import { call, message } from './desktop';
import { allowLeave, hasEdits, useDirty } from './dirty';
import { Prescription, Recorded } from './Execution';
import { Guidance } from './Reader';
import {
  label, outcomes, reasons, sides, statuses, units,
  type Action, type Actual, type Change, type HomePlan, type Outcome,
  type PreviewView, type Reason, type RecordingScope, type Round, type SessionView,
  type Step, type View,
} from './training';
import './training.css';

type Row = { amount: string; side: '' | 'left' | 'right'; order: number; note: string };

function nextAlternatingOrder(step: Step, rows: Row[]): number {
  for (const dose of step.sets) {
    const total = rows.some(row => row.order === dose.order && row.side === '');
    const left = rows.some(row => row.order === dose.order && row.side === 'left');
    const right = rows.some(row => row.order === dose.order && row.side === 'right');
    if (!total && !(left && right)) return dose.order;
  }
  return step.sets[0]?.order ?? 1;
}

function validateActual(rows: Row[], step: Step, alternate: boolean): string {
  if (!rows.length) return '请至少添加一行实际完成记录。';
  const seen = new Set<string>();
  const scopes = new Map<number, RecordingScope>();
  for (const row of rows) {
    const text = row.amount.trim();
    if (!text) {
      if (alternate) return '请填写交替动作的实际次数。';
      if (step.unit !== 'free' || !row.note.trim()) {
        return '请填写实际完成量；自由计数方式不填数值时需填写本组说明。';
      }
    } else {
      const value = Number(text);
      if (!Number.isFinite(value) || value < 0) return '实际完成量必须是有限且非负的数值。';
      if (alternate && !Number.isInteger(value)) return '交替动作的实际次数必须是非负整数。';
    }
    if (alternate) {
      const scope: RecordingScope = row.side ? 'sides' : 'total';
      const key = `${row.order}:${row.side || 'total'}`;
      if (seen.has(key)) return '同一计划组的同一侧不能重复记录。';
      seen.add(key);
      const previous = scopes.get(row.order);
      if (previous && previous !== scope) return '同一计划组不能同时记录总次数和左右次数。';
      scopes.set(row.order, scope);
    }
  }
  return '';
}

function hasEnteredRows(rows: Row[]): boolean {
  return rows.some(row => row.amount.trim() !== '' || row.note.trim() !== '');
}

function Home({ plans, openPlans, preview }: {
  plans: HomePlan[];
  openPlans: () => void;
  preview: (revision: string) => void;
}) {
  return <section className="training-home stack">
    <div className="section-heading"><h2>今天练什么？</h2><p>确认训练内容后开始。</p></div>
    {plans.length > 0 ? <>
      <div className="plan-launch-list">{plans.map(plan => <article className="panel plan-launch" key={plan.revision}>
        <span className="launch-icon"><Play /></span>
        <div className="launch-meta"><strong>{plan.name}</strong><span className="muted">{plan.stepCount} 个训练步骤{plan.bodyAreas.length > 0 ? ` · ${plan.bodyAreas.join('、')}` : ''}</span></div>
        <button className="primary" onClick={() => preview(plan.revision)}><Play />预览并开始</button>
      </article>)}</div>
      <div><button onClick={openPlans}>管理计划</button></div>
    </> : <div className="panel stack empty-plan">
      <span className="launch-icon"><Play /></span>
      <h3>还没有已启用的计划</h3>
      <p className="muted">在计划页点击「新增计划」，重新添加内置计划即可开练。自己编排或从外部导入的计划需先确认启用。</p>
      <div><button className="primary" onClick={openPlans}>前往计划页新增计划</button></div>
    </div>}
  </section>;
}

function Preview({ view, back, start, retry }: {
  view: PreviewView;
  back: () => void;
  start: () => void;
  retry: () => void;
}) {
  return <section className="training-preview stack">
    <div className="panel row preview-summary"><div className="section-heading"><h2>{view.name}</h2><p>训练日期 {view.date} · 共 {view.steps.length} 个训练步骤</p><p className="muted">「按计划完成」只确认完成计划训练量，不判断动作质量、疼痛或疲劳；训练中如有不适，请暂停或中止。</p></div><span className="spacer" /><span className="preview-badge">确认训练内容后开始</span></div>
    <div className="preview-list">{view.steps.map(step => <section className="panel preview-step" key={step.position}><Prescription step={step} /></section>)}</div>
    <div className="row training-actions">
      <button onClick={back}>返回</button>
      <button onClick={retry}>重新核对</button>
      <span className="spacer" />
      <button className="primary" onClick={start}><Play />确认训练内容后开始</button>
    </div>
  </section>;
}

function Runner({ session: s, round, cancelRound, send }: {
  session: SessionView;
  round: Round | null;
  cancelRound: () => void;
  send: (change: Change, version?: number) => Promise<View | Round | undefined>;
}) {
  const [note, setNote] = useState('');
  const [outcome, setOutcome] = useState<Outcome>('completed');
  const [rows, setRows] = useState<Row[]>([]);
  const [abort, setAbort] = useState(false);
  const [reason, setReason] = useState<Reason | ''>('');
  const [abortNote, setAbortNote] = useState('');
  const [error, setError] = useState('');
  const dirty = Boolean(note || outcome !== 'completed' || rows.length || reason || abortNote);
  const savedVersion = useRef(s.version);
  useDirty(dirty, !abort && !reason && !abortNote && !s.result && s.status !== 'paused' ? {
    label: '保存「' + outcomes[outcome] + '」',
    run: async () => {
      const saved = await submitOutcome(outcome);
      if (saved?.kind !== 'session') return false;
      savedVersion.current = saved.version;
      return true;
    },
  } : undefined);

  const step = s.step;
  const paused = s.status === 'paused';
  const alternate = typeof step.mode === 'object';
  const manual = outcome === 'partial' || outcome === 'exceeded';
  const next = s.progress[step.position + 1];
  const recordedCount = s.progress.filter(item => item.outcome !== null).length;

  async function change(action: Change) {
    if (dirty && !await allowLeave(action.kind === 'pause' ? '暂停' : '继续', 'plan')) return;
    await send(action, savedVersion.current);
  }

  function update(index: number, patch: Partial<Row>) {
    setRows(rows.map((row, i) => i === index ? { ...row, ...patch } : row));
  }

  function submitOutcome(target: Outcome) {
    const isManual = target === 'partial' || target === 'exceeded';
    const problem = isManual ? validateActual(rows, step, alternate) : '';
    if (problem) {
      setError(problem);
      return;
    }
    if (!isManual && hasEnteredRows(rows) && !confirm(`保存为「${outcomes[target]}」将丢弃已填写的实际完成输入。确定继续？取消可返回并保留这些输入。`)) {
      return;
    }
    const actual: Actual[] = isManual ? rows.map(row => ({
      unit: step.unit,
      value: row.amount.trim() ? Number(row.amount) : null,
      note: row.note,
      side: alternate ? row.side || null : step.side,
      ...(alternate ? {
        plannedSetOrder: row.order,
        recordingScope: (row.side ? 'sides' : 'total') as RecordingScope,
      } : {}),
    })) : [];
    setError('');
    return send({ kind: 'record', occurrence: s.occurrence, outcome: target, actual, note });
  }

  function completeAsPlanned() {
    submitOutcome('completed');
  }

  function chooseOutcome(value: Outcome) {
    setError('');
    if (value === 'not_completed' && (outcome === 'partial' || outcome === 'exceeded') && hasEnteredRows(rows)) {
      if (!confirm('改为「未完成」后，保存结果将不写入已填写的实际完成输入。确定切换吗？取消可继续当前录入。')) return;
    }
    setOutcome(value);
    if ((value === 'partial' || value === 'exceeded') && !rows.length) {
      setRows([{ amount: '', side: '', note: '', order: step.sets[0]?.order ?? 1 }]);
    }
  }

  return <div className="runner stack">
    <header className="panel session-bar">
      <div className="session-title"><strong>{s.name}</strong><span className="muted">{s.date} · {label(statuses, s.status)}</span>{s.previous && <strong className="danger">前一天训练未完成</strong>}</div>
      <div className="session-progress"><span>已记录 {recordedCount} / {s.progress.length}</span><progress value={recordedCount} max={s.progress.length} aria-label="训练记录进度" /></div>
      <div className="row session-controls">
        {paused
          ? <button className="primary" onClick={() => change({ kind: 'resume' })}><Play />继续训练</button>
          : <button onClick={() => change({ kind: 'pause' })}><Pause />暂停训练</button>}
        <button className="danger" onClick={() => setAbort(!abort)}>中止训练</button>
      </div>
    </header>
    <p className="muted-small session-rule-note">按计划完成仅确认完成计划训练量；如有不适请暂停或中止。</p>
    {s.previous && <p className="muted">凌晨 02:00 后，早于当天的未结束训练会标记为前一天训练；继续执行仍按 {s.date} 记录。</p>}
    {paused && <section className="panel stack state-panel">
      <h3>训练已暂停</h3>
      <p className="muted">暂停于 {s.pausedAt ? new Date(s.pausedAt).toLocaleString() : '未记录'}。暂停不会保存未提交的输入，恢复后可继续当前训练步骤。</p>
    </section>}
    {abort && <section className="panel stack abort-panel">
      <h3>中止后不能恢复</h3>
      <label>中止原因 <select aria-label="中止原因" value={reason} onChange={e => setReason(e.target.value as Reason)}>
        <option value="">请选择中止原因</option>
        {Object.entries(reasons).map(([value, text]) => <option key={value} value={value}>{text}</option>)}
      </select></label>
      <textarea value={abortNote} onChange={e => setAbortNote(e.target.value)} placeholder="中止补充说明（可选，保留原文）" />
      <div className="row">
        <button onClick={() => { setAbort(false); setReason(''); setAbortNote(''); }}>取消</button>
        <button className="danger" disabled={!reason} onClick={() => {
          if (reason && confirm('确认中止训练？中止后不能恢复或撤回，未保存的输入将放弃。')) {
            send({ kind: 'abort', reason, note: abortNote });
          }
        }}>确认中止</button>
      </div>
    </section>}
    <div className="runner-grid">
      <section className="panel stack current-step">
        <Prescription step={step} />
        <p className="next-step">{next
          ? `下一步：${next.position + 1}. ${next.name}${next.round ? ` · 第 ${next.round} 轮` : ''}${next.side ? ` · ${label(sides, next.side)}` : ''}`
          : '已是最后一步'}</p>
        {s.result ? <>
          <div className="recorded-result"><Recorded result={s.result} /></div>
          {!paused && !abort && <div className="row">
            <button onClick={() => {
              const batch = s.result?.batchId;
              if (confirm(batch ? '撤回这一整批结果？对应实际完成组和备注会归档后清空。' : '撤回该结果和实际完成量？原内容会归档后清空。')) {
                send(batch ? { kind: 'retractBatch', batch } : { kind: 'retract', occurrence: s.occurrence });
              }
            }}>{s.result.batchId ? '整批撤回' : '撤回结果'}</button>
          </div>}
        </> : !paused && !abort && <>
          <div className="outcome-quick stack">
            <div className="row outcome-primary-row">
              <button type="button" className="primary outcome-complete-button" onClick={completeAsPlanned}><Check />按计划完成</button>
              <span className="muted-small">一键记录并停在当前步骤</span>
            </div>
            <div className="row outcome-secondary" role="group" aria-label="其他完成情况">
              {(['exceeded', 'partial', 'not_completed'] as Outcome[]).map(value => <button
                type="button"
                key={value}
                aria-pressed={outcome === value}
                className={outcome === value ? 'selected-outcome' : undefined}
                onClick={() => chooseOutcome(value)}
              >{outcomes[value]}</button>)}
            </div>
          </div>
          {outcome === 'not_completed' && <p className="muted">未完成不会生成实际完成量，可填写本次备注后保存结果。</p>}
          {outcome === 'not_completed' && hasEnteredRows(rows) && <p className="inspector-stale-note" role="status">
            仍保留 {rows.length} 行尚未保存的实际完成输入；保存「未完成」前会再次要求确认丢弃，也可切回「超额完成」或「部分完成」继续编辑。
          </p>}
          {manual && <>
            <h3>实际完成记录（每行一组或一侧）</h3>
            {alternate && <p className="muted">同一计划组只能选择总次数或分别记录左右，不会自动补齐另一侧；未记录的起始侧保持未知。</p>}
            {rows.map((row, index) => <div key={index} className="row actual-row">
              {alternate && <>
                <select aria-label="计划组序" value={row.order} onChange={e => update(index, { order: Number(e.target.value) })}>
                  {step.sets.map(dose => <option key={dose.order} value={dose.order}>计划第 {dose.order} 组</option>)}
                </select>
                <select aria-label="计数方式" value={row.side} onChange={e => update(index, { side: e.target.value as Row['side'] })}>
                  <option value="">总次数</option>
                  <option value="left">左侧</option>
                  <option value="right">右侧</option>
                </select>
              </>}
              <label>实际完成 {index + 1} <input size={6} inputMode="decimal" value={row.amount} onChange={e => update(index, { amount: e.target.value })} /> {label(units, step.unit)}</label>
              <input aria-label={`第 ${index + 1} 行说明`} placeholder={step.unit === 'free' && !alternate ? '本组说明（自由计数方式必填）' : '本组说明（可选）'} value={row.note} onChange={e => update(index, { note: e.target.value })} />
              <button onClick={() => setRows(rows.filter((_, i) => i !== index))}>移除</button>
            </div>)}
            <div><button onClick={() => setRows([...rows, {
              amount: '',
              side: '',
              note: '',
              order: alternate ? nextAlternatingOrder(step, rows) : step.sets[0]?.order ?? 1,
            }])}>添加实际完成记录</button></div>
          </>}
          <textarea aria-label="本次动作备注" value={note} onChange={e => setNote(e.target.value)} placeholder="本次动作备注（可选，保留原文）" />
          {error && <p role="alert">{error}</p>}
          {outcome !== 'completed' && <div className="record-actions"><button className="primary" disabled={manual && rows.length === 0} onClick={() => submitOutcome(outcome)}>
            <Check />保存结果（停在当前步骤）
          </button></div>}
        </>}
        {step.group && !paused && !abort && !s.proposed && <div>
          {!round && <button disabled={dirty} onClick={() => send({ kind: 'previewRound' })}>预览整轮确认</button>}
          {round && <section className="panel stack round-preview">
            <h3>整轮确认预览</h3>
            <p className="muted">只确认以下尚未记录的训练步骤；确认后如需修改须整批撤回。</p>
            {round.steps.map(item => <Prescription key={item.position} step={item} />)}
            <div className="row">
              <button className="primary" disabled={dirty} onClick={() => send({ kind: 'confirmRound', token: round.token })}>全部按计划完成</button>
              <button onClick={cancelRound}>取消</button>
            </div>
          </section>}
        </div>}
        {!paused && !abort && <div className="row position-nav">
          <select aria-label="选择训练步骤" value={step.position} onChange={e => change({ kind: 'navigate', position: Number(e.target.value) })}>
            {s.progress.map(item => <option key={item.position} value={item.position}>
              {item.position + 1}. {item.name} {item.round && `第${item.round}轮`} {item.side && label(sides, item.side)} · {item.outcome ? label(outcomes, item.outcome) : '未记录'}
            </option>)}
          </select>
          <button disabled={step.position === 0} onClick={() => change({ kind: 'navigate', position: step.position - 1 })}>上一步</button>
          <button disabled={step.position + 1 >= s.progress.length} onClick={() => change({ kind: 'navigate', position: step.position + 1 })}>下一步</button>
          {s.proposed
            ? <button className="primary" onClick={() => { if (confirm('确认结束？结束后不能撤回结果。')) send({ kind: 'finish' }); }}>结束训练 · {label(statuses, s.proposed)}</button>
            : <button onClick={() => change({ kind: 'next' })}>下一个未记录步骤</button>}
        </div>}
      </section>
      <aside className="panel runner-guidance"><Guidance detail={s.guidance} /></aside>
    </div>
  </div>;
}

export function Training({ token, plans, history, focus }: {
  token: string;
  plans: () => void;
  history?: (active: boolean) => ReactNode;
  focus: (value: boolean) => void;
}) {
  const [view, setView] = useState<View>();
  const [round, setRound] = useState<Round | null>(null);
  const [focused, setFocused] = useState(false);
  const [historyEpoch, setHistoryEpoch] = useState(0);
  const [pendingStart, setPendingStart] = useState<{ revision: string; token: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const focusRef = useRef(focus);
  const [stale, setStale] = useState(false);
  useEffect(() => { focusRef.current = focus; }, [focus]);

  async function send(action: Action) {
    setPendingStart(null);
    setError('');
    setBusy(true);
    try {
      const result = await call('training', { rootToken: token, action });
      setStale(false);
      if (result.kind === 'round') {
        setRound(result);
      } else {
        if (view?.kind === 'session' && result.kind !== 'session') {
          setFocused(false);
          setHistoryEpoch(epoch => epoch + 1);
        }
        setRound(null);
        setView(result);
      }
      return result;
    } catch (e) {
      if (typeof e === 'object' && e && 'code' in e && e.code === 'STALE_TARGET') setStale(true);
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  useDirty(busy);
  useEffect(() => {
    setView(undefined);
    setRound(null);
    setFocused(false);
    void send({ kind: 'home' });
  }, [token]);
  const active = view?.kind === 'session';
  useEffect(() => { focus(active && focused); }, [active, focused, focus]);
  useEffect(() => () => focusRef.current(false), []);

  function requestStart(revision: string, startToken: string) {
    if (hasEdits('history')) {
      setError('');
      setPendingStart({ revision, token: startToken });
      return;
    }
    void send({ kind: 'start', revision, token: startToken });
  }

  return <div className="stack">
    {error && <p role="alert">{error}</p>}
    {stale && <div><button disabled={busy} onClick={() => {
      if (!hasEdits('page') || confirm('重新读取将放弃本页未保存的训练输入。确定继续？')) void send({ kind: 'home' });
    }}>重新读取当前训练</button></div>}
    {active && <div className="row focus-toolbar">
      <button onClick={() => setFocused(value => !value)}>{focused ? '退出专注布局' : '进入专注布局'}</button>
    </div>}
    {pendingStart && <section className="panel stack start-guard" role="alertdialog" aria-labelledby="start-guard-title" aria-describedby="start-guard-desc">
      <h3 id="start-guard-title">有未提交的反馈或备注修改</h3>
      <p id="start-guard-desc">下方历史详情中有尚未提交的次日反馈或备注修正。开始训练后未保存的输入会丢失；系统不会代为提交反馈。请选择如何处理：</p>
      <div className="row start-guard-actions">
        <button type="button" autoFocus disabled={busy} onClick={() => {
          setPendingStart(null);
          void send({ kind: 'home' }).then(() => {
            window.requestAnimationFrame(() => document.querySelector('.history-detail')?.scrollIntoView({ block: 'start' }));
          });
        }}>返回处理（保留输入）</button>
        <button type="button" disabled={busy} onClick={() => setPendingStart(null)}>取消开练</button>
        <span className="spacer" />
        <button type="button" className="danger" disabled={busy} onClick={() => {
          const next = pendingStart;
          setPendingStart(null);
          void send({ kind: 'start', revision: next.revision, token: next.token });
        }}>放弃未保存输入并开始训练</button>
      </div>
    </section>}
    <fieldset disabled={busy} className="stack">
      {!view && (busy ? <p role="status">正在读取训练…</p> : <button onClick={() => void send({ kind: 'home' })}>重新读取</button>)}
      {view?.kind === 'home' && <Home plans={view.plans} openPlans={plans} preview={revision => void send({ kind: 'preview', revision })} />}
      {view?.kind === 'preview' && <Preview view={view}
        back={() => void send({ kind: 'home' })}
        retry={() => void send({ kind: 'preview', revision: view.revision })}
        start={() => requestStart(view.revision, view.token)} />}
      {view?.kind === 'session' && <Runner key={`${view.id}:${view.version}`} session={view} round={round}
        cancelRound={() => setRound(null)}
        send={(change, version = view.version) => send({ kind: 'update', id: view.id, version, change })} />}
      {view?.kind === 'ended' && <section className="panel stack ended-summary">
        <div className="row ended-heading">
          <h2>本场结果 · {label(statuses, view.status)}</h2>
          <span className="preview-badge">{label(statuses, view.status)}</span>
        </div>
        {view.status === 'aborted' && <p className="danger">本场训练已中止，不计为完成{view.abortReason ? `（原因：${label(reasons, view.abortReason)}）` : ''}。</p>}
        <p>{view.name} · 训练日期 {view.date}</p>
        <div className="ended-facts">
          <div className="ended-fact"><strong>{view.recordedCount} / {view.totalSteps}</strong><span className="muted-small">已记录 / 总步骤</span></div>
          <div className="ended-fact"><strong>{view.completedCount}</strong><span className="muted-small">按计划完成</span></div>
          <div className="ended-fact"><strong>{view.exceededCount}</strong><span className="muted-small">超额完成</span></div>
          <div className="ended-fact"><strong>{view.partialCount}</strong><span className="muted-small">部分完成</span></div>
          <div className="ended-fact"><strong>{view.notCompletedCount}</strong><span className="muted-small">未完成</span></div>
        </div>
        <p className="muted-small">未记录 {Math.max(0, view.totalSteps - view.recordedCount)} 个步骤（不补零）。开始：{view.startedAt ? new Date(view.startedAt).toLocaleString() : '未记录'} · 结束：{view.endedAt ? new Date(view.endedAt).toLocaleString() : '未记录'}</p>
        <p className="muted">训练结果已保存；可在下方历史中查看详情，并在次日填写反馈。</p>
        <div><button className="primary" onClick={() => void send({ kind: 'home' })}>返回训练首页</button></div>
      </section>}
    </fieldset>
    <fieldset disabled={busy} className="stack" aria-label="训练历史与反馈">
      <div key={historyEpoch} className="stack">{history?.(active)}</div>
    </fieldset>
  </div>;
}
