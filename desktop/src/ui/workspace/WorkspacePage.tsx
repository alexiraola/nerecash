import type { CreateAccount } from "../../application/accounts/createAccount";
import type { ListAccounts } from "../../application/accounts/listAccounts";
import type { ListAccountStatement } from "../../application/accounts/listAccountStatement";
import { AccountsPage } from "../accounts/AccountsPage";
import { AccountStatementPage } from "../accountStatement/AccountStatementPage";
import { useWorkspace } from "./useWorkspace";

type Props = {
  listAccounts: ListAccounts;
  createAccount: CreateAccount;
  listAccountStatement: ListAccountStatement;
};

export function WorkspacePage({ listAccounts, createAccount, listAccountStatement }: Props) {
  const { state, activateTab, openAccount, closeTab } = useWorkspace();

  return (
    <div className="app">
      <div className="tabbar" role="tablist" aria-label="Open tabs">
        {state.tabs.map((tab) => {
          const active = tab.id === state.activeTabId;
          return (
            <div
              key={tab.id}
              className={["tab", active ? "active" : ""].filter(Boolean).join(" ")}
              role="tab"
              tabIndex={0}
              aria-selected={active}
              onClick={() => activateTab(tab.id)}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  activateTab(tab.id);
                }
              }}
            >
              <span className="tab-title">{tab.title}</span>
              {tab.kind !== "accounts" && (
                <button
                  type="button"
                  className="tab-close"
                  title="Close tab"
                  aria-label={`Close ${tab.title}`}
                  onClick={(e) => {
                    e.stopPropagation();
                    closeTab(tab.id);
                  }}
                >
                  ×
                </button>
              )}
            </div>
          );
        })}
      </div>

      <div className="workspace-body">
        {state.tabs.map((tab) => {
          const active = tab.id === state.activeTabId;
          return (
            <div
              key={tab.id}
              className={["tab-panel", active ? "active" : "hidden"].filter(Boolean).join(" ")}
              role="tabpanel"
              aria-hidden={!active}
            >
              {tab.kind === "accounts" ? (
                <AccountsPage
                  listAccounts={listAccounts}
                  createAccount={createAccount}
                  onOpenAccount={openAccount}
                />
              ) : (
                <AccountStatementPage
                  accountName={tab.accountName}
                  listAccountStatement={listAccountStatement}
                />
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
