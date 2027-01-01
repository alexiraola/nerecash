import { useEffect } from "react";
import type { CreateAccount } from "../../application/accounts/createAccount";
import type { ListAccounts } from "../../application/accounts/listAccounts";
import type { Account } from "../../domain/account";
import { formatMoney } from "../../domain/money";
import { useAccounts } from "./useAccounts";
import { NewAccountModal } from "./NewAccountModal";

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
  selectedId,
  onSelect,
  onOpen,
}: {
  nodes: AccountNode[];
  currency: string;
  depth: number;
  selectedId: string | null;
  onSelect: (accountId: string) => void;
  onOpen: (accountName: string) => void;
}) {
  return (
    <>
      {nodes.map((node) => {
        const selected = node.id === selectedId;
        return (
          <li key={node.id}>
            <div
              className={["account-row", selected ? "selected" : ""].filter(Boolean).join(" ")}
              style={{ paddingLeft: 12 + depth * 22 }}
              onClick={() => onSelect(node.id)}
              onDoubleClick={(e) => {
                e.preventDefault();
                window.getSelection()?.removeAllRanges();
                onOpen(node.name);
              }}
              onMouseDown={(e) => {
                if (e.detail > 1) e.preventDefault();
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  onOpen(node.name);
                } else if (e.key === " ") {
                  e.preventDefault();
                  onSelect(node.id);
                }
              }}
              role="button"
              tabIndex={0}
              aria-pressed={selected}
            >
              <div className="name-wrap">
                <span className="tree-marker" aria-hidden="true">
                  {depth === 0 ? "•" : "↳"}
                </span>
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
                <AccountRows
                  nodes={node.children}
                  currency={currency}
                  depth={depth + 1}
                  selectedId={selectedId}
                  onSelect={onSelect}
                  onOpen={onOpen}
                />
              </ul>
            )}
          </li>
        );
      })}
    </>
  );
}

type Props = {
  listAccounts: ListAccounts;
  createAccount: CreateAccount;
  onOpenAccount: (accountName: string) => void;
};

export function AccountsPage({ listAccounts, createAccount, onOpenAccount }: Props) {
  const { state, refresh, selectAccount, openCreate, closeForm, updateDraft, submitCreate } =
    useAccounts(listAccounts, createAccount);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (!state.form.open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !state.form.submitting) closeForm();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [state.form.open, state.form.submitting, closeForm]);

  const book = state.book;
  const tree = book ? buildTree(book.accounts) : [];
  const form = state.form;
  const selected = book?.accounts.find((a) => a.id === state.selectedAccountId) ?? null;

  return (
    <div className="tab-content">
      <header className="toolbar">
        <div className="toolbar-left">
          <div className="app-title">
            <span className="eyebrow">Nerecash</span>
            <h1>Accounts</h1>
          </div>
        </div>
        <div className="toolbar-actions">
          <span className="badge" title="Base currency">
            {book?.baseCurrency ?? "—"}
          </span>
          <button className="button" type="button" onClick={() => openCreate(state.selectedAccountId ?? "")}>
            New account
          </button>
        </div>
      </header>

      <main className="panel accounts-panel">
        <div className="panel-head">
          <div className="col-name">Account</div>
          <div className="col-type">Type</div>
          <div className="col-balance">Balance</div>
        </div>

        <div className="panel-body">
          {state.status === "loading" && <div className="status">Loading accounts…</div>}
          {state.status === "error" && <div className="status error">{state.error}</div>}
          {state.status === "ready" && tree.length === 0 && (
            <div className="status">No accounts yet.</div>
          )}
          {state.status === "ready" && tree.length > 0 && book && (
            <ul className="accounts" aria-label="Accounts">
              <AccountRows
                nodes={tree}
                currency={book.baseCurrency}
                depth={0}
                selectedId={state.selectedAccountId}
                onSelect={selectAccount}
                onOpen={onOpenAccount}
              />
            </ul>
          )}
        </div>
      </main>

      <footer className="statusbar">
        <span>{book ? `${book.accounts.length} account${book.accounts.length === 1 ? "" : "s"}` : " "}</span>
        <span className="statusbar-right">
          {selected ? `Selected: ${selected.name}` : "No selection"}
        </span>
      </footer>

      {form.open && (
        <NewAccountModal
          form={form}
          accounts={book?.accounts ?? []}
          onClose={closeForm}
          onDraftChange={updateDraft}
          onSubmit={() => void submitCreate()}
        />
      )}
    </div>
  );
}
