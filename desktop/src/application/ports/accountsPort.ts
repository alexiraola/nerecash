import type { AccountsBook } from "../../domain/accountsBook";
import type { AccountType } from "../../domain/account";

export type NewAccountInput = {
  name: string;
  code: string | null;
  description: string | null;
  parentId: string | null;
  accountType: AccountType;
};

export interface AccountsPort {
  listAccounts(): Promise<AccountsBook>;
  createAccount(input: NewAccountInput): Promise<void>;
}
