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

export function Maintenance({token}:{token:string|null}) {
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
        <p>保存当前目录的全部已提交数据、图片和原件。请在程序、工作树和数据目录之外选择空文件夹。恢复时打开完整副本，不覆盖原目录。</p></div>
      <div className="row maintenance-actions"><button className="primary" disabled={!token} onClick={()=>run('backup')}>备份当前数据目录</button></div>
    </section>
    <section className="panel stack maintenance-section">
      <div className="section-heading"><h2>手动检查更新</h2>
        <p>访问项目发布页，不会自动下载安装。请核对桌面版身份、支持的数据格式和签名，完成备份并退出后再安装。旧版安装包不能升级此客户端。</p></div>
      <div className="row maintenance-actions"><button onClick={()=>run('release')}>打开 GitHub 发布页</button></div>
    </section>
    <p className="maintenance-status" role="status">{busy?'正在处理，请勿退出…':notice}</p>
  </fieldset>;
}
