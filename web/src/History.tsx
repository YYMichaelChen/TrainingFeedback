import { useEffect, useState, type ReactNode } from 'react';
import { call, message, type ExerciseDetail } from './desktop';
import { useDirty } from './dirty';
import { Prescription, Recorded } from './Execution';
import { Guidance } from './Reader';
import { label, reasons, statuses, type Reason, type ResultRow, type Status, type Step } from './training';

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
    if(edit?.occurrence!==occurrence)return <button disabled={dirty} onClick={()=>setEdit({occurrence,expected,note:expected})}>修正备注</button>;
    return <div className="stack"><textarea aria-label="修正后的备注" value={edit.note} onChange={e=>setEdit({...edit,note:e.target.value})}/>
      <button onClick={()=>setEdit(undefined)}>取消修正</button><button disabled={edit.note===expected} onClick={()=>submit({kind:'correct',...edit})}>保留原文并提交修正</button></div>;
  }
  async function guide(occurrence:string){
    setBusy(true);setError('');
    try{setPicture({occurrence,detail:await history(token,{kind:'guidance',id:d.id,occurrence})});}
    catch(e){setError(message(e));}finally{setBusy(false);}
  }
  return <fieldset disabled={busy} className="stack">
    <div className="row"><button onClick={leave}>返回列表</button><strong>{d.date} · {d.name} · {label(statuses,d.status)}</strong></div>
    <p>{time(d.startedAt)} 至 {time(d.endedAt)}</p>
    {d.abortReason && <p>中止：{label(reasons,d.abortReason)} {d.abortNote}</p>}
    {error && <p role="alert">{error}</p>}
    {d.areas && !edit && <section className="panel stack"><h3>次日反馈 · 针对整场训练</h3>
      {d.areas.map(area=><label key={area}>{area} <select value={answers.has(area) ? answers.get(area) ?? 'unknown' : ''} onChange={e=>{
        const value=e.target.value; const updated=new Map(answers);
        if(!value)updated.delete(area);else updated.set(area,value==='unknown'?null:value as Value);
        setAnswers(updated);
      }}><option value="">请选择</option><option value="unknown">明确提交未知</option>
        {Object.entries(sensations).map(([v,t])=><option key={v} value={v}>{t}</option>)}</select></label>)}
      <textarea value={note} onChange={e=>setNote(e.target.value)} placeholder="整场训练备注（可选）"/>
      <div className="row"><button onClick={leave}>暂不填写</button><button className="primary" disabled={answers.size!==d.areas.length} onClick={()=>{
        if(confirm('反馈只能提交一次，确认提交？'))void submit({kind:'feedback',areas:Array.from(answers,([area,value])=>({area,value})),note:note||null});
      }}>提交反馈</button></div>
    </section>}
    {d.feedback && <section><h3>次日反馈 · {time(d.feedback.submittedAt)}</h3>
      {d.feedback.areas.map(a=><p key={a.area}>{a.area}：{a.value ? label(sensations,a.value) : '未知'}</p>)}
      <p>{d.feedback.overallNote}</p>{correction(null,d.feedback.overallNote??'')}
    </section>}
    {d.corrections.length>0 && <details><summary>备注修正记录</summary>{d.corrections.map((c,i)=><div className="panel" key={i}>
      <strong>{time(c.at)} · {c.occurrence ? d.rows.find(r=>r.id===c.occurrence)?.step.name : '整场反馈'}</strong><p>原文：{c.old}</p><p>修正：{c.note}</p>
    </div>)}</details>}
    {d.rows.map(r=><section className="panel stack" key={r.id}><Prescription step={r.step}/>
      {r.result ? <><Recorded result={r.result}/>{correction(r.id,r.result.note)}</> : <p>未记录</p>}
      {picture?.occurrence===r.id ? <Guidance detail={picture.detail}/> : <button onClick={()=>guide(r.id)}>查看训练时的指导</button>}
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
  return <fieldset disabled={busy} className="stack">
    <div className="row"><h2>{pending?'待反馈':'训练历史'}</h2><button onClick={()=>{setPending(!pending);setOffset(0);}}>{pending?'查看历史':'查看待反馈'}</button></div>
    {error && <p role="alert">{error}</p>}
    {page && !page.items.length && <p>{pending?'没有待填写的次日反馈。':'没有已结束的训练。'}</p>}
    {page?.items.map(row=><div className="row" key={row.id}>
      {!pending && exporter && <label><input type="checkbox" checked={ids.includes(row.id)} onChange={e=>setIds(e.target.checked?[...ids,row.id]:ids.filter(v=>v!==row.id))}/>导出</label>}
      <button onClick={()=>{setBusy(true);history(token,{kind:'detail',id:row.id}).then(setDetail).catch(e=>setError(message(e))).finally(()=>setBusy(false));}}>
        {row.trainingDate} · {row.planName} · {label(statuses,row.status)} · {pending?'填写反馈':'查看详情'}</button>
    </div>)}
    <div className="row">{offset>0&&<button onClick={()=>setOffset(offset-20)}>上一页</button>}{page?.more&&<button onClick={()=>setOffset(offset+20)}>下一页</button>}</div>
    {!pending&&ids.length>0&&exporter?.(ids)}
  </fieldset>;
}
