import { createContext, useContext, useLayoutEffect } from 'react';

export const EditScope = createContext('page');
const edits = new Map<symbol, string>();
export function hasEdits(scope?: string) {
  return scope ? Array.from(edits.values()).includes(scope) : edits.size !== 0;
}
export function hasEditsExcept(excludeScope: string) {
  for (const scope of edits.values()) {
    if (scope !== excludeScope) return true;
  }
  return false;
}
export function useDirty(dirty: boolean) {
  const scope = useContext(EditScope);
  useLayoutEffect(() => {
    if (!dirty) return;
    const id = Symbol();
    edits.set(id, scope);
    return () => { edits.delete(id); };
  }, [dirty, scope]);
}
