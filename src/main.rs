use auth::{with_auth, with_secret};
use db::DB;
use diesel::r2d2::{ConnectionManager, Pool};
use diesel::PgConnection;
use error::Error::DatabaseConnectionError;
use models::Role;
use std::env;
use std::sync::Arc;
use utoipa::{Modify, OpenApi};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa_swagger_ui::Config;
use warp::{reject, Filter, Rejection, Reply};
use warp::http::Uri;
use warp::hyper::{Response, StatusCode};
use warp::path::{FullPath, Tail};
use warp_rate_limit::{with_rate_limit, RateLimitConfig, RetryAfterFormat};

mod auth;
mod error;
mod schema;
mod models;
mod db;
mod routes;

type WebResult<T> = Result<T, Rejection>;

type PgPool = Pool<ConnectionManager<PgConnection>>;

fn pg_pool(db_url: &str) -> PgPool {
    let manager = ConnectionManager::<PgConnection>::new(db_url);
    Pool::builder()
        .max_size(32)
        .build(manager)
        .expect("Postgres connection pool could not be created")
}

fn with_db(pool: PgPool) -> impl Filter<Extract =  (DB,), Error = Rejection> + Clone {
    warp::any()
        .map(move || pool.clone())
        .and_then(|pool: PgPool| async move {  match pool.get() {
            Ok(conn) => Ok(DB::new(conn)),
            Err(_) => Err(reject::custom(DatabaseConnectionError)),
        }})
}

pub fn routes(pg_pool: PgPool) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET env not set");
    let jwt_secret_value: Vec<u8> = secret.into_bytes();
    let jwt_secret = Arc::new(jwt_secret_value); //Replace with Arc

    let config = Arc::new(Config::from("/api-doc.json"));

    let rate_limit = RateLimitConfig {
        max_requests: 5,
        window: std::time::Duration::from_secs(5),
        retry_after_format: RetryAfterFormat::HttpDate,
    };

    let register_route = warp::path!("register")
        .and(warp::post())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(with_rate_limit(rate_limit.clone()))
        .and_then(routes::register_handler);

    let login_route = warp::path!("login")
        .and(warp::post())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(warp::addr::remote())
        .and(with_secret(jwt_secret.clone()))
        .and_then(routes::login_handler);

    let users_route = warp::path!("users")
        .and(warp::get())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::Admin], jwt_secret.clone()))
        .and_then(routes::users_handler);

    let change_password_route = warp::path!("change_password")
        .and(warp::post())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(with_auth(vec![Role::User, Role::Admin], jwt_secret.clone()))
        .and_then(routes::change_password_handler);

    let delete_user_route = warp::path!("users" / i64 )
        .and(warp::delete())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::Admin], jwt_secret.clone()))
        .and_then(routes::delete_user_handler);

    let products_route = warp::path!("products")
        .and(warp::get())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::User, Role::Admin], jwt_secret.clone()))
        .and_then(routes::products_handler);

    let product_route = warp::path!("products" / i64)
        .and(warp::get())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::User, Role::Admin], jwt_secret.clone()))
        .and_then(routes::product_handler);

    let add_product_route = warp::path!("products")
        .and(warp::post())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(with_auth(vec![Role::Admin], jwt_secret.clone()))
        .and_then(routes::add_product_handler);

    let update_product_route = warp::path!("products" / i64 )
        .and(warp::patch())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(with_auth(vec![Role::Admin], jwt_secret.clone()))
        .and_then(routes::update_product_handler);

    let delete_product_route = warp::path!("products" / i64 )
        .and(warp::delete())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::Admin], jwt_secret.clone()))
        .and_then(routes::delete_product_handler);

    let cart_route = warp::path!("carts" / i64)
        .and(warp::get())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::User], jwt_secret.clone()))
        .and_then(routes::user_cart_handler);

    let add_cart_entry_route = warp::path!("carts")
        .and(warp::post())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(with_auth(vec![Role::User], jwt_secret.clone()))
        .and_then(routes::add_cart_entry_handler);

    let delete_cart_entry_route = warp::path!("carts" / i64 )
        .and(warp::delete())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(with_auth(vec![Role::User], jwt_secret.clone()))
        .and_then(routes::delete_cart_entry_handler);

    let update_cart_entry_route = warp::path!("carts" / i64 )
        .and(warp::patch())
        .and(warp::path::end())
        .and(with_db(pg_pool.clone()))
        .and(warp::body::json())
        .and(with_auth(vec![Role::User], jwt_secret.clone()))
        .and_then(routes::update_cart_handler);

    let api_doc = warp::path("api-doc.json")
        .and(warp::get())
        .map(|| warp::reply::json(&ApiDoc::openapi()));

    let swagger_ui = warp::path("swagger-ui")
        .and(warp::get())
        .and(warp::path::full())
        .and(warp::path::tail())
        .and(warp::any().map(move || config.clone()))
        .and_then(serve_swagger);

    let routes = api_doc
        .or(swagger_ui)
        .or(warp::path("api").and(login_route
            .or(register_route)
            .or(users_route)
            .or(change_password_route)
            .or(delete_user_route)
            .or(products_route)
            .or(product_route)
            .or(add_product_route)
            .or(update_product_route)
            .or(delete_product_route)
            .or(cart_route)
            .or(add_cart_entry_route)
            .or(delete_cart_entry_route)
            .or(update_cart_entry_route)
            .recover(error::handle_rejection)));
    routes
}

#[tokio::main]
async fn main() {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL env not set");
    let pg_pool = pg_pool(database_url.as_str());
    warp::serve(routes(pg_pool)).run(([127, 0, 0, 1], 8000)).await;
}

