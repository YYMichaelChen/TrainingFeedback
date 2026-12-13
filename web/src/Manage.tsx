import { useEffect, useRef, useState } from 'react';
import { Button } from './Button';
import { useDirty } from './dirty';
import { call, getExercise, message, type ExerciseCard, type ExerciseDetail } from './desktop';
import {
  ACTION_LABELS, CATEGORY_LABELS, ORIGIN_LABELS, POSITION_LABELS, REQUEST_STATUS_LABELS, REVIEW_LABELS,
  addExerciseAlias, applyLibraryRequest, downloadAuditExport, exportLibraryAudit, fileBytes,
  formatTimestamp, getLibraryRequest, listExerciseReviews, listExerciseVersions,
  listLibraryAudit, listLibraryRequests, previewExerciseAction, removeExerciseAlias, requestExerciseAction,
  revokeExerciseReview, saveCustomExercise, saveExerciseReview, setExerciseEnabled, toCard,
  transitionLibraryRequest, type CustomExerciseInput, type ExerciseCategory, type ExerciseReviewRecord,
  type ExerciseVersionSummary, type LibraryActionKind, type LibraryAuditEntry, type LibraryAuditFormat,
  type LibraryFacets, type LibraryRequestDetail, type LibraryRequestSummary, type ManagedExerciseDetail,
  type PositionKey, type RemovalImpact, type RemovalPreview, type ReviewConclusion, type VariantRole,
} from './library';
import { Picture } from './Reader';

const REVIEW_OPTIONS: ReviewConclusion[] = ['approved', 'insufficient_information', 'rejected'];
const MAX_ATTACHMENT_BYTES = 8 * 1024 * 1024;
const FIELD_LABELS: Record<string, string> = {
  name: '动作名称',
  primaryAreas: '主要部位',
  secondaryAreas: '次要部位',
  aliases: '检索别名',
  familyKey: '动作族',
  parentExerciseRef: '上级动作',
  images: '示意图',
  purpose: '目的与用途',
  startingPosition: '起始姿势说明',
  steps: '动作步骤',
  guidance: '动作指导',
};

interface Draft {
  exerciseKey: string | null;
  name: string;
  aliases: string[];
  category: ExerciseCategory;
  primaryAreas: string[];
  secondaryAreas: string[];
  familyKey: string;
  familyName: string;
  variantRole: VariantRole;
  parentExerciseRef: { source: 'bundled' | 'custom'; key: string } | null;
  startingPositionClass: PositionKey;
  purpose: string;
  startingPosition: string;
  steps: string[];
  breathing: string;
  counting: string;
  tempoOrPacing: string;
  intendedSensations: string[];
  commonCompensations: string[];
  stopCriteria: string[];
  regressions: string[];
  progressions: string[];
  equipment: string[];
  applicability: string;
  cautions: string;
  caption: string;
  imageRequired: boolean;
  image: { bytes: number[]; previewUrl: string; name: string } | null;
}

function blankDraft(): Draft {
  return {
    exerciseKey: null,
    name: '',
    aliases: [],
    category: 'main',
    primaryAreas: [],
    secondaryAreas: [],
    familyKey: '',
    familyName: '',
    variantRole: 'standalone',
    parentExerciseRef: null,
    startingPositionClass: 'unknown',
    purpose: '',
    startingPosition: '',
    steps: [''],
    breathing: '',
    counting: '',
    tempoOrPacing: '',
    intendedSensations: [''],
    commonCompensations: [''],
    stopCriteria: [''],
    regressions: [''],
    progressions: [''],
    equipment: [],
    applicability: '',
    cautions: '',
    caption: '动作示意图',
    imageRequired: true,
    image: null,
  };
}

function draftFromDetail(detail: ManagedExerciseDetail, exerciseKey: string | null, asVariant: boolean): Draft {
  const parent = exerciseKey && detail.familyKey ? { source: detail.origin, key: exerciseKey } : null;
  return {
    exerciseKey: asVariant ? null : exerciseKey,
    name: asVariant ? `${detail.name}（自定义）` : detail.name,
    aliases: [...detail.aliases],
    category: detail.category,
    primaryAreas: [...detail.primaryAreas],
    secondaryAreas: [...detail.secondaryAreas],
    familyKey: detail.familyKey ?? '',
    familyName: '',
    variantRole: detail.familyKey ? 'variant' : 'standalone',
    parentExerciseRef: asVariant ? parent : null,
    startingPositionClass: detail.positionKey,
    purpose: detail.purpose,
    startingPosition: detail.startingPosition,
    steps: detail.steps.map(step => step.text),
    breathing: detail.breathing,
    counting: detail.counting,
    tempoOrPacing: detail.tempoOrPacing,
    intendedSensations: [...detail.intendedSensations],
    commonCompensations: [...detail.commonCompensations],
    stopCriteria: [...detail.stopCriteria],
    regressions: [...detail.regressions],
    progressions: [...detail.progressions],
    equipment: [...detail.equipment],
    applicability: detail.applicability,
    cautions: detail.cautions,
    caption: detail.caption,
    imageRequired: detail.assets[0]?.required ?? true,
    image: null,
  };
}

