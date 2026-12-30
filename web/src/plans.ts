import { call, type ExerciseCard } from './desktop';

export type PlanStatus = 'draft' | 'active' | 'superseded';
export type DraftKind = 'new' | 'copy' | 'upgrade';
export type PlanPhase = 'preparation' | 'main' | 'cooldown';
export type PlanUnit = 'reps' | 'seconds' | 'minutes' | 'breaths' | 'free';
export type PlanSide = 'left' | 'right';
export type StartSide = 'left' | 'right' | 'either';
export type ExecutionMode = 'whole' | 'separate_sides' | 'alternating';
export type SideSequence = 'member_each_side' | 'same_side_then_switch' | 'all_rounds_then_switch';

export interface RawDose {
  id?: string;
  order?: number;
  value: string;
  note: string;
  restAfterSeconds: string;
}

export interface RawMember {
  id: string;
  exerciseRef?: string | null;
  exerciseName?: string;
  mode?: ExecutionMode | null;
  perSide?: boolean;
  start?: StartSide | '' | null;
  unit?: PlanUnit | null;
  restAfterSeconds: string;
  note: string;
  sets: RawDose[];
}

export interface RawPlanItem {
  id: string;
  kind: 'action' | 'group';
  exerciseRef?: string | null;
  exerciseName?: string;
  phase?: PlanPhase | null;
  mode?: ExecutionMode | null;
  perSide?: boolean;
  start?: StartSide | '' | null;
  firstSide?: PlanSide | '' | null;
  unit?: PlanUnit | null;
  restBetweenSidesSeconds?: string;
  restAfterSeconds?: string;
  note?: string;
  sets?: RawDose[];
  name?: string;
  roundCount?: string;
  sideSequence?: SideSequence | null;
  transition?: string;
  restBetweenRoundsSeconds?: string;
  members?: RawMember[];
}

export interface RawPlanDraft {
  formatVersion?: 1;
  name: string;
  purpose: string;
  rationale: string;
  items: RawPlanItem[];
}

export interface BuiltinPlan {
  key: string;
  name: string;
  revisionId: string | null;
  added: boolean;
}

export interface PlanListItem {
  revisionId: string;
  planId: string;
  status: PlanStatus;
  draftKind: DraftKind | null;
  name: string;
  displayName: string;
  baseNumber: number | null;
  planCode: string | null;
  versionLabel: string;
  activeRevisionId: string | null;
  activePlanCode: string | null;
  isComplete: boolean;
  issueCount: number;
  occurrenceCount: number;
  isBuiltin: boolean;
  editVersion: number;
  createdAt: string;
  updatedAt: string;
  activatedAt: string | null;
}

export interface PlanIssue {
  code: string;
  severity: 'error' | 'warning';
  path: string;
  itemId: string | null;
  field: string | null;
  message: string;
}

export interface PlanDiffEntry {
  kind: 'added' | 'removed' | 'modified';
  category: 'structure' | 'dose' | 'text';
  path: string;
  itemId: string | null;
  label: string;
  before: unknown;
  after: unknown;
  beforeText: string;
  afterText: string;
  structural: boolean;
}

export interface PlanOccurrence {
  position: number;
  groupId: string | null;
  groupName: string | null;
  round: number | null;
  batchSide: PlanSide | null;
  actionId: string;
  phase: PlanPhase;
  exerciseName: string;
  side: PlanSide | null;
  mode: 'whole' | 'separate_sides' | { alternating: { perSide: boolean; start: StartSide } };
  sets: { order: number; value: number | null; note: string; restAfterSeconds: number }[];
  unit: PlanUnit;
  note: string;
  restAfterSeconds: number;
  restBoundary: 'member' | 'side_switch' | 'round' | 'action_exit' | 'group_exit';
  transition?: string;
}

export interface PlanPreview {
  revisionId: string;
  editVersion: number;
  previewToken: string;
  name: string;
  baseNumber: number | null;
  planCode: string | null;
  canActivate: boolean;
  issues: PlanIssue[];
  diff: PlanDiffEntry[];
  occurrences: PlanOccurrence[];
}

export interface PlanEditorData {
  summary: PlanListItem;
  draft: RawPlanDraft;
  activeRevisionId: string | null;
  versionLabel: string;
  issues: PlanIssue[];
  diff: PlanDiffEntry[];
  occurrences: PlanOccurrence[];
  originalFileName: string | null;
}

