use color_eyre::eyre::Result;

use crate::{
    core::app::{App, Screen},
    features::categories::repository
};

pub fn load(app: &mut App) -> Result<()> {
    app.categories_state.categories = repository::find_all(&app.conn)?;
    Ok(())
}

pub fn save(app: &mut App) -> Result<()> {
    if app.categories_state.form_state.is_editing {
        repository::update(&app.conn, &app.categories_state.form_state.entity)?;
    } else {
        repository::create(&app.conn, &app.categories_state.form_state.entity)?;
    }

    app.categories_state.form_state.is_open = false;
    app.navigate(Screen::Categories)?;

    Ok(())
}

pub fn delete(app: &mut App) -> Result<()> {
    if let Some(row) = app.categories_state.table_state.selected()
        .and_then(|i| app.categories_state.categories.get(i)) 
    {
        repository::delete(&app.conn, &row)?;
        app.navigate(Screen::Categories)?;
    }

    Ok(())
}
