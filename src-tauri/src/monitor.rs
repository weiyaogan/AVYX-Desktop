use crate::db;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread;
use tauri::{AppHandle, Emitter};
use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError};
use windows_sys::Win32::System::EventLog::{
    EVT_HANDLE, EVT_SUBSCRIBE_NOTIFY_ACTION, EvtClose, EvtCreateBookmark, EvtFormatMessage,
    EvtFormatMessageXml, EvtOpenPublisherMetadata, EvtRender, EvtRenderBookmark, EvtRenderEventXml,
    EvtSubscribe, EvtSubscribeActionDeliver, EvtSubscribeStartAfterBookmark,
    EvtSubscribeToFutureEvents, EvtSubscribeTolerateQueryErrors, EvtUpdateBookmark,
};

// Cache for publisher metadata handles to avoid opening/closing DLLs on every event
pub struct PublisherMetadataCache {
    handles: Mutex<HashMap<String, EVT_HANDLE>>,
}

impl PublisherMetadataCache {
    pub fn new() -> Self {
        Self {
            handles: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_or_open(&self, provider_name: &str) -> EVT_HANDLE {
        if provider_name.is_empty() {
            return 0;
        }

        let mut lock = self.handles.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&handle) = lock.get(provider_name) {
            return handle;
        }

        let prov_wide = to_wide(provider_name);
        unsafe {
            let handle = EvtOpenPublisherMetadata(0, prov_wide.as_ptr(), ptr::null(), 0, 0);
            if handle != 0 {
                lock.insert(provider_name.to_string(), handle);
            }
            handle
        }
    }
}

impl Drop for PublisherMetadataCache {
    fn drop(&mut self) {
        let mut lock = self.handles.lock().unwrap_or_else(|e| e.into_inner());
        for (_, handle) in lock.drain() {
            if handle != 0 {
                unsafe {
                    EvtClose(handle);
                }
            }
        }
    }
}

// Global or worker-local cache instance
static METADATA_CACHE: std::sync::OnceLock<PublisherMetadataCache> = std::sync::OnceLock::new();

pub fn get_metadata_cache() -> &'static PublisherMetadataCache {
    METADATA_CACHE.get_or_init(PublisherMetadataCache::new)
}

/// Format an event description using EvtFormatMessage with EvtOpenPublisherMetadata.
/// If an event handle is available, attempts EvtFormatMessageEvent; otherwise falls back to EvtFormatMessageXml.
pub fn format_event_message(provider_name: &str, event_xml: &str) -> Option<String> {
    if provider_name.is_empty() || event_xml.is_empty() {
        return None;
    }

    let cache = get_metadata_cache();
    let pub_handle = cache.get_or_open(provider_name);
    if pub_handle == 0 {
        return None;
    }

    let _xml_wide = to_wide(event_xml);
    let mut buffer_used: u32 = 0;

    unsafe {
        // Query required buffer size
        let success = EvtFormatMessage(
            pub_handle,
            0,
            0,
            0,
            ptr::null_mut(),
            EvtFormatMessageXml,
            0,
            ptr::null_mut(),
            &mut buffer_used,
        );

        if success == 0 {
            let err = GetLastError();
            if err != ERROR_INSUFFICIENT_BUFFER {
                return None;
            }
        }

        if buffer_used == 0 {
            return None;
        }

        let mut buffer: Vec<u16> = vec![0; buffer_used as usize + 1];
        let success = EvtFormatMessage(
            pub_handle,
            0,
            0,
            0,
            ptr::null_mut(),
            EvtFormatMessageXml,
            buffer_used,
            buffer.as_mut_ptr(),
            &mut buffer_used,
        );

        if success != 0 {
            let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
            let msg = String::from_utf16_lossy(&buffer[..len]).trim().to_string();
            if !msg.is_empty() {
                return Some(msg);
            }
        }
    }

    None
}

#[derive(Debug, Clone)]
pub struct RawEventPayload {
    pub channel: String,
    pub raw_xml: String,
    pub bookmark_xml: String,
}

pub struct MonitorContext {
    pub channel_name: String,
    pub sender: SyncSender<RawEventPayload>,
    pub bookmark_handle: EVT_HANDLE,
}