function ListInput({ label, items, onChange, suggestions, placeholder }: {
  label: string;
  items: string[];
  onChange: (items: string[]) => void;
  suggestions?: string[] | undefined;
  placeholder?: string;
}) {
  const listId = `list-${label.replace(/\s+/g, '-')}`;
  return (
    <fieldset className="stack">
      <legend>{label}</legend>
      {items.map((item, index) => (
        <div className="row" key={index}>
          <input
            aria-label={`${label} ${index + 1}`}
            value={item}
            placeholder={placeholder}
            list={suggestions ? listId : undefined}
            onChange={event => onChange(items.map((value, i) => (i === index ? event.target.value : value)))}
          />
          <Button type="button" onClick={() => onChange(items.filter((_, i) => i !== index))}>移除</Button>
        </div>
      ))}
      {suggestions && (
        <datalist id={listId}>{suggestions.map(name => <option key={name} value={name} />)}</datalist>
      )}
      <div>
        <Button type="button" onClick={() => onChange([...items, ''])}>添加{label}</Button>
      </div>
    </fieldset>
  );
}

function StepsEditor({ steps, onChange }: { steps: string[]; onChange: (steps: string[]) => void }) {
  function move(index: number, offset: number) {
    const target = index + offset;
    if (target < 0 || target >= steps.length) return;
    const next = [...steps];
    const [item] = next.splice(index, 1);
    if (item === undefined) return;
    next.splice(target, 0, item);
    onChange(next);
  }
  return (
    <fieldset className="stack">
      <legend>动作步骤</legend>
      {steps.map((text, index) => (
        <div className="row" key={index}>
          <span className="muted">{index + 1}.</span>
          <textarea
            aria-label={`第 ${index + 1} 步`}
            rows={2}
            value={text}
            onChange={event => onChange(steps.map((value, i) => (i === index ? event.target.value : value)))}
          />
          <Button type="button" disabled={index === 0} onClick={() => move(index, -1)}>上移</Button>
          <Button type="button" disabled={index === steps.length - 1} onClick={() => move(index, 1)}>下移</Button>
          <Button type="button" onClick={() => onChange(steps.filter((_, i) => i !== index))}>删除</Button>
        </div>
      ))}
      <div><Button type="button" onClick={() => onChange([...steps, ''])}>添加步骤</Button></div>
    </fieldset>
  );
}

const stateNames: Record<string, string> = {
  draft: '草稿', active: '已启用', superseded: '已替代', open: '训练中', paused: '已暂停',
  completed: '已完成', partial: '部分完成', aborted: '已中止',
};

function ImpactSummary({ impact }: { impact: RemovalImpact }) {
  return (
    <div className="stack">
      <p className="muted">
        影响范围：计划 {impact.plans.length} 项 · 训练记录 {impact.sessions.length} 项 ·
        外部审核 {impact.reviews.length} 项 · 变式 {impact.variants.length} 项 · 已导出记录 {impact.exports} 项
      </p>
      {impact.plans.length > 0 && (
        <ul>{impact.plans.map(p => (
          <li key={p.revisionId}>{p.name}（第 {p.revisionNumber} 版，{p.occurrences} 处引用，状态：{stateNames[p.status] ?? '未知'}）</li>
        ))}</ul>
      )}
      {impact.sessions.length > 0 && (
        <ul>{impact.sessions.map(s => (
          <li key={s.sessionId}>{s.trainingDate} · {s.planName}（{stateNames[s.status] ?? '未知'}，已有训练按原快照继续）</li>
        ))}</ul>
      )}
      {impact.reviews.length > 0 && (
        <ul>{impact.reviews.map(r => <li key={r.reviewId}>{r.reviewer} 的外部审核：{REVIEW_LABELS[r.conclusion as ReviewConclusion] ?? '未知'}（应用移除时撤销）</li>)}</ul>
      )}
      {impact.variants.length > 0 && (
        <ul>{impact.variants.map(v => (
          <li key={v.exerciseRef}>{v.name}（{ORIGIN_LABELS[v.origin]}，{v.removed ? '已移除' : v.enabled ? '已启用' : '未启用'}）</li>
        ))}</ul>
      )}
    </div>
  );
}

