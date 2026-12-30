import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { Activity, BookOpen, CalendarDays, Dumbbell, FolderOpen, Settings } from 'lucide-react';
import { call, getAppInfo, getRootState, message, selectRoot, type Preferences, type RootMode, type RootState } from './desktop';
import { Button } from './Button';
import { Maintenance } from './Maintenance';
import { isTauri } from '@tauri-apps/api/core';
import { currentMonitor, getCurrentWindow, type Monitor } from '@tauri-apps/api/window';
import { PhysicalPosition, PhysicalSize } from '@tauri-apps/api/dpi';
import { Library, RootToken } from './Reader';
import { EditScope, hasEdits, allowLeave } from './dirty';
import { Plans } from './PlanEditor';
import type { LibraryChoiceMode, LibrarySelection, LibraryTarget } from './plans';
import { Training } from './TrainingPage';
import { History } from './History';
import { PlanExchange, Evidence } from './ExchangePanel';
import { hasPendingCommands } from './desktop';
import './style.css';

const pages = { 训练: Dumbbell, 计划: CalendarDays, 动作库: BookOpen, 设置: Settings };
type Page = keyof typeof pages;
type WindowSize = Preferences['windowSize'];
type WindowSizeOption = { label: string; width: number; height: number };

const windowSizes: Record<WindowSize, WindowSizeOption> = {
  '4k': { label: '4K', width: 3840, height: 2160 },
  '1800p': { label: '1800P', width: 3200, height: 1800 },
  '1620p': { label: '1620P', width: 2880, height: 1620 },
  '2k': { label: '2K', width: 2560, height: 1440 },
  '1296p': { label: '1296P', width: 2304, height: 1296 },
  '1152p': { label: '1152P', width: 2048, height: 1152 },
  '1080p': { label: '1080P', width: 1920, height: 1080 },
  '900p': { label: '900P', width: 1600, height: 900 },
  '720p': { label: '720P', width: 1280, height: 720 },
};

const defaultPrefs: Preferences = { theme: 'system', scalePercent: null, windowSize: '2k' };

function windowBounds(target: WindowSizeOption, area: Monitor['workArea'], inner: PhysicalSize, outer: PhysicalSize) {
  // All measurements are physical pixels. Reserve the actual non-client frame at this DPI.
  const frameWidth = outer.width - inner.width;
  const frameHeight = outer.height - inner.height;
  const availableWidth = area.size.width - frameWidth;
  const availableHeight = area.size.height - frameHeight;
  const units = Math.floor(Math.min(target.width / 16, availableWidth / 16, availableHeight / 9));
  if (units < 1) return null;
  const width = units * 16, height = units * 9;
  const x = area.position.x + Math.floor((availableWidth - width) / 2);
  const y = area.position.y + Math.floor((availableHeight - height) / 2);
  return { width, height, x, y };
}

function useWindowSize(size: WindowSize | undefined) {
  const [error, setError] = useState('');
  useEffect(() => {
    if (!isTauri() || !size) return;
    const win = getCurrentWindow();
    const target = windowSizes[size];
    let disposed = false;
    let timer: number | undefined;
    let lastMonitor: Monitor | undefined;
    function reportError() {
      if (!disposed) setError('无法调整窗口大小，请在设置中重新选择窗口大小。');
    }
    async function fit() {
      if (disposed || await win.isMinimized()) return;
      const monitor = await currentMonitor();
      if (disposed) return;
      if (!monitor) return reportError();
      const { position, size } = monitor.workArea;
      const previous = lastMonitor?.workArea;
      // A normal drag within the same workspace must not snap the window back to center.
      if (previous && lastMonitor?.scaleFactor === monitor.scaleFactor &&
          previous.position.x === position.x && previous.position.y === position.y &&
          previous.size.width === size.width && previous.size.height === size.height) return;
      const [inner, outer] = await Promise.all([win.innerSize(), win.outerSize()]);
      if (disposed) return;
      const bounds = windowBounds(target, monitor.workArea, inner, outer);
      if (!bounds) return reportError();
      const { width, height, x, y } = bounds;
      if (inner.width !== width || inner.height !== height) await win.setSize(new PhysicalSize(width, height));
      if (disposed) return;
      await win.setPosition(new PhysicalPosition(x, y));
      lastMonitor = monitor;
      if (!disposed) setError('');
    }
    // Wait for Windows to finish moving the frame and applying its new DPI.
    function schedule() {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => void fit().catch(reportError), 150);
    }
    const listeners = [win.onScaleChanged(schedule), win.onMoved(schedule), win.onResized(schedule)];
    for (const listener of listeners) void listener.catch(reportError);
    void fit().catch(reportError);
    return () => {
      disposed = true;
      window.clearTimeout(timer);
      for (const listener of listeners) void listener.then(stop => stop(), () => undefined);
    };
  }, [size]);
  return error;
}

