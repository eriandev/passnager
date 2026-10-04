//! What the vault file looks like, and how it gets there.
//!
//! Every release so far shipped its schema with `CREATE TABLE IF NOT EXISTS`, which
//! creates a table the first time and never touches it again. That is enough while a
//! schema only grows, and not enough the moment it has to change: a file written by an
//! earlier build keeps whatever shape that build gave it, forever, with nothing in it
//! to say which build that was.
//!
//! So the version now lives in the file. `PRAGMA user_version` is a header field
//! SQLite keeps for exactly this, and this module treats it as the only trustworthy
//! answer to "what shape is this vault".
//!
//! Two things follow from that, and both are the reason the classification happens
//! before anything is written:
//!
//! - A vault with no version is **not** migrated. There is no way to tell which build
//!   wrote it, and a migration written for version 2 would be run against a file that
//!   never saw version 1.
//! - A vault from a newer build is **not** opened. With automatic updates a downgrade
//!   is a routine event, not a curiosity: an installer cached on disk or a release that
//!   gets rolled back will meet a vault this build has never heard of. Guessing would
//!   mean writing rows the newer build cannot read.
//!
//! Everything in between — a vault at version 1 through the last one — is migrated
//! forward, one version at a time, each in its own transaction.

use rusqlite::Connection;
use serde::Serialize;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// The first versioned schema, and the shape every vault this build opens has.
///
/// The three numbers the blob columns are pinned to are not preferences, they are
/// facts about the crypto module: a 16 byte `crypto::generate_salt`, a 12 byte
/// `crypto::generate_nonce`, and a 32 byte DEK plus the 16 byte AES-GCM tag.
/// `crypto::tests` asserts the same facts from the other side, so neither drifts
/// alone. The rows themselves are rejected by `crypto::stored_nonce` before any of
/// this matters — these constraints exist so a malformed row cannot be written at
/// all, and so the shape is documented next to the data.
const V1: &str = "
        CREATE TABLE IF NOT EXISTS master_password (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            salt BLOB NOT NULL CHECK (length(salt) = 16),
            -- The DEK is 32 bytes and AES-GCM appends a 16 byte tag.
            wrapped_dek BLOB NOT NULL CHECK (length(wrapped_dek) = 48),
            dek_nonce BLOB NOT NULL CHECK (length(dek_nonce) = 12)
        );

        CREATE TABLE IF NOT EXISTS categories (
            id TEXT PRIMARY KEY,
            -- Metadata is capped in characters, matching the `chars()` counts in
            -- `check_max_chars`. Upper bound only: a vault from an earlier build may
            -- hold an empty name, and a lower bound would make that row un-editable.
            name TEXT NOT NULL CHECK (length(name) <= 64),
            icon TEXT CHECK (icon IS NULL OR length(icon) <= 16),
            color TEXT,
            -- The colour is interpolated into a CSS property, so only a hex triple.
            CHECK (color IS NULL OR color GLOB '#[0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F]')
        );

        CREATE TABLE IF NOT EXISTS passwords (
            id TEXT PRIMARY KEY,
            username TEXT NOT NULL CHECK (length(username) <= 128),
            -- Deliberately uncapped: there is no documented maximum password length,
            -- so picking one would be a product decision rather than a fix. See the
            -- `notes.encrypted_content` constraint for how the bounded half works.
            encrypted_password BLOB NOT NULL,
            nonce BLOB NOT NULL CHECK (length(nonce) = 12),
            url TEXT NOT NULL CHECK (length(url) <= 2048),
            category_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS notes (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL CHECK (length(title) <= 64),
            encrypted_content BLOB NOT NULL,
            nonce BLOB NOT NULL CHECK (length(nonce) = 12),
            color TEXT,
            category_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL,
            -- The body is capped at 256 characters. The column holds ciphertext, so
            -- the constraint can only bound the worst case in bytes: 256 * 4 UTF-8
            -- bytes plus the 16-byte AES-GCM tag, and at least 1 byte plus the tag.
            CHECK (length(encrypted_content) BETWEEN 17 AND 1040),
            -- The colour is interpolated into a CSS property, so only a hex triple.
            CHECK (color IS NULL OR color GLOB '#[0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F]')
        );
        ";

/// One step from one schema version to the next.
///
/// The versions are the indices of the list: appending to it is the only supported
/// way to change the shape of a vault, and every entry has to apply to every shape
/// between the previous one and its own.
struct Migration {
    version: i64,
    sql: &'static str,
}

/// The whole history of the schema, oldest first. Nothing may be reordered or edited
/// once it has shipped: a vault that has already run a migration has recorded the
/// version it reached, and the next build reads it from there.
const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    sql: V1,
}];

