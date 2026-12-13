import { boundaries, label, outcomes, phases, sides, units, type ResultRow, type Step } from './training';

export function Prescription({ step: s }: {step:Step}) {
  const alt = typeof s.mode === 'object' && s.mode.alternating;
  return <article className="stack">
    <div><span className="muted">{label(phases,s.phase)} {s.group} {s.round && `第 ${s.round} 轮`}</span>
      <h2>{s.position+1}. {s.name} {s.side && label(sides,s.side)}</h2></div>
    {alt && <p>交替 · {alt.perSide ? '每侧' : '总量'} · 每组起始侧：{label(sides,alt.start)}</p>}
    <div>{s.sets.map(d => <p key={d.order}>第 {d.order} 组：{d.value ?? ''} {label(units,s.unit)} {d.note}
      {d.restAfterSeconds > 0 && ` · 组间休息 ${d.restAfterSeconds} 秒`}</p>)}</div>
    {s.note && <p>{s.note}</p>}
    {s.transition && <p>过渡：{s.transition}</p>}
    <p>{label(boundaries,s.boundary)}休息 {s.rest} 秒</p>
  </article>;
}

export function Recorded({ result }: {result:ResultRow}) {
  return <div><h3>{label(outcomes,result.outcome)} {result.batchId && ' · 整轮确认'}</h3>
    {result.actualSets.map(a => <p key={a.order}>
      {a.plannedSetOrder ? `计划第 ${a.plannedSetOrder} 组` : `第 ${a.order} 组`} {a.side && label(sides,a.side)}
      {a.recordingScope === 'total' && '总量'} {a.value ?? ''} {label(units,a.unit)} {a.note} · {a.provenance === 'prescription_confirmed' ? '处方确认' : '手动记录'}
    </p>)}
    <p>{result.note}</p>
  </div>;
}
