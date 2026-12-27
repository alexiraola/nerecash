export type AccountRow = {
  id: string;
  name: string;
  parent_id: string | null;
  account_type: string;
  normal_balance: string;
  balance_cents: number;
};

export type AccountsView = {
  base_currency: string;
  accounts: AccountRow[];
};

export type ApiError = {
  code: string;
  message: string;
};