declare module './desktop' {
  interface Commands {
    list_plans: { request: { rootToken: string }; response: PlanListItem[] };
    list_builtin_plans: { request: { rootToken: string }; response: BuiltinPlan[] };
    set_builtin_plan: { request: { rootToken: string; key: string; revisionId: string | null }; response: null };
    get_plan: { request: { rootToken: string; revisionId: string }; response: PlanEditorData };
    create_plan: { request: { rootToken: string; draft: RawPlanDraft }; response: PlanEditorData };
    copy_plan: { request: { rootToken: string; revisionId: string }; response: PlanEditorData };
    upgrade_plan: { request: { rootToken: string; planId: string }; response: PlanEditorData };
    save_plan: {
      request: { rootToken: string; revisionId: string; editVersion: number; draft: RawPlanDraft };
      response: PlanEditorData;
    };
    preview_plan: {
      request: { rootToken: string; revisionId: string; editVersion: number; draft?: RawPlanDraft | null };
      response: PlanPreview;
    };
    activate_plan: {
      request: { rootToken: string; revisionId: string; editVersion: number; previewToken: string };
      response: PlanListItem;
    };
    discard_plan: {
      request: { rootToken: string; revisionId: string; editVersion: number };
      response: null;
    };
    list_plan_revisions: {
      request: { rootToken: string; planId: string };
      response: PlanListItem[];
    };
  }
}

export const PHASE_LABELS: Record<PlanPhase, string> = {
  preparation: '准备',
  main: '主训练',
  cooldown: '放松',
};

export const UNIT_LABELS: Record<PlanUnit, string> = {
  reps: '次',
  seconds: '秒',
  minutes: '分钟',
  breaths: '呼吸',
  free: '自由',
};

export const SIDE_LABELS: Record<PlanSide, string> = {
  left: '左侧',
  right: '右侧',
};

export const START_LABELS: Record<StartSide, string> = {
  left: '先左',
  right: '先右',
  either: '任选',
};

export const MODE_LABELS: Record<ExecutionMode, string> = {
  whole: '整体完成',
  separate_sides: '分侧完成',
  alternating: '左右交替',
};

export const SEQUENCE_LABELS: Record<SideSequence, string> = {
  member_each_side: '逐个成员完成',
  same_side_then_switch: '每轮同侧完成各成员后换侧',
  all_rounds_then_switch: '完成全部轮次后换侧',
};

export const STATUS_LABELS: Record<PlanStatus, string> = {
  draft: '草稿',
  active: '已启用',
  superseded: '历史版本',
};

export const DIFF_KIND_LABELS: Record<PlanDiffEntry['kind'], string> = {
  added: '新增',
  removed: '删除',
  modified: '修改',
};

export const DIFF_CATEGORY_LABELS: Record<PlanDiffEntry['category'], string> = {
  structure: '结构',
  dose: '训练量',
  text: '文字',
};

export const BOUNDARY_LABELS: Record<PlanOccurrence['restBoundary'], string> = {
  member: '组内动作间休息',
  side_switch: '换侧休息',
  round: '轮间休息',
  action_exit: '动作后休息',
  group_exit: '动作组后休息',
};

let sequence = 0;
export function nodeId(prefix: string): string {
  sequence += 1;
  const uuid = globalThis.crypto?.randomUUID?.();
  return uuid ? `${prefix}-${uuid}` : `${prefix}-${Date.now().toString(36)}-${sequence}`;
}

export function newDose(): RawDose {
  return { id: nodeId('dose'), value: '', note: '', restAfterSeconds: '' };
}

export interface ExerciseSelection {
  exerciseRef: string;
  exerciseName: string;
}

export type LibraryTarget =
  | { kind: 'replace-action'; draftKey: string; itemId: string; label: string }
  | { kind: 'replace-member'; draftKey: string; groupId: string; memberId: string; label: string }
  | { kind: 'group-add'; draftKey: string; groupId: string; label: string }
  | { kind: 'append'; draftKey: string; label: string }
  | { kind: 'new' };

export type LibraryChoiceMode = 'target' | 'append-draft' | 'new-plan';

export interface LibrarySelection {
  card: ExerciseCard;
  mode: LibraryChoiceMode;
  target: LibraryTarget;
}

function selectionName(selection: ExerciseSelection | ExerciseCard): string {
  return 'exerciseName' in selection ? selection.exerciseName : selection.name;
}

