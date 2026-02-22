use axum::{
    extract::State,
    extract::Path,
    Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
pub type DB = Arc<Mutex<Vec<User>>>;


//database model
#[derive(Serialize, Deserialize, Clone)]
pub struct User{
    id: u64,
    name: String,
    email: String,
    password: String,
}
//client request
#[derive(Deserialize)]
pub struct NewUser{
    name: String,
    email: String,
    password: String,
}

//list users
pub async fn list_users(State(db): State<DB>) -> Json<Vec<User>> {
    let users = db.lock().unwrap();
    Json(users.clone())
}

//create user
pub async fn create_user(State(db): State<DB>, Json(new_user): Json<NewUser>) -> Json<User> {
    let mut users = db.lock().unwrap();

    let new_user = User{
        id: (users.len() as u64) + 1,
        name: new_user.name,
        email: new_user.email,
        password: new_user.password,
    };

    users.push(new_user.clone());
    Json(new_user)
}

//delete user
pub async fn delete_user(
    State(db): State<DB>,
    Path(id): Path<u64>,
) -> Result<Json<String>, StatusCode> {
    let mut users = db.lock().unwrap();
    
    let before = users.len();
    users.retain(|u| u.id != id);

    if users.len() < before {
        Ok(Json(format!("User {} deleted", id)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

//update user
pub async fn update_user(
    State(db): State<DB>,
    Path(id): Path<u64>,
    Json(payload): Json<NewUser>,
) -> Result<Json<User>, StatusCode> {
    let mut users = db.lock().unwrap();

    if let Some(user) = users.iter_mut().find(|u| u.id == id) {
        user.name = payload.name;
        user.email = payload.email;
        user.password = payload.password;
        Ok(Json(user.clone()))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}