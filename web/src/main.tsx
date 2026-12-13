import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import {
  getAppInfo, getRootState, selectRoot,
  type AppInfo, type CommandError, type RootMode, type RootState,
} from './desktop';
import './style.css';

type Startup = { state: 'loading' } | { state: 'ready'; info: AppInfo }
  | { state: 'failed'; error: CommandError };

function App() {
  const [startup, setStartup] = useState<Startup>({ state: 'loading' });
  const [root, setRoot] = useState<RootState>({ state: 'unselected' });
  const [busy, setBusy] = useState(true);
  const [notice, setNotice] = useState('');

  function report(error: CommandError) {
    setNotice(error.message);
  }

  useEffect(() => {
    getAppInfo().then(info => {
      setStartup({ state: 'ready', info });
      return getRootState().then(setRoot, report);
    }, (error: CommandError) => setStartup({ state: 'failed', error }))
      .finally(() => setBusy(false));
  }, []);

  async function choose(mode: RootMode) {
    setBusy(true);
    setNotice('');
    try {
      const result = await selectRoot(mode, root.state === 'ready' ? root.rootToken : null);
      if (result.outcome === 'selected') setRoot(result.root);
    } catch (error) {
      const failure = error as CommandError;
      report(failure);
      if (failure.code === 'STALE_TARGET') await getRootState().then(setRoot, report);
    } finally {
      setBusy(false);
    }
  }

  return (
    <main>
      <header>TRAINING FEEDBACK</header>
      <h1>训练反馈</h1>
      <div role="status">
        {startup.state === 'loading' && '正在读取应用信息…'}
        {startup.state === 'failed' && startup.error.message}
        {startup.state === 'ready' && (
          <>
            <p>桌面开发版 · {startup.info.appVersion}</p>
            <p>{root.state === 'ready' ? `当前数据目录：${root.displayName}` :
              busy ? '正在读取数据目录…' : '尚未选择数据目录'}</p>
            {notice && <p>{notice}</p>}
          </>
        )}
      </div>
      {startup.state === 'ready' && (
        <div className="actions">
          <button disabled={busy} onClick={() => choose('open')}>打开数据目录</button>
          <button disabled={busy} onClick={() => choose('create')}>在空目录新建</button>
        </div>
      )}
    </main>
  );
}

createRoot(document.getElementById('root')!).render(<App />);
