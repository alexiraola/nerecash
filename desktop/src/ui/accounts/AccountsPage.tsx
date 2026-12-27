import { useEffect } from "react";
import type { ListAccounts } from "../../application/accounts/listAccounts";
import type { Account } from "../../domain/account";
import { formatMoney } from "../../domain/money";
import { useAccounts } from "./useAccounts";

type AccountNode = Account & { children: AccountNode[] };

function buildTree(accounts: readonly Account[]): AccountNode[] {
  const byId = new Map<string, AccountNode>();
  const nodes: AccountNode[] = accounts.map((account) => ({ ...account, children: [] }));
  for (const node of nodes) {
    byId.set(node.id, node);
  }

  const roots: AccountNode[] = [];
  for (const node of nodes) {
    if (node.parentId && byId.has(node.parentId)) {
      byId.get(node.parentId)!.children.push(node);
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
            <div className="account-type">{node.accountType}</div>
            <div
              className={[
                "balance",
                node.balanceCents < 0 ? "negative" : "",
                node.balanceCents === 0 ? "zero" : "",
              ]
                .filter(Boolean)
                .join(" ")}
            >
              {formatMoney(node.balanceCents, currency)}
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

type Props = {
  listAccounts: ListAccounts;
};

export function AccountsPage({ listAccounts }: Props) {
  const { state, refresh } = useAccounts(listAccounts);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const book = state.book;
  const tree = book ? buildTree(book.accounts) : [];

  return (
    <div className="app">
      <header className="header">
        <div>
          <p className="eyebrow">Nerecash</p>
          <h1>Accounts</h1>
          <p className="subtitle">Nested account balances from the ledger engine.</p>
        </div>
        <div className="header-meta">
          <span className="badge">{book?.baseCurrency ?? "—"}</span>
          <button
            className="button"
            type="button"
            onClick={() => void refresh()}
            disabled={state.status === "loading"}
          >
            {state.status === "loading" ? "Loading…" : "Refresh"}
          </button>
        </div>
      </header>

      <main className="panel">
        <div className="panel-head">
          <div className="col-name">Account</div>
          <div className="col-type">Type</div>
          <div className="col-balance">Balance</div>
        </div>

        {state.status === "loading" && <div className="status">Loading accounts…</div>}
        {state.status === "error" && <div className="status error">{state.error}</div>}
        {state.status === "ready" && tree.length === 0 && (
          <div className="status">No accounts yet.</div>
        )}
        {state.status === "ready" && tree.length > 0 && book && (
          <ul className="accounts" aria-live="polite">
            <AccountRows nodes={tree} currency={book.baseCurrency} depth={0} />
          </ul>
        )}
      </main>
    </div>
  );
}