/// The version this build expects a vault to be at.
///
/// Derived from the list rather than written out, because a number that can disagree
/// with the steps it claims to describe is the one bug no test can catch.
pub fn latest() -> i64 {
    MIGRATIONS.last().map_or(0, |migration| migration.version)
}

/// What the shape of the file turned out to be.
///
/// Deliberately about the schema and nothing else. Whether a vault has a master
/// password is a different question, asked by a different command, and folding the
/// two together here would lose the difference between "there is no vault" and "this
/// database cannot be read" — a distinction this codebase has already had to
/// rediscover the hard way twice.
///
/// Serialized as it is because this is the payload the frontend routes on, and it is
/// the one place the shape of that payload is decided. Tagged rather than a bare
/// string so that a refusal can carry the vault it is about: the file path is what a
/// person needs in front of them, and the version is what says whether the answer is
/// "update the app" or "this vault predates migrations".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum VaultStatus {
    /// The schema is the one this build expects. Whether a master password is set is
    /// a separate question with its own command.
    Current,
    /// Written before this app had a schema version, so nothing can say what shape it
    /// is. Refused rather than guessed at.
    NeedsMigration { path: PathBuf },
    /// Written by a build that expects a newer schema than this one does.
    FromTheFuture { path: PathBuf, version: i64 },
}

impl VaultStatus {
    /// One line about the vault, for the log at startup.
    ///
    /// Separate from the [`fmt::Display`] on [`MigrateError`] on purpose. That one is
    /// for a person being told the app cannot run, and it reads like an explanation.
    /// This one goes to a file nobody reads on purpose, so it leads with what was
    /// found rather than with what went wrong. The version is in both: when someone
    /// does go looking at the log it is usually to answer "which schema did this run
    /// against", and that should not require reading to the end of the line.
    pub fn summary(&self) -> String {
        match self {
            VaultStatus::Current => format!(
                "schema {latest}, the one this build expects",
                latest = latest()
            ),
            VaultStatus::NeedsMigration { path } => {
                format!("unversioned schema, needs migration, at {}", path.display())
            }
            VaultStatus::FromTheFuture { path, version } => format!(
                "schema {version}, newer than the {latest} this build expects, at {}",
                path.display(),
                latest = latest()
            ),
        }
    }
}

/// Everything that can go wrong between opening the file and being able to use it.
///
/// Only the things that went wrong, which after this commit is narrower than it looks:
/// a vault this build cannot read is no longer an error here. It is a [`VaultStatus`],
/// returned alongside the connection, because refusing to open a vault is something
/// the app now runs *in* rather than something it fails to start with. What is left is
/// the file being unreadable or unwritable, which is a failure of the medium and not a
/// decision about the schema.
#[derive(Debug)]
pub enum MigrateError {
    Sql(rusqlite::Error),
    Backup { source: std::io::Error },
}

impl fmt::Display for MigrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(error) => write!(f, "{error}"),
            Self::Backup { source } => write!(
                f,
                "the vault could not be copied before changing it, so it was left alone: {source}"
            ),
        }
    }
}

impl std::error::Error for MigrateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(error) => Some(error),
            Self::Backup { source } => Some(source),
        }
    }
}

