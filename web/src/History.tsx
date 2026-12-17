import { useEffect, useState, type ReactNode } from 'react';
import { call, message, type ExerciseDetail } from './desktop';
import { useDirty } from './dirty';
import { Prescription, Recorded } from './Execution';
import { Guidance } from './Reader';
import { label, reasons, statuses, type Reason, type ResultRow, type Status, type Step } from './training';
import './history.css';

const sensations = {significant_soreness:'明显酸痛',some_soreness:'轻微酸痛',no_obvious_sensation:'无明显感觉',discomfort_or_injury:'不适或受伤'};
type Value = keyof typeof sensations;
type Area = {area:string;value:Value|null};
type Summary = {id:string;planName:string;trainingDate:string;status:Status};
type Page = {items:Summary[];more:boolean};
type Detail = {
  id:string;version:number;name:string;date:string;status:Status;startedAt:string;endedAt:string;abortReason:Reason|null;abortNote:string|null;
  rows:{id:string;step:Step;result:ResultRow|null}[];areas:string[]|null;
  feedback:{overallNote:string|null;submittedAt:string;areas:Area[]}|null;
  corrections:{at:string;occurrence:string|null;old:string;note:string}[];
};
type Mutation = {kind:'correct';occurrence:string|null;expected:string;note:string} | {kind:'feedback';areas:Area[];note:string|null};
type Action = {kind:'list';offset:number;pending:boolean}|{kind:'detail';id:string}|{kind:'guidance';id:string;occurrence:string}|(Mutation & {id:string;version:number});
declare module './desktop' {
  interface Commands {history:{request:{rootToken:string;action:Action};response:Page|Detail|ExerciseDetail}}
}
function history<T extends Action>(rootToken:string,action:T) {
  return call('history',{rootToken,action}) as Promise<T extends {kind:'list'} ? Page : T extends {kind:'guidance'} ? ExerciseDetail : Detail>;
}
function time(at:string) {return new Date(at).toLocaleString();}

function SessionRecord({token,detail:d,close,reload}:{token:string;detail:Detail;close:()=>void;reload:(d:Detail)=>void}) {
  const [answers,setAnswers]=useState<Map<string,Value|null>>(new Map());
  const [note,setNote]=useState('');
  const [edit,setEdit]=useState<{occurrence:string|null;expected:string;note:string}>();
  const [picture,setPicture]=useState<{occurrence:string;detail:ExerciseDetail}>();
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState('');
  const dirty=!!(answers.size||note||edit);
  useDirty(dirty||busy);
  function leave(){if(!dirty||confirm('确定放弃未保存的内容？取消可继续填写。'))close();}
  async function submit(m:Mutation){
    setBusy(true);setError('');
    try {reload(await history(token,{...m,id:d.id,version:d.version}));}
    catch(e){setError(message(e));}finally{setBusy(false);}
  }
  function correction(occurrence:string|null,expected:string){
    if(edit?.occurrence!==occurrence)return <button className="history-inline-action" disabled={dirty} onClick={()=>setEdit({occurrence,expected,note:expected})}>修正备注</button>;
    return <div className="stack history-correction-editor"><textarea aria-label="修正后的备注" value={edit.note} onChange={e=>setEdit({...edit,note:e.target.value})}/>
      <div className="row"><button onClick={()=>setEdit(undefined)}>取消修正</button><button className="primary" disabled={edit.note===expected} onClick={()=>submit({kind:'correct',...edit})}>保留原文并提交修正</button></div></div>;
  }
  async function guide(occurrence:string){
    setBusy(true);setError('');
    try{setPicture({occurrence,detail:await history(token,{kind:'guidance',id:d.id,occurrence})});}
    catch(e){setError(message(e));}finally{setBusy(false);}
  }
  return <fieldset disabled={busy} className="stack history-detail">
    <div><button onClick={leave}>返回列表</button></div>
    <header className="panel stack history-detail-head">
      <div className="history-detail-heading">
        <div className="history-detail-names"><span className="history-date">{d.date}</span><h2>{d.name}</h2></div>
        <span className="history-status" data-status={d.status}>{label(statuses,d.status)}</span>
      </div>
      <p className="muted">{time(d.startedAt)} 至 {time(d.endedAt)}</p>
    </header>
    {d.abortReason && <p className="history-abort">中止：{label(reasons,d.abortReason)} {d.abortNote}</p>}
    {error && <p role="alert">{error}</p>}
    {d.areas && !edit && <section className="panel stack history-feedback-form" aria-labelledby="history-feedback-form-title">
      <div className="section-heading"><h3 id="history-feedback-form-title">次日反馈 · 针对整场训练</h3>
        <p>各部位默认未选择，请逐一确认；无法确定感受时可选择“明确提交未知”，全部选择后即可提交。</p></div>
      <div className="history-area-grid">{d.areas.map(area=><label className="history-area-field" key={area}>
        <span>{area}</span>
        <select data-unselected={!answers.has(area) || undefined} value={answers.has(area) ? answers.get(area) ?? 'unknown' : ''} onChange={e=>{
          const value=e.target.value; const updated=new Map(answers);
          if(!value)updated.delete(area);else updated.set(area,value==='unknown'?null:value as Value);
          setAnswers(updated);
        }}><option value="">请选择</option><option value="unknown">明确提交未知</option>
          {Object.entries(sensations).map(([v,t])=><option key={v} value={v}>{t}</option>)}</select></label>)}</div>
      <label className="history-note-field"><span>整场训练备注</span>
        <textarea value={note} onChange={e=>setNote(e.target.value)} placeholder="整场训练备注（可选）"/></label>
      <div className="row history-form-actions"><button onClick={leave}>暂不填写</button><button className="primary" disabled={answers.size!==d.areas.length} onClick={()=>{
        if(confirm('反馈只能提交一次，确认提交？'))void submit({kind:'feedback',areas:Array.from(answers,([area,value])=>({area,value})),note:note||null});
      }}>提交反馈</button></div>
    </section>}
    {d.feedback && <section className="panel stack history-feedback-summary">
      <h3>次日反馈 · {time(d.feedback.submittedAt)}</h3>
      <dl className="history-feedback-areas">{d.feedback.areas.map(a=><div className="history-feedback-area" key={a.area}>
        <dt>{a.area}</dt><dd data-unknown={!a.value || undefined}>{a.value ? label(sensations,a.value) : '未知'}</dd>
      </div>)}</dl>
      <p className="history-note">{d.feedback.overallNote}</p>{correction(null,d.feedback.overallNote??'')}
    </section>}
    {d.corrections.length>0 && <details className="history-corrections"><summary>备注修正记录</summary>
      <div className="stack history-correction-list">{d.corrections.map((c,i)=><div className="panel stack history-correction-item" key={i}>
        <strong>{time(c.at)} · {c.occurrence ? d.rows.find(r=>r.id===c.occurrence)?.step.name : '整场反馈'}</strong>
        <p className="history-note"><span className="muted">原文：</span>{c.old}</p>
        <p className="history-note"><span className="muted">修正：</span>{c.note}</p>
      </div>)}</div>
    </details>}
    {d.rows.map(r=><section className="panel stack history-exercise-card" key={r.id}><Prescription step={r.step}/>
      {r.result ? <><Recorded result={r.result}/>{correction(r.id,r.result.note)}</> : <p className="muted">未记录</p>}
      {picture?.occurrence===r.id ? <Guidance detail={picture.detail}/> : <button className="history-inline-action" onClick={()=>guide(r.id)}>查看训练时的指导</button>}
    </section>)}
  </fieldset>;
}

