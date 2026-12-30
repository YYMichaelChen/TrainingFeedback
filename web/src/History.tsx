import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { call, message, type GuidanceDetail } from './desktop';
import { EditScope, useDirty } from './dirty';
import { Prescription, Recorded } from './Execution';
import { Guidance } from './Reader';
import { label, reasons, statuses, type Reason, type ResultRow, type Status, type Step } from './training';
import './history.css';

const sensations = {significant_soreness:'明显酸痛',some_soreness:'轻微酸痛',no_obvious_sensation:'无明显感觉',discomfort_or_injury:'不适或受伤'};
type Value = keyof typeof sensations;
type Area = {area:string;value:Value|null};
type Summary = {id:string;planName:string;trainingDate:string;status:Status;startedAt:string|null;endedAt:string|null};
type Page = {items:Summary[];more:boolean};
type Detail = {
  id:string;version:number;name:string;date:string;status:Status;startedAt:string;endedAt:string|null;abortReason:Reason|null;abortNote:string|null;
  rows:{id:string;step:Step;result:ResultRow|null}[];areas:string[]|null;
  feedback:{overallNote:string|null;submittedAt:string;areas:Area[]}|null;
  corrections:{at:string;occurrence:string|null;old:string;note:string}[];
};
type Mutation = {kind:'correct';occurrence:string|null;expected:string;note:string} | {kind:'feedback';areas:Area[];note:string|null};
type Action = {kind:'list';offset:number;pending:boolean}|{kind:'detail';id:string}|{kind:'guidance';id:string;occurrence:string}|(Mutation & {id:string;version:number});
declare module './desktop' {
  interface Commands {history:{request:{rootToken:string;action:Action};response:Page|Detail|GuidanceDetail}}
}
function history<T extends Action>(rootToken:string,action:T) {
  return call('history',{rootToken,action}) as Promise<T extends {kind:'list'} ? Page : T extends {kind:'guidance'} ? GuidanceDetail : Detail>;
}
function time(at:string) {return new Date(at).toLocaleString();}
function durationText(startedAt:string|null,endedAt:string|null) {
  if(!startedAt||!endedAt)return '未记录';
  const start=new Date(startedAt).getTime();
  const end=new Date(endedAt).getTime();
  if(!Number.isFinite(start)||!Number.isFinite(end)||end<start)return '未记录';
  const minutes=Math.round((end-start)/60000);
  if(minutes<1)return '不足 1 分钟';
  const hours=Math.floor(minutes/60);
  const rest=minutes%60;
  return hours>0?`${hours} 小时${rest?` ${rest} 分`:''}`:`${rest} 分钟`;
}

