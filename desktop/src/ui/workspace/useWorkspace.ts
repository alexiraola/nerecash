import { useCallback, useState } from "react";
import { WorkspaceState } from "./WorkspaceState";

export function useWorkspace() {
  const [state, setState] = useState<WorkspaceState>(WorkspaceState.initial());

  const activateTab = useCallback((tabId: string) => {
    setState((current) => current.activate(tabId));
  }, []);

  const openAccount = useCallback((accountName: string) => {
    setState((current) => current.openAccount(accountName));
  }, []);

  const closeTab = useCallback((tabId: string) => {
    setState((current) => current.close(tabId));
  }, []);

  return { state, activateTab, openAccount, closeTab };
}
