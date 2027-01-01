export type StatementDirection = "debit" | "credit";

export type AccountStatementEntry = {
  transactionId: string;
  date: string;
  description: string;
  destination: string;
  direction: StatementDirection;
  amountCents: number;
  balanceCents: number;
};

export class AccountStatement {
  constructor(
    readonly accountName: string,
    readonly baseCurrency: string,
    readonly entries: readonly AccountStatementEntry[],
  ) {}
}