function ExerciseEditor({ token, detail, exerciseKey, facets, busy, invalidField, onSubmit, onCancel }: {
  token: string;
  detail: ManagedExerciseDetail | null;
  exerciseKey: string | null;
  facets: LibraryFacets | null;
  busy: boolean;
  invalidField: string;
  onSubmit: (input: CustomExerciseInput) => Promise<unknown>;
  onCancel: () => void;
}) {
  const asVariant = detail?.origin === 'bundled';
  const [draft, setDraft] = useState<Draft>(() =>
    detail ? draftFromDetail(detail, exerciseKey, asVariant) : blankDraft());
  const [dirty, setDirty] = useState(false);
  const [imageError, setImageError] = useState('');
  const previewRef = useRef<string | null>(null);
  useDirty(dirty);

  useEffect(() => () => {
    if (previewRef.current) URL.revokeObjectURL(previewRef.current);
  }, []);

  function update<K extends keyof Draft>(key: K, value: Draft[K]) {
    setDraft(current => ({ ...current, [key]: value }));
    setDirty(true);
  }

  async function pickImage(file: File | undefined) {
    if (!file) return;
    if (file.size > 16 * 1024 * 1024) {
      setImageError('图片超过 16 MiB，请选择较小的 PNG 图片。');
      return;
    }
    if (file.type !== 'image/png') {
      setImageError('请选择 PNG 格式的示意图。');
      return;
    }
    try {
      const buffer = await file.arrayBuffer();
      const bytes = Array.from(new Uint8Array(buffer));
      if (previewRef.current) URL.revokeObjectURL(previewRef.current);
      const previewUrl = URL.createObjectURL(new Blob([buffer], { type: 'image/png' }));
      previewRef.current = previewUrl;
      update('image', { bytes, previewUrl, name: file.name });
      setImageError('');
    } catch (error) {
      setImageError(error instanceof Error ? error.message : '无法读取图片文件。');
    }
  }

  function submit() {
    const input: CustomExerciseInput = {
      rootToken: token,
      exerciseKey: draft.exerciseKey,
      expectedRef: detail?.origin === 'custom' ? detail.exerciseRef : null,
      name: draft.name.trim(),
      aliases: draft.aliases.map(a => a.trim()).filter(Boolean),
      category: draft.category,
      primaryAreas: draft.primaryAreas.map(a => a.trim()).filter(Boolean),
      secondaryAreas: draft.secondaryAreas.map(a => a.trim()).filter(Boolean),
      familyKey: draft.familyKey || null,
      ...(draft.familyName.trim() ? { familyName: draft.familyName.trim() } : {}),
      variantRole: draft.variantRole,
      parentExerciseRef: draft.parentExerciseRef,
      startingPositionClass: draft.startingPositionClass,
      guidance: {
        purpose: draft.purpose,
        startingPosition: draft.startingPosition,
        steps: draft.steps.map((text, index) => ({ order: index + 1, text })).filter(step => step.text.trim()),
        breathing: draft.breathing,
        tempoOrPacing: draft.tempoOrPacing,
        intendedSensations: draft.intendedSensations.filter(s => s.trim()),
        commonCompensations: draft.commonCompensations.filter(s => s.trim()),
        stopCriteria: draft.stopCriteria.filter(s => s.trim()),
        regressions: draft.regressions.filter(s => s.trim()),
        progressions: draft.progressions.filter(s => s.trim()),
        equipment: draft.equipment.filter(s => s.trim()),
        applicability: draft.applicability,
        cautions: draft.cautions,
      },
      counting: draft.counting,
      images: draft.image
        ? [{ caption: draft.caption.trim() || '动作示意图', required: draft.imageRequired, pngBytes: draft.image.bytes }]
        : detail?.origin === 'custom' ? detail.assets.map((a,i) => ({
          existingAssetSha256: a.sha256, pngBytes: [], caption: i ? a.caption : draft.caption,
          required: i ? a.required : draft.imageRequired,
        })) : [],
    };
    void onSubmit(input);
  }

  const areaNames = facets?.areas.map(area => area.name);
  return (
    <section className="panel stack" aria-label={detail ? '编辑自定义动作' : '新建自定义动作'}>
      <div className="row">
        <h2>{detail ? (asVariant ? '复制为自定义动作' : '新建自定义修订版本') : '新建自定义动作'}</h2>
        {dirty && <span className="muted">有未保存的修改</span>}
      </div>
      <p className="muted">
        文本或图片变化会生成新的未审核版本，不会替换当前启用选择。保存后可在维护区明确启用。
      </p>
      <div className="split">
        <label className="stack">动作名称
          <input value={draft.name} aria-invalid={invalidField === 'name' || undefined}
            onChange={e => update('name', e.target.value)} />
        </label>
        <label className="stack">动作分类
          <select value={draft.category} onChange={e => update('category', e.target.value as ExerciseCategory)}>
            <option value="main">主训练</option>
            <option value="supporting">辅助动作</option>
          </select>
        </label>
        <label className="stack">起始体位分类
          <select value={draft.startingPositionClass}
            onChange={e => update('startingPositionClass', e.target.value as PositionKey)}>
            {Object.entries(POSITION_LABELS).map(([key, label]) => <option key={key} value={key}>{label}</option>)}
          </select>
        </label>
        <label className="stack">动作关系
          <select value={draft.variantRole} onChange={e => {
            const role = e.target.value as VariantRole;
            if (role === 'standalone') {
              setDraft(current => ({ ...current, variantRole: role, familyKey: '', familyName: '', parentExerciseRef: null }));
              setDirty(true);
            } else update('variantRole', role);
          }}>
            <option value="standalone">独立动作</option>
            <option value="base">动作族基础动作</option>
            <option value="variant">动作族变式</option>
          </select>
        </label>
        <label className="stack">所属动作族
          <select value={draft.familyKey} onChange={e => {
            const familyKey = e.target.value;
            setDraft(current => ({
              ...current,
              familyKey,
              variantRole: familyKey && current.variantRole === 'standalone' ? 'variant' : current.variantRole,
            }));
            setDirty(true);
          }}>
            <option value="">无</option>
            {facets?.families.map(f => <option key={f.key} value={f.key}>{f.name}</option>)}
          </select>
        </label>
        {draft.familyKey && draft.variantRole !== 'standalone' && (
          <label className="stack">新动作族显示名称（可选）
            <input value={draft.familyName} placeholder="留空沿用已有名称"
              onChange={e => update('familyName', e.target.value)} />
          </label>
        )}
      </div>
      <ListInput label="主要部位" items={draft.primaryAreas} onChange={v => update('primaryAreas', v)} suggestions={areaNames} />
      <ListInput label="次要部位" items={draft.secondaryAreas} onChange={v => update('secondaryAreas', v)} suggestions={areaNames} />
      <ListInput label="检索别名" items={draft.aliases} onChange={v => update('aliases', v)} />

      <fieldset className="stack">
        <legend>示意图（PNG）</legend>
        {draft.image ? (
          <figure><img src={draft.image.previewUrl} alt="新示意图预览" /><figcaption>{draft.image.name}</figcaption></figure>
        ) : detail ? (
          <figure><Picture image={detail.original} alt={detail.caption} /><figcaption>当前版本图片：{detail.caption}</figcaption></figure>
        ) : <p className="muted">尚未选择图片；启用前必须提供至少一张有效 PNG 图片。</p>}
        <div className="row">
          <input type="file" accept="image/png" aria-label="选择 PNG 示意图"
            onChange={e => void pickImage(e.target.files?.[0])} />
          {draft.image && <Button type="button" onClick={() => update('image', null)}>移除新图片</Button>}
        </div>
        {imageError && <p role="alert">{imageError}</p>}
        <div className="split">
          <label className="stack">图片说明
            <input value={draft.caption} onChange={e => update('caption', e.target.value)} />
          </label>
          <label className="row"><input type="checkbox" checked={draft.imageRequired}
            onChange={e => update('imageRequired', e.target.checked)} />必需图片（缺失时不可启用）</label>
        </div>
      </fieldset>

      <label className="stack">目的与用途
        <textarea value={draft.purpose} aria-invalid={invalidField === 'purpose' || undefined}
          onChange={e => update('purpose', e.target.value)} />
      </label>
      <label className="stack">起始姿势说明
        <textarea value={draft.startingPosition} aria-invalid={invalidField === 'startingPosition' || undefined}
          onChange={e => update('startingPosition', e.target.value)} />
      </label>
      <StepsEditor steps={draft.steps} onChange={v => update('steps', v)} />
      <div className="split">
        <label className="stack">呼吸方式
          <textarea value={draft.breathing} onChange={e => update('breathing', e.target.value)} />
        </label>
        <label className="stack">节奏与速度
          <textarea value={draft.tempoOrPacing} onChange={e => update('tempoOrPacing', e.target.value)} />
        </label>
      </div>
      <label className="stack">计数口径
        <input value={draft.counting} placeholder="如：每侧完成一次计 1 次，回中不计"
          onChange={e => update('counting', e.target.value)} />
      </label>
      <div className="split">
        <ListInput label="预期感受" items={draft.intendedSensations} onChange={v => update('intendedSensations', v)} />
        <ListInput label="常见错误与代偿" items={draft.commonCompensations} onChange={v => update('commonCompensations', v)} />
        <ListInput label="停止条件" items={draft.stopCriteria} onChange={v => update('stopCriteria', v)} />
        <ListInput label="退阶动作" items={draft.regressions} onChange={v => update('regressions', v)} />
        <ListInput label="进阶动作" items={draft.progressions} onChange={v => update('progressions', v)} />
        <ListInput label="器械（无器械可留空）" items={draft.equipment} onChange={v => update('equipment', v)} />
      </div>
      <label className="stack">适用范围
        <textarea value={draft.applicability} onChange={e => update('applicability', e.target.value)} />
      </label>
      <label className="stack">注意事项与禁忌
        <textarea value={draft.cautions} onChange={e => update('cautions', e.target.value)} />
      </label>
      <div className="row">
        <Button className="primary" disabled={busy || !draft.name.trim() || (!draft.exerciseKey && !draft.image)}
          onClick={() => void submit()}>保存动作版本</Button>
        {!draft.exerciseKey && !draft.image && <span className="muted">请选择一张 PNG 图片。</span>}
        <Button disabled={busy} onClick={() => { if (!dirty || confirm('确定放弃未保存的动作修改？')) onCancel(); }}>取消编辑</Button>
      </div>
    </section>
  );
}