const pageDescriptions: Record<Page, string> = {
  训练: '专注当前动作，按实际完成情况记录。',
  计划: '编排动作与训练量，核对后再启用。',
  动作库: '查找动作，查看完整图文指导。',
  设置: '管理外观、数据目录与备份。',
};

function App() {
  const [plansVisited, setPlansVisited] = useState(false);
  const [page, setPage] = useState<Page>('训练');
  const main = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    main.current?.scrollTo(0, 0);
    window.scrollTo(0, 0);
  }, [page]);
  const [focused, focus] = useState(false);
  const [selection, select] = useState<LibrarySelection | null>(null);
  const [libraryTarget, setLibraryTarget] = useState<LibraryTarget>({ kind: 'new' });
  const [openDraft, setOpenDraft] = useState<{ key: string; label: string } | null>(null);
  const handleEditorDraftChange = useCallback((info: { key: string; label: string } | null) => {
    setOpenDraft(info);
    setLibraryTarget(prev => prev.kind !== 'new' && prev.draftKey !== info?.key ? { kind: 'new' } : prev);
  }, []);
  async function navigate(target: Page) {
    if (target === page) return;
    if (busy || hasPendingCommands()) {
      setNotice('操作处理中，请完成后再切页。');
      return;
    }
    if (!await allowLeave('切页', 'plan')) return;
    setNotice('');
    if (target === '计划') setPlansVisited(true);
    setPage(target);
  }
  const [root, setRoot] = useState<RootState>({ state: 'unselected' });
  const [version, setVersion] = useState('');
  const [versionFailed, setVersionFailed] = useState(false);
  const [busy, setBusy] = useState(true);
  const [notice, setNotice] = useState('');
  const [savedPrefs, setPrefs] = useState<Preferences | null>(null);
  const prefs = savedPrefs ?? defaultPrefs;
  const windowError = useWindowSize(savedPrefs?.windowSize);
  const token = root.state === 'ready' ? root.rootToken : null;
  useEffect(() => {
    Promise.allSettled([
      getAppInfo().then(info => { setVersion(info.appVersion); setVersionFailed(false); }, error => { setVersionFailed(true); throw error; }),
      getRootState().then(setRoot), call('get_preferences', {}).then(setPrefs, error => {
        setPrefs(defaultPrefs);
        throw error;
      }),
    ]).then(results => {
      setNotice(results.flatMap(r => r.status === 'rejected' ? [message(r.reason)] : []).filter((v,i,a) => a.indexOf(v) === i).join(' '));
      setBusy(false);
    });
  }, []);
  useEffect(() => {
    document.documentElement.dataset.theme = prefs.theme;
    document.documentElement.style.fontSize = `${prefs.scalePercent ?? 100}%`;
  }, [prefs]);

  async function update(action: () => Promise<void>) {
    setBusy(true);
    setNotice('');
    try { await action(); } catch (e) { setNotice(message(e)); } finally { setBusy(false); }
  }
  useEffect(() => {
    if (!isTauri()) return;
    const win = getCurrentWindow();
    const unlisten = win.onCloseRequested(async event => {
      event.preventDefault();
      if (hasPendingCommands()) {
        setNotice('正在处理操作，请等待操作完成后再退出。');
        return;
      }
      if (await allowLeave('退出') && !hasPendingCommands()) {
        void win.destroy().catch(e => setNotice(message(e)));
      }
    });
    unlisten.catch(e => setNotice(message(e)));
    return () => { void unlisten.then(stop => stop(), () => undefined); };
  }, []);
  function choose(mode: RootMode) {
    if (hasPendingCommands()) {
      setNotice('操作处理中，请完成后再切换目录。');
      return;
    }
    if (hasEdits()) {
      setNotice('还有未保存的输入。请返回计划页保存或放弃修改再切换目录。');
      return;
    }
    void update(async () => {
      const result = await selectRoot(mode, token);
      if (result.outcome === 'selected') {
        select(null);
        setOpenDraft(null);
        setLibraryTarget({ kind: 'new' });
        setPlansVisited(false);
        setRoot(result.root);
      }
    });
  }
  function save(next: Preferences) {
    void update(async () => {
      await call('save_preferences', next);
      setPrefs(next);
    });
  }
  const directory = <section className="panel stack directory-panel">
    <h2><FolderOpen />训练数据目录</h2>
    <p>{root.state === 'ready' ? root.displayName : busy ? '正在读取数据目录…' : '尚未选择训练数据目录。可打开已有目录，或新建一个独立空目录。'}</p>
    <p className="muted-small">「打开数据目录」选择本应用已经建好的目录；「在空目录新建」请选一个程序安装目录之外的空文件夹。无法确认归属或格式不受支持的目录会被拒绝，原文件保持不变。</p>
    <div className="row">
      <Button className="primary" disabled={busy} onClick={() => choose('open')}><FolderOpen />打开数据目录</Button>
      <button disabled={busy} onClick={() => choose('create')}>在空目录新建</button>
    </div>
  </section>;
  return <div className={`shell ${focused ? 'is-focused' : ''}`}>
    <aside className="app-sidebar" hidden={focused}>
      <div className="brand"><span className="brand-mark"><Activity /></span>训练反馈</div>
      <nav aria-label="主导航">{(Object.keys(pages) as Page[]).map(name => {
        const Icon = pages[name];
        return <Button key={name} aria-current={name === page ? 'page' : undefined} onClick={() => { if (name === '动作库') setLibraryTarget({ kind: 'new' }); navigate(name); }}><Icon />{name}</Button>;
      })}</nav>
    </aside>
    <RootToken.Provider value={token ?? ''}>
    <main key={token} ref={main} className="app-main stack">
      {!focused && <header className="page-header"><h1>{page}</h1><p className="page-description">{pageDescriptions[page]}</p></header>}
      {notice && <p role="alert">{notice}</p>}
      {windowError && <p role="alert">{windowError}</p>}
      {(!token || page === '设置') && directory}
      {token && page === '训练' && <Training token={token} plans={() => navigate('计划')} focus={focus}
        history={active => active ? null : <EditScope.Provider value="history"><History token={token} exporter={ids => <Evidence token={token} ids={ids} />} /></EditScope.Provider>} />}
      {token && (plansVisited || page === '计划') && <div hidden={page !== '计划'}>
        <EditScope.Provider value="plan">
          <Plans token={token} selection={selection} consume={() => { select(null); setLibraryTarget({ kind: 'new' }); }}
            openLibraryTarget={target => { setLibraryTarget(target); navigate('动作库'); }}
            onEditorDraftChange={handleEditorDraftChange}
            exchange={props => <PlanExchange token={token} {...props} />} />
        </EditScope.Provider>
      </div>}
      {token && page === '动作库' && <Library token={token} target={libraryTarget} currentDraftLabel={openDraft?.label ?? null}
        onCancelTarget={() => setLibraryTarget({ kind: 'new' })}
        choose={(card, mode: LibraryChoiceMode) => {
          select({ card, mode, target: mode === 'target' ? libraryTarget : { kind: 'new' } });
          setPlansVisited(true);
          setPage('计划');
        }} />}
      {page === '设置' && <section className="panel stack settings-section">
        <div className="section-heading"><h2>外观</h2><p>主题、窗口大小和缩放只影响界面显示，不改变训练数据。</p></div>
        <div className="settings-rows">
          <label className="setting-row"><span><strong>主题</strong><small>可跟随 Windows 外观，或选择固定配色</small></span><select disabled={busy} value={prefs.theme} onChange={e => save({ ...prefs, theme: e.target.value as Preferences['theme'] })}>
            <option value="system">跟随系统</option><option value="light">浅色 · 莫奈</option><option value="dark">深色 · Nebula</option><option value="keqing">深色 · 刻晴</option>
          </select></label>
          <label className="setting-row"><span><strong>窗口大小</strong><small>窗口固定为 16:9。屏幕扣除任务栏后放不下所选档位时，会自动等比缩小到放得下的大小，不改变已保存档位。</small></span><select disabled={busy} value={prefs.windowSize} onChange={e => save({ ...prefs, windowSize: e.target.value as Preferences['windowSize'] })}>
            {(Object.entries(windowSizes) as [WindowSize, WindowSizeOption][]).map(([value, size]) =>
              <option key={value} value={value}>{size.label} · {size.width} × {size.height}</option>)}
          </select></label>
          <label className="setting-row"><span><strong>界面缩放</strong><small>「跟随系统」按 Windows 显示设置缩放界面；选择百分比（例如 110%）会直接放大或缩小文字和按钮，不额外叠加系统缩放。</small></span><select disabled={busy} value={prefs.scalePercent ?? ''} onChange={e => save({ ...prefs, scalePercent: Number(e.target.value) || null })}>
            <option value="">跟随系统</option>{Array.from({ length: 13 }, (_, i) => 80 + 10*i).map(n => <option key={n} value={n}>{n}%</option>)}
          </select></label>
        </div>
      </section>}
      {page === '设置' && <Maintenance token={token} version={version} versionFailed={versionFailed} onRetryVersion={() => {
        setVersionFailed(false);
        void getAppInfo().then(info => { setVersion(info.appVersion); setVersionFailed(false); }, () => setVersionFailed(true));
      }} />}
    </main>
    </RootToken.Provider>
  </div>;
}

createRoot(document.getElementById('root')!).render(<App />);
