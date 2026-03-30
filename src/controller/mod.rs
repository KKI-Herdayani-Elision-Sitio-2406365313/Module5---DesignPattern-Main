pub mod product;
pub mod notification;

use rocket::fairing::AdHoc;

pub fn route_stage() -> rocket::fairing::AdHoc {
    rocket::fairing::AdHoc::on_ignite("Notification Routes", |rocket| async {
        rocket.mount("/notification", routes![
            notification::subscribe,
            notification::unsubscribe
        ])
    })
}
