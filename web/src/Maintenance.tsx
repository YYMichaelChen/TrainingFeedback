import { useState } from 'react';
import { call, message } from './desktop';
import { hasEdits, useDirty } from './dirty';
import './history.css';

declare module './desktop' {
  interface Commands {
    backup_root: {request:{rootToken:string};response:boolean};
    open_releases: {request:Record<string,never>;response:null};
  }
}

export function Maintenance({token,version,versionFailed,onRetryVersion}:{token:string|null;version:string;versionFailed:boolean;onRetryVersion:()=>void}) {
  const [busy,setBusy]=useState(false);
  const [notice,setNotice]=useState('');
  useDirty(busy);
  async function run(action:'backup'|'release') {
    if (hasEdits()) {setNotice('请先处理未保存的修改。');return;}
    setNotice('');setBusy(true);
    try {
      if (action==='release') await call('open_releases',{});
      else if(token && await call('backup_root',{rootToken:token})) setNotice('备份已完成。需要恢复时，打开该副本即可。');
    } catch(e) {setNotice(message(e));} finally {setBusy(false);}
  }
  return <fieldset className="stack maintenance" disabled={busy}>
    <section className="panel stack maintenance-section">
      <div className="section-heading"><h2>备份与恢复</h2>
        <p>保存当前训练数据目录中的全部已提交数据、图片和原件。备份目标请选择程序安装目录和当前训练数据目录之外的空文件夹（例如其他磁盘下新建的空文件夹）。恢复时打开完整副本，不覆盖原目录。</p></div>
      <div className="row maintenance-actions"><button className="primary" disabled={!token} onClick={()=>run('backup')}>备份当前数据目录</button></div>
    </section>
    <section className="panel stack maintenance-section" aria-label="关于与更新">
      <div className="section-heading"><h2>关于与更新</h2></div>
      <div className="setting-row">
        <span><strong>应用版本</strong><small>当前运行的桌面程序版本</small></span>
        <div className="row version-status">
          {version ? <strong className="version-value">{version}</strong>
            : versionFailed ? <><span className="danger">版本读取失败</span><button onClick={onRetryVersion}>重试</button></>
            : <span className="muted">正在读取…</span>}
        </div>
      </div>
      {versionFailed && <p role="alert">未能读取应用版本号。请重试或重新打开应用；这不改变已保存的数据。</p>}
      <div className="stack update-block">
        <h3>手动检查更新</h3>
        <p className="muted">仅打开 GitHub 发布页，不会自动下载或安装更新。</p>
        <details className="update-notes">
          <summary>安装前注意事项（备份、签名与兼容性）</summary>
          <p className="muted">下载后请核对桌面版身份、支持的数据格式和签名，先完成备份并退出本应用再安装。旧版安装包不能升级此客户端。</p>
        </details>
        <div className="row maintenance-actions"><button onClick={()=>run('release')}>打开 GitHub 发布页</button></div>
      </div>
    </section>
    <p className="maintenance-status" role="status">{busy?'正在处理，请勿退出…':notice}</p>
  </fieldset>;
}