/// Opens the vault at `path`, bringing it to [`latest`] if it can.
///
/// The returned connection is open either way, including for a vault this build
/// refuses: the caller decides what to do with a status, and a decision needs the
/// facts rather than a closed file.
pub fn open(path: &Path) -> Result<(Connection, VaultStatus), MigrateError> {
    let conn = Connection::open(path).map_err(MigrateError::Sql)?;
    configure(&conn)?;

    let version = user_version(&conn)?;
    let latest = latest();

    let status = if version == 0 {
        // A file with no version at all is only a new vault if there is nothing in
        // it. Anything else was written by a build that had no versioning, and
        // running this build's migrations over it would stamp it with a version its
        // tables do not match — after which nothing could ever tell it apart from a
        // real one.
        if has_user_tables(&conn)? {
            VaultStatus::NeedsMigration {
                path: path.to_path_buf(),
            }
        } else {
            // Nothing to lose yet, so no copy is taken before the first migration:
            // an empty file has nothing in it that a backup could rescue.
            apply(&conn, 0)?;
            VaultStatus::Current
        }
    } else if version > latest {
        VaultStatus::FromTheFuture {
            path: path.to_path_buf(),
            version,
        }
    } else if version < latest {
        // A vault that is about to change shape, with no human watching because the
        // app was started by its own updater. The copy is what makes a migration
        // that turns out to be wrong recoverable at all, and taking it here rather
        // than per-migration means no future migration can be added without one.
        //
        // Only when a step is actually pending: a build that copies the vault on
        // every launch would leave a stale copy of it behind forever, and would make
        // the backup indistinguishable from a sign that something had gone wrong.
        backup(path)?;
        apply(&conn, version)?;
        VaultStatus::Current
    } else {
        VaultStatus::Current
    };

    Ok((conn, status))
}

/// Applies every migration in order, to a connection that is at version 0.
///
/// This is what an in-memory fixture wants: a database at the latest version,
/// produced by the same code path that produces a real one. A fixture built from a
/// copy of the schema instead would keep passing after the schema stopped being what
/// the migrations actually apply.
///
/// Only ever a fixture. A real vault reaches the latest version through [`open`],
/// which decides whether it should be moved there at all — that decision is the whole
/// point of this module and a test helper must not quietly make it differently.
#[cfg(test)]
pub fn apply_all(conn: &Connection) -> Result<(), MigrateError> {
    apply(conn, 0)
}

/// The version the file records.
pub fn user_version(conn: &Connection) -> Result<i64, MigrateError> {
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(MigrateError::Sql)
}

/// The per-connection settings the app depends on.
///
/// Foreign key enforcement is the one that matters here, and it is the precondition
/// of the only way SQLite allows a table to be rebuilt: a migration that changes a
/// constraint has to create a new table, copy into it and drop the old one, and for
/// that the `ON DELETE SET NULL` clauses on `passwords` and `notes` have to be out of
/// the way — `PRAGMA foreign_keys` is a no-op inside a transaction, so a migration
/// cannot turn it off once it has started one.
///
/// The bundled SQLite turns this on by default, which is why it worked before this
/// existed. It is set here rather than trusted because that default is a flag on
/// somebody else's build script, and the whole table rebuild procedure above would
/// quietly do nothing if it were ever compiled out.
fn configure(conn: &Connection) -> Result<(), MigrateError> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(MigrateError::Sql)
}

/// Whether the file holds anything this app put there.
///
/// `sqlite_%` is excluded because SQLite maintains those itself, so an empty database
/// that has never been written to can still show internal tables in a page cache.
fn has_user_tables(conn: &Connection) -> Result<bool, MigrateError> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )
        .map_err(MigrateError::Sql)?;

    Ok(count > 0)
}

fn apply(conn: &Connection, from: i64) -> Result<(), MigrateError> {
    apply_from(conn, MIGRATIONS, from)
}

