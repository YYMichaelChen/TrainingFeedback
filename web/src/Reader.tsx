import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { call, getExercise, listExercises, message, resolveImage, type Commands, type ExerciseCard, type ExerciseDetail, type GuidanceDetail, type ExerciseSearch, type ImageRef, type PositionKey } from './desktop';
import { AlertTriangle, ArrowLeft, Search, SlidersHorizontal } from 'lucide-react';
import { CustomActions, ImportExercise } from './Manage';
import type { LibraryChoiceMode, LibraryTarget } from './plans';
import { Zoom } from './Zoom';
import './reader.css';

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

export function Guidance({ detail: d, showName = true }: { detail: GuidanceDetail; showName?: boolean }) {
  const [text, showText] = useState(true);
  return <div className="guidance stack">
    <div className="readTabs" role="group" aria-label="指导视图切换">
      <button type="button" aria-pressed={text} onClick={() => showText(true)}>动作指导</button>
      <button type="button" aria-pressed={!text} onClick={() => showText(false)}>查看原图</button>
    </div>
    <article className={`reader ${text ? 'showText' : 'showImage'}`}>
      <div className="guidance-media">
        <Zoom caption={d.caption} key={d.exerciseRef}><Picture image={d.original} alt={d.caption} /></Zoom>
      </div>
      <section className="guidance-body stack">
        {showName && <h2>{d.name}</h2>}
        <p className="guidance-purpose">{d.purpose}</p>
        <h3>起始姿势</h3>
        <p>{d.startingPosition}</p>
        <div className="guidance-stop">
          <h3><AlertTriangle />停止条件</h3>
          <p>{d.stopCriteria.join('；')}</p>
        </div>
        <h3>动作步骤</h3>
        <ol>{d.steps.map(s => <li key={s.order}>{s.text}</li>)}</ol>
        <dl className="guidance-facts">
          <div><dt>呼吸</dt><dd>{d.breathing}</dd></div>
          <div><dt>计数</dt><dd>{d.counting}</dd></div>
          <div><dt>节奏</dt><dd>{d.tempoOrPacing}</dd></div>
          <div><dt>预期感受</dt><dd>{d.intendedSensations.join('；')}</dd></div>
          <div><dt>常见错误</dt><dd>{d.commonCompensations.join('；')}</dd></div>
        </dl>
        <details className="guidance-extra">
          <summary>进退阶与注意事项</summary>
          <div className="stack">
            <p>降低难度：{d.regressions.join('；')}</p><p>增加难度：{d.progressions.join('；')}</p>
            <p>器械：{d.equipment.join('、') || '未注明'}</p><p>{d.applicability}</p><p>{d.cautions}</p>
          </div>
        </details>
      </section>
    </article>
  </div>;
}

type Facets = Commands['list_exercise_facets']['response'];
function Browse({ token, hidden, select, imported, filters, update }: {
  token: string; hidden: boolean; select: (ref: string) => void; imported: (ref: string) => void;
  filters: ExerciseSearch; update: (value: ExerciseSearch) => void;
}) {
  const origin = useRef<{ card: HTMLButtonElement; top: number } | null>(null);
  useLayoutEffect(() => {
    if (hidden || !origin.current) return;
    const { card, top } = origin.current;
    origin.current = null;
    // Anchor to the card even if a window resize changed the grid's column count.
    const main = card.closest('main');
    const scroller = main && main.scrollHeight > main.clientHeight ? main : window;
    card.focus({ preventScroll: true });
    scroller.scrollBy(0, card.getBoundingClientRect().top - top);
  }, [hidden]);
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
  function resetFilters() {
    origin.current = null;
    setCursor(null);
    setCards([]);
    update({ rootToken: token, query: '', area: null, position: null, familyKey: null, origin: null, cursor: null, limit: filters.limit || 16 });
  }
  const canReset = Boolean(filters.query || filters.area || filters.position || filters.familyKey || filters.origin || cursor);
  return <section className="library-browse stack" aria-label="浏览动作库" hidden={hidden}>
    <div className="library-tools">
      <div className="library-search">
        <Search aria-hidden="true" />
        <input type="search" aria-label="搜索动作" placeholder="搜索动作名称或别名…" value={filters.query} onChange={e => filter({ query: e.target.value })} />
      </div>
      <ImportExercise token={token} imported={imported} />
    </div>
    <div className="library-toolbar" role="group" aria-label="筛选动作">
      <span className="library-toolbar-title"><SlidersHorizontal />筛选</span>
      <label className="library-filter"><span>主要部位</span>
        <select aria-label="主要部位" value={filters.area ?? ''} onChange={e => filter({ area: e.target.value || null })}>
          <option value="">全部部位</option>{facets?.areas.map(a => <option key={a.name}>{a.name}</option>)}
        </select>
      </label>
      <label className="library-filter"><span>体位</span>
        <select aria-label="体位" value={filters.position ?? ''} onChange={e => filter({ position: e.target.value as PositionKey || null })}>
          <option value="">全部体位</option>{facets?.positions.map(p => <option key={p.key} value={p.key}>{p.label}</option>)}
        </select>
      </label>
      <label className="library-filter"><span>动作系列</span>
        <select aria-label="动作系列" value={filters.familyKey ?? ''} onChange={e => filter({ familyKey: e.target.value || null })}>
          <option value="">全部动作系列</option>{facets?.families.map(f => <option key={f.key} value={f.key}>{f.name}</option>)}
        </select>
      </label>
      <label className="library-filter"><span>动作来源</span>
        <select aria-label="动作来源" value={filters.origin ?? ''} onChange={e => filter({ origin: e.target.value as 'bundled'|'custom' || null })}>
          <option value="">全部来源</option><option value="bundled">内置</option><option value="custom">自定义</option>
        </select>
      </label>
      <button type="button" className="library-reset" disabled={!canReset} title="清空搜索词与全部筛选并回到第一批动作" onClick={resetFilters}>重置搜索与筛选</button>
    </div>
    {error && <p role="alert">{error}</p>}
    {!cards.length && !busy && !error && <p className="library-empty">未找到匹配动作，请调整搜索条件。</p>}
    <div className="library-grid">{cards.map(card => <button className="library-card" key={card.exerciseRef} onClick={event => {
      const button = event.currentTarget;
      origin.current = { card: button, top: button.getBoundingClientRect().top };
      select(card.exerciseRef);
    }}>
      <span className="library-thumb"><Picture image={card.thumbnail} alt={card.name} thumbnail /></span>
      <strong>{card.name}</strong><span className="muted">{card.primaryAreas.join('、')} · {card.position}</span>
    </button>)}</div>
    {busy && <p className="library-status" role="status">正在加载动作…</p>}
    {next && <div className="library-more"><button onClick={() => setCursor(next)}>加载更多动作</button></div>}
  </section>;
}