function AliasesPanel({ token, detail, busy, run }: MaintenanceProps & { detail: ManagedExerciseDetail }) {
  const [alias, setAlias] = useState('');
  const [aliases, setAliases] = useState(detail.aliases);
  useDirty(!!alias);
  return (
    <section className="panel stack">
      <h3>检索别名</h3>
      {aliases.length === 0 ? <p className="muted">暂无别名。</p> : (
        <ul className="stack">
          {aliases.map(item => (
            <li className="row" key={item}>
              <span>{item}</span>
              <Button disabled={busy} onClick={() => void run(async () => setAliases((await removeExerciseAlias(token, detail.exerciseRef, item)).aliases), '已移除别名')}>移除</Button>
            </li>
          ))}
        </ul>
      )}
      <form className="row" onSubmit={event => {
        event.preventDefault();
        const value = alias.trim();
        if (!value) return;
        void run(async () => {
          setAliases((await addExerciseAlias(token, detail.exerciseRef, value)).aliases);
          setAlias('');
        }, '已添加别名');
      }}>
        <input aria-label="新别名" value={alias} onChange={e => setAlias(e.target.value)} placeholder="输入用于检索的别名" />
        <Button disabled={busy || !alias.trim()} type="submit">添加别名</Button>
      </form>
      <p className="muted">内置清单自带的别名需通过新建自定义版本调整。</p>
    </section>
  );
}

