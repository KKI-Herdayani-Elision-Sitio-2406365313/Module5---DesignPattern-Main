use rocket::{post, routes};
use rocket::serde::json::Json;
use crate::model::subscriber::Subscriber;
use crate::service::notification::NotificationService;

