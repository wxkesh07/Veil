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
