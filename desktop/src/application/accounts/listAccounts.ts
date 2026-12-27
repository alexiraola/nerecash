import type { AccountsBook } from "../../domain/accountsBook";
import type { AccountsPort } from "../ports/accountsPort";

export class ListAccounts {
  constructor(private readonly accounts: AccountsPort) {}

  execute(): Promise<AccountsBook> {
    return this.accounts.listAccounts();
  }
}
