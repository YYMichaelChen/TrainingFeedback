import { useCallback, useEffect, useState } from 'react';
import { Copy, Download, FolderOpen } from 'lucide-react';
import { Button } from './Button';
import { message } from './desktop';
import { useDirty } from './dirty';
import { fileBytes } from './library';
import { listPlans, STATUS_LABELS, type PlanListItem } from './plans';
import { DiffList, OccurrenceList } from './PlanEditor';
import {
  SESSION_STATUS_LABELS,
  confirmPlanImport,
  downloadBytes,
  downloadText,
  exportEvidenceBundle,
  formatBytes,
  getPlanTemplate,
  openPlanFolder,
  previewEvidenceExport,
  previewPlanExport,
  previewPlanImport,
  savePlanFile,
  sha256Hex,
  type EvidencePreview,
  type PlanExportIntent,
  type PlanExportPreview,
  type PlanImportPreview,
  type PlanTemplate,
} from './exchange';
import corePlan from '../../deliverables/training-feedback-first-plan.json';
import legPlan from '../../deliverables/training-feedback-second-plan.json';
import './plans.css';

const MAX_IMPORT_BYTES = 4 * 1024 * 1024;

type PendingImport = {
  fileName: string;
  bytes: number[];
  sha256: string;
  preview: PlanImportPreview;
};

function IssueList({ title, issues }: { title: string; issues: PlanImportPreview['issues'] }) {
  if (!issues.length) return null;
  return <div className="stack">
    <strong>{title}</strong>
    <div className="issue-list">
      {issues.map((issue, index) => <div className="panel" data-severity={issue.severity} key={`${issue.code}-${issue.path}-${index}`}>
        <span className="badge" data-issue={issue.severity === 'error' || undefined}>{issue.severity === 'error' ? '问题' : '提示'}</span>
        <p>{issue.message}</p>
      </div>)}
    </div>
  </div>;
}

type PlanSave = {
  busy: boolean;
  save: (format: 'json' | 'md' | 'zip', preview: PlanExportPreview | null) => Promise<void>;
  result: { source: 'template' | 'plan'; path: string | null; error: string } | null;
  openFolder: (path: string) => Promise<void>;
};

function SaveResult({ actions, source }: { actions: PlanSave; source: 'template' | 'plan' }) {
  const { result, busy, openFolder } = actions;
  if (result?.source !== source) return null;
  const { path, error } = result;
  return <div className="row">
    {path ? <>
      <p className="grow" role="status">已保存到：{path}</p>
      <Button disabled={busy} onClick={() => openFolder(path)}><FolderOpen />打开所在文件夹</Button>
    </> : !error && <p role="status">已取消保存，未写入文件。</p>}
    {error && <p role="alert">{error}</p>}
  </div>;
}

function TemplateTools({ token, actions }: { token: string; actions: PlanSave }) {
  const [format, setFormat] = useState<'json' | 'md'>('json');
  const [template, setTemplate] = useState<PlanTemplate | null>(null);
  const [show, setShow] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const label = format === 'json' ? 'JSON' : 'Markdown';
  const field = format === 'json' ? 'jsonText' : 'markdownText';
  const disabled = actions.busy || loading;

  async function readTemplate(copy: boolean) {
    setLoading(true);
    setNotice('');
    setError('');
    try {
      const content = template ?? await getPlanTemplate(token);
      setTemplate(content);
      if (!copy) {
        setShow(true);
        return;
      }
      try {
        await navigator.clipboard.writeText(content[field]);
        setNotice(`已复制 ${label} 模板。`);
      } catch {
        setShow(true);
        setError('无法自动复制，请选中下方模板内容手动复制。');
      }
    } catch (reason) {
      setError(message(reason));
    } finally {
      setLoading(false);
    }
  }

  return <section className="stack" aria-label="空白计划模板">
    <div className="row">
      <select aria-label="计划模板格式" value={format} disabled={disabled} onChange={event => {
        setFormat(event.target.value === 'md' ? 'md' : 'json');
        setNotice('');
        setError('');
      }}>
        <option value="json">JSON（填写后导入）</option>
        <option value="md">Markdown（阅读用）</option>
      </select>
      <Button className="primary" disabled={disabled} onClick={() => {
        setNotice('');
        setError('');
        void actions.save(format, null);
      }}><Download />下载计划模板</Button>
      <button disabled={disabled} aria-expanded={show} onClick={() => show ? setShow(false) : void readTemplate(false)}>
        {show ? '收起预览' : `预览 ${label}`}
      </button>
      <Button disabled={disabled} onClick={() => readTemplate(true)}><Copy />复制 {label}</Button>
    </div>
    <p className="muted">空白模板只含一个示例动作。导入前请在 JSON 中填写动作引用和处方。Markdown 仅供阅读。</p>
    <SaveResult actions={actions} source="template" />
    {notice && <p role="status">{notice}</p>}
    {error && <p role="alert">{error}</p>}
    {show && template && <textarea aria-label={`${label} 模板预览`} readOnly rows={10}
      value={template[field]} onFocus={event => event.target.select()} />}
  </section>;
}

