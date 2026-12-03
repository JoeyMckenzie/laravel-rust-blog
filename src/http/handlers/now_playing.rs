use laravel::prelude::*;
use serde_json::{Value, json};

use crate::spotify;

/// The footer widget's poll target.
pub async fn show() -> laravel::Result<Json<Value>> {
    let now_playing = spotify::cached_now_playing().await?;

    Ok(Json(json!({ "nowPlaying": now_playing })))
}