function VersionsPanel({ token, detail, refresh, run }: MaintenanceProps & {
  detail: ManagedExerciseDetail;
  refresh: (ref?: string) => void;
}) {
  const [versions, setVersions] = useState<ExerciseVersionSummary[]>([]);
  const reload = () => listExerciseVersions(token, detail.exerciseRef).then(page => setVersions(page.items));
  useEffect(() => {
    let active = true;
    listExerciseVersions(token, detail.exerciseRef)
      .then(page => { if (active) setVersions(page.items); })
      .catch(() => { if (active) setVersions([]); });
    return () => { active = false; };
  }, [token, detail.exerciseRef, detail.version]);
  return (
    <section className="panel stack">
      <h3>版本历史</h3>
      {versions.map(version => (
        <div className="row" key={version.exerciseRef}>
          <strong>第 {version.version} 版</strong>
          <span className="muted">{formatTimestamp(version.createdAt)}</span>
          {version.enabled && <span>已启用</span>}
          {version.reviewed && <span>已审核</span>}
          {version.removed && <span className="danger">已移除</span>}
          {version.exerciseRef === detail.exerciseRef ? <span className="muted">当前查看</span> : (
            <Button onClick={() => refresh(version.exerciseRef)}>查看此版本</Button>
          )}
        </div>
      ))}
      <Button onClick={() => void run(reload, '版本列表已刷新')}>刷新版本</Button>
    </section>
  );
}

interface MaintenanceProps {
  token: string;
  busy: boolean;
  run: (action: () => Promise<unknown>, successMessage?: string) => Promise<boolean>;
}

function GovernancePanel({ token, detail, busy, run, refresh }: MaintenanceProps & {
  detail: ManagedExerciseDetail;
  refresh: (ref?: string) => void;
}) {
  const [requests, setRequests] = useState<LibraryRequestSummary[]>([]);
  const [active, setActive] = useState<LibraryRequestDetail | null>(null);
  const [preview, setPreview] = useState<RemovalPreview | null>(null);
  const [reason, setReason] = useState('');
  const [occurredAt, setOccurredAt] = useState('');
  const [note, setNote] = useState('');
  const nextAction: LibraryActionKind = detail.removed ? 'restore' : 'removal';
  useDirty(!!(note || (preview && (reason || occurredAt))));

  const loadRequests = () => listLibraryRequests(token).then(page => {
    setRequests(page.items.filter(item => item.targets.some(t => t.exerciseRef === detail.exerciseRef)));
  });
  useEffect(() => {
    let disposed = false;
    setPreview(null);
    setActive(null);
    setReason('');
    setNote('');
    listLibraryRequests(token)
      .then(page => { if (!disposed) setRequests(page.items.filter(item => item.targets.some(t => t.exerciseRef === detail.exerciseRef))); })
      .catch(() => { if (!disposed) setRequests([]); });
    return () => { disposed = true; };
  }, [token, detail.exerciseRef, detail.removed]);

  return (
    <details className="panel stack">
      <summary>移除与恢复（需复核影响并批准）</summary>
      <div className="stack">
        <p className="muted">
          移除只阻止未来使用，保留稳定身份、引用关系与历史，不递归删除变式。
          恢复需另行批准并重新校验，不会自动启用、替换计划或恢复已撤销审核。
        </p>
        {!preview && !active && (
          <div className="row">
            <Button disabled={busy} onClick={() => void run(async () => {
              setPreview(await previewExerciseAction(token, nextAction, [detail.exerciseRef]));
            })}>{nextAction === 'removal' ? '预览移除影响' : '预览恢复校验与影响'}</Button>
          </div>
        )}
        {preview && (
          <section className="stack" aria-label="操作影响预览">
            <h4>{ACTION_LABELS[preview.action]}影响预览</h4>
            <ImpactSummary impact={preview.impact} />
            {preview.issues.map((issue, index) => <p className="danger" key={index}>{issue}</p>)}
            <label className="stack">申请理由
              <textarea value={reason} onChange={e => setReason(e.target.value)} placeholder={`记录本次${ACTION_LABELS[preview.action]}的原始理由`} />
            </label>
            <label className="stack">发生时间（可选，保留原精度）
              <input value={occurredAt} onChange={e => setOccurredAt(e.target.value)} placeholder="如 2026-12-14 或带时区时间，可留空" />
            </label>
            <div className="row">
              <Button className="primary" disabled={busy || !preview.canRequest || !reason.trim()} onClick={() => void run(async () => {
                const created = await requestExerciseAction(
                  token, preview.action, [detail.exerciseRef], reason, occurredAt.trim() || null);
                setPreview(null);
                setActive(created);
                await loadRequests();
                refresh();
              }, '已提交申请')}>提交{ACTION_LABELS[preview.action]}申请</Button>
              <Button disabled={busy} onClick={() => setPreview(null)}>放弃预览</Button>
            </div>
          </section>
        )}
        {active && (
          <section className="panel stack" aria-label="管理申请详情">
            <div className="row">
              <strong>{ACTION_LABELS[active.action]}申请</strong>
              <span>{REQUEST_STATUS_LABELS[active.status]}</span>
              <span className="muted">申请于 {formatTimestamp(active.requestedAt)}</span>
            </div>
            <p>理由：{active.reason}</p>
            {active.impactChanged && <p role="alert">当前引用影响与申请时不一致，应用前需重新核对最新影响。</p>}
            <ImpactSummary impact={active.impactChanged ? active.currentImpact : active.impact} />
            {active.status === 'approved' && !active.impactChanged && (
              <p className="danger">应用将冻结本次影响指纹；若应用时影响再次变化，事务会拒绝并要求重新确认。</p>
            )}
            {active.status !== 'applied' && active.status !== 'rejected' && active.status !== 'cancelled' && (
              <>
                <label className="stack">处理说明
                  <textarea value={note} onChange={e => setNote(e.target.value)} placeholder="填写复核、批准、驳回或取消说明" />
                </label>
                <div className="row">
                  {active.status === 'requested' && (
                    <Button disabled={busy || !note.trim()} onClick={() => void run(async () => {
                      setActive(await transitionLibraryRequest(token, active.id, 'review', note.trim()));
                      setNote('');
                      await loadRequests();
                    }, '已记录复核')}>标记已复核</Button>
                  )}
                  {(active.status === 'requested' || active.status === 'reviewed') && (
                    <Button disabled={busy || !note.trim()} onClick={() => void run(async () => {
                      setActive(await transitionLibraryRequest(token, active.id, 'approve', note.trim()));
                      setNote('');
                      await loadRequests();
                    }, '已批准，待应用')}>批准申请</Button>
                  )}
                  {active.status === 'approved' && (
                    <Button className={active.action === 'removal' ? 'danger' : 'primary'} disabled={busy} onClick={() => {
                      const summary = `${active.action === 'removal' ? '移除' : '恢复'}后：计划 ${active.impact.plans.length} 项、训练 ${active.impact.sessions.length} 项、审核 ${active.impact.reviews.length} 项。确认应用？`;
                      if (!window.confirm(summary)) return;
                      void run(async () => {
                        const applied = await applyLibraryRequest(token, active.id, active.impact.hash);
                        setActive(applied);
                        await loadRequests();
                        refresh();
                      }, '申请已应用');
                    }}>确认应用{ACTION_LABELS[active.action]}</Button>
                  )}
                  <Button disabled={busy || !note.trim()} onClick={() => void run(async () => {
                    setActive(await transitionLibraryRequest(token, active.id, 'reject', note.trim()));
                    setNote('');
                    await loadRequests();
                  }, '已驳回申请')}>驳回</Button>
                  <Button disabled={busy || !note.trim()} onClick={() => void run(async () => {
                    setActive(await transitionLibraryRequest(token, active.id, 'cancel', note.trim()));
                    setNote('');
                    await loadRequests();
                  }, '已取消申请')}>取消申请</Button>
                </div>
              </>
            )}
            <ol className="stack">
              {active.events.map((event, index) => (
                <li key={index}>{REQUEST_STATUS_LABELS[event.kind]} · {formatTimestamp(event.occurredAt)}{event.note ? `：${event.note}` : ''}</li>
              ))}
            </ol>
            <div><Button onClick={() => { setActive(null); refresh(); }}>关闭申请详情</Button></div>
          </section>
        )}
        {!active && requests.length > 0 && (
          <section className="stack">
            <h4>相关申请记录</h4>
            {requests.map(item => (
              <div className="row" key={item.id}>
                <span>{ACTION_LABELS[item.action]} · {REQUEST_STATUS_LABELS[item.status]} · {formatTimestamp(item.requestedAt)}</span>
                <Button disabled={busy} onClick={() => void run(async () => setActive(await getLibraryRequest(token, item.id)))}>查看处理</Button>
              </div>
            ))}
          </section>
        )}
      </div>
    </details>
  );
}