async fn serve_swagger(
    full_path: FullPath,
    tail: Tail,
    config: Arc<Config<'static>>,
) -> Result<Box<dyn Reply + 'static>, Rejection> {
    if full_path.as_str() == "/swagger-ui" {
        return Ok(Box::new(warp::redirect::found(Uri::from_static(
            "/swagger-ui/",
        ))));
    }

    let path = tail.as_str();
    match utoipa_swagger_ui::serve(path, config) {
        Ok(file) => {
            if let Some(file) = file {
                Ok(Box::new(
                    Response::builder()
                        .header("Content-Type", file.content_type)
                        .body(file.bytes),
                ))
            } else {
                Ok(Box::new(StatusCode::NOT_FOUND))
            }
        }
        Err(error) => Ok(Box::new(
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(error.to_string()),
        )),
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::register_handler,
        routes::users_handler,
        routes::login_handler,
        routes::change_password_handler,
        routes::delete_user_handler,
        routes::products_handler,
        routes::product_handler,
        routes::add_product_handler,
        routes::update_product_handler,
        routes::delete_product_handler,
        routes::user_cart_handler,
        routes::add_cart_entry_handler,
        routes::delete_cart_entry_handler,
        routes::update_cart_handler
    ),
    modifiers(&ApiDoc)
)]
pub struct ApiDoc;

impl Modify for ApiDoc {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "auth_token",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .description(Some("Protected by Bearer Key (JWT)"))
                        .build(),
                ),
            )
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
    use warp::http::header::AUTHORIZATION;
    use warp::http::StatusCode;
    use warp::test::request;
    use crate::auth::BEARER;
    use crate::models::{AddProductDTO, LoginRequest, LoginResponse, ProductDTO, RegisterRequest, User};
    use crate::db::tests::get_pool;
    use crate::routes;

    async fn get_auth_token(email: &str, password: &str) -> LoginResponse {
        let pool = get_pool();
        let response = request()
            .method("POST")
            .path("/api/login")
            .remote_addr(SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 12345)))
            .json(&LoginRequest{ email: String::from(email), pwd: String::from(password) })
            .reply(&routes(pool))
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        serde_json::from_slice(response.body()).expect("Can not get response")
    }

    #[tokio::test]
    async fn test_register() {
        let pool = get_pool();
        let response = request()
            .method("POST")
            .path("/api/register")
            .json(&RegisterRequest{ name: String::from("User"), email: String::from("user@example.de"), pwd: String::from("user") })
            .reply(&routes(pool))
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        let user: User = serde_json::from_slice(response.body()).expect("Can not get response");
        assert_eq!(user.name, "User");
        assert!(!user.roles.is_empty());
    }
    
    #[tokio::test]
    async fn test_login() {
        let pool = get_pool();
        let routes = routes(pool);
        let response = request()
            .method("POST")
            .path("/api/login")
            .remote_addr(SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 12345)))
            .json(&LoginRequest{ email: String::from("admin@emple.de"), pwd: String::from("an") })
            .reply(&routes)
            .await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let response = request()
            .method("POST")
            .path("/api/login")
            .remote_addr(SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 12345)))
            .json(&LoginRequest{ email: String::from("admin@example.de"), pwd: String::from("admin") })
            .reply(&routes)
            .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_users() {
        let pool = get_pool();
        let routes = routes(pool);
        let register_response = request()
            .method("POST")
            .path("/api/register")
            .json(&RegisterRequest{ name: String::from("User Get"), email: String::from("userget@example.de"), pwd: String::from("user") })
            .reply(&routes)
            .await;
        assert_eq!(register_response.status(), StatusCode::OK);
        let user_token = get_auth_token("userget@example.de", "user").await;
        let response = request()
            .method("GET")
            .header(AUTHORIZATION, String::from(BEARER) + user_token.token.as_str())
            .path("/api/users")
            .reply(&routes)
            .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let admin_token = get_auth_token("admin@example.de", "admin").await;
        let response = request()
            .method("GET")
            .header(AUTHORIZATION, String::from(BEARER) + admin_token.token.as_str())
            .path("/api/users")
            .reply(&routes)
            .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_product() {
        let pool = get_pool();
        let routes = routes(pool);
        let admin_token = get_auth_token("admin@example.de", "admin").await;
        let register_response = request()
            .method("POST")
            .header(AUTHORIZATION, String::from(BEARER) + admin_token.token.as_str())
            .path("/api/products")
            .json(&AddProductDTO{ name: String::from("Ü-EI"), description: String::from("Start Bio!"), price: 1.30, amount: 1 })
            .reply(&routes)
            .await;
        assert_eq!(register_response.status(), StatusCode::OK);
        let mut product_dto: ProductDTO = serde_json::from_slice(register_response.body()).expect("Can not get response");
        product_dto.price = 2.0;
        product_dto.description = String::from("New price!");
        let update_response = request()
            .method("PATCH")
            .header(AUTHORIZATION, String::from(BEARER) + admin_token.token.as_str())
            .path(format!("/api/products/{}", product_dto.id).as_str())
            .json(&product_dto)
            .reply(&routes)
            .await;
        assert_eq!(update_response.status(), StatusCode::OK);
        let updated_product_dto: ProductDTO = serde_json::from_slice(update_response.body()).expect("Can not get response");
        assert_eq!(updated_product_dto.price, product_dto.price);
        assert_eq!(updated_product_dto.description, product_dto.description);
        let delete_response = request()
            .method("DELETE")
            .header(AUTHORIZATION, String::from(BEARER) + admin_token.token.as_str())
            .path(format!("/api/products/{}", product_dto.id).as_str())
            .reply(&routes)
            .await;
        assert_eq!(delete_response.status(), StatusCode::OK);
    }
}