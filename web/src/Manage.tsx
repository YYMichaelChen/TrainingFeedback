import { useState } from 'react';
import { ChevronDown, Copy, Download, Upload } from 'lucide-react';
import { call, message, type ExerciseDetail } from './desktop';
import { downloadText } from './exchange';
import { guideRules, rewritePrompt, templates, type GuideFormat } from './library';
import { Button } from './Button';

function FileError({ text }: { text: string }) {
  const [status, setStatus] = useState('');
  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      setStatus('已复制错误信息');
    } catch {
      setStatus('请选中上方错误信息手动复制。');
    }
  }
  return <div className="fileError">
    <p role="alert">{text}</p>
    <div className="row"><Button onClick={copy}><Copy />复制错误信息</Button><span role="status">{status}</span></div>
  </div>;
}

export function CustomActions({ token, detail, done }: {
  token: string; detail: ExerciseDetail; done: (ref: string) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  async function change(remove: boolean) {
    if (remove && !confirm(`从动作库删除「${detail.name}」？\n已有计划和训练仍保留原图文。删除后如需重新选用，请重新导入。`)) return;
    setBusy(true);
    setError('');
    try {
      if (remove) {
        await call('delete_exercise', { rootToken: token, exerciseRef: detail.exerciseRef });
        done('');
      } else {
        const ref = await call('import_exercise', { rootToken: token, replaceRef: detail.exerciseRef });
        if (ref) done(ref);
      }
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }
  return <div className="custom-actions">
    <div className="custom-actions-bar">
      <div className="row custom-actions-buttons">
        <button type="button" disabled={busy} onClick={() => change(false)}>替换图文</button>
        <button type="button" disabled={busy} className="danger" onClick={() => change(true)}>删除动作</button>
      </div>
      <p className="muted custom-actions-hint">只更新动作库，已有计划和训练保留原图文。</p>
    </div>
    {error && <FileError text={error} />}
  </div>;
}

export function ImportExercise({ token, imported }: { token: string; imported: (ref: string) => void }) {
  const [format, setFormat] = useState<GuideFormat>('json');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [showPrompt, setShowPrompt] = useState(false);
  const prompt = rewritePrompt(format);

  async function pick() {
    setBusy(true);
    setError('');
    try {
      const ref = await call('import_exercise', { rootToken: token });
      if (ref) imported(ref);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(prompt);
      setNotice('已复制提示词和模板，请在末尾粘贴原指导。');
    } catch {
      setShowPrompt(true);
      setNotice('无法自动复制，请选中下方提示词手动复制。');
    }
  }

  return <details className="panel import-exercise">
    <summary className="import-summary">
      <span className="import-summary-title"><Upload />导入自定义动作<ChevronDown className="import-chevron" /></span>
      <span className="muted import-summary-hint">支持 JSON / Markdown 指导与示意图</span>
    </summary>
    <div className="stack importBody">
      <p className="muted">先选一份按模板填写的指导（UTF-8 JSON 或 Markdown，最多 256 KiB），再选一张 PNG、JPG、JPEG 或 WebP 示意图（最多 16 MiB）。校验通过后直接加入动作库，不覆盖同名动作。</p>
      <div className="row import-actions">
        <Button className="primary" disabled={busy} onClick={pick}><Upload />{busy ? '正在导入…' : '选择指导和图片'}</Button>
        <div className="row import-template-actions">
          <select aria-label="动作指导模板格式" value={format} onChange={e => { setFormat(e.target.value as GuideFormat); setNotice(''); }}>
            <option value="json">JSON</option><option value="md">Markdown</option>
          </select>
          <Button onClick={() => downloadText(`动作指导模板.${format}`, templates[format], format === 'json' ? 'application/json' : 'text/markdown')}><Download />下载模板</Button>
          <Button onClick={copy}><Copy />复制 AI 改写提示词</Button>
        </div>
      </div>
      {error && <FileError text={error} />}
      {notice && <p role="status">{notice}</p>}
      <p className="muted import-rules">{guideRules}</p>
      <details className="import-prompt" open={showPrompt} onToggle={e => setShowPrompt(e.currentTarget.open)}>
        <summary>查看 AI 提示词和模板</summary>
        <textarea aria-label="AI 改写提示词" readOnly rows={9} value={prompt} onFocus={e => e.target.select()} />
      </details>
    </div>
  </details>;
}
