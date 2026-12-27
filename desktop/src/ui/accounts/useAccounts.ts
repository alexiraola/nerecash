import { useCallback, useState } from "react";
import type { ListAccounts } from "../../application/accounts/listAccounts";
import { AccountsState } from "./AccountsState";

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === "string") {
      const code = (error as { code?: unknown }).code;
      return typeof code === "string" ? `${code}: ${message}` : message;
    }
  }
  return "Failed to load accounts";
}

export function useAccounts(listAccounts: ListAccounts) {
  const [state, setState] = useState<AccountsState>(AccountsState.loading());

  const refresh = useCallback(async () => {
    setState(AccountsState.loading());
    try {
      const book = await listAccounts.execute();
      setState(AccountsState.loading().loaded(book));
    } catch (error) {
      setState(AccountsState.loading().failed(errorMessage(error)));
    }
  }, [listAccounts]);

  return { state, refresh };
}
