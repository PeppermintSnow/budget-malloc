use color_eyre::eyre::Result;

use crate::{
    core::app::App,
    features::categories::repository::find_all
};

pub fn load(app: &mut App) -> Result<()> {
    app.categories_state.categories = find_all(&app.conn)?;
    Ok(())
}
