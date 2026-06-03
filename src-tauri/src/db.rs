use rusqlite::Connection;
use std::path::Path;

pub const DEFAULT_CATEGORIES: &[&str] = &[
    "Groceries",
    "Dining",
    "Transport",
    "Shopping",
    "Bills",
    "Health",
    "Entertainment",
    "Other",
];

/// Open the SQLite database, create the schema, and seed defaults. Idempotent.
pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    init_schema(&conn)?;
    seed_categories(&conn)?;
    Ok(conn)
}

fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS receipts (
          id            TEXT PRIMARY KEY,
          merchant      TEXT,
          total_cents   INTEGER NOT NULL,
          currency      TEXT NOT NULL DEFAULT 'USD',
          purchased_at  TEXT,
          category      TEXT,
          image_path    TEXT NOT NULL,
          raw_ocr       TEXT,
          status        TEXT NOT NULL DEFAULT 'pending',
          created_at    TEXT NOT NULL,
          updated_at    TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS categories (name TEXT PRIMARY KEY, color TEXT, budget_cents INTEGER);
        CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        CREATE INDEX IF NOT EXISTS idx_receipts_date ON receipts(purchased_at);
        CREATE INDEX IF NOT EXISTS idx_receipts_cat  ON receipts(category);
        "#,
    )
}

fn seed_categories(conn: &Connection) -> rusqlite::Result<()> {
    for name in DEFAULT_CATEGORIES {
        conn.execute(
            "INSERT OR IGNORE INTO categories (name) VALUES (?1)",
            [name],
        )?;
    }
    Ok(())
}
