import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";
import "./App.css";
import type { AccountRow, AccountsView, ApiError } from "./types";

type AccountNode = AccountRow & { children: AccountNode[] };

function formatMoney(cents: number, currency: string): string {
  const sign = cents < 0 ? "-" : "";
  const abs = Math.abs(cents);
  const major = Math.floor(abs / 100);
  const minor = String(abs % 100).padStart(2, "0");
  const grouped = String(major).replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  return `${sign}${grouped}.${minor} ${currency}`;
}

function buildTree(accounts: AccountRow[]): AccountNode[] {
  const byId = new Map<string, AccountNode>();
  const nodes: AccountNode[] = accounts.map((account) => ({ ...account, children: [] }));
  for (const node of nodes) {
    byId.set(node.id, node);
  }

  const roots: AccountNode[] = [];
  for (const node of nodes) {
    if (node.parent_id && byId.has(node.parent_id)) {
      byId.get(node.parent_id)!.children.push(node);
    } else {
      roots.push(node);
    }
  }

  const sortNodes = (items: AccountNode[]) => {
    items.sort((a, b) => a.name.localeCompare(b.name));
    for (const item of items) {
      sortNodes(item.children);
    }
  };
  sortNodes(roots);
  return roots;
}

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) {
    const apiError = error as Partial<ApiError>;
    if (apiError.code && apiError.message) {
      return `${apiError.code}: ${apiError.message}`;
    }
    if (typeof apiError.message === "string") return apiError.message;
  }
  return "Failed to load accounts";
}

function AccountRows({
  nodes,
  currency,
  depth,
}: {
  nodes: AccountNode[];
  currency: string;
  depth: number;
}) {
  return (
    <>
      {nodes.map((node) => (
        <li key={node.id}>
          <div className="account-row" style={{ paddingLeft: 20 + depth * 24 }}>
            <div className="name-wrap">
              <span className="tree-marker">{depth === 0 ? "" : "↳"}</span>
              <span className="account-name" title={node.name}>
                {node.name}
              </span>
            </div>
            <div className="account-type">{node.account_type}</div>
            <div
              className={[
                "balance",
                node.balance_cents < 0 ? "negative" : "",
                node.balance_cents === 0 ? "zero" : "",
              ]
                .filter(Boolean)
                .join(" ")}
            >
              {formatMoney(node.balance_cents, currency)}
            </div>
          </div>
          {node.children.length > 0 && (
            <ul className="account-children">
              <AccountRows nodes={node.children} currency={currency} depth={depth + 1} />
            </ul>
          )}
        </li>
      ))}
    </>
  );
}

function App() {
  const [view, setView] = useState<AccountsView | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const loadAccounts = async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<AccountsView>("list_accounts");
      setView(result);
    } catch (err) {
      setError(errorMessage(err));
      setView(null);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadAccounts();
  }, []);

  const tree = useMemo(() => buildTree(view?.accounts ?? []), [view]);

  return (
    <div className="app">
      <header className="header">
        <div>
          <p className="eyebrow">Nerecash</p>
          <h1>Accounts</h1>
          <p className="subtitle">Nested account balances from the ledger engine.</p>
        </div>
        <div className="header-meta">
          <span className="badge">{view?.base_currency ?? "—"}</span>
          <button className="button" type="button" onClick={() => void loadAccounts()} disabled={loading}>
            {loading ? "Loading…" : "Refresh"}
          </button>
        </div>
      </header>

      <main className="panel">
        <div className="panel-head">
          <div className="col-name">Account</div>
          <div className="col-type">Type</div>
          <div className="col-balance">Balance</div>
        </div>

        {loading && <div className="status">Loading accounts…</div>}
        {!loading && error && <div className="status error">{error}</div>}
        {!loading && !error && tree.length === 0 && <div className="status">No accounts yet.</div>}
        {!loading && !error && tree.length > 0 && view && (
          <ul className="accounts" aria-live="polite">
            <AccountRows nodes={tree} currency={view.base_currency} depth={0} />
          </ul>
        )}
      </main>
    </div>
  );
}

export default App;
