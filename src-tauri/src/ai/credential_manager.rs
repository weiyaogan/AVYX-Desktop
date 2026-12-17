use crate::ai::get_ai_model;
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::time::Duration;
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_ENTERPRISE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};

const CREDENTIAL_TARGET: &str = "AVYX_NVIDIA_API_KEY";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

use windows_sys::Win32::Foundation::ERROR_NOT_FOUND;

/// Read the NVIDIA API key from Windows Credential Manager.
/// Returns Ok(Some(key)) if found, Ok(None) if not found, Err on failure.
pub fn get_api_key() -> Result<Option<String>, String> {
    let target = to_wide_null(CREDENTIAL_TARGET);
    let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    unsafe {
        let status = CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr);

        if status == 0 {
            if cred_ptr.is_null() {
                return Ok(None);
            }
            return Err(format!("CredReadW failed with status: {}", status));
        }

        let cred = &*cred_ptr;
        let key = if cred.CredentialBlobSize > 0 && !cred.CredentialBlob.is_null() {
            let blob_u16 = unsafe {
                std::slice::from_raw_parts(
                    cred.CredentialBlob as *const u16,
                    cred.CredentialBlobSize as usize / 2,
                )
            };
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
pub fn store_api_key(key: &str) -> Result<(), String> {
    let target = to_wide_null(CREDENTIAL_TARGET);
    let key_wide: Vec<u16> = OsStr::new(key).encode_wide().collect();
    let key_blob_size = (key_wide.len() * 2) as u32;

    let mut cred: CREDENTIALW = unsafe { std::mem::zeroed() };
    cred.Flags = 0;
    cred.Type = CRED_TYPE_GENERIC;
    cred.TargetName = target.as_ptr() as *mut u16;
    cred.Persist = CRED_PERSIST_ENTERPRISE;
    cred.CredentialBlobSize = key_blob_size;
    cred.CredentialBlob = key_wide.as_ptr() as *mut u16 as *mut u8;

    let status = unsafe { CredWriteW(&mut cred, 0) };
    if status == 0 {
        let last_err = unsafe { windows_sys::Win32::Foundation::GetLastError() };
        return Err(format!("CredWriteW failed with last error: {}", last_err));
    }

    Ok(())
}

/// Delete the NVIDIA API key from Windows Credential Manager.
/// Returns Ok(true) if deleted, Ok(false) if not found.
pub fn delete_api_key() -> Result<bool, String> {
    let target = to_wide_null(CREDENTIAL_TARGET);

    let status = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
    if status == 0 {
        let last_err = unsafe { windows_sys::Win32::Foundation::GetLastError() };
        if last_err == ERROR_NOT_FOUND {
            return Ok(false); // nothing existed to delete
        }
        return Err(format!("CredDeleteW failed with last error: {}", last_err));
    }

    Ok(true)
}

/// Returns true if a Credential Manager API BOOL return value indicates
/// success (nonzero = TRUE), false if it indicates failure (zero = FALSE).
/// Must be called immediately after the API call.
fn is_bool_success(status: i32) -> bool {
    status != 0
}

/// Validate NVIDIA API key format.
/// Checks that the key is non-empty and starts with "nvapi-".
/// This is a format-only check; live authentication is not performed.
pub fn test_api_key_format(key: &str) -> Result<(), String> {
    if key.is_empty() {
        return Err("API key is empty".to_string());
    }
    if !key.starts_with("nvapi-") {
        return Err("Invalid NVIDIA API key format: key must start with 'nvapi-'".to_string());
    }
    Ok(())
}

/// Parse a NVIDIA test chat completion response body.
/// Validates that the response contains at least one choice with non-empty content.
fn parse_nim_test_response(body: &serde_json::Value) -> Result<(), String> {
    let choices = body["choices"]
        .as_array()
        .ok_or_else(|| "missing choices array".to_string())?;

    if choices.is_empty() {
        return Err("no choices in response".to_string());
    }

    let message = choices[0]["message"]
        .as_object()
        .ok_or_else(|| "missing message object in first choice".to_string())?;

    let content = message
        .get("content")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing content string in message".to_string())?;

    if content.trim().is_empty() {
        let finish_reason = choices[0]["finish_reason"].as_str().unwrap_or("unknown");
        return Err(format!(
            "empty content in NVIDIA response (finish_reason: {})",
            finish_reason
        ));
    }

    Ok(())
}

/// Production NVIDIA API endpoint used by `test_api_key_live`.
pub(crate) const NVIDIA_API_URL: &str = "https://integrate.api.nvidia.com/v1/chat/completions";

/// Perform a genuine, minimal authenticated request to a given URL.
/// Used for testing with a mock server; the production entry point
/// `test_api_key_live` always uses the real NVIDIA endpoint.
/// `timeout` is the HTTP request timeout for both connection and body read.
/// Production uses 15s; tests may pass a short value.
pub(crate) async fn test_api_key_live_with_url(
    key: &str,
    url: &str,
    timeout: Duration,
) -> Result<(), String> {
    test_api_key_format(key)?;

    let client = reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let payload = serde_json::json!({
        "model": get_ai_model(),
        "messages": [
            { "role": "user", "content": "Reply with exactly OK." }
        ],
        "stream": false,
        "temperature": 0.0,
        "max_tokens": 32,
        "chat_template_kwargs": { "enable_thinking": false },
    });

    let resp = tokio::time::timeout(
        timeout,
        client
            .post(url)
            .header("Authorization", format!("Bearer {}", key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send(),
    )
    .await
    .map_err(|_| format!("Request timed out after {:?}", timeout))?
    .map_err(|e| format!("Network error contacting NVIDIA API: {}", e))?;

    let status = resp.status();

    // NVIDIA may return HTTP 202 (async-queued inference). Do not mistake a
    // pending response for successful completion.
    if status.as_u16() == 202 {
        return Err(
            "NVIDIA API request accepted but still pending (HTTP 202). Try again.".to_string(),
        );
    }

    if !status.is_success() {
        let err_text = resp.text().await.unwrap_or_default();
        let sanitized_err = if err_text.contains(key) {
            err_text.replace(key, "[REDACTED]")
        } else {
            err_text
        };
        return match status.as_u16() {
            401 | 403 => Err(format!(
                "NVIDIA API authentication failed (HTTP {}): invalid API key. Details: {}",
                status, sanitized_err
            )),
            402 => Err(format!(
                "NVIDIA API insufficient credits (HTTP 402). Details: {}",
                sanitized_err
            )),
            404 => Err(format!(
                "NVIDIA model not found (HTTP 404). Details: {}",
                sanitized_err
            )),
            422 => Err(format!(
                "NVIDIA API request validation failed (HTTP 422). Details: {}",
                sanitized_err
            )),
            429 => Err(format!(
                "NVIDIA API rate limit exceeded (HTTP 429). Details: {}",
                sanitized_err
            )),
            500..=599 => Err(format!(
                "NVIDIA API service unavailable (HTTP {}): {}",
                status, sanitized_err
            )),
            _ => Err(format!(
                "NVIDIA API returned HTTP {}: {}",
                status, sanitized_err
            )),
        };
    }

    let body: serde_json::Value = tokio::time::timeout(timeout, resp.json::<serde_json::Value>())
        .await
        .map_err(|_| format!("Request timed out after {:?}", timeout))?
        .map_err(|e| format!("Invalid JSON response from NVIDIA API: {}", e))?;

    parse_nim_test_response(&body)
}

/// Perform a genuine, minimal authenticated request to the production NVIDIA endpoint.
pub async fn test_api_key_live(key: &str) -> Result<(), String> {
    test_api_key_live_with_url(key, NVIDIA_API_URL, Duration::from_secs(15)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_key_live_genuine_request_timeout() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let url = format!("http://{}/v1/chat/completions", addr);

        let (release_tx, release_rx) = std::sync::mpsc::channel();

        let server_handle = std::thread::spawn(move || {
            if let Ok((mut stream, _addr)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let mut total = 0usize;
                while total < buf.len() {
                    match stream.read(&mut buf[total..]) {
                        Ok(0) => break,
                        Ok(n) => {
                            total += n;
                            if total >= 4 && buf[..total].windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                // Send headers but deliberately stall the body to force a timeout.
                let headers = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 1000\r\n\r\n";
                let _ = stream.write_all(headers);
                let _ = stream.flush();
                let _ = release_rx.recv_timeout(std::time::Duration::from_secs(20));
            }
        });

        let rt = tokio::runtime::Runtime::new().unwrap();
        let start = std::time::Instant::now();
        let result = rt.block_on(async {
            crate::ai::credential_manager::test_api_key_live_with_url(
                "nvapi-test-key-12345",
                &url,
                Duration::from_secs(1),
            )
            .await
        });
        let elapsed = start.elapsed();

        release_tx.send(()).ok();
        assert!(result.is_err(), "Expected error from stalled server");
        let err = result.unwrap_err();
        // The stalled server causes either a reqwest timeout or a JSON decoding
        // error; either way it proves the request didn't hang indefinitely.
        assert!(
            err.contains("timed out") || err.contains("timeout") || err.contains("decoding"),
            "Error should indicate a timeout or decoding failure, got: {}",
            err
        );
        assert!(
            elapsed < Duration::from_secs(4),
            "Elapsed {:?} should be under 4s for a stalled request",
            elapsed
        );
    }

    #[test]
    fn test_api_key_format_valid() {
        assert!(test_api_key_format("nvapi-valid-key-12345").is_ok());
        assert!(test_api_key_format("nvapi-").is_ok());
    }

    #[test]
    fn test_api_key_format_invalid() {
        assert!(test_api_key_format("").is_err());
        assert!(test_api_key_format("invalid-key").is_err());
        assert!(test_api_key_format("sk-12345").is_err());
        assert!(test_api_key_format("NVAI-KEY").is_err());
    }

    #[test]
    fn test_api_key_live_http_200_success() {
        let body = r#"{"choices":[{"message":{"content":"OK"},"finish_reason":"stop"}]}"#;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let url = format!("http://{}/v1/chat/completions", addr);

        let server_handle = std::thread::spawn(move || {
            if let Ok((mut stream, _addr)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let mut total = 0usize;
                while total < buf.len() {
                    match stream.read(&mut buf[total..]) {
                        Ok(0) => break,
                        Ok(n) => {
                            total += n;
                            if total >= 4 && buf[..total].windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });

        let rt = tokio::runtime::Runtime::new().unwrap();
        let start = std::time::Instant::now();
        let result = rt.block_on(async {
            test_api_key_live_with_url("nvapi-test-key-12345", &url, Duration::from_secs(15)).await
        });
        let elapsed = start.elapsed();

        println!("HTTP 200 elapsed: {:?}", elapsed);
        assert!(
            result.is_ok(),
            "Expected Ok for HTTP 200 with valid content, got: {:?}",
            result
        );
        assert!(
            elapsed < Duration::from_secs(5),
            "Elapsed time {:?} should be under 5s for a successful response",
            elapsed
        );
    }
}
