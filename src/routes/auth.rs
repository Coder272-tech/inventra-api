use axum::{
    Json,
    extract::Extension,
    http::StatusCode,
};
use tower_cookies::{Cookies, Cookie};
use sqlx::PgPool;

use crate::models::auth::LoginRequest;

#[derive(serde::Serialize)]
pub struct UserResponse {
    pub email: String,
    pub role: String,
}

pub async fn login(
    Json(payload): Json<LoginRequest>,
    Extension(pool): Extension<PgPool>,
    cookies: Cookies,
) -> Result<Json<UserResponse>, (StatusCode, String)> {

    let user = sqlx::query!(
        "SELECT email, role, password_hash FROM users WHERE email = $1",
        payload.email
    )
    .fetch_optional(&pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "DB error".into()))?;

    let user = match user {
        Some(u) => u,
        None => return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into())),
    };

    // MVP password check (replace with hashing later)
    if payload.password != user.password_hash {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into()));
    }

    cookies.add(Cookie::new("session_id", "demo-session"));

    Ok(Json(UserResponse {
        email: user.email,
        role: user.role,
    }))
}

pub async fn me(
    cookies: Cookies,
) -> Result<Json<UserResponse>, StatusCode> {
    if cookies.get("session_id").is_none() {
        return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(Json(UserResponse {
        email: "demo@inventra.com".to_string(),
        role: "store_manager".to_string(),
    }))
}