function PlanExportCard({ preview, actions, close }: {
  preview: PlanExportPreview;
  actions: PlanSave;
  close: () => void;
}) {
  const { busy, save } = actions;
  return <section className="panel stack" aria-label="计划导出预览">
    <div className="row">
      <h3>{preview.name}</h3>
      <span className="badge">{preview.intent === 'upgrade' ? '升级草稿文件' : '新建计划文件'}</span>
      <span className="muted">{STATUS_LABELS[preview.status]}</span>
    </div>
    <p className="muted">
      来源版本：{preview.sourceVersion ?? '未记录'}
      {preview.targetBaseNumber !== null ? ` · 目标基础编号 ${String(preview.targetBaseNumber).padStart(3, '0')}` : ''}
      {preview.planCode ? ` · 目标启用版 ${preview.planCode}` : ''}
    </p>
    <p>
      可用图片 {preview.imageCount} 张
      {preview.missingImages.length > 0 ? ` · 缺失 ${preview.missingImages.length} 张（已在文件中标记，不替代）` : ''}
      {' · '}{preview.originalFileName ? `随附导入原件 ${preview.originalFileName}` : '无随附原件'}
    </p>
    {preview.warnings.map((warning, index) => <p className="danger" key={index}>{warning}</p>)}
    <details>
      <summary>查看 ZIP 包内文件（{preview.files.length} 项）</summary>
      {preview.files.map(file => <p className="muted-small" key={file.path}>
        <code>{file.path}</code> · {formatBytes(file.bytes)} · SHA-256 <code>{file.sha256 || '见导出清单'}</code>
      </p>)}
    </details>
    <details>
      <summary>预览 Markdown 内容</summary>
      <pre style={{ whiteSpace: 'pre-wrap', maxHeight: '22rem', overflow: 'auto' }}>{preview.markdownText}</pre>
    </details>
    <div className="row">
      <button disabled={busy} onClick={() => save('json', preview)}>另存 JSON</button>
      <button disabled={busy} onClick={() => save('md', preview)}>另存 Markdown</button>
      <button className="primary" disabled={busy} onClick={() => save('zip', preview)}>另存可移植 ZIP 包（含原件与图片）</button>
      <button disabled={busy} onClick={close}>收起预览</button>
    </div>
    <SaveResult actions={actions} source="plan" />
  </section>;
}