function ReviewsPanel({ token, detail, busy, run, refresh }: MaintenanceProps & {
  detail: ManagedExerciseDetail;
  refresh: (ref?: string) => void;
}) {
  const [reviews, setReviews] = useState<ExerciseReviewRecord[]>([]);
  const [conclusion, setConclusion] = useState<ReviewConclusion | ''>('');
  const [reviewer, setReviewer] = useState('');
  const [occurredAt, setOccurredAt] = useState('');
  const [responseText, setResponseText] = useState('');
  const [attachment, setAttachment] = useState<{ fileName: string; data: number[] } | null>(null);
  const [attachmentError, setAttachmentError] = useState('');
  const [revoking, setRevoking] = useState('');
  const [revokeReason, setRevokeReason] = useState('');
  useDirty(!!(conclusion || reviewer || occurredAt || responseText || attachment || revokeReason));

  const reload = () => listExerciseReviews(token, detail.exerciseRef).then(page => setReviews(page.items));
  useEffect(() => {
    let disposed = false;
    listExerciseReviews(token, detail.exerciseRef)
      .then(page => { if (!disposed) setReviews(page.items); })
      .catch(() => { if (!disposed) setReviews([]); });
    return () => { disposed = true; };
  }, [token, detail.exerciseRef, detail.reviewed]);

  return (
    <details className="panel stack">
      <summary>外部内容审核（绑定准确文字与图片版本）</summary>
      <div className="stack">
        {reviews.length === 0 ? <p className="muted">该版本尚无外部审核记录。</p> : reviews.map(review => (
          <article className="panel stack" key={review.id}>
            <div className="row">
              <strong>{REVIEW_LABELS[review.status]}</strong>
              <span>{review.reviewer}</span>
              <span className="muted">确认于 {formatTimestamp(review.confirmedAt)}</span>
            </div>
            <p className="muted">发生时间：{formatTimestamp(review.occurredAt)}</p>
            <p>{review.responseText}</p>
            {review.attachmentName && <p className="muted">原件：{review.attachmentName}</p>}
            {review.revokedAt && <p className="danger">已于 {formatTimestamp(review.revokedAt)} 撤销：{review.revokeReason}</p>}
            {review.status !== 'revoked' && (revoking === review.id ? (
              <div className="row">
                <input aria-label="撤销原因" value={revokeReason} onChange={e => setRevokeReason(e.target.value)} placeholder="撤销原因" />
                <Button disabled={busy || !revokeReason.trim()} onClick={() => void run(async () => {
                  await revokeExerciseReview(token, review.id, revokeReason.trim());
                  setRevoking('');
                  setRevokeReason('');
                  await reload();
                  refresh();
                }, '审核已撤销')}>确认撤销</Button>
                <Button onClick={() => setRevoking('')}>取消</Button>
              </div>
            ) : <div><Button disabled={busy} onClick={() => setRevoking(review.id)}>撤销审核</Button></div>)}
          </article>
        ))}
        <form className="stack" onSubmit={event => {
          event.preventDefault();
          if (!conclusion || !confirm('确认按所选结论保存这份外部答复？')) return;
          void run(async () => {
            await saveExerciseReview({
              rootToken: token,
              exerciseRef: detail.exerciseRef,
              conclusion,
              reviewer: reviewer.trim(),
              occurredAt: occurredAt.trim() || null,
              responseText,
              attachment,
            });
            setReviewer('');
            setOccurredAt('');
            setResponseText('');
            setAttachment(null);
            await reload();
            refresh();
          }, '已记录外部审核');
        }}>
          <h4>记录外部审核答复</h4>
          <div className="split">
            <label className="stack">审核结论
              <select required value={conclusion} onChange={e => setConclusion(e.target.value as ReviewConclusion)}>
                <option value="">请选择审核结论</option>
                {REVIEW_OPTIONS.map(value => <option key={value} value={value}>{REVIEW_LABELS[value]}</option>)}
              </select>
            </label>
            <label className="stack">审核来源 / 审核者
              <input value={reviewer} required onChange={e => setReviewer(e.target.value)} />
            </label>
            <label className="stack">发生时间（可选）
              <input value={occurredAt} onChange={e => setOccurredAt(e.target.value)} placeholder="日期或带时区时间，保留原精度" />
            </label>
            <label className="stack">答复附件（可选，最大 8 MiB）
              <input type="file" onChange={event => {
                const file = event.target.files?.[0];
                setAttachmentError('');
                if (!file) {
                  setAttachment(null);
                  return;
                }
                void fileBytes(file, MAX_ATTACHMENT_BYTES)
                  .then(data => setAttachment({ fileName: file.name, data }))
                  .catch(error => {
                    setAttachment(null);
                    setAttachmentError(error instanceof Error ? error.message : '无法读取附件。');
                  });
              }} />
            </label>
          </div>
          <label className="stack">原始答复与依据
            <textarea value={responseText} required onChange={e => setResponseText(e.target.value)} />
          </label>
          {attachment && <p className="muted">已选择：{attachment.fileName}</p>}
          {attachmentError && <p role="alert">{attachmentError}</p>}
          <div><Button className="primary" type="submit" disabled={busy || !detail.eligible || !reviewer.trim() || !responseText.trim()}>
            保存审核记录
          </Button></div>
          {!detail.eligible && <p className="muted">原图或文字失效时不能新增审核记录。</p>}
        </form>
      </div>
    </details>
  );
}

