export type AccountType = "asset" | "liability" | "equity" | "income" | "expense";
export type NormalBalance = "debit" | "credit";

export type AccountProps = {
  id: string;
  name: string;
  parentId: string | null;
  accountType: AccountType;
  normalBalance: NormalBalance;
  balanceCents: number;
};

export class Account {
  readonly id: string;
  readonly name: string;
  readonly parentId: string | null;
  readonly accountType: AccountType;
  readonly normalBalance: NormalBalance;
  readonly balanceCents: number;

  constructor(props: AccountProps) {
    this.id = props.id;
    this.name = props.name;
    this.parentId = props.parentId;
    this.accountType = props.accountType;
    this.normalBalance = props.normalBalance;
    this.balanceCents = props.balanceCents;
  }
}
