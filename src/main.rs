use axum::{routing::{get, post, delete, put}, Router};

mod user;
use crate::user::{list_users, create_user, delete_user, update_user, DB};


#[tokio::main]
async fn main() {
    //create database
    let db = DB::default();

    //create router
    let app = Router::new()
    .route("/user", get(list_users))
    .route("/user", post(create_user))
    .route("/user/:id", delete(delete_user))
    .route("/user/:id", put(update_user))
    .with_state(db);

    //bind router to TCP listener
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server launched on http://127.0.0.1:3000");

    //serve router
    axum::serve(listener, app).await.unwrap();
}
