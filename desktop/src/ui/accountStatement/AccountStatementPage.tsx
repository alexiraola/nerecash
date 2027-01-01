import { useEffect, useRef } from "react";
import type { ListAccountStatement } from "../../application/accounts/listAccountStatement";
import { formatMoney } from "../../domain/money";
import { useAccountStatement } from "./useAccountStatement";

type Props = {
  accountName: string;
  listAccountStatement: ListAccountStatement;
};

export function AccountStatementPage({ accountName, listAccountStatement }: Props) {
  const { state, refresh } = useAccountStatement(listAccountStatement, accountName);
  const bodyRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (state.status !== "ready") return;
    const el = bodyRef.current;
    if (!el) return;
    const scrollToBottom = () => {
      el.scrollTop = el.scrollHeight;
      const rows = el.querySelectorAll("tbody tr");
      const last = rows[rows.length - 1];
      if (last) last.scrollIntoView({ block: "end" });
    };
    requestAnimationFrame(() => {
      requestAnimationFrame(scrollToBottom);
    });
    setTimeout(scrollToBottom, 60);
  }, [state.status, state.statement]);

  const statement = state.statement;

  return (
    <div className="tab-content">
      <header className="toolbar">
        <div className="toolbar-left">
          <div className="app-title">
            <span className="eyebrow">Account</span>
            <h1>{accountName}</h1>
          </div>
        </div>
        <div className="toolbar-actions">
          <span className="badge" title="Base currency">
            {statement?.baseCurrency ?? "—"}
          </span>
        </div>
      </header>

      <main className="panel accounts-panel">
        <div className="panel-body" ref={bodyRef}>
          {state.status === "loading" && <div className="status">Loading transactions…</div>}
          {state.status === "error" && <div className="status error">{state.error}</div>}
          {state.status === "ready" && statement && statement.entries.length === 0 && (
            <div className="status">No transactions for this account.</div>
          )}
          {state.status === "ready" && statement && statement.entries.length > 0 && (
            <table className="statement-table">
              <thead>
                <tr>
                  <th className="col-date">Date</th>
                  <th className="col-desc">Description</th>
                  <th className="col-transfer">Transfer</th>
                  <th className="col-amount">Debit</th>
                  <th className="col-amount">Credit</th>
                  <th className="col-balance">Balance</th>
                </tr>
              </thead>
              <tbody>
                {statement.entries.map((entry, index) => (
                  <tr key={`${entry.transactionId}-${index}`}>
                    <td className="col-date">{entry.date}</td>
                    <td className="col-desc" title={entry.description}>
                      {entry.description}
                    </td>
                    <td className="col-transfer" title={entry.destination}>
                      {entry.destination}
                    </td>
                    <td className="col-amount amount">
                      {entry.direction === "debit"
                        ? formatMoney(entry.amountCents, statement.baseCurrency)
                        : ""}
                    </td>
                    <td className="col-amount amount">
                      {entry.direction === "credit"
                        ? formatMoney(entry.amountCents, statement.baseCurrency)
                        : ""}
                    </td>
                    <td
                      className={[
                        "col-balance",
                        "balance",
                        entry.balanceCents < 0 ? "negative" : "",
                        entry.balanceCents === 0 ? "zero" : "",
                      ]
                        .filter(Boolean)
                        .join(" ")}
                    >
                      {formatMoney(entry.balanceCents, statement.baseCurrency)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </main>

      <footer className="statusbar">
        <span>
          {statement ? `${statement.entries.length} transaction${statement.entries.length === 1 ? "" : "s"}` : " "}
        </span>
        <span className="statusbar-right">{accountName}</span>
      </footer>
    </div>
  );
}
