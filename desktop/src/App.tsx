import "./App.css";
import { ListAccounts } from "./application/accounts/listAccounts";
import { TauriAccounts } from "./infrastructure/tauri/accountsTauri";
import { AccountsPage } from "./ui/accounts/AccountsPage";

const accountsPort = new TauriAccounts();
const listAccounts = new ListAccounts(accountsPort);

function App() {
  return <AccountsPage listAccounts={listAccounts} />;
}

export default App;
