import { useCallback, useRef, useState } from 'react';
import { PlanHistory, emptyDraft, newDose, type PlanEditorData, type RawPlanDraft, type PlanPreview, type PlanListItem } from './plans';
export type InspectorTab = 'check' | 'diff' | 'preview';
export function usePlanSession() {
  const [active, setActive] = useState<PlanEditorData | null>(null);
  const [draft, setDraft] = useState<RawPlanDraft>(emptyDraft);
  const [dirty, setDirty] = useState(false);
  const [preview, setPreview] = useState<PlanPreview | null>(null);
  const [revisions, setRevisions] = useState<{ planName: string; items: PlanListItem[] } | null>(null);
  const [inspectorTab, setInspectorTab] = useState<InspectorTab>('check');
  const historyRef = useRef(new PlanHistory());
  const draftSessionRef = useRef(0);
  const [draftSession, setDraftSession] = useState(0);
  const savedDraftJsonRef = useRef<string>('');
  const applyEditor = useCallback((data: PlanEditorData) => {
    draftSessionRef.current += 1;
    setDraftSession(draftSessionRef.current);
    setActive(data);
    setInspectorTab(data.issues.some(issue => issue.severity === 'error') ? 'check' : 'preview');
    const restored = structuredClone(data.draft);
    for (const item of restored.items) {
      for (const owner of item.kind === 'group' ? item.members ?? [] : [item]) {
        for (const dose of owner.sets ?? []) dose.id ||= newDose().id!;
      }
    }
    setDraft(restored);
    savedDraftJsonRef.current = JSON.stringify(restored);
    setDirty(false);
    historyRef.current.clear();
    setRevisions(null);
  }, []);
  function updateDraft(recipe: (current: RawPlanDraft) => RawPlanDraft, structural = false) {
    const next = recipe(draft);
    if (structural) historyRef.current.record(draft, next);
    applyDraft(next);
  }

  function applyDraft(next: RawPlanDraft | null) {
    if (!next) return;
    setDraft(next);
    setDirty(JSON.stringify(next) !== savedDraftJsonRef.current);
    setPreview(null);
  }
  function undo() { applyDraft(historyRef.current.undo(draft)); }
  function redo() { applyDraft(historyRef.current.redo(draft)); }
  function resetSession() {
    draftSessionRef.current += 1;
    setDraftSession(draftSessionRef.current);
    setActive(null);
    setDraft(emptyDraft());
    setDirty(false);
    setPreview(null);
    historyRef.current.clear();
  }
  return { active, setActive, draft, dirty, setDirty, preview, setPreview,
    revisions, setRevisions, inspectorTab, setInspectorTab,
    canUndo: historyRef.current.canUndo, canRedo: historyRef.current.canRedo,
    sessionId: () => draftSessionRef.current, draftSession, resetSession, applyEditor, updateDraft, undo, redo };
}