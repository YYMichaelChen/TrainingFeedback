import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { call, getExercise, listExercises, message, resolveImage, type Commands, type ExerciseCard, type ExerciseDetail, type ExerciseSearch, type ImageRef, type PositionKey } from './desktop';
import { CustomActions, ImportExercise } from './Manage';
import { Zoom } from './Zoom';

export const RootToken = createContext('');

export function Picture({ image, alt, thumbnail = false }: { image: ImageRef; alt: string; thumbnail?: boolean }) {
  const token = useContext(RootToken);
  const [source, setSource] = useState<string>();
  const [reason, setReason] = useState('');
  useEffect(() => {
    let disposed = false;
    let release: (() => void) | undefined;
    setSource(undefined);
    setReason('');
    resolveImage(image, token, thumbnail).then(result => {
      if ('url' in result) {
        if (disposed) return result.release();
        release = result.release;
        setSource(result.url);
      } else if (!disposed) setReason(result.reason);
    });
    return () => { disposed = true; release?.(); };
  }, [image, token, thumbnail]);
  return reason || !source ? <span role="status">{reason || '正在读取图片…'}</span> :
    <img src={source} alt={alt} onError={() => setReason('图片损坏，请参考文字指导。')} />;
}

export function Guidance({ detail: d, showName = true }: { detail: ExerciseDetail; showName?: boolean }) {
  const [text, showText] = useState(true);
  return <div className="stack">
    <div className="readTabs row">
      <button aria-pressed={text} onClick={() => showText(true)}>动作指导</button>
      <button aria-pressed={!text} onClick={() => showText(false)}>查看原图</button>
    </div>
    <article className={`reader split ${text ? 'showText' : 'showImage'}`}>
      <Zoom caption={d.caption} key={d.exerciseRef}><Picture image={d.original} alt={d.caption} /></Zoom>
      <section className="stack">
        {showName && <h2>{d.name}</h2>}
        <p>{d.purpose}</p>
        <h3>起始姿势</h3><p>{d.startingPosition}</p>
        <ol>{d.steps.map(s => <li key={s.order}>{s.text}</li>)}</ol>
        <p>呼吸：{d.breathing}</p><p>计数：{d.counting}</p>
        <p>节奏：{d.tempoOrPacing}</p><p>预期感受：{d.intendedSensations.join('；')}</p>
        <p>常见错误：{d.commonCompensations.join('；')}</p>
        <p className="danger">停止条件：{d.stopCriteria.join('；')}</p>
        <details><summary>进退阶与注意事项</summary>
          <p>降低难度：{d.regressions.join('；')}</p><p>增加难度：{d.progressions.join('；')}</p>
          <p>器械：{d.equipment.join('、') || '未注明'}</p><p>{d.applicability}</p><p>{d.cautions}</p>
        </details>
      </section>
    </article>
  </div>;
}

