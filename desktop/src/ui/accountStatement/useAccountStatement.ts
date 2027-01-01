import { useCallback, useState } from "react";
import type { ListAccountStatement } from "../../application/accounts/listAccountStatement";
import { AccountStatementState } from "./AccountStatementState";

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === "string") {
      const code = (error as { code?: unknown }).code;
      return typeof code === "string" ? `${code}: ${message}` : message;
    }
  }
  return "Something went wrong";
}

export function useAccountStatement(listAccountStatement: ListAccountStatement, accountName: string) {
  const [state, setState] = useState<AccountStatementState>(AccountStatementState.loading());

  const refresh = useCallback(async () => {
    setState(AccountStatementState.loading());
    try {
      const statement = await listAccountStatement.execute(accountName);
      setState(AccountStatementState.loading().loaded(statement));
    } catch (error) {
      setState(AccountStatementState.loading().failed(errorMessage(error)));
    }
  }, [listAccountStatement, accountName]);

  return { state, refresh };
}
