import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { getAppInfo, type AppInfo, type CommandError } from './desktop';
import './style.css';

type Startup = { state: 'loading' } | { state: 'ready'; info: AppInfo }
  | { state: 'failed'; error: CommandError };

function App() {
  const [startup, setStartup] = useState<Startup>({ state: 'loading' });
  useEffect(() => {
    getAppInfo().then(
      info => setStartup({ state: 'ready', info }),
      (error: CommandError) => setStartup({ state: 'failed', error }),
    );
  }, []);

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
            <p>{startup.info.platform === 'windows' ? 'Windows' : '其他平台'} · 未打开训练数据</p>
          </>
        )}
      </div>
    </main>
  );
}

createRoot(document.getElementById('root')!).render(<App />);