type Facets = Commands['list_exercise_facets']['response'];
function Browse({ token, select, filters, update }: {
  token: string; select: (ref: string) => void; filters: ExerciseSearch; update: (value: ExerciseSearch) => void;
}) {
  const [facets, setFacets] = useState<Facets>();
  const [cards, setCards] = useState<ExerciseCard[]>([]);
  const [cursor, setCursor] = useState<string | null>(null);
  const [next, setNext] = useState<string | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(true);
  useEffect(() => {
    let active = true;
    call('list_exercise_facets', { rootToken: token }).then(f => { if (active) setFacets(f); })
      .catch(e => { if (active) setError(message(e)); });
    return () => { active = false; };
  }, [token]);
  useEffect(() => {
    let active = true;
    setBusy(true);
    setNext(null);
    setError('');
    const timer = window.setTimeout(() => {
      listExercises({ ...filters, cursor }).then(page => {
        if (!active) return;
        setCards(old => cursor ? old.concat(page.items) : page.items);
        setNext(page.nextCursor);
      }).catch(e => { if (active) setError(message(e)); }).finally(() => { if (active) setBusy(false); });
    }, cursor ? 0 : 150);
    return () => { active = false; clearTimeout(timer); };
  }, [filters, cursor]);
  function filter(patch: Partial<ExerciseSearch>) {
    setCursor(null);
    setCards([]);
    update({ ...filters, ...patch });
  }
  return <>
    <div className="row">
      <input type="search" aria-label="搜索动作" placeholder="名称或别名" value={filters.query} onChange={e => filter({ query: e.target.value })} />
      <select aria-label="主要部位" value={filters.area ?? ''} onChange={e => filter({ area: e.target.value || null })}>
        <option value="">全部部位</option>{facets?.areas.map(a => <option key={a.name}>{a.name}</option>)}
      </select>
      <select aria-label="体位" value={filters.position ?? ''} onChange={e => filter({ position: e.target.value as PositionKey || null })}>
        <option value="">全部体位</option>{facets?.positions.map(p => <option key={p.key} value={p.key}>{p.label}</option>)}
      </select>
      <select aria-label="动作族" value={filters.familyKey ?? ''} onChange={e => filter({ familyKey: e.target.value || null })}>
        <option value="">全部动作族</option>{facets?.families.map(f => <option key={f.key} value={f.key}>{f.name}</option>)}
      </select>
      <select aria-label="动作来源" value={filters.origin ?? ''} onChange={e => filter({ origin: e.target.value as 'bundled'|'custom' || null })}>
        <option value="">全部来源</option><option value="bundled">内置</option><option value="custom">自定义</option>
      </select>
    </div>
    {error && <p role="alert">{error}</p>}
    {!cards.length && !busy && !error && <p>未找到匹配动作，请调整搜索条件。</p>}
    <div className="cards">{cards.map(card => <button className="card" key={card.exerciseRef} onClick={() => select(card.exerciseRef)}>
      <Picture image={card.thumbnail} alt={card.name} thumbnail />
      <strong>{card.name}</strong><span className="muted">{card.primaryAreas.join('、')} · {card.position}</span>
    </button>)}</div>
    {busy && <p role="status">正在加载动作…</p>}
    {next && <button onClick={() => setCursor(next)}>加载更多动作</button>}
  </>;
}

export function Library({ token, choose }: { token: string; choose: (card: ExerciseCard) => void }) {
  const [filters, update] = useState<ExerciseSearch>({ rootToken: token, query: '', area: null, cursor: null, limit: 16 });
  const [selected, select] = useState('');
  const [detail, setDetail] = useState<ExerciseDetail>();
  const summary = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    const header = summary.current;
    const container = header?.parentElement;
    if (!header || !container) return;
    const observer = new ResizeObserver(() => {
      container.style.setProperty('--summary-height', `${header.offsetHeight}px`);
    });
    observer.observe(header);
    return () => observer.disconnect();
  }, [detail]);
  const [error, setError] = useState('');
  useEffect(() => {
    if (!selected) return;
    let active = true;
    getExercise(token, selected).then(d => { if (active) setDetail(d); })
      .catch(e => { if (active) setError(message(e)); });
    return () => { active = false; };
  }, [token, selected]);

  function open(ref: string) {
    setError('');
    setDetail(undefined);
    select(ref);
    document.querySelector('main')?.scrollTo(0, 0);
    window.scrollTo(0, 0);
  }

  if (!selected) return <div className="stack">
    <ImportExercise token={token} imported={open} />
    <Browse token={token} filters={filters} update={update} select={open} />
  </div>;
  return <div className="stack libraryDetail">
    <div><button onClick={() => open('')}>返回动作库</button></div>
    {error && <p role="alert">{error}</p>}
    {!detail && !error && <p role="status">正在读取动作指导…</p>}
    {detail && <>
      <header ref={summary} className="panel row exerciseSummary">
        <div>
          <div className="row">
            <h2>{detail.name}</h2>
            <span className="muted">{detail.origin === 'bundled' ? '内置' : '自定义'} · {detail.category === 'main' ? '主动作' : '辅助动作'}</span>
          </div>
          <p className="muted">{detail.position} · 主要部位：{detail.primaryAreas.join('、')}
            {detail.secondaryAreas.length > 0 && ` · 次要部位：${detail.secondaryAreas.join('、')}`}</p>
          {detail.unavailableReason && <p role="alert">{detail.unavailableReason}</p>}
        </div>
        <button className="primary" disabled={!detail.eligible} onClick={() => choose(detail)}>用于计划</button>
      </header>
      {detail.origin === 'custom' && <CustomActions token={token} detail={detail} done={open} />}
      <Guidance detail={detail} showName={false} />
    </>}
  </div>;
}
