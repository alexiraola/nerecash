import type { Account, AccountType } from "../../domain/account";
import type { AccountFormState, AccountFormDraft } from "./AccountsState";

const ACCOUNT_TYPES: AccountType[] = ["asset", "liability", "equity", "income", "expense"];

type Props = {
  form: AccountFormState;
  accounts: readonly Account[];
  onClose: () => void;
  onDraftChange: (patch: Partial<AccountFormDraft>) => void;
  onSubmit: () => void;
};

export function NewAccountModal({ form, accounts, onClose, onDraftChange, onSubmit }: Props) {
  const parent = accounts.find((a) => a.id === form.draft.parentId) ?? null;

  return (
    <div
      className="modal-overlay"
      role="dialog"
      aria-modal="true"
      aria-label="New account"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && !form.submitting) onClose();
      }}
    >
      <div className="modal">
        <div className="modal-head">
          <div>
            <h2 className="form-title">New account</h2>
            <p className="form-subtitle">
              {parent ? `Child of ${parent.name}.` : "Top-level account."}
            </p>
          </div>
          <button className="button" type="button" onClick={onClose} disabled={form.submitting}>
            Close
          </button>
        </div>
        <form
          className="account-form"
          onSubmit={(e) => {
            e.preventDefault();
            onSubmit();
          }}
        >
          <label className="field">
            <span>Name *</span>
            <input
              value={form.draft.name}
              onChange={(e) => onDraftChange({ name: e.target.value })}
              required
              maxLength={100}
              placeholder="e.g. Savings"
              autoFocus
            />
          </label>
          <label className="field">
            <span>Code</span>
            <input
              value={form.draft.code}
              onChange={(e) => onDraftChange({ code: e.target.value })}
              maxLength={32}
              placeholder="Optional"
            />
          </label>
          <label className="field field-wide">
            <span>Description</span>
            <input
              value={form.draft.description}
              onChange={(e) => onDraftChange({ description: e.target.value })}
              maxLength={500}
              placeholder="Optional"
            />
          </label>
          <label className="field">
            <span>Parent</span>
            <select
              value={form.draft.parentId}
              onChange={(e) => onDraftChange({ parentId: e.target.value })}
            >
              <option value="">(Top level)</option>
              {accounts.map((account) => (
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
              onChange={(e) => onDraftChange({ accountType: e.target.value as AccountType })}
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
            <button className="button" type="button" onClick={onClose} disabled={form.submitting}>
              Cancel
            </button>
            <button className="button primary" type="submit" disabled={form.submitting}>
              {form.submitting ? "Creating…" : "Create account"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