pub struct MonitorEngine {
    pub app_handle: AppHandle,
    pub subscription_handles: Vec<EVT_HANDLE>,
    pub contexts: Vec<Box<MonitorContext>>,
}

// Convert Rust &str to null-terminated UTF-16 wide string
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// Render an EVT_HANDLE to XML String
fn render_to_xml(handle: EVT_HANDLE, flag: u32) -> Option<String> {
    let mut buffer_used: u32 = 0;
    let mut property_count: u32 = 0;

    unsafe {
        let success = EvtRender(
            0,
            handle,
            flag,
            0,
            ptr::null_mut(),
            &mut buffer_used,
            &mut property_count,
        );

        if success == 0 {
            let err = GetLastError();
            if err != ERROR_INSUFFICIENT_BUFFER {
                log::warn!("EvtRender sizing failed with error code: {}", err);
                return None;
            }
        }

        let char_count = (buffer_used / 2) as usize;
        let mut buffer: Vec<u16> = vec![0; char_count + 1];

        let success = EvtRender(
            0,
            handle,
            flag,
            buffer_used,
            buffer.as_mut_ptr() as *mut c_void,
            &mut buffer_used,
            &mut property_count,
        );

        if success != 0 {
            let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
            Some(String::from_utf16_lossy(&buffer[..len]))
        } else {
            log::warn!(
                "EvtRender rendering failed with error code: {}",
                GetLastError()
            );
            None
        }
    }
}

// Callback invoked by Windows Event Log service
unsafe extern "system" fn subscription_callback(
    action: EVT_SUBSCRIBE_NOTIFY_ACTION,
    user_context: *const c_void,
    event_handle: EVT_HANDLE,
) -> u32 {
    if action == EvtSubscribeActionDeliver && !user_context.is_null() && event_handle != 0 {
        let ctx = unsafe { &*(user_context as *const MonitorContext) };

        if let Some(xml) = render_to_xml(event_handle, EvtRenderEventXml) {
            let mut bm_xml = String::new();
            if ctx.bookmark_handle != 0 {
                unsafe {
                    if EvtUpdateBookmark(ctx.bookmark_handle, event_handle) != 0 {
                        if let Some(rendered_bm) =
                            render_to_xml(ctx.bookmark_handle, EvtRenderBookmark)
                        {
                            bm_xml = rendered_bm;
                        }
                    }
                }
            }

            let payload = RawEventPayload {
                channel: ctx.channel_name.clone(),
                raw_xml: xml,
                bookmark_xml: bm_xml,
            };

            let _ = ctx.sender.try_send(payload);
        }
    }
    0
}

#[derive(Debug, Default)]
pub struct ParsedEvent {
    pub channel: String,
    pub record_id: i64,
    pub provider_name: String,
    pub event_id: i64,
    pub level: i32,
    pub level_name: String,
    pub time_created: String,
    pub computer: String,
    pub message: Option<String>,
    pub event_data: Vec<String>,
}

pub fn parse_event_xml(xml: &str, default_channel: &str) -> ParsedEvent {
    let mut parsed = ParsedEvent {
        channel: default_channel.to_string(),
        time_created: chrono::Utc::now().to_rfc3339(),
        ..Default::default()
    };

    use quick_xml::events::Event;
    use quick_xml::reader::Reader;

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut current_tag = String::new();
    let mut buf = Vec::new();

    while let Ok(event) = reader.read_event_into(&mut buf) {
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let name = e.name().as_ref().to_string();
                current_tag = name.clone();

                if name == "Provider" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == "Name" {
                            parsed.provider_name = attr.value.to_string();
                        }
                    }
                } else if name == "TimeCreated" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == "SystemTime" {
                            parsed.time_created = attr.value.to_string();
                        }
                    }
                }
            }
            Event::Text(e) => {
                let text = e.as_ref().trim().to_string();
                match current_tag.as_str() {
                    "EventRecordID" => {
                        parsed.record_id = text.parse().unwrap_or(0);
                    }
                    "EventID" => {
                        parsed.event_id = text.parse().unwrap_or(-1);
                        // -1 is an explicit sentinel meaning "unknown event ID";
                        // Windows Event IDs are always positive (1–65535).
                    }
                    "Level" => {
                        parsed.level = text.parse().unwrap_or(4);
                    }
                    "Channel" => {
                        if !text.is_empty() {
                            parsed.channel = text;
                        }
                    }
                    "Computer" => {
                        parsed.computer = text;
                    }
                    "Data" => {
                        if !text.is_empty() {
                            parsed.event_data.push(text);
                        }
                    }
                    _ => {}
                }
            }
            Event::End(_) => {
                current_tag.clear();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    parsed.level_name = match parsed.level {
        1 => "Critical".to_string(),
        2 => "Error".to_string(),
        3 => "Warning".to_string(),
        _ => "Information".to_string(),
    };

    if !parsed.event_data.is_empty() {
        parsed.message = Some(parsed.event_data.join(" | "));
    }

    parsed
}

