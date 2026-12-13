import { invoke, isTauri } from '@tauri-apps/api/core';

export interface AppInfo {
  appVersion: string;
  platform: string;
}

export interface CommandError {
  code: string;
  message: string;
  field?: string;
}

type ReadyRoot = { state: 'ready'; rootToken: string; displayName: string };
export type RootState = { state: 'unselected' } | ReadyRoot;
export type RootMode = 'create' | 'open';

export type ImageRef =
  | { kind: 'bundled'; key: string; size: 'thumbnail' | 'original' }
  | { kind: 'custom' | 'frozen'; handle: string }
  | { kind: 'unavailable'; reason: string };

export interface ExerciseCard {
  exerciseRef: string;
  name: string;
  primaryAreas: string[];
  position: string;
  thumbnail: ImageRef;
}

export interface ExerciseDetail extends ExerciseCard {
  original: ImageRef;
  caption: string;
  purpose: string;
  startingPosition: string;
  steps: { order: number; text: string }[];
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
}

interface ExerciseSearch {
  rootToken: string;
  query: string;
  area: string | null;
  cursor: string | null;
  limit: number;
}

export interface Preferences {
  theme: 'system' | 'light' | 'dark';
  scalePercent: number | null;
}

export function message(error: unknown): string {
  return commandError(error).message;
}

export interface Commands {
  get_preferences: { request: Record<string, never>; response: Preferences };
  save_preferences: { request: Preferences; response: null };
  list_exercises: {
    request: ExerciseSearch;
    response: { items: ExerciseCard[]; nextCursor: string | null };
  };
  get_exercise: { request: { rootToken: string; exerciseRef: string }; response: ExerciseDetail };
  get_exercise_image: { request: Extract<ImageRef, { kind: 'bundled' }>; response: ArrayBuffer };
  get_app_info: { request: Record<string, never>; response: AppInfo };
  get_root_state: { request: Record<string, never>; response: RootState };
  select_root: {
    request: { mode: RootMode; expectedRootToken: string | null };
    response: { outcome: 'cancelled' } | { outcome: 'selected'; root: ReadyRoot };
  };
}

function commandError(error: unknown): CommandError {
  if (typeof error === 'object' && error !== null &&
      'code' in error && typeof error.code === 'string' &&
      'message' in error && typeof error.message === 'string') {
    const result: CommandError = { code: error.code, message: error.message };
    if ('field' in error && typeof error.field === 'string') result.field = error.field;
    return result;
  }
  return { code: 'IPC_FAILED', message: '无法与桌面应用通信，请重新打开应用。' };
}

export async function call<K extends keyof Commands>(
  command: K, request: Commands[K]['request'],
): Promise<Commands[K]['response']> {
  if (!isTauri()) {
    throw { code: 'NO_DESKTOP', message: '请从桌面应用打开，浏览器无法连接本机服务。' };
  }
  try {
    return await invoke<Commands[K]['response']>(command, { request });
  } catch (error) {
    throw commandError(error);
  }
}

export function getAppInfo() {
  return call('get_app_info', {});
}

export function getRootState() {
  return call('get_root_state', {});
}

export function selectRoot(mode: RootMode, expectedRootToken: string | null) {
  return call('select_root', { mode, expectedRootToken });
}

export function listExercises(request: ExerciseSearch) {
  return call('list_exercises', request);
}

export function getExercise(rootToken: string, exerciseRef: string) {
  return call('get_exercise', { rootToken, exerciseRef });
}

export type ResolvedImage = { url: string; release: () => void } | { reason: string };

export async function resolveImage(ref: ImageRef): Promise<ResolvedImage> {
  if (ref.kind === 'unavailable') return { reason: ref.reason };
  if (ref.kind !== 'bundled') {
    return { reason: ref.kind === 'frozen' ? '历史示意图不可用。' : '自定义示意图不可用。' };
  }
  try {
    const bytes = await call('get_exercise_image', ref);
    const url = URL.createObjectURL(new Blob([bytes], { type: 'image/png' }));
    return { url, release: () => URL.revokeObjectURL(url) };
  } catch {
    return { reason: '无法读取示意图，仍可阅读文字指导。' };
  }
}
