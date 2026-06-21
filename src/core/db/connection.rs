use color_eyre::eyre::{Context, Result};
use rusqlite::{Connection};

pub fn connect() -> Result<Connection> {
    let connection = Connection::open_in_memory()
        .wrap_err("failed to open database")?;

    migrate(&connection).wrap_err("failed to migrate schemas")?;

    Ok(connection)
}

fn migrate(conn: &Connection) -> Result<()> {
    conn.execute(
        " 
        CREATE TABLE IF NOT EXISTS migrations (
            version INTEGER PRIMARY KEY
        )
        ", 
        []
    )?;

    let current_version: u16 = conn.query_row(
        "
        SELECT COALESCE(MAX(version), 0)
        FROM migrations
        ",
        [],
        |r| r.get(0)
    )?;

    if current_version < 1 {
        apply_migration(conn, 1, include_str!("./migrations/001_init.sql"))
            .wrap_err("failed to apply migration 001")?;
    }

    Ok(())
}

fn apply_migration(conn: &Connection, version: u16, sql: &str) -> Result<()> {
    let tx = conn.unchecked_transaction()?;

    tx.execute_batch(sql)?;

    tx.execute(
        "INSERT INTO migrations(version) VALUES(?1)",
        [version]
    )?;

    tx.commit()?;

    Ok(())
}
