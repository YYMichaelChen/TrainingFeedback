import { boundaries, label, outcomes, phases, sides, units, type ResultRow, type Step } from './training';

export function Prescription({ step: s }: {step:Step}) {
  const alt = typeof s.mode === 'object' && s.mode.alternating;
  return <article className="stack prescription">
    <div className="prescription-heading"><span className="phase-label">{label(phases,s.phase)} {s.group} {s.round && `第 ${s.round} 轮`}</span>
      <h2><span className="position-number">{s.position+1}</span>{s.name} {s.side && <span className="side-badge">{label(sides,s.side)}</span>}</h2></div>
    {alt && <p className="mode-hint">交替 · {alt.perSide ? '每侧' : '总量'} · 每组起始侧：{label(sides,alt.start)}</p>}
    <div className="dose-list">{s.sets.map(d => <div className="dose-row" key={d.order}>
      <span className="dose-order">第 {d.order} 组</span>
      <strong className="dose-value">{d.value ?? ''} <small>{label(units,s.unit)}</small></strong>
      {d.note && <span className="dose-note">{d.note}</span>}
      {d.restAfterSeconds > 0 && <span className="dose-rest">组间休息 {d.restAfterSeconds} 秒</span>}
    </div>)}</div>
    {s.note && <p className="prescription-note">{s.note}</p>}
    {s.transition && <p className="prescription-note">过渡：{s.transition}</p>}
    {s.rest > 0 && <p className="rest-summary">{label(boundaries,s.boundary)}休息 <strong>{s.rest} 秒</strong></p>}
  </article>;
}

export function Recorded({ result }: {result:ResultRow}) {
  return <div className="recorded"><h3>{label(outcomes,result.outcome)} {result.batchId && ' · 整轮确认'}</h3>
    {result.actualSets.map(a => <p key={a.order}>
      {a.plannedSetOrder ? `计划第 ${a.plannedSetOrder} 组` : `第 ${a.order} 组`} {a.side && label(sides,a.side)}
      {a.recordingScope === 'total' && '总量'} {a.value ?? ''} {label(units,a.unit)} {a.note} · {a.provenance === 'prescription_confirmed' ? '按计划确认' : '手动记录'}
    </p>)}
    <p>{result.note}</p>
  </div>;
}
