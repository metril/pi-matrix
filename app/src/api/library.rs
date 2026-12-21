use super::{ApiError, Body, ErrorBody, InUse, Shared};
use crate::library::{LibError, Page, PageData, Playlist, PlaylistItem};
use crate::models::FieldError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;

/// Playlist as sent to `PUT /playlists/{id}`.
#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct PlaylistIn {
    pub id: String,
    pub name: String,
    pub items: Vec<PlaylistItem>,
    /// Listed in Home Assistant's playlist select. Absent: an existing playlist keeps its
    /// value and a new one is listed.
    pub ha: Option<bool>,
}

async fn run<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ApiError::Server(e.to_string()))
}

fn same_id(path: &str, body: &str) -> Result<(), ApiError> {
    if path == body {
        Ok(())
    } else {
        Err(ApiError::Field(FieldError::new(
            "id",
            "must equal the id in the path",
        )))
    }
}

#[utoipa::path(get, path = "/pages", tag = "library", security(("bearer" = [])),
    responses((status = 200, body = Vec<Page>), (status = 401, body = ErrorBody)))]
pub async fn list_pages(State(c): State<Shared>) -> Json<Vec<Page>> {
    Json(c.state.library.get().pages.clone())
}

/// One page with its current live data (a page list can be a revision behind live values).
#[utoipa::path(get, path = "/pages/{id}", tag = "library", security(("bearer" = [])),
    params(("id" = String, Path)),
    responses((status = 200, body = Page), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody)))]
pub async fn get_page(
    State(c): State<Shared>,
    Path(id): Path<String>,
) -> Result<Json<Page>, ApiError> {
    c.state
        .library
        .get()
        .pages
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .map(Json)
        .ok_or_else(|| ApiError::from(LibError::NotFound))
}

/// Creates or replaces a page. Live data (text, value, percent, points) pushed by
/// `PATCH /pages/{id}/data` is kept in memory only. If the body's data fields equal the last
/// saved ones (a client echoing what it loaded), the page keeps its current live data, so a
/// stale copy cannot overwrite a newer value. A body whose data differs from the saved data
/// is taken as an edit and replaces the live data.
#[utoipa::path(put, path = "/pages/{id}", tag = "library", security(("bearer" = [])),
    params(("id" = String, Path, description = "Page id, must equal the body id")),
    request_body = Page,
    responses((status = 201, body = Page, description = "Created"),
        (status = 200, body = Page, description = "Replaced"),
        (status = 401, body = ErrorBody), (status = 422, body = FieldError),
        (status = 500, body = ErrorBody),
        (status = 507, body = ErrorBody, description = "Library full")))]
pub async fn put_page(
    State(c): State<Shared>,
    Path(id): Path<String>,
    Body(page): Body<Page>,
) -> Result<(StatusCode, Json<Page>), ApiError> {
    same_id(&id, &page.id)?;
    run(move || {
        let new = !c.state.library.get().pages.iter().any(|p| p.id == page.id);
        c.state.put_page(page.clone())?;
        let code = if new {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        };
        Ok((code, Json(page)))
    })
    .await?
}

#[utoipa::path(patch, path = "/pages/{id}/data", tag = "library", security(("bearer" = [])),
    params(("id" = String, Path)), request_body = PageData,
    responses((status = 200, body = Page), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 422, body = FieldError)))]
pub async fn patch_page_data(
    State(c): State<Shared>,
    Path(id): Path<String>,
    Body(data): Body<PageData>,
) -> Result<Json<Page>, ApiError> {
    let page = c.state.library.patch_data(&id, data)?;
    Ok(Json(page))
}

#[utoipa::path(delete, path = "/pages/{id}", tag = "library", security(("bearer" = [])),
    params(("id" = String, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = InUse, description = "Used by playlists (or `panel`)")))]
pub async fn delete_page(
    State(c): State<Shared>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    run(move || c.state.delete_page(&id)).await??;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/playlists", tag = "library", security(("bearer" = [])),
    responses((status = 200, body = Vec<Playlist>), (status = 401, body = ErrorBody)))]
pub async fn list_playlists(State(c): State<Shared>) -> Json<Vec<Playlist>> {
    Json(c.state.library.get().playlists.clone())
}

#[utoipa::path(put, path = "/playlists/{id}", tag = "library", security(("bearer" = [])),
    params(("id" = String, Path, description = "Playlist id, must equal the body id")),
    request_body = PlaylistIn,
    responses((status = 201, body = Playlist, description = "Created"),
        (status = 200, body = Playlist, description = "Replaced"),
        (status = 401, body = ErrorBody), (status = 422, body = FieldError),
        (status = 500, body = ErrorBody),
        (status = 507, body = ErrorBody, description = "Library full")))]
pub async fn put_playlist(
    State(c): State<Shared>,
    Path(id): Path<String>,
    Body(inp): Body<PlaylistIn>,
) -> Result<(StatusCode, Json<Playlist>), ApiError> {
    same_id(&id, &inp.id)?;
    run(move || {
        let old = c
            .state
            .library
            .get()
            .playlists
            .iter()
            .find(|p| p.id == inp.id)
            .map(|p| p.ha);
        let new = old.is_none();
        let pl = Playlist {
            ha: inp.ha.or(old).unwrap_or(true),
            id: inp.id,
            name: inp.name,
            items: inp.items,
        };
        c.state.put_playlist(pl.clone())?;
        let code = if new {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        };
        Ok((code, Json(pl)))
    })
    .await?
}

#[utoipa::path(delete, path = "/playlists/{id}", tag = "library", security(("bearer" = [])),
    params(("id" = String, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = InUse, description = "`panel` while the panel shows it")))]
pub async fn delete_playlist(
    State(c): State<Shared>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    run(move || c.state.delete_playlist(&id)).await??;
    Ok(StatusCode::NO_CONTENT)
}
