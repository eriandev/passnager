use crate::migrations::{self, MigrateError, VaultStatus};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, Runtime};
use zeroize::Zeroizing;

pub struct DbConn(pub Mutex<Connection>);

/// The unlocked-vault state: the in-memory DEK that every encrypted row is
/// sealed with.
///
/// The mutex is private so the key can only be read, stored or dropped through
/// the three methods below. That is the whole point of this type: no command
/// should be reaching into the key material, and hiding the field makes that a
/// compile error rather than a convention someone can quietly break.
#[derive(Default)]
pub struct Session(Mutex<Option<Zeroizing<[u8; 32]>>>);

impl Session {
    /// Shared so every rejection reads the same to the frontend.
    const LOCKED: &'static str = "No active session. Unlock first.";

    pub fn new() -> Self {
        Self::default()
    }

    /// The key for the current session, or an error if the vault is locked.
    ///
    /// Takes `&self` and hands back an owned copy, so the DEK a command encrypts
    /// with cannot outlive the borrow of the session and the lock is not held
    /// across the encryption itself.
    pub fn dek(&self) -> Result<Zeroizing<[u8; 32]>, String> {
        self.0
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| Self::LOCKED.to_string())
    }

    /// Errors unless the vault is unlocked, without handing out the key.
    ///
    /// For the commands that read metadata but never touch ciphertext. They are
    /// still reading the vault's contents, so they belong behind the same gate as
    /// the ones that decrypt, but they have no reason to clone a DEK just to find
    /// out whether there is one.
    pub fn require_unlocked(&self) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .map(|_| ())
            .ok_or_else(|| Self::LOCKED.to_string())
    }

    /// Stores `dek` as the session key, replacing any previous one.
    ///
    /// Takes the key already wrapped, so the only place raw DEK bytes exist is
    /// the worker that unwraps them, and they are zeroed the moment this drops.
    pub fn unlock(&self, dek: Zeroizing<[u8; 32]>) {
        *self.0.lock().unwrap() = Some(dek);
    }

    /// Drops the session key. This is what locking the vault means.
    pub fn lock(&self) {
        *self.0.lock().unwrap() = None;
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordEntry {
    pub id: String,
    pub username: String,
    pub url: String,
    pub category_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteEntry {
    pub id: String,
    pub title: String,
    pub color: Option<String>,
    pub category_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MasterPasswordInfo {
    pub salt: Vec<u8>,
    pub wrapped_dek: Vec<u8>,
    pub dek_nonce: Vec<u8>,
}

/// The directory holding the vault and the log file.
///
/// Panics when the OS will not name a config dir: with nowhere to put a
/// vault there is no app to run, and a panic in `setup` is a louder and more
/// honest outcome than a vault that silently appears somewhere else.
pub fn config_dir<R: Runtime>(app: &AppHandle<R>) -> std::path::PathBuf {
    let dir = app
        .path()
        .app_config_dir()
        .expect("failed to get app config dir");
    fs::create_dir_all(&dir).ok();
    dir
}

pub fn db_path<R: Runtime>(app: &AppHandle<R>) -> std::path::PathBuf {
    config_dir(app).join("passnager.db")
}

/// Upper bounds on the vault's plaintext columns, in characters.
///
/// SQLite's `length()` on TEXT counts code points, so these are directly
/// comparable with the `chars().count()` the commands check with — one number,
/// enforced on both sides, and `db::tests` ties them together from the schema's
/// side.
///
/// The values are ordinary UI ceilings rather than a security requirement: none of
/// this data is secret and the frontend already caps what it will type. What the
/// bounds stop is a row growing without limit, which for `url` in particular means
/// a caller deciding how much memory one field costs.
pub const CATEGORY_NAME_MAX_CHARS: usize = 64;
/// Generous for "one emoji": a single grapheme can be several code points, and a
/// ZWJ sequence is several graphemes.
pub const CATEGORY_ICON_MAX_CHARS: usize = 16;
pub const USERNAME_MAX_CHARS: usize = 128;
/// The longest URL anything in the wild accepts in practice.
pub const URL_MAX_CHARS: usize = 2048;
/// A title is a label, not a paragraph: the body is where the note lives, and this
/// is the same ceiling a category name gets.
pub const NOTE_TITLE_MAX_CHARS: usize = 64;
/// The 256 that `notes.content` has always allowed, kept as-is: this one is a
/// product rule the frontend also enforces, not a bound being introduced here.
pub const NOTE_CONTENT_MAX_CHARS: usize = 256;

/// Rejects a metadata value longer than its column allows.
///
/// Upper bound only, and deliberately no lower one: these columns were written
/// without validation for as long as the app existed, so a vault may already hold
/// an empty name or title. Refusing those on update would leave the row
/// un-editable rather than repair it, which is worse than leaving it be. The
/// frontend is where "is this field filled in" belongs.
pub fn check_max_chars(field: &str, value: &str, max: usize) -> Result<(), String> {
    if value.chars().count() > max {
        return Err(format!("{field} must be {max} characters or fewer"));
    }

    Ok(())
}

/// Opens the vault, registers what it found, and returns the verdict.
///
/// The verdict is managed rather than returned only, because the frontend needs to
/// ask for it after the fact: by the time the webview is up, `setup` is long over,
/// and the one question it must be able to answer is whether this build could open
/// the vault at all. `VaultStatus` carries no connection and cannot fail, so it is
/// available in every state including the ones where nothing else is.
///
/// The connection and the session are registered only for a vault that is usable.
/// Leaving them unmanaged otherwise is what makes a refused vault unreachable: a
/// command that asks for `DbConn` finds no state and fails, rather than running
/// against a file this build has already said it cannot read. That is the safe
/// direction to fail in — an unregistered state is loud to the code and silent to
/// the user, and the user is told why by the status instead.
///
/// Generic over the runtime so a test can stand an app up on the mock one and drive
/// this against a real file, rather than against whatever config directory a test
/// app resolves to.
pub fn init_db<R: Runtime>(app: &AppHandle<R>) -> Result<VaultStatus, MigrateError> {
    register(app, &db_path(app))
}

/// The same, against a path given rather than resolved.
///
/// Split out because the decision this makes — which state the app ends up with — has
/// to be testable against a file, and a test cannot hand `init_db` an `AppHandle`
/// whose config directory it knows in advance. It resolves to whatever the mock runtime
/// says, which on Linux is a real path under the user's home that the test would then
/// have to clean up and could collide on.
fn register<R: Runtime>(app: &AppHandle<R>, path: &Path) -> Result<VaultStatus, MigrateError> {
    let (conn, status) = migrations::open(path)?;

    app.manage(status.clone());

    if status == VaultStatus::Current {
        app.manage(DbConn(Mutex::new(conn)));
        app.manage(Session::new());
    }

    Ok(status)
}

pub fn unix_timestamp() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto;
    use rusqlite::Result as SqlResult;
    use std::path::PathBuf;
    use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};
    use tauri::App;

    /// A database at the version this build expects, built by running the migrations
    /// rather than by pasting the schema in. The distinction matters: a fixture built
    /// from a copy of the schema keeps passing after the migrations stop producing
    /// that schema, which is the one drift these tests exist to catch.
    fn in_memory() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        migrations::apply_all(&conn).unwrap();
        conn
    }

    /// The nonce is written as `zeroblob(12)` rather than passed in: it is the same
    /// on every row, and the point of most of these tests is a different column
    /// entirely. Before the `CHECK` landed this fixture used a one byte `x'00'`,
    /// which the constraint now refuses — a reminder that the fixtures were
    /// writing a shape the app never writes.
    fn insert_note(conn: &Connection, id: &str, body: &[u8], color: Option<&str>) -> SqlResult<()> {
        conn.execute(
            "INSERT INTO notes (id, title, encrypted_content, nonce, color, created_at, updated_at) \
            VALUES (?1, 't', ?2, zeroblob(12), ?3, '1', '1')",
            rusqlite::params![id, body, color],
        )
        .map(|_| ())
    }

    fn insert_category(conn: &Connection, id: &str, color: Option<&str>) -> SqlResult<()> {
        conn.execute(
            "INSERT INTO categories (id, name, color) VALUES (?1, 'n', ?2)",
            rusqlite::params![id, color],
        )
        .map(|_| ())
    }

    /// The `notes.encrypted_content` bound is derived from a fact about AES-GCM,
    /// not from a preference: RustCrypto returns `ciphertext || tag` and the tag
    /// is 16 bytes. If a dependency bump ever changed that, the constraint would
    /// silently start rejecting legitimate bodies, and `crypto::tests` asserts the
    /// same fact from the other side. Both are here so neither drifts alone.
    const TAG_LEN: usize = 16;

    fn insert_master(
        conn: &Connection,
        salt: &[u8],
        wrapped_dek: &[u8],
        dek_nonce: &[u8],
    ) -> SqlResult<usize> {
        conn.execute(
            "INSERT INTO master_password (id, salt, wrapped_dek, dek_nonce) \
            VALUES (1, ?1, ?2, ?3)",
            rusqlite::params![salt, wrapped_dek, dek_nonce],
        )
    }

    fn insert_password(conn: &Connection, id: &str, nonce: &[u8]) -> SqlResult<usize> {
        conn.execute(
            "INSERT INTO passwords (id, username, encrypted_password, nonce, url, created_at, updated_at) \
            VALUES (?1, 'u', x'00', ?2, 'https://example.test', '1', '1')",
            rusqlite::params![id, nonce],
        )
    }

    /// Every blob the crypto module reads is written by that module and nowhere
    /// else, so the schema pins the three lengths against the functions that
    /// produce them. A dependency bump that changed the salt, the nonce or the tag
    /// size would fail here instead of silently rejecting every row the app writes.
    #[test]
    fn the_pinned_blob_lengths_are_the_ones_the_crypto_module_produces() {
        assert_eq!(16, crypto::generate_salt().len());
        assert_eq!(12, crypto::generate_nonce().len());

        // `wrap_dek` only needs the key to be 32 bytes, so an all-zero one keeps
        // this test off the Argon2 path it is not about.
        let (wrapped, _) = crypto::wrap_dek(&crypto::generate_dek(), &[0u8; 32]).unwrap();
        assert_eq!(48, wrapped.len(), "32 byte DEK plus the 16 byte tag");
    }

    #[test]
    fn accepts_the_master_row_the_setup_command_writes() {
        let conn = in_memory();
        let salt = vec![0u8; 16];
        let wrapped = vec![0u8; 32 + TAG_LEN];
        let nonce = vec![0u8; 12];
        insert_master(&conn, &salt, &wrapped, &nonce).expect("the shapes setup writes must fit");
    }

    /// Startup decides what the app has to work with, so it is tested the way the app
    /// does it: against a real file, on a real app, and through the same function
    /// `init_db` calls.
    ///
    /// A path in the system temp directory rather than an in-memory database because
    /// what is being decided is about a file: an in-memory database has no header to
    /// read a version out of, and the header is the part being decided on.
    fn fresh_path() -> PathBuf {
        std::env::temp_dir().join(format!("passnager-{}.db", uuid::Uuid::new_v4()))
    }

    /// A path standing in for a vault written before this app had a schema version:
    /// real tables, no version recorded.
    fn unversioned_path() -> PathBuf {
        let path = fresh_path();
        migrations::unversioned_file(&path);
        path
    }

    /// A path standing in for a vault a newer build wrote.
    fn future_path() -> PathBuf {
        let path = fresh_path();
        let conn = Connection::open(&path).unwrap();
        migrations::apply_all(&conn).unwrap();
        conn.pragma_update(None, "user_version", migrations::latest() + 1)
            .unwrap();
        path
    }

    /// An app put through startup with the vault at `path`, holding both of the answers
    /// it produced: the one `register` returned, and the one a frontend reads after.
    struct Started {
        path: PathBuf,
        app: App<MockRuntime>,
        returned: VaultStatus,
    }

    impl Started {
        fn on(path: PathBuf) -> Self {
            let app = mock_builder()
                .build(mock_context(noop_assets()))
                .expect("a mock app has no reason to fail to build");
            let returned =
                register(app.handle(), &path).expect("refusing a vault is not a failure");
            Self {
                path,
                app,
                returned,
            }
        }

        /// The verdict as a frontend would get it, through managed state. The
        /// connection is read with `try_state` because "is this registered" is the
        /// question being asked, and that is how Tauri answers it.
        fn managed(&self) -> VaultStatus {
            self.app.state::<VaultStatus>().inner().clone()
        }

        fn has_connection(&self) -> bool {
            self.app.try_state::<DbConn>().is_some()
        }

        fn has_session(&self) -> bool {
            self.app.try_state::<Session>().is_some()
        }
    }

    impl Drop for Started {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    #[test]
    fn a_vault_this_build_reads_gets_a_connection_and_a_session() {
        let vault = Started::on(fresh_path());

        assert_eq!(vault.returned, VaultStatus::Current);
        assert!(vault.has_connection());
        assert!(vault.has_session());
    }

    /// The load-bearing one. A refused vault that still had a connection would be a
    /// worse bug than the refusal itself: the commands would run against a file this
    /// build has already said it cannot read, and the only thing telling the user so
    /// would be a screen the frontend has not been told to show.
    #[test]
    fn a_vault_that_needs_migrating_is_reported_without_a_connection() {
        let path = unversioned_path();
        let vault = Started::on(path.clone());

        assert_eq!(
            vault.returned,
            VaultStatus::NeedsMigration { path: path.clone() }
        );
        assert!(!vault.has_connection());
        assert!(!vault.has_session());
    }

    #[test]
    fn a_vault_from_the_future_is_reported_without_a_connection() {
        let path = future_path();
        let version = migrations::latest() + 1;
        let vault = Started::on(path.clone());

        assert_eq!(
            vault.returned,
            VaultStatus::FromTheFuture {
                path: path.clone(),
                version
            }
        );
        assert!(!vault.has_connection());
        assert!(!vault.has_session());
    }

    /// The verdict is managed rather than only returned because the frontend asks for
    /// it long after `setup` has returned. This is what stops it being a value passed
    /// once and then dropped.
    #[test]
    fn the_verdict_reads_back_the_same_in_every_state() {
        for vault in [
            Started::on(fresh_path()),
            Started::on(unversioned_path()),
            Started::on(future_path()),
        ] {
            assert_eq!(vault.managed(), vault.returned);
        }
    }

    /// A refused vault is reported, not repaired. The migrations cover the file not being
    /// touched; this covers startup not being the thing that touches it. Asserted
    /// before `Started` goes out of scope, because dropping it removes the file.
    #[test]
    fn a_refused_vault_is_not_copied_over() {
        let path = unversioned_path();
        let _vault = Started::on(path.clone());

        assert!(path.exists());
        assert!(!migrations::backup_path(&path).exists());
    }

    /// The metadata bounds exist twice: as the `CHECK` clauses the migrations apply
    /// and as the constants `check_max_chars` is called with. SQLite's `length()` on
    /// TEXT counts code points and the Rust side counts `chars()`, so the two agree —
    /// but only for as long as the numbers are the same, and nothing at compile time
    /// holds them together. This is where they are held together.
    #[test]
    fn the_metadata_bounds_are_the_ones_the_commands_check_with() {
        // (column, constant, an INSERT that puts the value under test in ?2)
        let cases: [(&str, usize, &str); 5] = [
            (
                "categories.name",
                CATEGORY_NAME_MAX_CHARS,
                "INSERT INTO categories (id, name) VALUES (?1, ?2)",
            ),
            (
                "categories.icon",
                CATEGORY_ICON_MAX_CHARS,
                "INSERT INTO categories (id, name, icon) VALUES (?1, 'n', ?2)",
            ),
            (
                "passwords.username",
                USERNAME_MAX_CHARS,
                "INSERT INTO passwords (id, username, encrypted_password, nonce, url, created_at, updated_at) \
                VALUES (?1, ?2, zeroblob(17), zeroblob(12), 'u', '1', '1')",
            ),
            (
                "passwords.url",
                URL_MAX_CHARS,
                "INSERT INTO passwords (id, username, encrypted_password, nonce, url, created_at, updated_at) \
                VALUES (?1, 'u', zeroblob(17), zeroblob(12), ?2, '1', '1')",
            ),
            (
                "notes.title",
                NOTE_TITLE_MAX_CHARS,
                "INSERT INTO notes (id, title, encrypted_content, nonce, created_at, updated_at) \
                VALUES (?1, ?2, zeroblob(17), zeroblob(12), '1', '1')",
            ),
        ];

        let conn = in_memory();

        for (index, (column, max, sql)) in cases.iter().enumerate() {
            let at_limit = "a".repeat(*max);
            let over_limit = "a".repeat(max + 1);

            assert!(
                insert_bound(&conn, sql, index, &at_limit).is_ok(),
                "{column} must accept exactly {max} characters"
            );
            assert!(
                insert_bound(&conn, sql, 100 + index, &over_limit).is_err(),
                "{column} must refuse {max} plus one"
            );
        }
    }

    /// No lower bound, on purpose: these columns were written without validation for
    /// as long as the app existed, so a vault may hold an empty name already. A
    /// minimum would turn that row into one the owner can no longer edit.
    #[test]
    fn the_metadata_bounds_do_not_refuse_an_empty_value() {
        let conn = in_memory();
        assert!(
            insert_bound(
                &conn,
                "INSERT INTO categories (id, name) VALUES (?1, ?2)",
                0,
                "",
            )
            .is_ok(),
            "an empty name must survive: that row already exists in some vault"
        );
    }

    /// The one blob left uncapped, and the reason is recorded next to the column
    /// rather than here: there is no documented maximum password length, so any bound
    /// would be a product decision. This test is here so that taking one has to be
    /// a deliberate act rather than a leftover.
    #[test]
    fn the_encrypted_password_is_still_uncapped() {
        let conn = in_memory();
        conn.execute(
            "INSERT INTO passwords (id, username, encrypted_password, nonce, url, created_at, updated_at) \
            VALUES ('p', 'u', ?1, zeroblob(12), 'u', '1', '1')",
            rusqlite::params![vec![0u8; 1 << 20]],
        )
        .expect("nothing caps this column yet");
    }

    fn insert_bound(conn: &Connection, sql: &str, index: usize, value: &str) -> SqlResult<()> {
        conn.execute(sql, rusqlite::params![format!("row{index}"), value])
            .map(|_| ())
    }

    #[test]
    fn dbg_empty_name() {
        let conn = in_memory();
        let r = conn.execute(
            "INSERT INTO categories (id, name) VALUES ('c', ?1)",
            rusqlite::params![""],
        );
        eprintln!("empty -> {r:?}");
        let r2 = conn.execute("INSERT INTO categories (id, name) VALUES ('d', 'n')", []);
        eprintln!("normal -> {r2:?}");
    }

    /// These three columns are handed to the crypto module untouched, and
    /// `Nonce::from_slice` asserts the length instead of checking it. A row that
    /// reached the database with a short value would abort the process, so the
    /// constraint is what keeps it out.
    #[test]
    fn rejects_a_master_row_whose_blobs_are_the_wrong_length() {
        let conn = in_memory();
        let salt = vec![0u8; 16];
        let wrapped = vec![0u8; 32 + TAG_LEN];
        let nonce = vec![0u8; 12];

        for bad_salt in [0usize, 1, 15, 17, 32] {
            assert!(
                insert_master(&conn, &vec![0u8; bad_salt], &wrapped, &nonce).is_err(),
                "a {bad_salt}-byte salt must be rejected"
            );
        }
        for bad_wrapped in [0usize, 1, 32, 47, 49, 64] {
            assert!(
                insert_master(&conn, &salt, &vec![0u8; bad_wrapped], &nonce).is_err(),
                "a {bad_wrapped}-byte wrapped dek must be rejected"
            );
        }
        for bad_nonce in [0usize, 1, 8, 11, 13, 16] {
            assert!(
                insert_master(&conn, &salt, &wrapped, &vec![0u8; bad_nonce]).is_err(),
                "a {bad_nonce}-byte dek nonce must be rejected"
            );
        }
    }

    #[test]
    fn accepts_a_password_row_whose_nonce_is_the_right_length() {
        let conn = in_memory();
        insert_password(&conn, "p1", &[0u8; 12]).unwrap();
    }

    #[test]
    fn rejects_a_password_row_whose_nonce_is_the_wrong_length() {
        let conn = in_memory();
        for bad in [0usize, 1, 11, 13, 16] {
            assert!(
                insert_password(&conn, &format!("p{bad}"), &vec![0u8; bad]).is_err(),
                "a {bad}-byte password nonce must be rejected"
            );
        }
    }

    /// Same column, same reason, on the other table: a short nonce there is what
    /// reaches `decrypt_note_by_id`, so it needs the same door closed.
    #[test]
    fn rejects_a_note_row_whose_nonce_is_the_wrong_length() {
        let conn = in_memory();
        for bad in [0usize, 1, 11, 13, 16] {
            let id = format!("n{bad}");
            assert!(
                conn.execute(
                    "INSERT INTO notes (id, title, encrypted_content, nonce, created_at, updated_at) \
                    VALUES (?1, 't', ?2, ?3, '1', '1')",
                    rusqlite::params![id, vec![0u8; 1 + TAG_LEN], vec![0u8; bad]],
                )
                .is_err(),
                "a {bad}-byte note nonce must be rejected"
            );
        }
    }

    #[test]
    fn accepts_a_note_row_whose_nonce_is_the_right_length() {
        // Every other note test already goes through `insert_note`, which writes
        // `zeroblob(12)`, so this pins that fixture to the real shape rather than
        // to whatever the constraint happens to accept.
        let conn = in_memory();
        insert_note(&conn, "n1", &[0u8; 1 + TAG_LEN], None).unwrap();
    }

    #[test]
    fn accepts_the_longest_body_the_constraint_allows() {
        let conn = in_memory();
        // 256 characters of 4 UTF-8 bytes each, the worst case the limit assumes.
        insert_note(&conn, "max", &vec![0u8; 256 * 4 + TAG_LEN], Some("#fff740")).unwrap();
    }

    #[test]
    fn accepts_a_short_body() {
        let conn = in_memory();
        insert_note(&conn, "min", &[0u8; 1 + TAG_LEN], None).unwrap();
    }

    #[test]
    fn rejects_a_body_one_byte_over_the_limit() {
        let conn = in_memory();
        let over = 256 * 4 + TAG_LEN + 1;
        let result = insert_note(&conn, "over", &vec![0u8; over], None);
        assert!(result.is_err(), "a 257-character body must not fit");
    }

    #[test]
    fn rejects_a_body_with_no_plaintext_behind_the_tag() {
        let conn = in_memory();
        assert!(
            insert_note(&conn, "empty", &[0u8; TAG_LEN], None).is_err(),
            "a tag with no ciphertext behind it is not a body"
        );
    }

    #[test]
    fn accepts_both_colour_cases_and_null_on_notes() {
        let conn = in_memory();
        for (i, color) in [Some("#fff740"), Some("#FFF740"), None].iter().enumerate() {
            insert_note(&conn, &format!("n{i}"), &[0u8; 1 + TAG_LEN], *color).unwrap();
        }
    }

    #[test]
    fn accepts_both_colour_cases_and_null_on_categories() {
        let conn = in_memory();
        for (i, color) in [Some("#3ee0cf"), Some("#3EE0CF"), None].iter().enumerate() {
            insert_category(&conn, &format!("c{i}"), *color).unwrap();
        }
    }

    /// The colour reaches a CSS property, so the constraint is the last thing
    /// stopping a value that breaks out of the declaration. The Rust side rejects
    /// these too, but the constraint has to stand on its own for a writer that
    /// forgets to call `color::normalize`.
    #[test]
    fn rejects_colours_that_are_not_a_hex_triple() {
        let conn = in_memory();
        let bad = [
            "red",
            "#fff",
            "#22c55e00",
            "#22c55e; color: red",
            "#FFF740; background: url(x)",
            "#gggggg",
            "fff740 ",
            "0x22c55e",
        ];
        for (i, color) in bad.iter().enumerate() {
            assert!(
                insert_category(&conn, &format!("cat{i}"), Some(color)).is_err(),
                "category colour {color:?} must be rejected"
            );
            assert!(
                insert_note(&conn, &format!("note{i}"), &[0u8; 1 + TAG_LEN], Some(color)).is_err(),
                "note colour {color:?} must be rejected"
            );
        }
    }

    /// `ON DELETE SET NULL` is what keeps a note reachable after its category is
    /// gone: the note survives with a null reference instead of being cascaded
    /// away or left pointing at nothing.
    ///
    /// Nothing in the app runs `PRAGMA foreign_keys = ON`, so this only works
    /// because the bundled SQLite enables enforcement by default. The first assert
    /// pins that, so if dropping the `bundled` feature or a dependency bump ever
    /// turns enforcement off, this fails with a reason instead of quietly leaving
    /// dangling `category_id` values behind.
    #[test]
    fn a_deleted_category_clears_the_reference_without_cascading() {
        let conn = in_memory();

        let enforcement: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            enforcement, 1,
            "foreign key enforcement is off, so ON DELETE SET NULL is inert"
        );

        insert_category(&conn, "c1", None).unwrap();
        conn.execute(
            "INSERT INTO notes (id, title, encrypted_content, nonce, category_id, created_at, updated_at) \
            VALUES ('n2', 't', ?1, zeroblob(12), 'c1', '1', '1')",
            [vec![0u8; 1 + TAG_LEN]],
        )
        .unwrap();

        conn.execute("DELETE FROM categories WHERE id = 'c1'", [])
            .unwrap();

        let reference: Option<String> = conn
            .query_row("SELECT category_id FROM notes WHERE id = 'n2'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(reference, None, "the reference should be cleared");

        let surviving: i64 = conn
            .query_row("SELECT COUNT(*) FROM notes WHERE id = 'n2'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(surviving, 1, "the note itself must not be cascaded away");
    }

    mod session {
        use super::Session;
        use zeroize::Zeroizing;

        fn wrapped(byte: u8) -> Zeroizing<[u8; 32]> {
            Zeroizing::new([byte; 32])
        }

        #[test]
        fn a_fresh_session_is_locked() {
            let session = Session::new();
            assert!(session.dek().is_err());
            assert!(session.require_unlocked().is_err());
        }

        #[test]
        fn dek_is_rejected_until_unlocked() {
            let session = Session::new();
            let err = session.dek().unwrap_err();
            assert_eq!(err, "No active session. Unlock first.");
        }

        #[test]
        fn unlock_publishes_the_key() {
            let session = Session::new();
            session.unlock(wrapped(7));
            assert_eq!(*session.dek().unwrap(), [7u8; 32]);
            assert!(session.require_unlocked().is_ok());
        }

        #[test]
        fn lock_withdraws_the_key() {
            let session = Session::new();
            session.unlock(wrapped(7));
            session.lock();
            assert!(session.dek().is_err());
            assert!(session.require_unlocked().is_err());
        }

        #[test]
        fn unlocking_again_replaces_the_key() {
            let session = Session::new();
            session.unlock(wrapped(1));
            session.unlock(wrapped(2));
            assert_eq!(*session.dek().unwrap(), [2u8; 32]);
        }

        #[test]
        fn a_successful_unlock_can_be_locked_repeatedly() {
            let session = Session::new();
            for _ in 0..3 {
                session.unlock(wrapped(9));
                assert!(session.require_unlocked().is_ok());
                session.lock();
                assert!(session.require_unlocked().is_err());
            }
        }

        /// `dek()` hands back an owned copy so a command can encrypt without
        /// holding the mutex. That is deliberate, but it also means a caller can
        /// hold the key after `lock()`, so the test pins the guarantee that
        /// actually matters: the session stops publishing it.
        #[test]
        fn a_key_handed_out_before_lock_stays_valid_but_is_no_longer_published() {
            let session = Session::new();
            session.unlock(wrapped(3));
            let held = session.dek().unwrap();
            session.lock();
            assert_eq!(*held, [3u8; 32]);
            assert!(session.dek().is_err());
        }
    }
}
