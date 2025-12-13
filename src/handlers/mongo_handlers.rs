use actix_web::{web, HttpResponse};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/mongo")
            .route(web::get().to(get_mongo_data))
    );
}

async fn get_mongo_data() -> HttpResponse {
    HttpResponse::Ok().body("Mongo data")
}