/// Runs every migration newer than `from`, one transaction each.
///
/// The version is written inside the transaction rather than after it. `user_version`
/// lives in the database header, so it is journaled like any other page: a migration
/// that dies half way leaves the file at the version it had reached, and the next
/// start runs that same step again. Advancing the number first, or outside the
/// transaction, is what would leave a vault marked as migrated when it is not.
fn apply_from(conn: &Connection, migrations: &[Migration], from: i64) -> Result<(), MigrateError> {
    for migration in migrations.iter().filter(|m| m.version > from) {
        let tx = conn.unchecked_transaction().map_err(MigrateError::Sql)?;
        tx.execute_batch(migration.sql).map_err(MigrateError::Sql)?;
        tx.pragma_update(None, "user_version", migration.version)
            .map_err(MigrateError::Sql)?;
        tx.commit().map_err(MigrateError::Sql)?;
    }

    Ok(())
}

/// Copies the vault next to itself before anything changes it.
///
/// Beside itself and under the same name with a suffix, so it is obvious what it is
/// and so it cannot land somewhere the user is not already looking. There is no
/// rotation and no pruning: this runs once per upgrade of a file that holds one
/// person's passwords, and keeping a stale copy of that is a far smaller problem than
/// deleting the only one.
fn backup(path: &Path) -> Result<PathBuf, MigrateError> {
    let destination = backup_path(path);
    fs::copy(path, &destination).map_err(|source| MigrateError::Backup { source })?;

    Ok(destination)
}

/// Where [`backup`] puts the copy.
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bak");
    path.with_file_name(name)
}