export function PlanExchange({ token, reload }: { token: string; reload: () => void }) {
  const [open, setOpen] = useState(false);
  const [plans, setPlans] = useState<PlanListItem[]>([]);
  const [revisionId, setRevisionId] = useState('');
  const [intent, setIntent] = useState<PlanExportIntent>('new');
  const [pendingImport, setPendingImport] = useState<PendingImport | null>(null);
  const [exportPreview, setExportPreview] = useState<PlanExportPreview | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [result, setResult] = useState<PlanSave['result']>(null);
  useDirty(busy || Boolean(pendingImport) || Boolean(exportPreview));

  const refreshPlans = useCallback(async () => {
    const rows = await listPlans(token);
    setPlans(rows);
    setRevisionId(current => current || rows[0]?.revisionId || '');
  }, [token]);

  useEffect(() => {
    if (!open) return;
    let active = true;
    refreshPlans().catch(reason => { if (active) setError(message(reason)); });
    return () => { active = false; };
  }, [open, refreshPlans]);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError('');
    setNotice('');
    try { await action(); } catch (reason) { setError(message(reason)); } finally { setBusy(false); }
  }

  const actions: PlanSave = {
    busy,
    result,
    async save(format, preview) {
      setBusy(true);
      setResult(null);
      const source = preview ? 'plan' : 'template';
      try {
        const path = await savePlanFile(token, format, preview);
        setResult({ source, path, error: '' });
      } catch (reason) {
        setResult({ source, path: null, error: message(reason) });
      } finally {
        setBusy(false);
      }
    },
    async openFolder(path) {
      if (!result) return;
      setBusy(true);
      try {
        await openPlanFolder(path);
        setResult({ ...result, error: '' });
      } catch (reason) {
        setResult({ ...result, error: message(reason) });
      } finally {
        setBusy(false);
      }
    },
  };

  function discardImport() {
    if (pendingImport && !confirm('确定放弃这份尚未确认导入的计划文件？不会保存任何内容。')) return;
    setPendingImport(null);
  }

  function closeExport() {
    if (exportPreview && !confirm('确定收起当前导出预览？')) return;
    setExportPreview(null);
  }

  function chooseFile(file: File | undefined) {
    if (!file) return;
    if (pendingImport && !confirm('选择新文件将替换当前未确认的导入预览。确定继续？')) return;
    void run(async () => {
      setPendingImport(null);
      if (file.size > MAX_IMPORT_BYTES) {
        setError('文件过大，请选择不超过 4 MiB 的计划文件。');
        return;
      }
      const bytes = await fileBytes(file);
      const sha256 = await sha256Hex(new Uint8Array(bytes));
      const preview = await previewPlanImport(token, file.name, bytes);
      setPendingImport({ fileName: file.name, bytes, sha256, preview });
      setExportPreview(null);
    });
  }

  return <section className="panel stack" aria-label="计划文件交接">
    <TemplateTools token={token} actions={actions} />
    <div className="row">
      <div className="grow">
        <h3>计划文件导入与导出</h3>
        <p className="muted">支持 TrainingFeedback 计划 v1（UTF-8 JSON，最大 4 MiB）。导入只保存为新草稿，不会启用计划或生成训练记录。</p>
      </div>
      <button disabled={busy} onClick={() => {
        if (open && (pendingImport || exportPreview) && !confirm('关闭面板将放弃当前预览，确定关闭？')) return;
        setOpen(!open);
        setPendingImport(null);
        setExportPreview(null);
      }}>{open ? '收起交接面板' : '内置计划 / 导入 / 导出计划文件'}</button>
    </div>
    {error && <p role="alert">{error}</p>}
    {notice && <p role="status">{notice}</p>}
    {open && <>
      <div className="split">
        <div className="panel stack">
          <h3>内置计划</h3>
          <p className="muted">选择计划预览，确认后保存为草稿，不会自动启用。</p>
          {[corePlan, legPlan].map(template => <Button key={template.plan.name} disabled={busy}
            onClick={() => chooseFile(new File([JSON.stringify(template)], `${template.plan.name}.json`, { type: 'application/json' }))}>
            {template.plan.name}
          </Button>)}
          <h3>导入外部计划</h3>
          <p className="muted">读取一次原件并校验格式、重复键、嵌套和取值上限；确认前会展示完整差异和执行顺序。</p>
          <label className="field">
            <span>选择计划 JSON 文件</span>
            <input type="file" accept=".json,application/json" disabled={busy} onChange={event => {
              chooseFile(event.target.files?.[0]);
              event.target.value = '';
            }} />
          </label>
        </div>
        <div className="panel stack">
          <h3>导出已有计划</h3>
          <label className="field">
            <span>计划版本</span>
            <select value={revisionId} disabled={busy || !plans.length} onChange={event => { setExportPreview(null); setRevisionId(event.target.value); }}>
              {!plans.length && <option value="">暂无计划</option>}
              {plans.map(plan => <option key={plan.revisionId} value={plan.revisionId}>
                {plan.displayName || '未命名草稿'} · {plan.versionLabel || '待编号'} · {STATUS_LABELS[plan.status]}
              </option>)}
            </select>
          </label>
          <label className="field">
            <span>导出用途</span>
            <select value={intent} disabled={busy} onChange={event => { setExportPreview(null); setIntent(event.target.value as PlanExportIntent); }}>
              <option value="new">导出为新计划（不含目标编号，可导入为独立草稿）</option>
              <option value="upgrade">导出为升级提案（绑定当前已启用目标版本）</option>
            </select>
          </label>
          <button disabled={busy || !revisionId} onClick={() => run(async () => {
            const preview = await previewPlanExport(token, revisionId, intent);
            if (result?.source === 'plan') setResult(null);
            setExportPreview(preview);
            setPendingImport(null);
          })}>预览导出范围</button>
        </div>
      </div>

      {pendingImport && <section className="panel stack" aria-label="导入计划预览">
        <div className="row">
          <h3>{pendingImport.preview.name || '未命名计划'}</h3>
          <span className="badge">{pendingImport.preview.intent === 'upgrade' ? '升级草稿' : '新建草稿'}</span>
          <span className="muted">{pendingImport.fileName}</span>
        </div>
        {!pendingImport.preview.valid && <p className="danger">该文件存在阻断问题，修正后才能导入。</p>}
        <IssueList title="阻断问题" issues={pendingImport.preview.issues.filter(issue => issue.severity === 'error')} />
        <IssueList title="警告与提示" issues={[...pendingImport.preview.warnings, ...pendingImport.preview.issues.filter(issue => issue.severity === 'warning')]} />
        <strong>与当前启用版本差异（{pendingImport.preview.diff.length} 项）</strong>
        <DiffList diff={pendingImport.preview.diff} />
        <strong>展开后的训练位置（{pendingImport.preview.occurrences.length} 个）</strong>
        <OccurrenceList occurrences={pendingImport.preview.occurrences} />
        <div className="row">
          <button disabled={busy} onClick={discardImport}>取消导入</button>
          <button className="primary" disabled={busy || !pendingImport.preview.valid} onClick={() => {
            const item = pendingImport;
            if (!confirm(`确认将「${item.preview.name}」保存为${item.preview.intent === 'upgrade' ? '升级' : '新建'}草稿？导入后仍需在计划页预览并手动启用。`)) return;
            void run(async () => {
              await confirmPlanImport(token, item.fileName, item.bytes, item.sha256);
              setPendingImport(null);
              await refreshPlans();
              reload();
              setNotice('计划已作为草稿导入，原始文件已一并保留；尚未启用。');
            });
          }}>确认保存为草稿</button>
        </div>
      </section>}

      {exportPreview && <PlanExportCard preview={exportPreview} actions={actions} close={closeExport} />}
    </>}
  </section>;
}

