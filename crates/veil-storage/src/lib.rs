#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
pub fn load_or_create(profile: &str) -> Result<veil_crypto::Identity> {
    ensure!(
        !profile.is_empty()
            && profile.len() <= 64
            && profile
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "invalid identity profile"
    );
    // Serialize read/create across processes so two first launches cannot
    // generate different seeds for the same keyring entry.
    let dirs = directories::ProjectDirs::from("org", "Veil", "Veil")
        .ok_or_else(|| anyhow::anyhow!("user data directory unavailable"))?;
    std::fs::create_dir_all(dirs.data_local_dir())?;
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dirs.data_local_dir().join("identity.lock"))?;
    lock.lock()?;
    let entry = keyring::Entry::new("Veil-identity-v1", profile)?;
    let seed = match entry.get_secret() {
        Ok(bytes) => zeroize::Zeroizing::new(bytes),
        Err(keyring::Error::NoEntry) => {
            let seed = veil_crypto::new_seed()?;
            entry.set_secret(seed.as_ref())?;
            zeroize::Zeroizing::new(seed.to_vec())
        }
        Err(e) => return Err(e.into()),
    };
    ensure!(seed.len() == 32, "invalid stored identity");
    Ok(veil_crypto::identity(seed.as_slice().try_into()?))
}
