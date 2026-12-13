import { call, type ExerciseCard, type ExerciseDetail } from './desktop';

export type ExerciseOrigin = 'bundled' | 'custom';
export type ExerciseCategory = 'main' | 'supporting';
export type PositionKey =
  | 'supine' | 'prone' | 'side_lying' | 'quadruped' | 'seated'
  | 'kneeling' | 'standing' | 'mixed' | 'unknown';
export type VariantRole = 'base' | 'variant' | 'standalone';

export const POSITION_LABELS: Record<PositionKey, string> = {
  supine: '仰卧',
  prone: '俯卧',
  side_lying: '侧卧',
  quadruped: '四点支撑',
  seated: '坐姿',
  kneeling: '跪姿',
  standing: '站姿',
  mixed: '混合体位',
  unknown: '体位未注明',
};

export const ORIGIN_LABELS: Record<ExerciseOrigin, string> = {
  bundled: '内置',
  custom: '自定义',
};

export const CATEGORY_LABELS: Record<ExerciseCategory, string> = {
  main: '主训练',
  supporting: '辅助动作',
};

export interface ExerciseImpactCounts {
  plans: number;
  sessions: number;
  reviews: number;
  variants: number;
}

export interface ExerciseMetadata {
  origin: ExerciseOrigin;
  category: ExerciseCategory;
  version: number;
  secondaryAreas: string[];
  positionKey: PositionKey;
  familyKey: string | null;
  enabled: boolean;
  reviewed: boolean;
  removed: boolean;
  eligible: boolean;
  unavailableReason: string | null;
  impact: ExerciseImpactCounts;
}

export interface ExerciseAssetSummary {
  path: string;
  sha256: string;
  caption: string;
  required: boolean;
  available: boolean;
}

export type ManagedExerciseDetail = ExerciseDetail;

export interface LibraryFacets {
  areas: { name: string; count: number; primaryCount: number }[];
  positions: { key: PositionKey; label: string; count: number }[];
  families: { key: string; name: string; count: number }[];
}

export interface GuidanceInput {
  purpose: string;
  startingPosition: string;
  steps: { order: number; text: string }[];
  breathing: string;
  tempoOrPacing: string;
  intendedSensations: string[];
  commonCompensations: string[];
  stopCriteria: string[];
  regressions: string[];
  progressions: string[];
  equipment: string[];
  applicability: string;
  cautions: string;
}

export interface CustomImageInput {
  caption: string;
  required: boolean;
  pngBytes: number[];
  existingAssetSha256?: string | null;
}

export interface CustomExerciseInput {
  expectedRef: string | null;
  rootToken: string;
  exerciseKey: string | null;
  name: string;
  aliases: string[];
  category: ExerciseCategory;
  primaryAreas: string[];
  secondaryAreas: string[];
  familyKey: string | null;
  familyName?: string | null;
  variantRole: VariantRole;
  parentExerciseRef: { source: ExerciseOrigin; key: string } | null;
  startingPositionClass: PositionKey;
  guidance: GuidanceInput;
  counting: string;
  images: CustomImageInput[];
}

export interface ExerciseVersionSummary {
  exerciseRef: string;
  version: number;
  createdAt: string;
  enabled: boolean;
  reviewed: boolean;
  removed: boolean;
  eligible: boolean;
  unavailableReason: string | null;
  impactCounts: ExerciseImpactCounts;
}

export type LibraryActionKind = 'removal' | 'restore';
export type LibraryRequestStatus =
  | 'requested' | 'reviewed' | 'approved' | 'applied' | 'rejected' | 'cancelled';

export const REQUEST_STATUS_LABELS: Record<LibraryRequestStatus, string> = {
  requested: '待复核',
  reviewed: '已复核',
  approved: '已批准',
  applied: '已应用',
  rejected: '已驳回',
  cancelled: '已取消',
};

export const ACTION_LABELS: Record<LibraryActionKind, string> = {
  removal: '移除',
  restore: '恢复',
};

export interface ImpactPlan {
  planId: string;
  revisionId: string;
  name: string;
  status: string;
  revisionNumber: number;
  occurrences: number;
}

export interface ImpactSession {
  sessionId: string;
  planName: string;
  trainingDate: string;
  status: string;
}

export interface ImpactReview {
  reviewId: string;
  conclusion: string;
  reviewer: string;
}

export interface ImpactVariant {
  exerciseRef: string;
  name: string;
  origin: ExerciseOrigin;
  enabled: boolean;
  removed: boolean;
}

export interface RemovalImpact {
  plans: ImpactPlan[];
  sessions: ImpactSession[];
  reviews: ImpactReview[];
  variants: ImpactVariant[];
  exports: number;
  hash: string;
}

export interface LibraryRequestEvent {
  kind: LibraryRequestStatus;
  occurredAt: string;
  note: string;
  impactHash: string;
}