/// The schema as v0.1.0 wrote it, which is the shape every unversioned vault has.
///
/// Kept verbatim rather than approximated because what it has to reproduce is a file
/// that really existed. `notes` is the column that gives it away: this build reads
/// and writes `encrypted_content` and `nonce`, and this table has neither — it holds
/// `content` in the clear instead.
#[cfg(test)]
const UNVERSIONED: &str = "
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS master_password (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            salt BLOB NOT NULL,
            wrapped_dek BLOB NOT NULL,
            dek_nonce BLOB NOT NULL
        );

        CREATE TABLE IF NOT EXISTS categories (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            icon TEXT,
            color TEXT
        );

        CREATE TABLE IF NOT EXISTS passwords (
            id TEXT PRIMARY KEY,
            username TEXT NOT NULL,
            encrypted_password BLOB NOT NULL,
            nonce BLOB NOT NULL,
            url TEXT NOT NULL,
            category_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS notes (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            category_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL
        );

        INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark');
        ";

/// Writes a vault at `path` that looks like one written before this app had a
/// schema version.
///
/// Shared rather than written per test module so that every test standing in for an
/// unversioned vault is standing in for the same file.
#[cfg(test)]
pub fn unversioned_file(path: &Path) {
    let conn = Connection::open(path).expect("the fixture file has to be openable");
    conn.execute_batch(UNVERSIONED)
        .expect("the v0.1.0 schema has to be valid SQL");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A real file, because what is being decided here is what happens to one. An
    /// in-memory database has no header to read the version back from, and the header
    /// is the part that matters.
    struct Vault {
        path: PathBuf,
    }

    impl Vault {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("passnager-{}.db", uuid::Uuid::new_v4()));
            Self { path }
        }

        /// A vault as v0.1.0 left it: real tables, no version recorded.
        fn unversioned() -> Self {
            let vault = Self::new();
            unversioned_file(&vault.path);
            vault
        }

        fn open(&self) -> (Connection, VaultStatus) {
            super::open(&self.path).unwrap()
        }

        fn columns(&self, table: &str) -> Vec<String> {
            let conn = Connection::open(&self.path).unwrap();
            let sql = format!("SELECT name FROM pragma_table_info('{table}')");
            let mut stmt = conn.prepare(&sql).unwrap();
            let rows = stmt
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            rows
        }

        fn version(&self) -> i64 {
            let conn = Connection::open(&self.path).unwrap();
            user_version(&conn).unwrap()
        }
    }

    /// Removed even when a test panics, so a failing run does not leave files behind
    /// for the next one to trip over.
    impl Drop for Vault {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
            let _ = fs::remove_file(backup_path(&self.path));
        }
    }

    fn tables(conn: &Connection) -> Vec<String> {
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )
            .unwrap();
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows
    }

    #[test]
    fn the_version_this_build_expects_is_the_last_migration() {
        assert_eq!(latest(), MIGRATIONS.last().unwrap().version);
        assert_eq!(latest(), 1, "there is only the first version so far");
    }

    /// The list is the history, so it has to be a history: one step per version, in
    /// order, with no gaps. A version that nothing applies would leave a vault
    /// claiming to be at a shape no code has ever written, and `apply` would skip
    /// straight over it.
    #[test]
    fn the_migrations_are_one_step_per_version_in_order() {
        for (index, migration) in MIGRATIONS.iter().enumerate() {
            assert_eq!(
                migration.version,
                index as i64 + 1,
                "a migration has to be numbered {index} to leave no gap",
                index = index + 1
            );
        }
    }

    #[test]
    fn a_file_that_does_not_exist_yet_becomes_a_current_vault() {
        let vault = Vault::new();
        let (conn, status) = vault.open();

        assert_eq!(status, VaultStatus::Current);
        assert_eq!(vault.version(), latest());
        assert_eq!(
            tables(&conn),
            ["categories", "master_password", "notes", "passwords"]
        );
    }

    /// Re-opening must not be a migration. A build that rewrote a vault on every
    /// launch would take a copy on every launch, and the copy is the thing standing
    /// between a mistake and a lost vault.
    #[test]
    fn a_vault_already_at_the_latest_version_is_left_alone() {
        let vault = Vault::new();
        let (_, first) = vault.open();
        assert_eq!(first, VaultStatus::Current);

        let before = fs::read(&vault.path).unwrap();
        let (conn, status) = vault.open();

        assert_eq!(status, VaultStatus::Current);
        assert_eq!(before, fs::read(&vault.path).unwrap());
        assert!(
            !backup_path(&vault.path).exists(),
            "nothing changed, so nothing should have been copied"
        );
        assert_eq!(
            tables(&conn),
            ["categories", "master_password", "notes", "passwords"]
        );
    }

    /// The whole reason the classification runs before anything is written.
    ///
    /// This build's first migration is `CREATE TABLE IF NOT EXISTS`, which against
    /// this file creates nothing: the tables are already there under their old names.
    /// So running it would succeed, stamp `user_version = 1` on a file whose `notes`
    /// table has no `nonce` column, and leave behind a vault that every later build
    /// would read as current. Nothing after that point could tell it apart from a real
    /// one, which is why the check is here rather than in the caller.
    #[test]
    fn an_unversioned_vault_is_reported_and_not_touched() {
        let vault = Vault::unversioned();
        let before = fs::read(&vault.path).unwrap();

        let (_, status) = vault.open();

        assert_eq!(
            status,
            VaultStatus::NeedsMigration {
                path: vault.path.clone()
            }
        );
        assert_eq!(
            vault.version(),
            0,
            "a refused vault must not be stamped with a version"
        );
        assert_eq!(
            vault.columns("notes"),
            [
                "id",
                "title",
                "content",
                "category_id",
                "created_at",
                "updated_at"
            ],
            "the table this build cannot read has to be left exactly as it was"
        );
        assert_eq!(
            before,
            fs::read(&vault.path).unwrap(),
            "not one byte of an unreadable vault may change"
        );
        assert!(!backup_path(&vault.path).exists());
    }

    /// With automatic updates a downgrade is a normal event: an installer cached on
    /// disk, or a release that gets rolled back. The file belongs to the newer build
    /// and this one has no business reading or writing it.
    #[test]
    fn a_vault_from_a_newer_build_is_reported_with_its_version() {
        let vault = Vault::new();
        let (conn, _) = vault.open();
        let newer = latest() + 1;
        conn.pragma_update(None, "user_version", newer).unwrap();
        drop(conn);

        let (_, status) = vault.open();

        assert_eq!(
            status,
            VaultStatus::FromTheFuture {
                path: vault.path.clone(),
                version: newer
            }
        );
        assert_eq!(
            vault.version(),
            newer,
            "and the version is left as it was found"
        );
    }

    /// The version is the only record of what a vault has been through, so it has to
    /// move with the migration or not at all. A step that fails leaves the file
    /// exactly at the version it had reached, and the next start runs that step again
    /// — which is what makes a migration safe to interrupt, and the reason a
    /// half-applied one cannot be mistaken for a finished one.
    #[test]
    fn a_migration_that_fails_leaves_the_version_and_the_schema_where_they_were() {
        let conn = Connection::open_in_memory().unwrap();
        let broken = [Migration {
            version: 1,
            sql: "CREATE TABLE half_done (id TEXT); SELECT no_such_function_at_all();",
        }];

        assert!(apply_from(&conn, &broken, 0).is_err());

        assert_eq!(user_version(&conn).unwrap(), 0);
        assert!(
            !tables(&conn).contains(&"half_done".to_string()),
            "the table the failed step created must not survive it"
        );
    }

    /// The copy is taken before a vault that is about to change shape, so it is the
    /// last thing standing between a wrong migration and a lost vault.
    #[test]
    fn the_backup_is_a_copy_of_the_vault_and_lives_next_to_it() {
        let vault = Vault::new();
        vault.open();

        let destination = backup(&vault.path).unwrap();

        assert_eq!(destination, vault.path.with_extension("db.bak"));
        assert_eq!(
            fs::read(&destination).unwrap(),
            fs::read(&vault.path).unwrap()
        );
    }

    #[test]
    fn the_backup_sits_next_to_the_vault_under_a_name_of_its_own() {
        let vault = Vault::new();
        vault.open();

        assert_eq!(
            backup_path(&vault.path),
            vault.path.with_extension("db.bak")
        );
    }

    /// The setting the table rebuild procedure depends on. It is set per connection
    /// and it is a no-op inside a transaction, so a migration can only rely on it
    /// being right when the file is opened.
    #[test]
    fn a_vault_this_app_opens_has_foreign_keys_enforced() {
        let vault = Vault::new();
        let (conn, _) = vault.open();

        let enforcement: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();

        assert_eq!(
            enforcement, 1,
            "a migration that rebuilds a table cannot do it with these left to chance"
        );
    }

    /// The fixture every other test in the suite builds its database from. It runs
    /// the migrations rather than pasting the schema, so a change to what the
    /// migrations actually apply is something these tests notice.
    #[test]
    fn apply_all_produces_the_same_schema_the_migrations_describe() {
        let conn = Connection::open_in_memory().unwrap();
        apply_all(&conn).unwrap();

        assert_eq!(user_version(&conn).unwrap(), latest());
        assert_eq!(
            tables(&conn),
            ["categories", "master_password", "notes", "passwords"]
        );
    }

    /// The version is stamped by the migration itself, so a fresh file and one built
    /// in memory agree on it. If these two ever differ, one of the two paths is not
    /// running the same code a real vault would.
    #[test]
    fn a_fresh_file_and_an_in_memory_database_end_up_identical() {
        let vault = Vault::new();
        let (from_file, _) = vault.open();

        let in_memory = Connection::open_in_memory().unwrap();
        apply_all(&in_memory).unwrap();

        for table in ["categories", "master_password", "notes", "passwords"] {
            let sql = "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1";
            let from_disk: Option<String> = from_file
                .query_row(sql, [&table], |row| row.get(0))
                .unwrap();
            let from_memory: Option<String> = in_memory
                .query_row(sql, [&table], |row| row.get(0))
                .unwrap();

            assert_eq!(
                from_disk, from_memory,
                "{table} is not the same shape on disk as in memory"
            );
        }
    }
}
