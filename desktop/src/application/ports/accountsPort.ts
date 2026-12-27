import type { AccountsBook } from "../../domain/accountsBook";

export interface AccountsPort {
  listAccounts(): Promise<AccountsBook>;
}
