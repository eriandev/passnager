use crate::migrations::VaultStatus;
use tauri::State;

/// The one command that answers in every state the app can be in.
///
/// It takes no `DbConn`, and that is the whole reason it exists. Every other command
/// in this crate asks for a connection, so every other command is unreachable in the
/// two states where the vault was refused — which is exactly when the frontend needs
/// an answer. This one reads a value that startup managed unconditionally, so it can
/// say "this build cannot open this vault" instead of leaving the frontend to guess
/// from a state error.
///
/// The verdict is decided once, in `db::init_db`, and never changes while the app is
/// running: the file is not reopened and no migration is applied behind a running
/// session. So this is a read, and it is the reason it is not a `Result` — there is
/// no failure here to report, and a `Result` that can only ever be `Ok` would be a
/// shape the frontend has to unwrap for nothing.
#[tauri::command]
pub fn vault_status(status: State<'_, VaultStatus>) -> VaultStatus {
    status.inner().clone()
}
