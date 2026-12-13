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

interface Commands {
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

async function call<K extends keyof Commands>(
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
