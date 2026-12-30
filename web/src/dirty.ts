import { createContext, useContext, useLayoutEffect } from 'react';

export const EditScope = createContext('page');
type Save = { label: string; run: () => Promise<boolean> };
const edits = new Map<symbol, {scope: string; save?: Save | undefined}>();
export function hasEdits(scope?: string) {
  return scope ? Array.from(edits.values()).some(entry => entry.scope === scope) : edits.size !== 0;
}
export function useDirty(dirty: boolean, save?: Save) {
  const scope = useContext(EditScope);
  useLayoutEffect(() => {
    if (!dirty) return;
    const id = Symbol();
    edits.set(id, {scope, save});
    return () => { edits.delete(id); };
  }, [dirty, scope, save]);
}

let deciding = false;
export async function allowLeave(action: string, except?: string) {
  if (deciding) return false;
  const pending = [...edits.values()].filter(entry => entry.scope !== except);
  if (!pending.length) return true;
  const save = pending.length === 1 ? pending[0]?.save : undefined;
  deciding = true;
  const dialog = document.createElement('dialog');
  try {
    const title = document.createElement('h2');
    title.textContent = action + '前有未保存的输入';
    dialog.setAttribute('aria-label', title.textContent);
    const row = document.createElement('div');
    row.className = 'row';
    dialog.append(title, row);
    function choice(label: string, value: string) {
      const button = document.createElement('button');
      button.textContent = label;
      button.onclick = () => dialog.close(value);
      row.append(button);
    }
    choice('继续编辑', 'cancel');
    if (save) choice(save.label + '并' + action, 'save');
    choice('放弃未保存输入并' + action, 'discard');
    document.body.append(dialog);
    const closed = new Promise<void>(resolve => dialog.onclose = () => resolve());
    dialog.showModal();
    await closed;
    if (dialog.returnValue === 'discard') return true;
    if (dialog.returnValue !== 'save' || !save) return false;
    return await save.run();
  } finally {
    deciding = false;
    dialog.remove();
  }
}