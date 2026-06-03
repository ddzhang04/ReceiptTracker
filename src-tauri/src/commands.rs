use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::Connection;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::keychain;
use crate::models::{CategoryTotal, MonthSummary, Receipt, ReceiptFilter, ReceiptUpdate};
use crate::ocr;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub receipts_dir: PathBuf,
}

const DEFAULT_CURRENCY: &str = "USD";

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn get_setting(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        [key],
        |r| r.get::<_, String>(0),
    )
    .ok()
}

fn ext_to_mime(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        "heic" | "heif" => "image/heic",
        "gif" => "image/gif",
        "pdf" => "application/pdf",
        _ => "image/jpeg",
    }
}

// ── Ingest pipeline ──────────────────────────────────────────────────────────
// The single entry point for adding a receipt. Drag-drop and the file picker
// both call import_image; future capture methods (folder-watch, LAN server) can
// reuse this same path/bytes interface.
#[tauri::command]
pub async fn import_image(
    app: AppHandle,
    state: State<'_, AppState>,
    path: Option<String>,
    bytes: Option<Vec<u8>>,
    mime: Option<String>,
) -> Result<Receipt, String> {
    // Resolve raw bytes and a file extension from whichever input was given.
    let (data, ext) = if let Some(p) = path.as_ref() {
        let bytes = fs::read(p).map_err(|e| format!("failed to read {p}: {e}"))?;
        let ext = Path::new(p)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("jpg")
            .to_string();
        (bytes, ext)
    } else if let Some(b) = bytes {
        let ext = mime
            .as_deref()
            .and_then(|m| m.rsplit('/').next())
            .unwrap_or("jpg")
            .to_string();
        (b, ext)
    } else {
        return Err("import_image requires a path or bytes".into());
    };

    let mime_type = ext_to_mime(&ext);
    let id = Uuid::new_v4().to_string();
    let dest = state.receipts_dir.join(format!("{id}.{ext}"));
    fs::write(&dest, &data).map_err(|e| format!("failed to save image: {e}"))?;
    let image_path = dest.to_string_lossy().to_string();

    // Read the configured currency without holding the lock across the OCR await.
    let currency = {
        let conn = state.db.lock().unwrap();
        get_setting(&conn, "currency").unwrap_or_else(|| DEFAULT_CURRENCY.to_string())
    };

    // OCR is best-effort. No key or any failure → empty fields + manual entry.
    let (extracted, raw_ocr) = match keychain::get_api_key() {
        Some(key) => {
            let model = {
                let conn = state.db.lock().unwrap();
                get_setting(&conn, "model").unwrap_or_else(|| ocr::DEFAULT_MODEL.to_string())
            };
            let result = ocr::extract(&key, &model, &data, mime_type).await;
            (result.extracted, Some(result.raw))
        }
        None => (
            ocr::Extracted::default(),
            Some("No API key configured; manual entry.".to_string()),
        ),
    };

    let now = now_iso();
    let receipt = Receipt {
        id: id.clone(),
        merchant: extracted.merchant,
        total_cents: extracted.total_cents.unwrap_or(0),
        currency,
        purchased_at: extracted.date,
        category: extracted.category,
        image_path,
        raw_ocr,
        status: "pending".to_string(),
        created_at: now.clone(),
        updated_at: now,
    };

    {
        let conn = state.db.lock().unwrap();
        conn.execute(
            "INSERT INTO receipts
               (id, merchant, total_cents, currency, purchased_at, category,
                image_path, raw_ocr, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![
                receipt.id,
                receipt.merchant,
                receipt.total_cents,
                receipt.currency,
                receipt.purchased_at,
                receipt.category,
                receipt.image_path,
                receipt.raw_ocr,
                receipt.status,
                receipt.created_at,
                receipt.updated_at,
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    app.emit("receipt-added", &receipt).ok();
    Ok(receipt)
}

#[tauri::command]
pub fn get_receipts(
    state: State<'_, AppState>,
    filter: Option<ReceiptFilter>,
) -> Result<Vec<Receipt>, String> {
    let filter = filter.unwrap_or_default();
    let conn = state.db.lock().unwrap();

    let mut sql = String::from("SELECT * FROM receipts");
    let mut clauses: Vec<String> = Vec::new();
    let mut params: Vec<String> = Vec::new();

    if let Some(cat) = filter.category.filter(|c| !c.is_empty()) {
        params.push(cat);
        clauses.push(format!("category = ?{}", params.len()));
    }
    if let Some(status) = filter.status.filter(|s| !s.is_empty()) {
        params.push(status);
        clauses.push(format!("status = ?{}", params.len()));
    }
    if !clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&clauses.join(" AND "));
    }
    sql.push_str(" ORDER BY purchased_at DESC NULLS LAST, created_at DESC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let param_refs: Vec<&dyn rusqlite::ToSql> =
        params.iter().map(|p| p as &dyn rusqlite::ToSql).collect();
    let rows = stmt
        .query_map(param_refs.as_slice(), Receipt::from_row)
        .map_err(|e| e.to_string())?;

    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_receipt(
    state: State<'_, AppState>,
    id: String,
    fields: ReceiptUpdate,
) -> Result<Receipt, String> {
    let conn = state.db.lock().unwrap();

    let mut sets: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(merchant) = fields.merchant {
        params.push(Box::new(merchant));
        sets.push(format!("merchant = ?{}", params.len()));
    }
    if let Some(total) = fields.total_cents {
        params.push(Box::new(total));
        sets.push(format!("total_cents = ?{}", params.len()));
    }
    if let Some(date) = fields.purchased_at {
        params.push(Box::new(date));
        sets.push(format!("purchased_at = ?{}", params.len()));
    }
    if let Some(cat) = fields.category {
        params.push(Box::new(cat));
        sets.push(format!("category = ?{}", params.len()));
    }

    params.push(Box::new(now_iso()));
    sets.push(format!("updated_at = ?{}", params.len()));

    params.push(Box::new(id.clone()));
    let sql = format!(
        "UPDATE receipts SET {} WHERE id = ?{}",
        sets.join(", "),
        params.len()
    );
    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    conn.execute(&sql, param_refs.as_slice())
        .map_err(|e| e.to_string())?;

    conn.query_row("SELECT * FROM receipts WHERE id = ?1", [&id], Receipt::from_row)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn confirm_receipt(state: State<'_, AppState>, id: String) -> Result<Receipt, String> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "UPDATE receipts SET status = 'confirmed', updated_at = ?1 WHERE id = ?2",
        rusqlite::params![now_iso(), id],
    )
    .map_err(|e| e.to_string())?;
    conn.query_row("SELECT * FROM receipts WHERE id = ?1", [&id], Receipt::from_row)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_receipt(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().unwrap();
    let image_path: Option<String> = conn
        .query_row("SELECT image_path FROM receipts WHERE id = ?1", [&id], |r| r.get(0))
        .ok();
    conn.execute("DELETE FROM receipts WHERE id = ?1", [&id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    if let Some(p) = image_path {
        let _ = fs::remove_file(p);
    }
    Ok(())
}

#[tauri::command]
pub fn get_month_summary(
    state: State<'_, AppState>,
    month: String,
) -> Result<MonthSummary, String> {
    let conn = state.db.lock().unwrap();
    let like = format!("{month}%");

    let total_cents: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(total_cents), 0) FROM receipts
             WHERE status = 'confirmed' AND purchased_at LIKE ?1",
            [&like],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT COALESCE(category, 'Other') AS cat, SUM(total_cents)
             FROM receipts
             WHERE status = 'confirmed' AND purchased_at LIKE ?1
             GROUP BY cat
             ORDER BY SUM(total_cents) DESC",
        )
        .map_err(|e| e.to_string())?;
    let by_category = stmt
        .query_map([&like], |r| {
            Ok(CategoryTotal {
                category: r.get(0)?,
                total_cents: r.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;

    Ok(MonthSummary {
        month,
        total_cents,
        by_category,
    })
}

#[tauri::command]
pub fn list_categories(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let conn = state.db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT name FROM categories ORDER BY rowid")
        .map_err(|e| e.to_string())?;
    let cats = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    Ok(cats)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, String> {
    let conn = state.db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT key, value FROM settings")
        .map_err(|e| e.to_string())?;
    let mut map: HashMap<String, String> = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<HashMap<_, _>>>()
        .map_err(|e| e.to_string())?;
    map.entry("currency".into())
        .or_insert_with(|| DEFAULT_CURRENCY.to_string());
    Ok(map)
}

#[tauri::command]
pub fn set_setting(state: State<'_, AppState>, key: String, value: String) -> Result<(), String> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        rusqlite::params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn set_api_key(key: String) -> Result<(), String> {
    keychain::set_api_key(&key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn has_api_key() -> bool {
    keychain::has_api_key()
}
