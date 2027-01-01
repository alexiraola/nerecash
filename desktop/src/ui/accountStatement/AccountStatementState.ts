import type { AccountStatement } from "../../domain/accountStatement";

export type AccountStatementStatus = "loading" | "ready" | "error";

export class AccountStatementState {
  private constructor(
    readonly status: AccountStatementStatus,
    readonly statement: AccountStatement | null,
    readonly error: string | null,
  ) {}

  static loading(): AccountStatementState {
    return new AccountStatementState("loading", null, null);
  }

  loaded(statement: AccountStatement): AccountStatementState {
    return new AccountStatementState("ready", statement, null);
  }

  failed(error: string): AccountStatementState {
    return new AccountStatementState("error", null, error);
  }
}
