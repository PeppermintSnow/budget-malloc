use color_eyre::eyre::{Result};
use rusqlite::{Connection, Row};

use crate::features::categories::model::Category;

fn map_category(row: &Row) -> rusqlite::Result<Category> {
    Ok(Category {
        id: row.get("id")?,
        name: row.get("name")?,
        created_at: row.get("created_at")?
    })
}

pub fn find_all(conn: &Connection) -> Result<Vec<Category>> {
    let mut stmt = conn.prepare(
        "
        SELECT 
            id,
			name,
			created_at
        FROM categories
        ORDER BY created_at DESC
        LIMIT 50
        "
    )?;

    let rows = stmt.query_map([], map_category)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    
    Ok(rows)
}
