import { call } from './desktop';
import type { PlanDiffEntry, PlanEditorData, PlanIssue, PlanOccurrence } from './plans';

export type PlanExportIntent = 'new' | 'upgrade';
export type ExportedSessionStatus = 'open' | 'paused' | 'completed' | 'partial' | 'aborted';

export interface PlanImportPreview {
  fileName: string | null;
  valid: boolean;
  name: string;
  intent: 'new' | 'copy' | 'upgrade';
  issues: PlanIssue[];
  warnings: PlanIssue[];
  diff: PlanDiffEntry[];
  occurrences: PlanOccurrence[];
}

export interface ExportedFile {
  path: string;
  sha256: string;
  bytes: number;
}

export interface PlanTemplate {
  jsonText: string;
  markdownText: string;
}

export interface PlanExportPreview extends PlanTemplate {
  revisionId: string;
  planId: string;
  intent: PlanExportIntent;
  status: 'draft' | 'active' | 'superseded';
  planCode: string | null;
  sourceVersion: string | null;
  targetBaseNumber: number | null;
  name: string;
  jsonSha256: string;
  markdownSha256: string;
  originalFileName: string | null;
  originalSha256: string | null;
  imageCount: number;
  missingImages: string[];
  warnings: string[];
  files: ExportedFile[];
  previewToken: string;
}

export interface EvidenceSessionSummary {
  sessionId: string;
  planName: string;
  sourceVersion: string | null;
  trainingDate: string;
  status: ExportedSessionStatus;
  occurrenceCount: number;
  recordedCount: number;
  feedbackSubmitted: boolean;
  retractionCount: number;
  correctionCount: number;
  reviewCount: number;
  imageCount: number;
  missingImageCount: number;
  unreviewedExercises: string[];
}

export interface EvidencePreview {
  sessionIds: string[];
  summaries: EvidenceSessionSummary[];
  totalOccurrences: number;
  totalImages: number;
  missingImages: number;
  imageBytes: number;
  attachmentCount: number;
  bundleFileName: string;
  jsonText: string;
  markdownText: string;
  jsonSha256: string;
  markdownSha256: string;
  warnings: string[];
  files: ExportedFile[];
  previewToken: string;
}

declare module './desktop' {
  interface Commands {
    preview_plan_import: {
      request: { rootToken: string; fileName: string; bytes: number[] };
      response: PlanImportPreview;
    };
    confirm_plan_import: {
      request: { rootToken: string; fileName: string | null; bytes: number[]; expectedSha256: string };
      response: PlanEditorData;
    };
    preview_plan_export: {
      request: { rootToken: string; revisionId: string; intent: PlanExportIntent };
      response: PlanExportPreview;
    };
    save_plan_file: {
      request: {
        rootToken: string;
        format: 'json' | 'md' | 'zip';
        plan: Pick<PlanExportPreview, 'name' | 'revisionId' | 'intent' | 'previewToken'> | null;
      };
      response: string | null;
    };
    open_plan_folder: { request: { path: string }; response: null };
    get_plan_template: {
      request: { rootToken: string };
      response: PlanTemplate;
    };
    preview_evidence_export: {
      request: { rootToken: string; sessionIds: string[] };
      response: EvidencePreview;
    };
    export_evidence_bundle: {
      request: { rootToken: string; sessionIds: string[]; previewToken: string };
      response: ArrayBuffer;
    };
  }
}

export const SESSION_STATUS_LABELS: Record<ExportedSessionStatus, string> = {
  open: '进行中',
  paused: '已暂停',
  completed: '已完成',
  partial: '部分完成',
  aborted: '已中止',
};

export function previewPlanImport(rootToken: string, fileName: string, bytes: number[]) {
  return call('preview_plan_import', { rootToken, fileName, bytes });
}

export function confirmPlanImport(rootToken: string, fileName: string | null, bytes: number[], expectedSha256: string) {
  return call('confirm_plan_import', { rootToken, fileName, bytes, expectedSha256 });
}

export function previewPlanExport(rootToken: string, revisionId: string, intent: PlanExportIntent) {
  return call('preview_plan_export', { rootToken, revisionId, intent });
}

export function savePlanFile(rootToken: string, format: 'json' | 'md' | 'zip', preview: PlanExportPreview | null) {
  const plan = preview && {
    name: preview.name, revisionId: preview.revisionId, intent: preview.intent, previewToken: preview.previewToken,
  };
  return call('save_plan_file', { rootToken, format, plan });
}

export function openPlanFolder(path: string) {
  return call('open_plan_folder', { path });
}

export function getPlanTemplate(rootToken: string) {
  return call('get_plan_template', { rootToken });
}

export function previewEvidenceExport(rootToken: string, sessionIds: string[]) {
  return call('preview_evidence_export', { rootToken, sessionIds });
}

export function exportEvidenceBundle(rootToken: string, sessionIds: string[], previewToken: string) {
  return call('export_evidence_bundle', { rootToken, sessionIds, previewToken });
}

export async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const buffer = new Uint8Array(bytes.length);
  buffer.set(bytes);
  const digest = await crypto.subtle.digest('SHA-256', buffer);
  return Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${bytes} B`;
}

export function downloadText(fileName: string, text: string, mimeType: string): void {
  const url = URL.createObjectURL(new Blob([text], { type: `${mimeType};charset=utf-8` }));
  triggerDownload(fileName, url);
}

export function downloadBytes(fileName: string, bytes: ArrayBuffer, mimeType: string): void {
  const url = URL.createObjectURL(new Blob([bytes], { type: mimeType }));
  triggerDownload(fileName, url);
}

function triggerDownload(fileName: string, url: string): void {
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = fileName;
  anchor.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}
