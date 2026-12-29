import { useEffect } from "react";
import type { CreateAccount } from "../../application/accounts/createAccount";
import type { ListAccounts } from "../../application/accounts/listAccounts";
import type { Account, AccountType } from "../../domain/account";
import { formatMoney } from "../../domain/money";
import { useAccounts } from "./useAccounts";

type AccountNode = Account & { children: AccountNode[] };

const ACCOUNT_TYPES: AccountType[] = ["asset", "liability", "equity", "income", "expense"];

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
  onNewChild,
}: {
  nodes: AccountNode[];
  currency: string;
  depth: number;
  onNewChild: (accountId: string) => void;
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
              <button
                type="button"
                className="row-action"
                title="Create child account"
                onClick={() => onNewChild(node.id)}
              >
                + child
              </button>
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
              <AccountRows nodes={node.children} currency={currency} depth={depth + 1} onNewChild={onNewChild} />
            </ul>
          )}
        </li>
      ))}
    </>
  );
}

type Props = {
  listAccounts: ListAccounts;
  createAccount: CreateAccount;
};

export function AccountsPage({ listAccounts, createAccount }: Props) {
  const { state, refresh, openCreate, closeForm, updateDraft, submitCreate } =
    useAccounts(listAccounts, createAccount);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const book = state.book;
  const tree = book ? buildTree(book.accounts) : [];
  const form = state.form;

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
          <button className="button" type="button" onClick={() => openCreate()}>
            New account
          </button>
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

      {form.open && (
        <section className="panel form-panel">
          <div className="form-head">
            <div>
              <h2 className="form-title">New account</h2>
              <p className="form-subtitle">
                {form.draft.parentId ? "Creating a child account." : "Creating a top-level account."}
              </p>
            </div>
            <button className="button" type="button" onClick={closeForm} disabled={form.submitting}>
              Cancel
            </button>
          </div>
          <form
            className="account-form"
            onSubmit={(e) => {
              e.preventDefault();
              void submitCreate();
            }}
          >
            <label className="field">
              <span>Name *</span>
              <input
                value={form.draft.name}
                onChange={(e) => updateDraft({ name: e.target.value })}
                required
                maxLength={100}
                placeholder="e.g. Savings"
              />
            </label>
            <label className="field">
              <span>Code</span>
              <input
                value={form.draft.code}
                onChange={(e) => updateDraft({ code: e.target.value })}
                maxLength={32}
                placeholder="Optional"
              />
            </label>
            <label className="field field-wide">
              <span>Description</span>
              <input
                value={form.draft.description}
                onChange={(e) => updateDraft({ description: e.target.value })}
                maxLength={500}
                placeholder="Optional"
              />
            </label>
            <label className="field">
              <span>Parent</span>
              <select
                value={form.draft.parentId}
                onChange={(e) => updateDraft({ parentId: e.target.value })}
              >
                <option value="">(Top level)</option>
                {(book?.accounts ?? []).map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Type</span>
              <select
                value={form.draft.accountType}
                onChange={(e) => updateDraft({ accountType: e.target.value as AccountType })}
              >
                {ACCOUNT_TYPES.map((type) => (
                  <option key={type} value={type}>
                    {type}
                  </option>
                ))}
              </select>
            </label>
            <div className="form-actions">
              {form.error && <div className="form-error">{form.error}</div>}
              <button className="button primary" type="submit" disabled={form.submitting}>
                {form.submitting ? "Creating…" : "Create account"}
              </button>
            </div>
          </form>
        </section>
      )}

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
            <AccountRows nodes={tree} currency={book.baseCurrency} depth={0} onNewChild={openCreate} />
          </ul>
        )}
      </main>
    </div>
  );
}
