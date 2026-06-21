use chrono::{Datelike, Local, TimeZone};
use color_eyre::eyre::{Result};
use rusqlite::{Connection, Row};

use crate::features::transactions::model::Transaction;

fn map_transaction(row: &Row) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: row.get("id")?,
        payment_source_id: row.get("payment_source_id")?,
        name: row.get("name")?,
        location_id: row.get("location_id")?,
        transaction_at: row.get("transaction_at")?,
        description: row.get("description")?,
        total: row.get("total")?,
        created_at: row.get("created_at")?
    })
}

pub fn find_recent_with_totals(conn: &Connection) -> Result<Vec<Transaction>> {
    let mut stmt = conn.prepare(
        "
        SELECT 
            t.id,
			t.payment_source_id,
			t.name,
			t.location_id,
			t.transaction_at,
			t.description,
			t.created_at,
            COALESCE(SUM(td.subtotal), 0) AS total
        FROM transactions t
        LEFT JOIN transaction_details td
            ON t.id = td.transaction_id
        GROUP BY t.id
        ORDER BY t.transaction_at DESC
        LIMIT 50
        "
    )?;

    let rows = stmt.query_map([], map_transaction)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    
    Ok(rows)
}

pub fn find_monthly_expense(conn: &Connection) -> Result<i64> {
    let now = Local::now();
    let start = Local.with_ymd_and_hms(now.year(), now.month(), 1, 0, 0, 0)
        .unwrap()
        .timestamp();
    let end = if now.month() == 12 {
        Local.with_ymd_and_hms(now.year() + 1, 1, 1, 0, 0, 0)
    } else {
        Local.with_ymd_and_hms(now.year(), now.month() + 1, 1, 0, 0, 0)
    }
    .unwrap()
    .timestamp();

    Ok(
        conn.query_row(
            "
            SELECT COALESCE(SUM(td.subtotal), 0) AS total
            FROM transactions t 
            LEFT JOIN transaction_details td
                ON t.id = td.transaction_id
            WHERE t.transaction_at >= ?
                AND t.transaction_at < ?
            ",
            [start, end],
            |r| r.get(0)
        )?
    )
}
