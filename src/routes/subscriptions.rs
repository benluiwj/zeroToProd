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

pub async fn subscribe(form: web::Form<FormData>, pool: web::Data<PgPool>) -> HttpResponse {
    let id = sqlx::types::Uuid::from_bytes(*Uuid::new_v4().as_bytes());
    let span = tracing::info_span!("Adding subscriber.", %id, email = %form.email, name=%form.name);
    let _span_guard = span.enter();
    tracing::info!(
        "Request_id {} - Adding '{}' '{}' as a new subscriber.",
        id,
        form.email,
        form.name
    );
    tracing::info!(
        "Request_id {} - Saving new subscriber details in the database.",
        id
    );
    match sqlx::query!(
        "
    INSERT INTO subscriptions (id, email, name, subscribed_at)
    VALUES ($1, $2, $3, $4)
    ",
        id,
        form.email,
        form.name,
        Utc::now()
    )
    .execute(pool.get_ref())
    .await
    {
        Ok(_) => {
            tracing::info!("Request_id {} - New subscriber details have been saved", id);
            HttpResponse::Ok().finish()
        }
        Err(e) => {
            tracing::error!("Request_id {} - Failed to execute query: {:?}", id, e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
