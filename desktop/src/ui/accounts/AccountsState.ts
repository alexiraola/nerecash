import type { AccountsBook } from "../../domain/accountsBook";
import type { AccountType } from "../../domain/account";

export type AccountsStatus = "loading" | "ready" | "error";

export type AccountFormDraft = {
  name: string;
  code: string;
  description: string;
  parentId: string;
  accountType: AccountType;
};

export type AccountFormState = {
  open: boolean;
  submitting: boolean;
  error: string | null;
  draft: AccountFormDraft;
};

export function emptyDraft(parentId = ""): AccountFormDraft {
  return {
    name: "",
    code: "",
    description: "",
    parentId,
    accountType: "asset",
  };
}

const closedForm: AccountFormState = {
  open: false,
  submitting: false,
  error: null,
  draft: emptyDraft(),
};

export class AccountsState {
  private constructor(
    readonly status: AccountsStatus,
    readonly book: AccountsBook | null,
    readonly error: string | null,
    readonly form: AccountFormState,
    readonly selectedAccountId: string | null,
  ) {}

  static loading(form: AccountFormState = closedForm, selectedAccountId: string | null = null): AccountsState {
    return new AccountsState("loading", null, null, form, selectedAccountId);
  }

  loaded(book: AccountsBook): AccountsState {
    const selectedAccountId =
      this.selectedAccountId && book.accounts.some((a) => a.id === this.selectedAccountId)
        ? this.selectedAccountId
        : null;
    return new AccountsState("ready", book, null, this.form, selectedAccountId);
  }

  failed(error: string): AccountsState {
    return new AccountsState("error", null, error, this.form, this.selectedAccountId);
  }

  select(accountId: string): AccountsState {
    const selectedAccountId = this.selectedAccountId === accountId ? null : accountId;
    return new AccountsState(this.status, this.book, this.error, this.form, selectedAccountId);
  }

  openCreate(parentId = ""): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      open: true,
      submitting: false,
      error: null,
      draft: emptyDraft(parentId),
    }, this.selectedAccountId);
  }

  closeForm(): AccountsState {
    return new AccountsState(this.status, this.book, this.error, closedForm, this.selectedAccountId);
  }

  updateDraft(patch: Partial<AccountFormDraft>): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      ...this.form,
      error: null,
      draft: { ...this.form.draft, ...patch },
    }, this.selectedAccountId);
  }

  submitForm(): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      ...this.form,
      submitting: true,
      error: null,
    }, this.selectedAccountId);
  }

  formError(error: string): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      ...this.form,
      submitting: false,
      error,
    }, this.selectedAccountId);
  }
}