function targetButtonText(target: LibraryTarget): string {
  switch (target.kind) {
    case 'replace-action': return '替换到指定动作位置';
    case 'replace-member': return '替换到指定成员';
    case 'group-add': return '加入该动作组';
    case 'append': return '追加到当前草稿末尾';
    default: return '用于计划';
  }
}

export function Library({ token, target, currentDraftLabel, onCancelTarget, choose }: {
  token: string;
  target: LibraryTarget;
  currentDraftLabel: string | null;
  onCancelTarget: () => void;
  choose: (card: ExerciseCard, mode: LibraryChoiceMode) => void;
}) {
  const [filters, update] = useState<ExerciseSearch>({ rootToken: token, query: '', area: null, cursor: null, limit: 16 });
  const [revision, setRevision] = useState(0);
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
    if (ref) {
      document.querySelector('main')?.scrollTo(0, 0);
      window.scrollTo(0, 0);
    }
  }

  function libraryChanged(ref: string) {
    // A mutation invalidates both the loaded cards and their pagination cursor.
    setRevision(value => value + 1);
    open(ref);
  }

  const detailView = selected && <div className="stack libraryDetail">
    <div><button className="library-back" autoFocus onClick={() => open('')}><ArrowLeft />返回动作库</button></div>
    {error && <p role="alert">{error}</p>}
    {!detail && !error && <p role="status">正在读取动作指导…</p>}
    {detail && <>
      <header ref={summary} className="panel exerciseSummary">
        <div className="exerciseSummary-info">
          <div className="row exerciseSummary-title">
            <h2>{detail.name}</h2>
            <span className="muted">{detail.origin === 'bundled' ? '内置' : '自定义'} · {detail.category === 'main' ? '主动作' : '辅助动作'}</span>
          </div>
          <p className="muted">{detail.position} · 主要部位：{detail.primaryAreas.join('、')}
            {detail.secondaryAreas.length > 0 && ` · 次要部位：${detail.secondaryAreas.join('、')}`}</p>
          {detail.unavailableReason && <p role="alert">{detail.unavailableReason}</p>}
        </div>
        <div className="stack library-plan-actions">
          {target.kind !== 'new' ? <>
            <button className="primary exerciseSummary-action" disabled={!detail.eligible} onClick={() => choose(detail, 'target')}>{targetButtonText(target)}</button>
            <small className="muted-small">目标：{target.label}（不自动保存或启用）</small>
          </> : <>
            <button className="primary exerciseSummary-action" disabled={!detail.eligible} onClick={() => choose(detail, 'new-plan')}>新建计划并加入</button>
            <button className="exerciseSummary-action" disabled={!detail.eligible || !currentDraftLabel} onClick={() => choose(detail, 'append-draft')}>加入当前草稿</button>
            <small className="muted-small">{currentDraftLabel ? `当前草稿：${currentDraftLabel}` : '当前未打开草稿，可新建计划并加入'}</small>
          </>}
          <small className="muted-small">只改草稿，不自动保存或启用。</small>
        </div>
      </header>
      {detail.origin === 'custom' && <CustomActions token={token} detail={detail} done={libraryChanged} />}
      <Guidance detail={detail} showName={false} />
    </>}
  </div>;
  return <>
    {target.kind !== 'new' && <div className="panel library-target-banner" role="status">
      <div className="row">
        <strong>当前选动作目标：{target.label}</strong>
        <span className="spacer" />
        <button type="button" onClick={onCancelTarget}>取消此目标</button>
      </div>
      <p className="muted-small">只会写入草稿指定位置并返回计划页，不会自动保存或启用计划。</p>
    </div>}
    <Browse key={revision} token={token} hidden={!!selected} filters={filters} update={update}
      select={open} imported={libraryChanged} />
    {detailView}
  </>;
}
