use rusqlite::Row;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    pub id: String,
    pub merchant: Option<String>,
    pub total_cents: i64,
    pub currency: String,
    pub purchased_at: Option<String>,
    pub category: Option<String>,
    pub image_path: String,
    pub raw_ocr: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Receipt {
    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Receipt {
            id: row.get("id")?,
            merchant: row.get("merchant")?,
            total_cents: row.get("total_cents")?,
            currency: row.get("currency")?,
            purchased_at: row.get("purchased_at")?,
            category: row.get("category")?,
            image_path: row.get("image_path")?,
            raw_ocr: row.get("raw_ocr")?,
            status: row.get("status")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}

/// Editable fields applied during review. Absent (None) fields are left unchanged.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptUpdate {
    #[serde(default, deserialize_with = "double_option")]
    pub merchant: Option<Option<String>>,
    pub total_cents: Option<i64>,
    #[serde(default, deserialize_with = "double_option")]
    pub purchased_at: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub category: Option<Option<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptFilter {
    pub category: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotal {
    pub category: String,
    pub total_cents: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub total_cents: i64,
    pub by_category: Vec<CategoryTotal>,
}

/// Distinguishes "field absent" from "field present and null" in incoming JSON,
/// so review edits can explicitly clear a value.
fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}
