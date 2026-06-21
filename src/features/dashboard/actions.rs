use color_eyre::eyre::Result;

use crate::{
    core::app::App,
    features::transactions::repository::find_recent_with_totals
};

pub fn load(app: &mut App) -> Result<()> {
    app.dashboard_state.transactions = find_recent_with_totals(&app.conn)?;
    Ok(())
}