function AuditPanel({ token, exerciseRef, busy, run }: MaintenanceProps & { exerciseRef: string }) {
  const [entries, setEntries] = useState<LibraryAuditEntry[]>([]);
  const reload = () => listLibraryAudit(token, exerciseRef).then(page => setEntries(page.items));
  useEffect(() => {
    let disposed = false;
    listLibraryAudit(token, exerciseRef)
      .then(page => { if (!disposed) setEntries(page.items); })
      .catch(() => { if (!disposed) setEntries([]); });
    return () => { disposed = true; };
  }, [token, exerciseRef]);
  return (
    <details className="panel stack">
      <summary>管理审计记录与导出</summary>
      <div className="stack">
        <div className="row">
          <Button disabled={busy} onClick={() => void run(reload, '审计记录已刷新')}>刷新记录</Button>
          {(['json', 'csv', 'markdown'] as const).map(format => (
            <Button key={format} disabled={busy} onClick={() => void run(async () => {
              downloadAuditExport(await exportLibraryAudit(token, format as LibraryAuditFormat));
            }, `已导出 ${format.toUpperCase()} 审计表`)}>导出 {format.toUpperCase()}</Button>
          ))}
        </div>
        {entries.length === 0 ? <p className="muted">暂无审计事件。</p> : (
          <ol className="stack">
            {entries.map(entry => (
              <li key={entry.id}>
                <span className="muted">{formatTimestamp(entry.occurredAt)}</span>
                <p>{entry.summary}</p>
              </li>
            ))}
          </ol>
        )}
      </div>
    </details>
  );
}