export function Evidence({ token, ids }: { token: string; ids: string[] }) {
  const [preview, setPreview] = useState<EvidencePreview | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useDirty(busy);
  const key = ids.join(',');

  const load = useCallback(async () => {
    if (!ids.length) {
      setPreview(null);
      return;
    }
    setBusy(true);
    setError('');
    try { setPreview(await previewEvidenceExport(token, ids)); }
    catch (reason) { setError(message(reason)); }
    finally { setBusy(false); }
    // `key` captures the selected session IDs for this root token.
  }, [token, key]);

  useEffect(() => {
    let active = true;
    if (!ids.length) {
      setPreview(null);
      return;
    }
    setBusy(true);
    setError('');
    setPreview(null);
    previewEvidenceExport(token, ids)
      .then(result => { if (active) setPreview(result); })
      .catch(reason => { if (active) setError(message(reason)); })
      .finally(() => { if (active) setBusy(false); });
    return () => { active = false; };
  }, [token, key]);

  if (!ids.length) return null;

  async function confirmExport() {
    if (!preview) return;
    setBusy(true);
    setError('');
    try {
      const bytes = await exportEvidenceBundle(token, ids, preview.previewToken);
      downloadBytes(preview.bundleFileName, bytes, 'application/zip');
    } catch (reason) {
      setError(message(reason));
      await load();
    } finally {
      setBusy(false);
    }
  }

  return <section className="panel stack" aria-label="训练证据导出" style={{ marginTop: '1rem' }}>
    <div className="row">
      <h3>导出所选训练证据</h3>
      <span className="muted">已选择 {ids.length} 场已结束训练</span>
      <span className="spacer" style={{ flex: 1 }} />
      <button disabled={busy} onClick={() => void load()}>重新核对范围</button>
    </div>
    {error && <p role="alert">{error}</p>}
    {busy && !preview && <p role="status">正在汇总导出范围…</p>}
    {preview && <>
      <p>
        共 {preview.totalOccurrences} 个执行位置 · {preview.totalImages} 张去重图片（{formatBytes(preview.imageBytes)}）
        {preview.missingImages > 0 ? ` · ${preview.missingImages} 张图片缺失` : ''}
        {preview.attachmentCount > 0 ? ` · ${preview.attachmentCount} 份外部审核附件` : ''}
      </p>
      {preview.warnings.map((warning, index) => <p className="danger" key={index}>{warning}</p>)}
      <div className="stack">
        {preview.summaries.map(session => <div className="occurrence" key={session.sessionId}>
          <strong>{session.trainingDate} · {session.planName} · {SESSION_STATUS_LABELS[session.status]}</strong>
          <p className="muted-small">
            计划版本 {session.sourceVersion ?? '未记录'} · 已记录 {session.recordedCount}/{session.occurrenceCount} 个位置
            {' · '}{session.feedbackSubmitted ? '已提交次日反馈' : '未提交次日反馈'}
            {session.retractionCount > 0 ? ` · ${session.retractionCount} 次撤回` : ''}
            {session.correctionCount > 0 ? ` · ${session.correctionCount} 次备注修正` : ''}
            {` · ${session.reviewCount} 条外部审核 · ${session.imageCount} 张图片`}
            {session.missingImageCount > 0 ? `（缺 ${session.missingImageCount} 张）` : ''}
          </p>
          {session.unreviewedExercises.length > 0 && <p className="muted-small">开练时未审核：{session.unreviewedExercises.join('、')}</p>}
        </div>)}
      </div>
      <p className="muted">包含动作指导、处方、实际结果、备注原话、反馈、审核和管理事件、撤回记录及外部理由。分享前请核对接收方。</p>
      <details>
        <summary>查看 Markdown 导出内容</summary>
        <pre style={{ whiteSpace: 'pre-wrap', maxHeight: '24rem', overflow: 'auto' }}>{preview.markdownText}</pre>
      </details>
      <div className="row">
        <button disabled={busy} onClick={() => downloadText(preview.bundleFileName.replace(/\.zip$/, '.json'), preview.jsonText, 'application/json')}>下载 JSON</button>
        <button disabled={busy} onClick={() => downloadText(preview.bundleFileName.replace(/\.zip$/, '.md'), preview.markdownText, 'text/markdown')}>下载 Markdown</button>
        <button className="primary" disabled={busy} onClick={() => {
          if (confirm(`确认导出 ${preview.summaries.length} 场训练的证据包（含可用图片与审核附件）？`)) void confirmExport();
        }}>确认并下载可移植证据包 (.zip)</button>
      </div>
    </>}
  </section>;
}
