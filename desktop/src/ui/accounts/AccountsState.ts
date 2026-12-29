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
  ) {}

  static loading(form: AccountFormState = closedForm): AccountsState {
    return new AccountsState("loading", null, null, form);
  }

  loaded(book: AccountsBook): AccountsState {
    return new AccountsState("ready", book, null, this.form);
  }

  failed(error: string): AccountsState {
    return new AccountsState("error", null, error, this.form);
  }

  openCreate(parentId = ""): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      open: true,
      submitting: false,
      error: null,
      draft: emptyDraft(parentId),
    });
  }

  closeForm(): AccountsState {
    return new AccountsState(this.status, this.book, this.error, closedForm);
  }

  updateDraft(patch: Partial<AccountFormDraft>): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      ...this.form,
      error: null,
      draft: { ...this.form.draft, ...patch },
    });
  }

  submitForm(): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      ...this.form,
      submitting: true,
      error: null,
    });
  }

  formError(error: string): AccountsState {
    return new AccountsState(this.status, this.book, this.error, {
      ...this.form,
      submitting: false,
      error,
    });
  }
}
