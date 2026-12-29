import type { AccountsPort, NewAccountInput } from "../ports/accountsPort";

export class CreateAccount {
  constructor(private readonly accounts: AccountsPort) {}

  execute(input: NewAccountInput): Promise<void> {
    return this.accounts.createAccount(input);
  }
}
