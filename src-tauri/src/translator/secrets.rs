use crate::error::{AppError, AppResult};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Clone)]
pub struct SecretStore {
    path: PathBuf,
    cache: Arc<Mutex<Option<BTreeMap<String, String>>>>,
}

impl SecretStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            cache: Arc::new(Mutex::new(None)),
        }
    }

    pub fn get(&self, id: &str) -> AppResult<Option<String>> {
        self.with_secrets(|secrets| Ok(secrets.get(id).cloned()))
    }

    pub fn ids(&self) -> AppResult<Vec<String>> {
        self.with_secrets(|secrets| Ok(secrets.keys().cloned().collect()))
    }

    pub fn set(&self, id: &str, secret: Option<&str>) -> AppResult<()> {
        self.with_secrets(|secrets| {
            let mut next = secrets.clone();
            match secret.map(str::trim).filter(|secret| !secret.is_empty()) {
                Some(secret) => next.insert(id.to_string(), secret.to_string()),
                None => next.remove(id),
            };
            let json = serde_json::to_vec(&next)
                .map_err(|_| AppError::new("io", "API keys could not be serialized"))?;
            if let Some(parent) = self.path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let temporary = self.path.with_extension("tmp");
            std::fs::write(&temporary, platform::protect(&json)?)?;
            std::fs::rename(temporary, &self.path)?;
            *secrets = next;
            Ok(())
        })
    }

    fn with_secrets<T>(
        &self,
        use_secrets: impl FnOnce(&mut BTreeMap<String, String>) -> AppResult<T>,
    ) -> AppResult<T> {
        let mut cache = self
            .cache
            .lock()
            .map_err(|_| AppError::new("io", "The API key store is unavailable"))?;
        if cache.is_none() {
            *cache = Some(self.load()?);
        }
        use_secrets(cache.as_mut().expect("secrets loaded"))
    }

    fn load(&self) -> AppResult<BTreeMap<String, String>> {
        if !self.path.is_file() {
            return Ok(BTreeMap::new());
        }
        let protected = std::fs::read(&self.path)?;
        let plain = match platform::unprotect(&protected) {
            Ok(plain) => plain,
            Err(error) => {
                log::warn!("stored API keys could not be decrypted: {error}");
                return Ok(BTreeMap::new());
            }
        };
        Ok(serde_json::from_slice(&plain).unwrap_or_default())
    }
}

#[cfg(windows)]
mod platform {
    use crate::error::{AppError, AppResult};
    use windows::Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    };
    use windows::core::PCWSTR;

    pub fn protect(plain: &[u8]) -> AppResult<Vec<u8>> {
        let input = blob(plain);
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptProtectData(
                &input,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
        .map_err(|error| crypt_error("protected", error))?;
        Ok(take(output))
    }

    pub fn unprotect(protected: &[u8]) -> AppResult<Vec<u8>> {
        let input = blob(protected);
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
        .map_err(|error| crypt_error("read", error))?;
        Ok(take(output))
    }

    fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB {
            cbData: bytes.len() as u32,
            pbData: bytes.as_ptr() as *mut u8,
        }
    }

    fn take(output: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        let bytes =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
        unsafe {
            LocalFree(Some(HLOCAL(output.pbData.cast())));
        }
        bytes
    }

    fn crypt_error(action: &str, error: windows::core::Error) -> AppError {
        log::error!("DPAPI failure: {error}");
        AppError::new("io", format!("API keys could not be {action}"))
    }
}

#[cfg(not(windows))]
mod platform {
    use crate::error::AppResult;

    pub fn protect(plain: &[u8]) -> AppResult<Vec<u8>> {
        Ok(plain.to_vec())
    }

    pub fn unprotect(protected: &[u8]) -> AppResult<Vec<u8>> {
        Ok(protected.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn keys_round_trip_encrypted() {
        let path = std::env::temp_dir().join(format!("vnexus-keys-{}.bin", Uuid::new_v4()));
        let store = SecretStore::new(path.clone());
        store.set("llm", Some(" sk-secret ")).unwrap();
        assert_eq!(store.get("llm").unwrap().as_deref(), Some("sk-secret"));
        assert!(
            !std::fs::read(&path)
                .unwrap()
                .windows(9)
                .any(|window| window == b"sk-secret")
        );
        store.set("llm", None).unwrap();
        assert!(store.ids().unwrap().is_empty());
        let _ = std::fs::remove_file(path);
    }
}