export function newAction(selection?: ExerciseSelection | ExerciseCard): RawPlanItem {
  return {
    id: nodeId('action'),
    kind: 'action',
    exerciseRef: selection?.exerciseRef ?? null,
    exerciseName: selection ? selectionName(selection) : '',
    phase: null,
    mode: null,
    perSide: false,
    start: null,
    firstSide: null,
    unit: null,
    restBetweenSidesSeconds: '',
    restAfterSeconds: '',
    note: '',
    sets: [newDose()],
  };
}

export function newMember(selection?: ExerciseSelection | ExerciseCard): RawMember {
  return {
    id: nodeId('member'),
    exerciseRef: selection?.exerciseRef ?? null,
    exerciseName: selection ? selectionName(selection) : '',
    mode: null,
    perSide: false,
    start: null,
    unit: null,
    restAfterSeconds: '',
    note: '',
    sets: [newDose()],
  };
}

export function newGroup(members?: RawMember[]): RawPlanItem {
  return {
    id: nodeId('group'),
    kind: 'group',
    name: '',
    phase: null,
    roundCount: '1',
    sideSequence: 'member_each_side',
    firstSide: null,
    transition: '',
    restBetweenSidesSeconds: '',
    restBetweenRoundsSeconds: '',
    restAfterSeconds: '',
    note: '',
    members: members ?? [newMember(), newMember()],
  };
}

export function emptyDraft(): RawPlanDraft {
  return { formatVersion: 1, name: '', purpose: '', rationale: '', items: [] };
}

export function asAction(item: RawPlanItem): Required<Pick<RawPlanItem, 'sets' | 'note' | 'restAfterSeconds' | 'restBetweenSidesSeconds'>> & RawPlanItem {
  return {
    ...item,
    sets: item.sets ?? [],
    note: item.note ?? '',
    restAfterSeconds: item.restAfterSeconds ?? '',
    restBetweenSidesSeconds: item.restBetweenSidesSeconds ?? '',
  };
}

export function asGroup(item: RawPlanItem): Required<Pick<RawPlanItem, 'name' | 'roundCount' | 'sideSequence' | 'transition' | 'restAfterSeconds' | 'restBetweenSidesSeconds' | 'restBetweenRoundsSeconds' | 'note' | 'members'>> & RawPlanItem {
  return {
    ...item,
    name: item.name ?? '',
    roundCount: item.roundCount ?? '',
    sideSequence: item.sideSequence ?? 'member_each_side',
    transition: item.transition ?? '',
    restAfterSeconds: item.restAfterSeconds ?? '',
    restBetweenSidesSeconds: item.restBetweenSidesSeconds ?? '',
    restBetweenRoundsSeconds: item.restBetweenRoundsSeconds ?? '',
    note: item.note ?? '',
    members: item.members ?? [],
  };
}

export function alternatingExplanation(value: string, perSide: boolean, start: StartSide | '' | null | undefined): string {
  const unitHint = value.trim() && !/^\d+$/.test(value.trim()) ? '（当前输入不是非负整数，启用前需修正）' : '';
  if (perSide) return `按每侧计数：按所填次数分别完成左右两侧，换计数方式不改动原数值；到达一侧计一次，回中不计。${unitHint}`;
  const order = start === 'left' ? '每组先左' : start === 'right' ? '每组先右' : '每组可任选起始侧';
  return `按总量计数：左右合计为所填次数，${order}；到达一侧计一次，回中不计。${unitHint}`;
}

export function formatTimestamp(value: string | null): string {
  if (!value) return '未记录';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '时间未识别';
  return new Intl.DateTimeFormat('zh-CN', {
    year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit',
  }).format(date);
}

const doseKeys = new WeakMap<RawDose, string>();
export function doseKey(dose: RawDose): string {
  if (dose.id) return dose.id;
  let key = doseKeys.get(dose);
  if (!key) {
    key = nodeId('dose');
    doseKeys.set(dose, key);
  }
  return key;
}

export function move<T>(list: T[], index: number, delta: number): T[] {
  const target = index + delta;
  if (target < 0 || target >= list.length) return list;
  const next = [...list];
  const [item] = next.splice(index, 1);
  if (item === undefined) return list;
  next.splice(target, 0, item);
  return next;
}

