import type { AccountsBook } from "../../domain/accountsBook";

export type AccountsStatus = "loading" | "ready" | "error";

export class AccountsState {
  private constructor(
    readonly status: AccountsStatus,
    readonly book: AccountsBook | null,
    readonly error: string | null,
  ) {}

  static loading(): AccountsState {
    return new AccountsState("loading", null, null);
  }

  loaded(book: AccountsBook): AccountsState {
    return new AccountsState("ready", book, null);
  }

  failed(error: string): AccountsState {
    return new AccountsState("error", null, error);
  }
}
