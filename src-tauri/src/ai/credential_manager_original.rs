use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_ENTERPRISE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};

const CREDENTIAL_TARGET: &str = "AVYX_NVIDIA_API_KEY";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// Read the NVIDIA API key from Windows Credential Manager.
/// Returns Ok(Some(key)) if found, Ok(None) if not found, Err on failure.
pub fn get_api_key() -> Result<Option<String>, String> {
    let target = to_wide_null(CREDENTIAL_TARGET);
    let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    unsafe {
        let status = CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr);

        if status != 0 {
            // Credential not found or error
            if cred_ptr.is_null() {
                return Ok(None);
            }
            return Err(format!("CredReadW failed with status: {}", status));
        }

        if cred_ptr.is_null() {
            return Ok(None);
        }

        let cred = &*cred_ptr;
        let key = if cred.CredentialBlobSize > 0 && !cred.CredentialBlob.is_null() {
            let blob_u16 = std::slice::from_raw_parts(
                cred.CredentialBlob as *const u16,
                cred.CredentialBlobSize as usize / 2,
            );
            String::from_utf16(blob_u16)
                .map_err(|e| format!("Failed to decode credential blob as UTF-16: {}", e))?
        } else {
            String::new()
        };

        CredFree(cred_ptr as *mut std::ffi::c_void);

        if key.is_empty() {
            Ok(None)
        } else {
            Ok(Some(key))
        }
    }
}

/// Store the NVIDIA API key in Windows Credential Manager.
/// Writes the key as a UTF-16LE credential blob.
pub fn store_api_key(key: &str) -> Result<(), String> {
    let target = to_wide_null(CREDENTIAL_TARGET);
    let key_wide: Vec<u16> = to_wide_null(key);
    let key_blob_size = (key_wide.len() * 2) as u32; // UTF-16LE = 2 bytes per char

    let mut cred: CREDENTIALW = unsafe { std::mem::zeroed() };
    cred.Flags = 0;
    cred.Type = CRED_TYPE_GENERIC;
    cred.TargetName = target.as_ptr() as *mut u16;
    cred.Persist = CRED_PERSIST_ENTERPRISE;
    cred.CredentialBlobSize = key_blob_size;
    cred.CredentialBlob = key_wide.as_ptr() as *mut u16 as *mut u8;

    unsafe {
        let status = CredWriteW(&mut cred, 0);
        if status != 0 {
            return Err(format!("CredWriteW failed with status: {}", status));
        }
    }

    Ok(())
}

/// Delete the NVIDIA API key from Windows Credential Manager.
/// Returns Ok(true) if deleted, Ok(false) if not found.
pub fn delete_api_key() -> Result<bool, String> {
    let target = to_wide_null(CREDENTIAL_TARGET);

    unsafe {
        let status = CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0);

        if status != 0 {
            // Credential not found
            return Ok(false);
        }

        Ok(true)
    }
}

/// Validate NVIDIA API key format.
/// Checks that the key is non-empty and starts with "nvapi-".
/// This is a format-only check; live authentication is not performed.
pub async fn test_api_key(key: &str) -> Result<(), String> {
    if key.is_empty() {
        return Err("API key is empty".to_string());
    }
    if !key.starts_with("nvapi-") {
        return Err("Invalid NVIDIA API key format: key must start with 'nvapi-'".to_string());
    }
    Ok(())
}