function SessionRecord({token,detail:d,close,reload,listError}:{token:string;detail:Detail;close:()=>void;reload:(d:Detail)=>void;listError?:string}) {
  const [answers,setAnswers]=useState<Map<string,Value|null>>(new Map());
  const [note,setNote]=useState('');
  const [edit,setEdit]=useState<{occurrence:string|null;expected:string;note:string}>();
  const [picture,setPicture]=useState<{occurrence:string;detail:GuidanceDetail}>();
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
    if(edit && edit.occurrence===occurrence && edit.expected===expected){
      return <div className="stack history-correction-editor"><textarea aria-label="修正后的备注" value={edit.note} onChange={e=>setEdit({...edit,note:e.target.value})}/>
        <div className="row"><button onClick={()=>setEdit(undefined)}>取消修正</button><button className="primary" disabled={edit.note===expected} onClick={()=>void submit({kind:'correct',...edit})}>保留原文并提交修正</button></div></div>;
    }
    return <details className="note-correction-menu">
      <summary>备注操作</summary>
      <button className="history-inline-action" disabled={dirty||edit!==undefined} onClick={()=>setEdit({occurrence,expected,note:expected})}>修正备注</button>
    </details>;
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
      <p className="muted">{time(d.startedAt)} 至 {d.endedAt ? time(d.endedAt) : '未记录'}</p>
      <p className="muted">总用时（含暂停）：{durationText(d.startedAt,d.endedAt)}</p>
    </header>
    {d.abortReason && <p className="history-abort">中止：{label(reasons,d.abortReason)} {d.abortNote}</p>}
    {(error || listError) && <p role="alert">{error || listError}</p>}
    {d.areas && !edit && <section className="panel stack history-feedback-form" aria-labelledby="history-feedback-form-title">
      <div className="section-heading"><h3 id="history-feedback-form-title">次日反馈 · 针对整场训练</h3>
        <p>各部位默认未选择，请逐一选择；无法确定感受时主动选择“暂无法判断”（与“暂不填写”不同，后者本次不提交），全部选择后即可提交。</p></div>
      <div className="history-area-grid">{d.areas.map(area=><label className="history-area-field" key={area}>
        <span>{area}</span>
        <select data-unselected={!answers.has(area) || undefined} value={answers.has(area) ? answers.get(area) ?? 'unknown' : ''} onChange={e=>{
          const value=e.target.value; const updated=new Map(answers);
          if(!value)updated.delete(area);else updated.set(area,value==='unknown'?null:value as Value);
          setAnswers(updated);
        }}><option value="">请选择</option><option value="unknown">暂无法判断</option>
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
        <dt>{a.area}</dt><dd data-unknown={!a.value || undefined}>{a.value ? label(sensations,a.value) : '暂无法判断'}</dd>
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
      {picture?.occurrence===r.id ? <Guidance detail={picture.detail}/> : <button className="history-inline-action" onClick={()=>void guide(r.id)}>查看训练时的指导</button>}
    </section>)}
  </fieldset>;
}

export function History({token,exporter}:{token:string;exporter?:(ids:string[])=>ReactNode}) {
  const [pending,setPending]=useState(true);
  const [page,setPage]=useState<Page>();
  const [offset,setOffset]=useState(0);
  const [detail,setDetail]=useState<Detail>();
  const [selecting,setSelecting]=useState(false);
  const [ids,setIds]=useState<string[]>([]);
  const [error,setError]=useState('');
  const [busy,setBusy]=useState(false);
  const [listLoading,setListLoading]=useState(false);
  const [listEpoch,setListEpoch]=useState(0);
  const rootRef=useRef<HTMLFieldSetElement>(null);
  const returnRef=useRef<{id:string;index:number;top:number}|null>(null);
  const restoreRef=useRef<{id:string;index:number;top:number|null}|null>(null);
  const latestRequest=useRef<symbol>(Symbol());
  const skipQueryRef=useRef('');
  const actionInFlightRef=useRef(false);
  const inDetail=detail!==undefined;
  const listControlsDisabled=busy||listLoading;

  useEffect(()=>{
    setPending(true);setOffset(0);setIds([]);setSelecting(false);setPage(undefined);
    returnRef.current=null;restoreRef.current=null;setError('');
  },[token]);

  useEffect(()=>{
    if(inDetail)return;
    const queryKey=`${token}|${pending}|${offset}`;
    if(skipQueryRef.current===queryKey){skipQueryRef.current='';return;}
    let cancelled=false;
    const seq=Symbol();
    latestRequest.current=seq;
    const restore=restoreRef.current;
    setListLoading(true);
    setPage(undefined);
    setError('');
    void (async()=>{
      try{
        let targetOffset=offset;
        let result=await history(token,{kind:'list',pending,offset:targetOffset});
        if(restore){
          while(!result.items.length&&targetOffset>0){
            targetOffset=Math.max(0,targetOffset-20);
            result=await history(token,{kind:'list',pending,offset:targetOffset});
          }
        }
        if(cancelled||latestRequest.current!==seq)return;
        if(targetOffset!==offset){
          skipQueryRef.current=`${token}|${pending}|${targetOffset}`;
          setOffset(targetOffset);
        }
        setPage(result);
      }catch(e){
        if(cancelled||latestRequest.current!==seq)return;
        setPage(undefined);
        setError(message(e));
      }finally{
        if(!cancelled&&latestRequest.current===seq)setListLoading(false);
      }
    })();
    return ()=>{cancelled=true;};
  },[token,pending,offset,listEpoch,inDetail]);

  useLayoutEffect(()=>{
    if(detail||!page||!restoreRef.current)return;
    const {id,index,top}=restoreRef.current;
    const container=rootRef.current;
    if(!container)return;
    const cards=Array.from(container.querySelectorAll<HTMLElement>('.history-record'));
    const byId=id?container.querySelector<HTMLButtonElement>(`[data-session-id="${CSS.escape(id)}"] .history-open-detail`):null;
    const fallbackCard=cards.length?cards[Math.min(Math.max(index,0),cards.length-1)]:undefined;
    const target=byId
      || fallbackCard?.querySelector<HTMLButtonElement>('.history-open-detail')
      || container.querySelector<HTMLButtonElement>('.history-compact-empty button, .history-pagination button, button');
    if(!target)return;
    restoreRef.current=null;
    target.focus({preventScroll:true});
    if(top===null)return;
    const card=target.closest<HTMLElement>('.history-record');
    if(!card)return;
    const delta=card.getBoundingClientRect().top-top;
    if(Math.abs(delta)<2)return;
    const main=card.closest<HTMLElement>('main.app-main')??card.closest('main');
    if(main&&main.scrollHeight>main.clientHeight)main.scrollBy(0,delta);else window.scrollBy(0,delta);
  },[page,detail]);

  function switchScope(nextPending:boolean){
    if(pending===nextPending||listControlsDisabled)return;
    skipQueryRef.current='';
    setPending(nextPending);setOffset(0);setIds([]);setSelecting(false);setPage(undefined);
    setListLoading(true);setError('');
    returnRef.current=null;restoreRef.current=null;
  }

  function changePage(nextOffset:number){
    if(listControlsDisabled||nextOffset===offset)return;
    setPage(undefined);setListLoading(true);setError('');
    setOffset(Math.max(0,nextOffset));
  }

  function openDetail(id:string,index:number,button:HTMLButtonElement){
    if(actionInFlightRef.current||listControlsDisabled)return;
    actionInFlightRef.current=true;
    const card=button.closest<HTMLElement>('.history-record');
    returnRef.current={id,index,top:card?card.getBoundingClientRect().top:button.getBoundingClientRect().top};
    setBusy(true);setError('');
    void history(token,{kind:'detail',id})
      .then(d=>{setDetail(d);})
      .catch(e=>{returnRef.current=null;setError(message(e));})
      .finally(()=>{setBusy(false);actionInFlightRef.current=false;});
  }

  function closeDetail(){
    if(actionInFlightRef.current)return;
    actionInFlightRef.current=true;
    try{
      const anchor=returnRef.current;
      returnRef.current=null;
      restoreRef.current=anchor?{...anchor}:null;
      setError('');
      setPage(undefined);
      setListLoading(true);
      setDetail(undefined);
    }finally{
      actionInFlightRef.current=false;
    }
  }

  function exitSelection(){
    setSelecting(false);setIds([]);setError('');
  }

  function toggleSelect(id:string,checked:boolean){
    setError('');
    if(!checked){setIds(ids.filter(v=>v!==id));return;}
    if(ids.includes(id))return;
    if(ids.length>=50){setError('一次最多选择 50 场训练，请先减少勾选。');return;}
    setIds([...ids,id]);
  }

  function selectPage(){
    if(!page)return;
    const next=Array.from(new Set([...ids,...page.items.map(item=>item.id)]));
    if(next.length>50){setError('一次最多选择 50 场训练，请分批导出。');return;}
    setError('');setIds(next);
  }

  if(detail)return <SessionRecord token={token} key={`${detail.id}:${detail.version}`} detail={detail} listError={error} close={closeDetail} reload={d=>{setError('');setDetail(d);}}/>;

  const compactEmpty=pending&&!!page&&!page.items.length;
  const showExportMode=selecting&&!pending&&!!exporter;

  return <fieldset ref={rootRef} disabled={listControlsDisabled} className="stack history">
    {compactEmpty ? <div className="panel row history-compact-empty">
      <span className="muted">没有待填写的次日反馈。</span>
      <span className="spacer" />
      <button onClick={()=>switchScope(false)}>查看训练历史</button>
      <button onClick={()=>setListEpoch(value=>value+1)} aria-label="刷新待反馈" disabled={listControlsDisabled}>刷新</button>
    </div> : <>
    <div className="history-toolbar">
      <div className="section-heading"><h2>{pending?'待反馈':'训练历史'}{pending && !!page?.items.length && ` · ${page.items.length}${page.more ? '+' : ''} 场（本页起）`}</h2>
        <p>{pending?'训练结束后可在此填写次日反馈。':showExportMode?'勾选要导出的训练记录后，在下方核对导出范围。':'查看已结束训练的详情与总用时；需要导出时点击「导出记录」。'}</p></div>
      <div className="history-toolbar-actions row">
        <div className="history-segments" role="group" aria-label="历史记录范围">
          <button aria-pressed={pending} onClick={()=>switchScope(true)}>待反馈</button>
          <button aria-pressed={!pending} onClick={()=>switchScope(false)}>训练历史</button>
        </div>
        {!pending&&exporter&&!selecting&&<button onClick={()=>{setIds([]);setError('');setSelecting(true);}} disabled={listControlsDisabled}>导出记录</button>}
      </div>
    </div>
    {showExportMode && <div className="panel export-select-bar" role="region" aria-label="导出记录范围选择">
      <div className="row">
        <strong>已选择 {ids.length} 场</strong>
        <span className="muted-small">导出范围：仅下方已勾选的记录（一次最多 50 场）</span>
        <span className="spacer" />
        <button disabled={!page?.items.length} onClick={selectPage}>勾选本页</button>
        <button disabled={!ids.length} onClick={()=>{setIds([]);setError('');}}>清空勾选</button>
        <button onClick={exitSelection}>取消选择</button>
      </div>
    </div>}
    </>}
    {error && <div className="panel stack history-list-error"><p role="alert">{error}</p><div><button onClick={()=>setListEpoch(value=>value+1)} disabled={listControlsDisabled}>重新读取列表</button></div></div>}
    {page && !page.items.length && !pending && <p className="panel history-empty">没有已结束的训练。</p>}
    {listLoading && <p className="muted" role="status">正在读取列表…</p>}
    {!!page?.items.length && <div className="history-list" role="list" aria-label={pending?'待反馈记录':'训练历史记录'}>
      {page.items.map((row,index)=><article className="panel history-record" data-exportable={showExportMode || undefined} data-session-id={row.id} key={row.id} role="listitem">
        {showExportMode && <label className="history-export-check">
          <input type="checkbox" checked={ids.includes(row.id)} onChange={e=>toggleSelect(row.id,e.target.checked)}/><span>选择</span>
        </label>}
        <div className="history-record-times">
          <span className="history-date">{row.trainingDate}</span>
          <span className="history-duration muted">总用时（含暂停）：{durationText(row.startedAt,row.endedAt)}</span>
        </div>
        <strong className="history-record-plan">{row.planName}</strong>
        <span className="history-status" data-status={row.status}>{label(statuses,row.status)}</span>
        <button className={`history-open-detail${pending ? ' primary' : ''}`} aria-label={`${row.trainingDate} · ${row.planName} · ${pending?'填写反馈':'查看详情'}`}
          onClick={e=>openDetail(row.id,index,e.currentTarget)}>
          {pending?'填写反馈':'查看详情'}</button>
      </article>)}
    </div>}
    <div className="row history-pagination">{offset>0&&<button disabled={listControlsDisabled} onClick={()=>changePage(offset-20)}>上一页</button>}{page?.more&&<button disabled={listControlsDisabled} onClick={()=>changePage(offset+20)}>下一页</button>}</div>
    {showExportMode&&ids.length>0&&exporter&&<div className="history-export-region"><EditScope.Provider value="export">{exporter(ids)}</EditScope.Provider></div>}
  </fieldset>;
}
