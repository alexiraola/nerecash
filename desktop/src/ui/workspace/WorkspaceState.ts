export type Tab =
  | { kind: "accounts"; id: "accounts"; title: "Accounts" }
  | { kind: "account-statement"; id: string; accountName: string; title: string };

export class WorkspaceState {
  private constructor(
    readonly tabs: readonly Tab[],
    readonly activeTabId: string,
  ) {}

  static initial(): WorkspaceState {
    return new WorkspaceState([{ kind: "accounts", id: "accounts", title: "Accounts" }], "accounts");
  }

  activate(tabId: string): WorkspaceState {
    if (!this.tabs.some((t) => t.id === tabId)) return this;
    return new WorkspaceState(this.tabs, tabId);
  }

  openAccount(accountName: string): WorkspaceState {
    const id = `account:${accountName}`;
    const existing = this.tabs.find((t) => t.id === id);
    if (existing) {
      return new WorkspaceState(this.tabs, id);
    }
    const tab: Tab = { kind: "account-statement", id, accountName, title: accountName };
    return new WorkspaceState([...this.tabs, tab], id);
  }

  close(tabId: string): WorkspaceState {
    if (tabId === "accounts") return this;
    const tabs = this.tabs.filter((t) => t.id !== tabId);
    if (tabs.length === this.tabs.length) return this;
    const activeTabId = this.activeTabId === tabId ? tabs[tabs.length - 1].id : this.activeTabId;
    return new WorkspaceState(tabs, activeTabId);
  }
}
