import { createContext, useContext, useEffect, useState } from 'react';
import { call, getExercise, listExercises, message, resolveImage, type Commands, type ExerciseCard, type ExerciseDetail, type ExerciseSearch, type ImageRef, type PositionKey } from './desktop';
import { Manage } from './Manage';
import { Zoom } from './Zoom';
import { hasEdits } from './dirty';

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

export function Guidance({ detail: d }: { detail: ExerciseDetail }) {
  const [text, showText] = useState(true);
  return <div className="stack">
    <div className="readTabs row">
      <button aria-pressed={text} onClick={() => showText(true)}>动作指导</button>
      <button aria-pressed={!text} onClick={() => showText(false)}>查看原图</button>
    </div>
    <article className={`reader split ${text ? 'showText' : 'showImage'}`}>
      <Zoom caption={d.caption} key={d.exerciseRef}><Picture image={d.original} alt={d.caption} /></Zoom>
      <section className="stack">
        <h2>{d.name}</h2><p>{d.purpose}</p>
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
      <label><input type="checkbox" checked={!!filters.enabled} onChange={e => filter({ enabled: e.target.checked || null })} />仅已启用</label>
      <label><input type="checkbox" checked={!!filters.removed} onChange={e => filter({ removed: e.target.checked })} />查看已移除</label>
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
  const [filters, update] = useState<ExerciseSearch>({ rootToken: token, query: '', area: null, cursor: null, limit: 16, removed: false });
  const [selected, select] = useState('');
  const [creating, create] = useState(false);
  const [detail, setDetail] = useState<ExerciseDetail>();
  const [revision, reload] = useState(0);
  const [error, setError] = useState('');
  useEffect(() => {
    if (!selected) return;
    let active = true;
    getExercise(token, selected).then(d => { if (active) setDetail(d); })
      .catch(e => { if (active) setError(message(e)); });
    return () => { active = false; };
  }, [token, selected, revision]);
  function refresh(ref = selected) {
    setError(''); setDetail(undefined); create(false); select(ref); reload(r => r + 1);
  }
  if (!selected && !creating) return <div className="stack">
    <div><button className="primary" onClick={() => create(true)}>新建自定义动作</button></div>
    <Browse token={token} filters={filters} update={update} select={refresh} />
  </div>;
  return <div className="stack">
    <div><button onClick={() => { if (!hasEdits('page') || confirm('放弃未保存的动作输入并返回？')) refresh(''); }}>返回动作库</button></div>
    {error && <p role="alert">{error}</p>}
    {detail && <Guidance detail={detail} />}
    {(creating || detail) && <Manage token={token} detail={detail ?? null} refresh={refresh} choose={choose} />}
  </div>;
}