export interface LibraryRequestSummary {
  id: string;
  action: LibraryActionKind;
  status: LibraryRequestStatus;
  reason: string;
  occurredAt: string | null;
  requestedAt: string;
  appliedAt: string | null;
  targets: { exerciseRef: string; name: string; version: number }[];
  impact: RemovalImpact;
}

export interface LibraryRequestDetail extends LibraryRequestSummary {
  events: LibraryRequestEvent[];
  currentImpact: RemovalImpact;
  impactChanged: boolean;
}

export interface RemovalPreview {
  action: LibraryActionKind;
  targets: ExerciseVersionSummary[];
  impact: RemovalImpact;
  issues: string[];
  canRequest: boolean;
}

export type ReviewConclusion = 'approved' | 'insufficient_information' | 'rejected';
export type ReviewStatus = ReviewConclusion | 'revoked';

export const REVIEW_LABELS: Record<ReviewStatus, string> = {
  approved: '审核通过',
  insufficient_information: '信息不足',
  rejected: '未通过',
  revoked: '已撤销',
};

export interface ExerciseReviewRecord {
  id: string;
  exerciseRef: string;
  conclusion: string;
  status: ReviewStatus;
  reviewer: string;
  occurredAt: string | null;
  confirmedAt: string;
  responseText: string;
  attachmentName: string | null;
  attachmentSha256: string | null;
  revokedAt: string | null;
  revokeReason: string | null;
}

export interface LibraryAuditEntry {
  id: string;
  occurredAt: string;
  action: string;
  exerciseKey: string | null;
  exerciseRef: string | null;
  requestId: string | null;
  reviewId: string | null;
  summary: string;
  detailsJson: string;
}

export type LibraryAuditFormat = 'json' | 'csv' | 'markdown';

export interface LibraryAuditTable {
  name: 'audit_events' | 'review_records' | 'governance_requests';
  title: string;
  columns: string[];
  rows: string[][];
}

export interface LibraryAuditExport {
  format: LibraryAuditFormat;
  fileName: string;
  mimeType: string;
  text: string;
  tables: LibraryAuditTable[];
}

declare module './desktop' {
  interface Commands {
    list_exercise_facets: {
      request: { rootToken: string };
      response: LibraryFacets;
    };
    save_custom_exercise: {
      request: CustomExerciseInput;
      response: ExerciseDetail;
    };
    set_exercise_enabled: {
      request: { rootToken: string; exerciseRef: string; enabled: boolean };
      response: ExerciseDetail;
    };
    list_exercise_versions: {
      request: { rootToken: string; exerciseRef: string };
      response: { exerciseKey: string; items: ExerciseVersionSummary[] };
    };
    add_exercise_alias: {
      request: { rootToken: string; exerciseRef: string; alias: string };
      response: ExerciseDetail;
    };
    remove_exercise_alias: {
      request: { rootToken: string; exerciseRef: string; alias: string };
      response: ExerciseDetail;
    };
    preview_exercise_action: {
      request: { rootToken: string; action: LibraryActionKind; exerciseRefs: string[] };
      response: RemovalPreview;
    };
    request_exercise_action: {
      request: {
        rootToken: string;
        action: LibraryActionKind;
        exerciseRefs: string[];
        reason: string;
        occurredAt?: string | null;
      };
      response: LibraryRequestDetail;
    };
    review_library_request: {
      request: { rootToken: string; requestId: string; note: string };
      response: LibraryRequestDetail;
    };
    approve_library_request: {
      request: { rootToken: string; requestId: string; note: string };
      response: LibraryRequestDetail;
    };
    apply_library_request: {
      request: { rootToken: string; requestId: string; expectedImpactHash: string };
      response: LibraryRequestDetail;
    };
    reject_library_request: {
      request: { rootToken: string; requestId: string; note: string };
      response: LibraryRequestDetail;
    };
    cancel_library_request: {
      request: { rootToken: string; requestId: string; note: string };
      response: LibraryRequestDetail;
    };
    list_library_requests: {
      request: {
        rootToken: string;
        status?: LibraryRequestStatus | null;
        cursor?: string | null;
        limit: number;
      };
      response: { items: LibraryRequestSummary[]; nextCursor: string | null };
    };
    get_library_request: {
      request: { rootToken: string; requestId: string };
      response: LibraryRequestDetail;
    };
    save_exercise_review: {
      request: {
        rootToken: string;
        exerciseRef: string;
        conclusion: ReviewConclusion;
        reviewer: string;
        occurredAt: string | null;
        responseText: string;
        attachment: { fileName: string; data: number[] } | null;
      };
      response: ExerciseReviewRecord;
    };
    revoke_exercise_review: {
      request: { rootToken: string; reviewId: string; reason: string };
      response: ExerciseReviewRecord;
    };
    list_exercise_reviews: {
      request: { rootToken: string; exerciseRef: string };
      response: { items: ExerciseReviewRecord[] };
    };
    list_library_audit: {
      request: {
        rootToken: string;
        exerciseRef?: string | null;
        action?: string | null;
        cursor?: string | null;
        limit: number;
      };
      response: { items: LibraryAuditEntry[]; nextCursor: string | null };
    };
    export_library_audit: {
      request: { rootToken: string; format: LibraryAuditFormat };
      response: LibraryAuditExport;
    };
  }
}

