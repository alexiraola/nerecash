import "./App.css";
import { CreateAccount } from "./application/accounts/createAccount";
import { ListAccountStatement } from "./application/accounts/listAccountStatement";
import { ListAccounts } from "./application/accounts/listAccounts";
import { TauriAccounts } from "./infrastructure/tauri/accountsTauri";
import { WorkspacePage } from "./ui/workspace/WorkspacePage";

const accountsPort = new TauriAccounts();
const listAccounts = new ListAccounts(accountsPort);
const createAccount = new CreateAccount(accountsPort);
const listAccountStatement = new ListAccountStatement(accountsPort);

function App() {
  return (
    <WorkspacePage
      listAccounts={listAccounts}
      createAccount={createAccount}
      listAccountStatement={listAccountStatement}
    />
  );
}

export default App;
