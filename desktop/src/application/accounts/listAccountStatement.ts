import type { AccountStatement } from "../../domain/accountStatement";
import type { AccountsPort } from "../ports/accountsPort";

export class ListAccountStatement {
  constructor(private readonly accounts: AccountsPort) {}

  execute(accountName: string): Promise<AccountStatement> {
    return this.accounts.listAccountStatement(accountName);
  }
}
