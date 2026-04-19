use actix_web::HttpResponse;
use actix_web::web;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;
#[derive(serde::Deserialize)]
pub struct FormData {
    email: String,
    name: String,
}

#[tracing::instrument(
    name = "Adding new subscriber",
    skip(form, pool),
    fields(
        id = %sqlx::types::Uuid::from_bytes(*Uuid::new_v4().as_bytes()), 
        email= %form.email,
        name=%form.name
    )
)]
pub async fn subscribe(form: web::Form<FormData>, pool: web::Data<PgPool>) -> HttpResponse {
    match insert_subscriber(&pool, &form).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(_) => HttpResponse::InternalServerError().finish()
    }
}

#[tracing::instrument(
    name = "Saving new subscriber details in the database",
    skip(form, pool)
)]
pub async fn insert_subscriber(pool: &PgPool, form: &FormData) -> Result<(), sqlx::Error> {
let id = sqlx::types::Uuid::from_bytes(*Uuid::new_v4().as_bytes());

sqlx::query!(
        "
    INSERT INTO subscriptions (id, email, name, subscribed_at)
    VALUES ($1, $2, $3, $4)
    ",
        id,
        form.email,
        form.name,
        Utc::now()
    )
    .execute(pool)
    .await
    .map_err(|e| {
tracing::error!(" Failed to execute query: {:?}", e);
e
        })?;
    Ok(())
}
