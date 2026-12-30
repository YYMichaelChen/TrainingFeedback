import { useCallback, useState } from 'react';
import { listPlans, type PlanListItem, type BuiltinPlan } from './plans';

export function usePlanIndex(token: string) {
  const [plans, setPlans] = useState<PlanListItem[]>([]);
  const [builtins, setBuiltins] = useState<BuiltinPlan[]>([]);
  const refreshList = useCallback(async (live?: () => boolean) => {
    const { plans: rows, builtins: defaults } = await listPlans(token);
    if (live && !live()) return;
    setPlans(rows);
    setBuiltins(defaults);
  }, [token]);
  return { plans, builtins, refreshList };
}
