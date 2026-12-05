use zeroize::Zeroizing;

#[cfg(any(windows, test))]
fn read_or_migrate_with<R, W, D>(
    target: &str,
    legacy_target: &str,
    mut read: R,
    mut write: W,
    mut delete: D,
) -> Result<Option<Zeroizing<Vec<u8>>>, String>
where
    R: FnMut(&str) -> Result<Option<Zeroizing<Vec<u8>>>, String>,
    W: FnMut(&str, &[u8]) -> Result<(), String>,
    D: FnMut(&str) -> Result<(), String>,
{
    if let Some(secret) = read(target)? {
        let _ = delete(legacy_target);
        return Ok(Some(secret));
    }
    let Some(secret) = read(legacy_target)? else {
        return Ok(None);
    };
    write(target, &secret)?;
    let _ = delete(legacy_target);
    Ok(Some(secret))
}

#[cfg(windows)]
mod native {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_NOT_FOUND},
        Security::Credentials::*,
    };
    use zeroize::Zeroize;

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(Some(0)).collect()
    }
    fn failure() -> String {
        format!("vaultUnavailable: Windows {}", unsafe { GetLastError() })
    }

    pub fn write(target: &str, secret: &[u8]) -> Result<(), String> {
        if secret.is_empty() || secret.len() > 2048 {
            return Err("invalidSecret".to_owned());
        }
        let mut target = wide(target);
        let mut user = wide("Cykit");
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            CredentialBlobSize: secret.len() as u32,
            CredentialBlob: secret.as_ptr() as *mut u8,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: user.as_mut_ptr(),
            ..unsafe { std::mem::zeroed() }
        };
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            Err(failure())
        } else {
            Ok(())
        }
    }

    pub fn read(target: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
        let target = wide(target);
        let mut credential: *mut CREDENTIALW = std::ptr::null_mut();
        if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
            return if unsafe { GetLastError() } == ERROR_NOT_FOUND {
                Ok(None)
            } else {
                Err(failure())
            };
        }
        let result = unsafe {
            let size = (*credential).CredentialBlobSize as usize;
            if size > 2048 || (*credential).CredentialBlob.is_null() || size == 0 {
                Err("invalidStoredSecret".to_owned())
            } else {
                let blob = std::slice::from_raw_parts_mut((*credential).CredentialBlob, size);
                let copy = Zeroizing::new(blob.to_vec());
                blob.zeroize();
                Ok(Some(copy))
            }
        };
        unsafe {
            CredFree(credential.cast());
        }
        result
    }

    pub fn delete(target: &str) -> Result<(), String> {
        let target = wide(target);
        if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } != 0
            || unsafe { GetLastError() } == ERROR_NOT_FOUND
        {
            Ok(())
        } else {
            Err(failure())
        }
    }

    pub fn read_or_migrate(
        target: &str,
        legacy_target: &str,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
        read_or_migrate_with(target, legacy_target, read, write, delete)
    }
}

#[cfg(all(windows, test))]
pub use native::read;
#[cfg(windows)]
pub use native::{delete, read_or_migrate, write};

#[cfg(not(windows))]
pub fn write(_target: &str, _secret: &[u8]) -> Result<(), String> {
    Err("vaultUnsupported".to_owned())
}
#[cfg(not(windows))]
pub fn read(_target: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    Err("vaultUnsupported".to_owned())
}
#[cfg(not(windows))]
pub fn read_or_migrate(
    _target: &str,
    _legacy_target: &str,
) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    Err("vaultUnsupported".to_owned())
}
#[cfg(not(windows))]
pub fn delete(_target: &str) -> Result<(), String> {
    Err("vaultUnsupported".to_owned())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an interactive Windows user credential vault; run locally"]
    fn windows_vault_roundtrip_in_an_isolated_test_entry() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let target = format!(
            "io.github.alln13k.cykit:test-vault:{}:{nonce}",
            std::process::id()
        );
        struct Cleanup(String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = delete(&self.0);
            }
        }
        let _cleanup = Cleanup(target.clone());
        assert!(read(&target).unwrap().is_none());
        write(&target, b"local-test-value").unwrap();
        let value = read(&target).unwrap().unwrap();
        assert!(value.as_slice() == b"local-test-value");
        delete(&target).unwrap();
        assert!(read(&target).unwrap().is_none());
    }

    #[test]
    #[ignore = "requires an interactive Windows user credential vault; run locally"]
    fn migrates_rootme_key_to_the_cykit_credential_entry() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let legacy = format!("io.github.7myo.cylearn:root-me:test:{nonce}");
        let current = format!("io.github.alln13k.cykit:root-me:test:{nonce}");
        struct Cleanup(String, String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = delete(&self.0);
                let _ = delete(&self.1);
            }
        }
        let _cleanup = Cleanup(legacy.clone(), current.clone());
        write(&legacy, b"local-test-secret").unwrap();
        assert_eq!(
            read_or_migrate(&current, &legacy)
                .unwrap()
                .unwrap()
                .as_slice(),
            b"local-test-secret"
        );
        assert_eq!(
            read(&current).unwrap().unwrap().as_slice(),
            b"local-test-secret"
        );
        assert!(read(&legacy).unwrap().is_none());
    }
}

#[cfg(test)]
mod migration_tests {
    use super::*;
    use std::{cell::RefCell, collections::HashMap};

    #[test]
    fn moves_the_existing_secret_to_the_new_credential_target() {
        let store = RefCell::new(HashMap::from([(
            "legacy".to_owned(),
            Zeroizing::new(b"rootme-test-key".to_vec()),
        )]));
        let secret = read_or_migrate_with(
            "cykit",
            "legacy",
            |target| {
                Ok(store
                    .borrow()
                    .get(target)
                    .map(|value| Zeroizing::new(value.to_vec())))
            },
            |target, value| {
                store
                    .borrow_mut()
                    .insert(target.to_owned(), Zeroizing::new(value.to_vec()));
                Ok(())
            },
            |target| {
                store.borrow_mut().remove(target);
                Ok(())
            },
        )
        .unwrap()
        .unwrap();

        assert_eq!(secret.as_slice(), b"rootme-test-key");
        let store = store.borrow();
        assert_eq!(store.len(), 1);
        assert_eq!(store.get("cykit").unwrap().as_slice(), b"rootme-test-key");
    }

    #[test]
    fn retains_the_legacy_secret_if_writing_the_new_target_fails() {
        let store = RefCell::new(HashMap::from([(
            "legacy".to_owned(),
            Zeroizing::new(b"rootme-test-key".to_vec()),
        )]));
        let result = read_or_migrate_with(
            "cykit",
            "legacy",
            |target| {
                Ok(store
                    .borrow()
                    .get(target)
                    .map(|value| Zeroizing::new(value.to_vec())))
            },
            |_, _| Err("write failed".to_owned()),
            |target| {
                store.borrow_mut().remove(target);
                Ok(())
            },
        );

        assert_eq!(result.unwrap_err(), "write failed");
        assert!(store.borrow().contains_key("legacy"));
        assert!(!store.borrow().contains_key("cykit"));
    }
}
