import { invoke } from "@tauri-apps/api/core";
import { Account } from "../../domain/account";
import type { AccountType, NormalBalance } from "../../domain/account";
import { AccountStatement } from "../../domain/accountStatement";
import type { StatementDirection } from "../../domain/accountStatement";
import { AccountsBook } from "../../domain/accountsBook";
import type { AccountsPort, NewAccountInput } from "../../application/ports/accountsPort";

type AccountRowDto = {
  id: string;
  name: string;
  parent_id: string | null;
  account_type: string;
  normal_balance: string;
  balance_cents: number;
};

type AccountsViewDto = {
  base_currency: string;
  accounts: AccountRowDto[];
};

type AccountStatementEntryDto = {
  transaction_id: string;
  date: string;
  description: string;
  destination: string;
  direction: string;
  amount_cents: number;
  balance_cents: number;
};

type AccountStatementViewDto = {
  account_name: string;
  base_currency: string;
  entries: AccountStatementEntryDto[];
};

export class TauriAccounts implements AccountsPort {
  async listAccounts(): Promise<AccountsBook> {
    const view = await invoke<AccountsViewDto>("list_accounts");
    return new AccountsBook(
      view.base_currency,
      view.accounts.map(
        (row) =>
          new Account({
            id: row.id,
            name: row.name,
            parentId: row.parent_id,
            accountType: row.account_type as AccountType,
            normalBalance: row.normal_balance as NormalBalance,
            balanceCents: row.balance_cents,
          }),
      ),
    );
  }

  async createAccount(input: NewAccountInput): Promise<void> {
    await invoke("create_account", {
      input: {
        name: input.name,
        code: input.code,
        description: input.description,
        parent_id: input.parentId,
        account_type: input.accountType,
      },
    });
  }

  async listAccountStatement(accountName: string): Promise<AccountStatement> {
    const view = await invoke<AccountStatementViewDto>("list_account_statement", {
      accountName,
    });
    return new AccountStatement(
      view.account_name,
      view.base_currency,
      view.entries.map((entry) => ({
        transactionId: entry.transaction_id,
        date: entry.date,
        description: entry.description,
        destination: entry.destination,
        direction: entry.direction as StatementDirection,
        amountCents: entry.amount_cents,
        balanceCents: entry.balance_cents,
      })),
    );
  }
}
