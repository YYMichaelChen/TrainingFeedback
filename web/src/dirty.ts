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
  const sources: Record<string,string> = {plan:'计划与交接',history:'历史反馈与备注',page:'当前页面'};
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
    for (const [index, entry] of pending.entries()) {
      const line = document.createElement('p');
      line.textContent = sources[entry.scope] + (entry.save ? ' · ' + entry.save.label : ' · 请返回处理，不会自动提交');
      dialog.insertBefore(line, row);
      if (entry.save) choice(entry.save.label + (pending.length === 1 ? '并' + action : '并返回'), String(index));
    }
    choice('放弃未保存输入并' + action, 'discard');
    document.body.append(dialog);
    const closed = new Promise<void>(resolve => dialog.onclose = () => resolve());
    dialog.showModal();
    await closed;
    if (dialog.returnValue === 'discard') return true;
    if (!dialog.returnValue) return false;
    const entry = pending[Number(dialog.returnValue)];
    if (!entry?.save || !Array.from(edits.values()).includes(entry)) return false;
    const saved = await entry.save.run();
    return saved && pending.length === 1;
  } finally {
    deciding = false;
    dialog.remove();
  }
}