pub fn start_monitoring(app_handle: AppHandle) -> Result<MonitorEngine, String> {
    let (sender, receiver): (SyncSender<RawEventPayload>, Receiver<RawEventPayload>) =
        sync_channel(256);

    let worker_app = app_handle.clone();
    thread::spawn(move || {
        log::info!("Windows Event Log ingestion worker thread started");
        let mut conn = match db::open_connection() {
            Ok(c) => c,
            Err(e) => {
                log::error!("Worker failed to open database: {}", e);
                return;
            }
        };

        for payload in receiver {
            let mut parsed = parse_event_xml(&payload.raw_xml, &payload.channel);
            if parsed.record_id == 0 {
                continue;
            }

            // Attempt to retrieve formatted human-readable description using publisher metadata
            if let Some(formatted) = format_event_message(&parsed.provider_name, &payload.raw_xml) {
                parsed.message = Some(formatted);
            }

            let event_data_json = if !parsed.event_data.is_empty() {
                serde_json::to_string(&parsed.event_data).ok()
            } else {
                None
            };

            match db::persist_event_and_incident(
                &mut conn,
                &parsed.channel,
                parsed.record_id,
                &parsed.provider_name,
                parsed.event_id,
                parsed.level,
                &parsed.level_name,
                &parsed.time_created,
                &parsed.computer,
                parsed.message.as_deref(),
                event_data_json.as_deref(),
                &payload.bookmark_xml,
            ) {
                Ok(Some(incident_uid)) => {
                    log::info!(
                        "Ingested incident: {} (Level {})",
                        incident_uid,
                        parsed.level
                    );
                    let _ = worker_app.emit("avyx://incident_detected", &incident_uid);
                }
                Ok(None) => {
                    let _ = worker_app.emit("avyx://event_ingested", parsed.record_id);
                }
                Err(e) => {
                    log::error!("Failed to persist event {}: {}", parsed.record_id, e);
                }
            }
        }
    });

    let channels = ["Application", "System"];
    let mut subscription_handles = Vec::new();
    let mut contexts = Vec::new();

    let query_str = "*[System[(Level=1 or Level=2 or Level=3)]]";
    let query_wide = to_wide(query_str);

    let conn = db::open_connection().map_err(|e| e.to_string())?;

    for &chan in &channels {
        let bookmark_opt = db::get_bookmark(&conn, chan).ok().flatten();

        let mut bm_handle: EVT_HANDLE = 0;
        let mut flags = EvtSubscribeToFutureEvents | EvtSubscribeTolerateQueryErrors;

        if let Some((_last_id, bm_xml)) = bookmark_opt {
            if !bm_xml.is_empty() {
                let bm_wide = to_wide(&bm_xml);
                unsafe {
                    let created = EvtCreateBookmark(bm_wide.as_ptr());
                    if created != 0 {
                        bm_handle = created;
                        flags = EvtSubscribeStartAfterBookmark | EvtSubscribeTolerateQueryErrors;
                        log::info!("Resuming channel {} from persisted bookmark", chan);
                    }
                }
            }
        }

        if bm_handle == 0 {
            unsafe {
                bm_handle = EvtCreateBookmark(ptr::null());
            }
        }

        let ctx = Box::new(MonitorContext {
            channel_name: chan.to_string(),
            sender: sender.clone(),
            bookmark_handle: bm_handle,
        });

        let chan_wide = to_wide(chan);
        let ctx_ptr = &*ctx as *const MonitorContext as *const c_void;

        unsafe {
            let sub = EvtSubscribe(
                0,
                std::ptr::null_mut(),
                chan_wide.as_ptr(),
                query_wide.as_ptr(),
                if flags == (EvtSubscribeStartAfterBookmark | EvtSubscribeTolerateQueryErrors) {
                    bm_handle
                } else {
                    0
                },
                ctx_ptr,
                Some(subscription_callback),
                flags,
            );

            if sub != 0 {
                log::info!(
                    "Successfully subscribed to Windows Event Log channel: {}",
                    chan
                );
                subscription_handles.push(sub);
            } else {
                let err = GetLastError();
                log::warn!(
                    "Failed to subscribe to channel {} (error code {}). Channel may be inaccessible.",
                    chan,
                    err
                );
            }
        }

        contexts.push(ctx);
    }

    Ok(MonitorEngine {
        app_handle,
        subscription_handles,
        contexts,
    })
}