export function saveCustomExercise(input: CustomExerciseInput) {
  const request: CustomExerciseInput = { ...input };
  if (request.familyName == null) delete request.familyName;
  return call('save_custom_exercise', request);
}

export function setExerciseEnabled(rootToken: string, exerciseRef: string, enabled: boolean) {
  return call('set_exercise_enabled', { rootToken, exerciseRef, enabled });
}

export function listExerciseVersions(rootToken: string, exerciseRef: string) {
  return call('list_exercise_versions', { rootToken, exerciseRef });
}

export function addExerciseAlias(rootToken: string, exerciseRef: string, alias: string) {
  return call('add_exercise_alias', { rootToken, exerciseRef, alias });
}

export function removeExerciseAlias(rootToken: string, exerciseRef: string, alias: string) {
  return call('remove_exercise_alias', { rootToken, exerciseRef, alias });
}

export function previewExerciseAction(
  rootToken: string, action: LibraryActionKind, exerciseRefs: string[],
) {
  return call('preview_exercise_action', { rootToken, action, exerciseRefs });
}

export function requestExerciseAction(
  rootToken: string,
  action: LibraryActionKind,
  exerciseRefs: string[],
  reason: string,
  occurredAt?: string | null,
) {
  return call('request_exercise_action', {
    rootToken, action, exerciseRefs, reason,
    ...(occurredAt === undefined ? {} : { occurredAt }),
  });
}

export function transitionLibraryRequest(
  rootToken: string,
  requestId: string,
  transition: 'review' | 'approve' | 'reject' | 'cancel',
  note: string,
) {
  const command = {
    review: 'review_library_request',
    approve: 'approve_library_request',
    reject: 'reject_library_request',
    cancel: 'cancel_library_request',
  } as const;
  return call(command[transition], { rootToken, requestId, note });
}

export function applyLibraryRequest(rootToken: string, requestId: string, expectedImpactHash: string) {
  return call('apply_library_request', { rootToken, requestId, expectedImpactHash });
}

export function listLibraryRequests(rootToken: string, limit = 20) {
  return call('list_library_requests', { rootToken, limit });
}

export function getLibraryRequest(rootToken: string, requestId: string) {
  return call('get_library_request', { rootToken, requestId });
}

export function saveExerciseReview(input: {
  rootToken: string;
  exerciseRef: string;
  conclusion: ReviewConclusion;
  reviewer: string;
  occurredAt: string | null;
  responseText: string;
  attachment: { fileName: string; data: number[] } | null;
}) {
  return call('save_exercise_review', input);
}

export function revokeExerciseReview(rootToken: string, reviewId: string, reason: string) {
  return call('revoke_exercise_review', { rootToken, reviewId, reason });
}

export function listExerciseReviews(rootToken: string, exerciseRef: string) {
  return call('list_exercise_reviews', { rootToken, exerciseRef });
}

export function listLibraryAudit(rootToken: string, exerciseRef: string | null, limit = 30) {
  return call('list_library_audit', { rootToken, exerciseRef, limit });
}

export function exportLibraryAudit(rootToken: string, format: LibraryAuditFormat) {
  return call('export_library_audit', { rootToken, format });
}

export async function fileBytes(file: File, maxBytes?: number): Promise<number[]> {
  if (maxBytes !== undefined && file.size > maxBytes) {
    throw new Error(`文件超过 ${Math.floor(maxBytes / (1024 * 1024))} MiB 上限。`);
  }
  return Array.from(new Uint8Array(await file.arrayBuffer()));
}

export function downloadAuditExport(result: LibraryAuditExport) {
  const url = URL.createObjectURL(new Blob([result.text], { type: `${result.mimeType};charset=utf-8` }));
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = result.fileName;
  anchor.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function toCard(detail: ManagedExerciseDetail): ExerciseCard {
  return {
    exerciseRef: detail.exerciseRef,
    name: detail.name,
    primaryAreas: detail.primaryAreas,
    position: detail.position,
    thumbnail: detail.thumbnail,
    origin: detail.origin,
    category: detail.category,
    version: detail.version,
    secondaryAreas: detail.secondaryAreas,
    positionKey: detail.positionKey,
    familyKey: detail.familyKey,
    supporting: detail.category === 'supporting',
    enabled: detail.enabled,
    reviewed: detail.reviewed,
    removed: detail.removed,
    eligible: detail.eligible,
    unavailableReason: detail.unavailableReason,
    impactCounts: {
      plans: detail.impact.plans.length,
      sessions: detail.impact.sessions.length,
      reviews: detail.impact.reviews.length,
      variants: detail.impact.variants.length,
    },
  };
}

export function formatTimestamp(value: string | null): string {
  if (!value) return '未记录';
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString('zh-CN');
}