export function Manage({ token, detail, refresh, choose }: {
  token: string;
  detail: ExerciseDetail | null;
  refresh: (ref?: string) => void;
  choose: (card: ExerciseCard) => void;
}) {
  const managed = detail as ManagedExerciseDetail | null;
  const [facets, setFacets] = useState<LibraryFacets | null>(null);
  const [exerciseKey, setExerciseKey] = useState<string | null>(null);
  const [editing, setEditing] = useState(detail === null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [invalidField, setInvalidField] = useState('');
  const [notice, setNotice] = useState('');
  const [discloseUnreviewed, setDiscloseUnreviewed] = useState(false);
  useDirty(busy);

  useEffect(() => {
    let disposed = false;
    call('list_exercise_facets', { rootToken: token })
      .then(result => { if (!disposed) setFacets(result); })
      .catch(() => { if (!disposed) setFacets(null); });
    return () => { disposed = true; };
  }, [token]);

  useEffect(() => {
    setEditing(detail === null);
    setDiscloseUnreviewed(false);
    setError('');
    setInvalidField('');
    setNotice('');
    if (!detail) {
      setExerciseKey(null);
      return;
    }
    let disposed = false;
    listExerciseVersions(token, detail.exerciseRef)
      .then(page => { if (!disposed) setExerciseKey(page.exerciseKey); })
      .catch(() => { if (!disposed) setExerciseKey(null); });
    return () => { disposed = true; };
  }, [token, detail?.exerciseRef]);

  async function run(action: () => Promise<unknown>, successMessage?: string): Promise<boolean> {
    setBusy(true);
    setError('');
    setInvalidField('');
    setNotice('');
    try {
      await action();
      if (successMessage) setNotice(successMessage);
      return true;
    } catch (cause) {
      setError(message(cause));
      setInvalidField(
        typeof cause === 'object' && cause !== null && 'field' in cause && typeof cause.field === 'string'
          ? cause.field : '');
      return false;
    } finally {
      setBusy(false);
    }
  }

  function closeEditor() {
    setEditing(false);
    setInvalidField('');
    if (!managed) refresh();
  }

  const props: MaintenanceProps = { token, busy, run };
  return (
    <div className="stack">
      {error && <p role="alert">{error}{invalidField ? `（请检查：${FIELD_LABELS[invalidField] ?? FIELD_LABELS[invalidField.split('.').at(-1) ?? ''] ?? '输入内容'}）` : ''}</p>}
      {notice && <p role="status">{notice}</p>}
      {managed && (
        <section className="panel stack">
          <div className="row">
            <h2>{managed.name}</h2>
            <span className="muted">{ORIGIN_LABELS[managed.origin]} · {CATEGORY_LABELS[managed.category]} · 第 {managed.version} 版</span>
            {managed.enabled && <span>已启用</span>}
            {managed.reviewed && <span>已审核</span>}
            {managed.removed && <span className="danger">已移除</span>}
          </div>
          <p className="muted">
            {managed.position} · 主要部位：{managed.primaryAreas.join('、') || '未填写'}
            {managed.secondaryAreas.length > 0 ? ` · 次要部位：${managed.secondaryAreas.join('、')}` : ''}
          </p>
          <p className="muted">
            影响：计划 {managed.impact.plans.length} 项 · 训练 {managed.impact.sessions.length} 项 ·
            审核 {managed.impact.reviews.length} 项 · 变式 {managed.impact.variants.length} 项
          </p>
          {!managed.eligible && (
            <p className="danger">{managed.unavailableReason ?? '文字指导或必需图片不完整，暂不能启用或用于新训练。'}</p>
          )}
          <div className="row">
            <Button className="primary" disabled={busy || !managed.enabled || managed.removed}
              onClick={() => choose(toCard(managed))}>用于计划</Button>
            {managed.enabled ? (
              <Button disabled={busy} onClick={() => void run(async () => {
                await setExerciseEnabled(token, managed.exerciseRef, false);
                refresh();
              }, '已停用该版本')}>停用</Button>
            ) : (
              <Button disabled={busy || !managed.eligible || (!managed.reviewed && !discloseUnreviewed)}
                onClick={() => {
                  if (!managed.eligible || (!managed.reviewed && !discloseUnreviewed)) return;
                  void run(async () => {
                    const latest = await getExercise(token, managed.exerciseRef);
                    if (!latest.eligible || latest.removed) {
                      refresh();
                      throw new Error('该版本当前不满足启用条件，已刷新最新状态，请核对后再试。');
                    }
                    await setExerciseEnabled(token, managed.exerciseRef, true);
                    setDiscloseUnreviewed(false);
                    refresh();
                  }, '已启用该版本');
                }}>启用此版本</Button>
            )}
            <Button disabled={busy || editing || !exerciseKey} onClick={() => setEditing(true)}>
              {managed.origin === 'bundled' ? '复制为自定义动作' : '编辑为新修订版本'}
            </Button>
          </div>
          {!managed.enabled && managed.eligible && !managed.reviewed && (
            <label className="row">
              <input type="checkbox" checked={discloseUnreviewed} onChange={e => setDiscloseUnreviewed(e.target.checked)} />
              该版本尚未通过外部审核；我确认明确启用并冻结当前文字与图片版本。
            </label>
          )}
        </section>
      )}

      {editing ? (
        <ExerciseEditor
          key={`${token}:${managed?.exerciseRef ?? 'new'}:${managed?.version ?? 0}`}
          token={token}
          detail={managed}
          exerciseKey={exerciseKey}
          facets={facets}
          busy={busy}
          invalidField={invalidField}
          onSubmit={input => run(async () => {
            const saved = await saveCustomExercise(input);
            setEditing(false);
            refresh(saved.exerciseRef);
          }, '已保存自定义动作版本')}
          onCancel={closeEditor}
        />
      ) : managed && (
        <>
          <AliasesPanel {...props} detail={managed} />
          <VersionsPanel {...props} detail={managed} refresh={refresh} />
          <GovernancePanel {...props} detail={managed} refresh={refresh} />
          <ReviewsPanel {...props} detail={managed} refresh={refresh} />
          <AuditPanel {...props} exerciseRef={managed.exerciseRef} />
        </>
      )}
    </div>
  );
}