export function History({token,exporter}:{token:string;exporter?:(ids:string[])=>ReactNode}) {
  const [pending,setPending]=useState(true);
  const [page,setPage]=useState<Page>();
  const [offset,setOffset]=useState(0);
  const [detail,setDetail]=useState<Detail>();
  const [ids,setIds]=useState<string[]>([]);
  const [error,setError]=useState('');
  const [busy,setBusy]=useState(false);
  useEffect(()=>{
    if(detail)return;
    let active=true;setError('');setPage(undefined);
    history(token,{kind:'list',pending,offset}).then(result=>{if(active)setPage(result);}).catch(e=>{if(active)setError(message(e));});
    return ()=>{active=false;};
  },[token,detail,pending,offset]);
  if(detail)return <SessionRecord token={token} key={`${detail.id}:${detail.version}`} detail={detail} close={()=>{setOffset(0);setDetail(undefined);}} reload={setDetail}/>;
  return <fieldset disabled={busy} className="stack history">
    <div className="history-toolbar">
      <div className="section-heading"><h2>{pending?'待反馈':'训练历史'}</h2>
        <p>{pending?'训练结束后可在此填写次日反馈。':'查看已结束训练的详情；勾选导出后，可在列表下方核对并导出证据。'}</p></div>
      <div className="history-segments" role="group" aria-label="历史记录范围">
        <button aria-pressed={pending} onClick={()=>{if(!pending){setPending(true);setOffset(0);}}}>待反馈</button>
        <button aria-pressed={!pending} onClick={()=>{if(pending){setPending(false);setOffset(0);}}}>训练历史</button>
      </div>
    </div>
    {!pending && !!exporter && ids.length>0 && <p className="muted history-selection" role="status">已选择 {ids.length} 场训练，导出面板位于列表下方。</p>}
    {error && <p role="alert">{error}</p>}
    {page && !page.items.length && <p className="panel history-empty">{pending?'没有待填写的次日反馈。':'没有已结束的训练。'}</p>}
    {!!page?.items.length && <div className="history-list" role="list" aria-label={pending?'待反馈记录':'训练历史记录'}>
      {page.items.map(row=><article className="panel history-record" data-exportable={!pending && !!exporter || undefined} key={row.id} role="listitem">
        {!pending && exporter && <label className="history-export-check">
          <input type="checkbox" checked={ids.includes(row.id)} onChange={e=>setIds(e.target.checked?[...ids,row.id]:ids.filter(v=>v!==row.id))}/><span>导出</span>
        </label>}
        <span className="history-date">{row.trainingDate}</span>
        <strong className="history-record-plan">{row.planName}</strong>
        <span className="history-status" data-status={row.status}>{label(statuses,row.status)}</span>
        <button className={pending ? 'primary' : undefined} aria-label={`${row.trainingDate} · ${row.planName} · ${pending?'填写反馈':'查看详情'}`}
          onClick={()=>{setBusy(true);history(token,{kind:'detail',id:row.id}).then(setDetail).catch(e=>setError(message(e))).finally(()=>setBusy(false));}}>
          {pending?'填写反馈':'查看详情'}</button>
      </article>)}
    </div>}
    <div className="row history-pagination">{offset>0&&<button onClick={()=>setOffset(offset-20)}>上一页</button>}{page?.more&&<button onClick={()=>setOffset(offset+20)}>下一页</button>}</div>
    {!pending&&ids.length>0&&exporter&&<div className="history-export-region">{exporter(ids)}</div>}
  </fieldset>;
}
