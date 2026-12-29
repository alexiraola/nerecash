import "./App.css";
import { CreateAccount } from "./application/accounts/createAccount";
import { ListAccounts } from "./application/accounts/listAccounts";
import { TauriAccounts } from "./infrastructure/tauri/accountsTauri";
import { AccountsPage } from "./ui/accounts/AccountsPage";

const accountsPort = new TauriAccounts();
const listAccounts = new ListAccounts(accountsPort);
const createAccount = new CreateAccount(accountsPort);

function App() {
  return <AccountsPage listAccounts={listAccounts} createAccount={createAccount} />;
}

export default App;
