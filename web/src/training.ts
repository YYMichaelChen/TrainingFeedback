import type { ExerciseDetail } from './desktop';

export const outcomes = {
  completed: '按计划完成',
  exceeded: '超额完成',
  partial: '部分完成',
  not_completed: '未完成',
} as const;
export const statuses = {
  open: '训练中',
  paused: '已暂停',
  completed: '完成',
  partial: '部分完成',
  aborted: '已中止',
} as const;
export const reasons = {
  discomfort: '身体不适',
  pain_or_injury: '疼痛或受伤',
  urgent_interruption: '临时急事',
  insufficient_time: '时间不足',
  other: '其他',
} as const;
export const units = {
  reps: '次',
  minutes: '分钟',
  seconds: '秒',
  breaths: '呼吸',
  free: '自由',
} as const;
export const sides = { left: '左侧', right: '右侧', either: '任选' } as const;
export const phases = { preparation: '准备', main: '主训练', cooldown: '放松' } as const;
export const boundaries = {
  member: '组内动作间',
  side_switch: '换侧',
  round: '轮间',
  action_exit: '动作后',
  group_exit: '动作组后',
} as const;

export function label<T extends string>(labels: Record<T, string>, key: T) {
  return labels[key] ?? '未知状态';
}

export type Outcome = keyof typeof outcomes;
export type Status = keyof typeof statuses;
export type EndedStatus = 'completed' | 'partial' | 'aborted';
export type Side = 'left' | 'right';
export type StartSide = Side | 'either';
export type Reason = keyof typeof reasons;
export type Unit = keyof typeof units;
export type Phase = keyof typeof phases;
export type RestBoundary = keyof typeof boundaries;
export type RecordingScope = 'total' | 'sides';
export type ExecutionMode =
  | 'whole'
  | 'separate_sides'
  | { alternating: { perSide: boolean; start: StartSide } };

export type Dose = {
  order: number;
  value: number | null;
  note: string;
  restAfterSeconds: number;
};

export type Step = {
  position: number;
  name: string;
  phase: Phase;
  group: string | null;
  round: number | null;
  side: Side | null;
  mode: ExecutionMode;
  unit: Unit;
  sets: Dose[];
  note: string;
  rest: number;
  boundary: RestBoundary;
  transition: string | null;
};

export type ProgressItem = {
  position: number;
  name: string;
  side: Side | null;
  round: number | null;
  outcome: Outcome | null;
};

export type Actual = {
  value: number | null;
  unit: Unit;
  side: Side | null;
  note: string;
  plannedSetOrder?: number;
  recordingScope?: RecordingScope;
};

export type ActualSet = Actual & {
  order: number;
  provenance: 'prescription_confirmed' | 'user_entered';
};

export type ResultRow = {
  outcome: Outcome;
  note: string;
  batchId: string | null;
  recordedAt: string;
  actualSets: ActualSet[];
};

export type SessionView = {
  kind: 'session';
  id: string;
  version: number;
  name: string;
  previous: boolean;
  date: string;
  status: 'open' | 'paused';
  step: Step;
  occurrence: string;
  result: ResultRow | null;
  proposed: EndedStatus | null;
  guidance: ExerciseDetail;
  pausedAt: string | null;
  progress: ProgressItem[];
};

export type HomePlan = {
  revision: string;
  name: string;
  stepCount: number;
  bodyAreas: string[];
};

export type HomeView = { kind: 'home'; plans: HomePlan[] };

export type PreviewView = {
  kind: 'preview';
  revision: string;
  token: string;
  name: string;
  date: string;
  steps: Step[];
};

export type EndedView = {
  kind: 'ended';
  status: EndedStatus;
  name: string;
  date: string;
  totalSteps: number;
  recordedCount: number;
  completedCount: number;
  exceededCount: number;
  partialCount: number;
  notCompletedCount: number;
  startedAt: string | null;
  endedAt: string | null;
  abortReason: Reason | null;
};
export type Round = { kind: 'round'; token: string; steps: Step[] };
export type View = SessionView | HomeView | PreviewView | EndedView;

export type Change =
  | { kind: 'navigate'; position: number }
  | { kind: 'next' | 'previewRound' | 'pause' | 'resume' | 'finish' }
  | { kind: 'record'; occurrence: string; outcome: Outcome; actual: Actual[]; note: string }
  | { kind: 'confirmRound'; token: string }
  | { kind: 'retract'; occurrence: string }
  | { kind: 'retractBatch'; batch: string }
  | { kind: 'abort'; reason: Reason; note: string };

export type Action =
  | { kind: 'home' }
  | { kind: 'preview'; revision: string }
  | { kind: 'start'; revision: string; token: string }
  | { kind: 'update'; id: string; version: number; change: Change };

declare module './desktop' {
  interface Commands {
    training: { request: { rootToken: string; action: Action }; response: View | Round };
  }
}
