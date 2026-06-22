use color_eyre::eyre::{Result};
use rusqlite::{Connection, Row, params};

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

pub fn create(conn: &Connection, entity: &Category) -> Result<()> {
    conn.execute(
        "INSERT INTO categories (name) VALUES (?1)", 
        [&entity.name]
    )?;

    Ok(())
}

pub fn update(conn: &Connection, entity: &Category) -> Result<()> {
    conn.execute(
        "UPDATE categories SET name = ?1 WHERE id = ?2", 
        params![&entity.name, &entity.id]
    )?;

    Ok(())
}

pub fn delete(conn: &Connection, entity: &Category) -> Result<()> {
    conn.execute(
        "DELETE FROM categories WHERE id = ?1",
        [&entity.id]
    )?;

    Ok(())
}