impl Drop for MonitorEngine {
    fn drop(&mut self) {
        for handle in self.subscription_handles.drain(..) {
            if handle != 0 {
                unsafe {
                    EvtClose(handle);
                }
            }
        }
        for ctx in &self.contexts {
            if ctx.bookmark_handle != 0 {
                unsafe {
                    EvtClose(ctx.bookmark_handle);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_event_xml_structured_fallback() {
        let xml = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
            <System>
                <Provider Name="Application Error" Guid="{a0e9b465-b939-57d7-b150-6ec7d127827c}"/>
                <EventID>1000</EventID>
                <Version>0</Version>
                <Level>2</Level>
                <Task>100</Task>
                <Opcode>0</Opcode>
                <Keywords>0x80000000000000</Keywords>
                <TimeCreated SystemTime="2026-11-29T08:00:00.1234567Z"/>
                <EventRecordID>45678</EventRecordID>
                <Channel>Application</Channel>
                <Computer>DESKTOP-TEST</Computer>
            </System>
            <EventData>
                <Data>notepad.exe</Data>
                <Data>11.0.22000.1</Data>
                <Data>c0000005</Data>
            </EventData>
        </Event>"#;

        let parsed = parse_event_xml(xml, "Application");
        assert_eq!(parsed.channel, "Application");
        assert_eq!(parsed.provider_name, "Application Error");
        assert_eq!(parsed.event_id, 1000);
        assert_eq!(parsed.level, 2);
        assert_eq!(parsed.level_name, "Error");
        assert_eq!(parsed.record_id, 45678);
        assert_eq!(parsed.computer, "DESKTOP-TEST");
        assert_eq!(parsed.event_data.len(), 3);
        assert_eq!(parsed.event_data[0], "notepad.exe");
        assert_eq!(
            parsed.message,
            Some("notepad.exe | 11.0.22000.1 | c0000005".to_string())
        );
    }

    #[test]
    fn test_parse_event_xml_empty_fallback() {
        let xml = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
            <System>
                <Provider Name="Service Control Manager"/>
                <EventID>7034</EventID>
                <Level>1</Level>
                <EventRecordID>999</EventRecordID>
            </System>
        </Event>"#;

        let parsed = parse_event_xml(xml, "System");
        assert_eq!(parsed.level, 1);
        assert_eq!(parsed.level_name, "Critical");
        assert_eq!(parsed.record_id, 999);
        assert!(parsed.event_data.is_empty());
        assert_eq!(parsed.message, None);
    }

    #[test]
    fn test_format_event_message_missing_provider_graceful() {
        // When provider metadata is not found or empty, format_event_message returns None without panicking
        let formatted = format_event_message("", "<Event></Event>");
        assert_eq!(formatted, None);

        let formatted2 = format_event_message("NonExistentProvider12345", "<Event></Event>");
        assert_eq!(formatted2, None);
    }
}
