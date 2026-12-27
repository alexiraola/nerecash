import type { Account } from "./account";

export class AccountsBook {
  constructor(
    readonly baseCurrency: string,
    readonly accounts: readonly Account[],
  ) {}
}