function mergeDoses(target: RawDose[], current: RawDose[]) {
  const live = new Map(current.map(dose => [dose.id, dose]));
  return target.map(dose => (dose.id && live.get(dose.id)) || dose);
}

function mergeMemberInputs(template: RawMember, current: RawMember | undefined): RawMember {
  if (!current) return template;
  return {
    ...current,
    ...template,
    note: current.note,
    restAfterSeconds: current.restAfterSeconds,
    sets: mergeDoses(template.sets, current.sets),
  };
}

function mergeItemInputs(template: RawPlanItem, current: RawPlanItem | undefined): RawPlanItem {
  if (!current || current.kind !== template.kind) return template;
  if (template.kind === 'action') {
    return {
      ...current,
      ...template,
      note: current.note ?? '',
      restAfterSeconds: current.restAfterSeconds ?? '',
      restBetweenSidesSeconds: current.restBetweenSidesSeconds ?? '',
      kind: 'action',
      sets: mergeDoses(template.sets ?? [], current.sets ?? []),
    };
  }
  const liveMembers = new Map((current.members ?? []).map(member => [member.id, member]));
  return {
    ...current,
    phase: template.phase ?? null,
    sideSequence: template.sideSequence ?? null,
    firstSide: template.firstSide ?? null,
    kind: 'group',
    members: (template.members ?? []).map(member => mergeMemberInputs(member, liveMembers.get(member.id))),
  };
}

export function mergeDraftStructure(target: RawPlanDraft, current: RawPlanDraft): RawPlanDraft {
  const liveItems = new Map(current.items.map(item => [item.id, item]));
  return {
    ...current,
    formatVersion: 1,
    name: current.name,
    purpose: current.purpose,
    rationale: current.rationale,
    items: target.items.map(item => mergeItemInputs(item, liveItems.get(item.id))),
  };
}

export class PlanHistory {
  private past: RawPlanDraft[] = [];
  private future: RawPlanDraft[] = [];

  get canUndo(): boolean { return this.past.length > 0; }
  get canRedo(): boolean { return this.future.length > 0; }

  record(before: RawPlanDraft, after: RawPlanDraft): boolean {
    if (JSON.stringify(before) === JSON.stringify(after)) return false;
    this.past.push(before);
    if (this.past.length > 100) this.past.shift();
    this.future = [];
    return true;
  }

  undo(current: RawPlanDraft): RawPlanDraft | null {
    const target = this.past.pop();
    if (!target) return null;
    this.future.push(current);
    return mergeDraftStructure(target, current);
  }

  redo(current: RawPlanDraft): RawPlanDraft | null {
    const target = this.future.pop();
    if (!target) return null;
    this.past.push(current);
    return mergeDraftStructure(target, current);
  }

  clear(): void {
    this.past = [];
    this.future = [];
  }
}

export function listPlans(rootToken: string) {
  return call('list_plans', { rootToken });
}

export function listBuiltinPlans(rootToken: string) {
  return call('list_builtin_plans', { rootToken });
}

export function setBuiltinPlan(rootToken: string, key: string, revisionId: string | null) {
  return call('set_builtin_plan', { rootToken, key, revisionId });
}

export function getPlan(rootToken: string, revisionId: string) {
  return call('get_plan', { rootToken, revisionId });
}

export function createPlan(rootToken: string, draft: RawPlanDraft) {
  return call('create_plan', { rootToken, draft });
}

export function savePlan(rootToken: string, revisionId: string, editVersion: number, draft: RawPlanDraft) {
  return call('save_plan', { rootToken, revisionId, editVersion, draft });
}

export function previewPlan(rootToken: string, revisionId: string, editVersion: number) {
  return call('preview_plan', { rootToken, revisionId, editVersion });
}

export function activatePlan(rootToken: string, revisionId: string, editVersion: number, previewToken: string) {
  return call('activate_plan', { rootToken, revisionId, editVersion, previewToken });
}

export function copyPlan(rootToken: string, revisionId: string) {
  return call('copy_plan', { rootToken, revisionId });
}

export function upgradePlan(rootToken: string, planId: string) {
  return call('upgrade_plan', { rootToken, planId });
}

export function discardPlan(rootToken: string, revisionId: string, editVersion: number) {
  return call('discard_plan', { rootToken, revisionId, editVersion });
}

export function listPlanRevisions(rootToken: string, planId: string) {
  return call('list_plan_revisions', { rootToken, planId });
}
