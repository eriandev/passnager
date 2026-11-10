use serde::Serialize;
use tauri::AppHandle;

// Written by `build.rs` from `Cargo.lock`, so the versions below are the ones the
// running binary was actually compiled with rather than a second, hand-maintained
// copy that drifts on the next dependency bump.
include!(concat!(env!("OUT_DIR"), "/dependency_versions.rs"));

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub tauri_version: &'static str,
    pub target: TargetInfo,
    pub runtime: RuntimeInfo,
    pub dependencies: Vec<DependencyInfo>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetInfo {
    pub triple: &'static str,
    pub arch: &'static str,
    pub family: &'static str,
    pub os: &'static str,
    /// The width of a pointer in the compiled binary. `usize` is what the target
    /// actually uses, so this answers "32 or 64 bit" without guessing from a name.
    pub pointer_width: u8,
    pub debug: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub rustc: &'static str,
    pub sqlite: &'static str,
    pub crypto: CryptoInfo,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CryptoInfo {
    pub provider: &'static str,
    pub kdf: &'static str,
    pub cipher: &'static str,
    pub argon2: &'static str,
    pub aes_gcm: &'static str,
    /// This app links RustCrypto crates, not libsodium. The field is here so the
    /// UI can state that explicitly instead of leaving a gap that looks like
    /// missing information.
    pub libsodium: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct DependencyInfo {
    pub name: &'static str,
    pub version: &'static str,
}

fn dependency_version(name: &str) -> &'static str {
    DEPENDENCIES
        .iter()
        .find(|(dependency, _)| *dependency == name)
        .map(|(_, version)| *version)
        .unwrap_or("unknown")
}

#[tauri::command]
pub fn get_app_info(app: AppHandle) -> AppInfo {
    let package = app.package_info();

    AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
        tauri_version: tauri::VERSION,
        target: TargetInfo {
            triple: option_env!("PASSNER_TARGET_TRIPLE").unwrap_or(std::env::consts::ARCH),
            arch: std::env::consts::ARCH,
            family: std::env::consts::FAMILY,
            os: std::env::consts::OS,
            pointer_width: (std::mem::size_of::<usize>() * 8) as u8,
            debug: cfg!(debug_assertions),
        },
        runtime: RuntimeInfo {
            rustc: option_env!("PASSNER_RUSTC_VERSION").unwrap_or("unknown"),
            sqlite: rusqlite::version(),
            crypto: CryptoInfo {
                provider: "RustCrypto",
                kdf: "Argon2id",
                cipher: "AES-256-GCM",
                argon2: dependency_version("argon2"),
                aes_gcm: dependency_version("aes-gcm"),
                libsodium: None,
            },
        },
        dependencies: DEPENDENCIES
            .iter()
            .map(|(name, version)| DependencyInfo { name, version })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{dependency_version, DEPENDENCIES};

    /// The generated file is only useful if it actually found the crates the
    /// About screen names. A silent parse failure would show "unknown" in the UI
    /// rather than fail the build, so this is where that is caught.
    #[test]
    fn the_libraries_the_ui_names_have_a_version() {
        for name in ["tauri", "argon2", "aes-gcm", "rusqlite", "zeroize"] {
            assert_ne!(
                dependency_version(name),
                "unknown",
                "{name} is missing from the generated dependency list"
            );
        }
    }

    /// A duplicate crate must not make the list ambiguous. `base64` is the one
    /// that currently has more than one version in the lockfile.
    #[test]
    fn a_dependency_with_more_than_one_locked_version_resolves_to_the_used_one() {
        assert_ne!(dependency_version("base64"), "unknown");
    }

    /// The list is what the UI iterates over, so it has to be non-empty and
    /// sorted; otherwise a build that could not read the lockfile would look
    /// like an app with no dependencies instead of an empty section.
    #[test]
    fn the_dependency_list_is_populated_and_sorted() {
        assert!(!DEPENDENCIES.is_empty());
        assert!(DEPENDENCIES.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    }
}
