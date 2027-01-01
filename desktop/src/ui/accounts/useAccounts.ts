import { useCallback, useState } from "react";
import type { ListAccounts } from "../../application/accounts/listAccounts";
import type { CreateAccount } from "../../application/accounts/createAccount";
import { AccountsState } from "./AccountsState";
import type { AccountFormDraft } from "./AccountsState";

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === "string") {
      const code = (error as { code?: unknown }).code;
      return typeof code === "string" ? `${code}: ${message}` : message;
    }
  }
  return "Something went wrong";
}

export function useAccounts(listAccounts: ListAccounts, createAccount: CreateAccount) {
  const [state, setState] = useState<AccountsState>(AccountsState.loading());

  const refresh = useCallback(async () => {
    setState((current) => AccountsState.loading(current.form, current.selectedAccountId));
    try {
      const book = await listAccounts.execute();
      setState((current) => current.loaded(book));
    } catch (error) {
      setState((current) => current.failed(errorMessage(error)));
    }
  }, [listAccounts]);

  const selectAccount = useCallback((accountId: string) => {
    setState((current) => current.select(accountId));
  }, []);

  const openCreate = useCallback((parentId = "") => {
    setState((current) => current.openCreate(parentId));
  }, []);

  const closeForm = useCallback(() => {
    setState((current) => current.closeForm());
  }, []);

  const updateDraft = useCallback((patch: Partial<AccountFormDraft>) => {
    setState((current) => current.updateDraft(patch));
  }, []);

  const submitCreate = useCallback(async () => {
    const d = state.form.draft;
    setState((current) => current.submitForm());
    try {
      await createAccount.execute({
        name: d.name,
        code: d.code.trim() === "" ? null : d.code,
        description: d.description.trim() === "" ? null : d.description,
        parentId: d.parentId === "" ? null : d.parentId,
        accountType: d.accountType,
      });
      const book = await listAccounts.execute();
      setState((current) => current.closeForm().loaded(book));
    } catch (error) {
      setState((current) => current.formError(errorMessage(error)));
    }
  }, [state.form.draft, createAccount, listAccounts]);

  return { state, refresh, selectAccount, openCreate, closeForm, updateDraft, submitCreate };
}
