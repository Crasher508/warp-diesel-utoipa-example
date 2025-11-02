use std::net::SocketAddr;
use std::sync::Arc;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::SaltString;
use warp::{reject, reply, Reply};
use warp_rate_limit::RateLimitInfo;
use crate::db::DB;
use crate::{auth, WebResult};
use crate::error::Error::{DatabaseError, InvalidAuthHeaderError, NoPermissionError, WrongCredentialsError};
use crate::models::{AddCartEntryDTO, AddProductDTO, AddUserRoleDTO, CartEntryDTO, ChangePasswordRequest, LoginRequest, LoginResponse, ProductDTO, RegisterRequest, RegisterUserDTO, Role, User};

#[utoipa::path(
    post,
    path = "/api/register",
    request_body = RegisterRequest,
    responses(
            (status = 200, description = "Register successful", body = [User]),
            (status = 400, description = "Failed")
    )
)]
pub async fn register_handler(mut db: DB, body: RegisterRequest, rate_limit_info: RateLimitInfo) -> WebResult<impl Reply> {
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default().hash_password(&body.pwd.into_bytes(), &salt).map_err(|_| reject::custom(DatabaseError))?;
    let user_dto = db.create_user(RegisterUserDTO {
        name: body.name,
        email: body.email,
        pwd: password_hash.to_string(),
        active: true,
    }).map_err(|_| reject::custom(DatabaseError))?;
    db.create_user_role(AddUserRoleDTO {
        user_id: user_dto.id,
        role: Role::User,
    }).map_err(|_| reject::custom(DatabaseError))?;
    match db.get_user(user_dto) {
        Ok(user) => Ok(reply::json(&user)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    get,
    path = "/api/users",
    responses(
            (status = 200, description = "Get all users", body = [Vec<User>]),
            (status = 400, description = "Missing bearer token header")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn users_handler(mut db: DB, _uid: String) -> WebResult<impl Reply> {
    match db.get_users() {
        Ok(users) => Ok(reply::json(&users)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    post,
    path = "/api/login",
    request_body = LoginRequest,
    responses(
            (status = 200, description = "Login successful", body = [LoginResponse]),
            (status = 400, description = "Database error"),
            (status = 403, description = "Failed by wrong credentials or other reasons")
    )
)]
pub async fn login_handler(mut db: DB, body: LoginRequest, remote_addr: Option<SocketAddr>, jwt_secret: Arc<Vec<u8>>) -> WebResult<impl Reply> {
    match db.get_user_dto_by_email(body.email) {
        Ok(user_dto) => {
            if !user_dto.active { 
                return Err(reject::custom(WrongCredentialsError));
            }
            match PasswordHash::new(&user_dto.pwd) { 
                Ok(password_hash) => {
                    if !Argon2::default().verify_password(&body.pwd.into_bytes(), &password_hash).is_ok() {
                        return Err(reject::custom(WrongCredentialsError));
                    }
                    let ip = match remote_addr {
                        Some(addr) => addr.to_string(),
                        None => return Err(reject::custom(InvalidAuthHeaderError))
                    };
                    let user = db.get_user(user_dto).map_err(|_| reject::custom(DatabaseError))?;
                    let token = auth::create_jwt(
                        &user.uid, user.roles, jwt_secret
                    ).map_err(|e| reject::custom(e))?;
                    println!("Login from {} as {}", ip, user.email);
                    Ok(reply::json(&LoginResponse { token }))
                },
                Err(_) => Err(reject::custom(WrongCredentialsError))
            }
        },
        Err(_) => Err(reject::custom(WrongCredentialsError))
    }
}

#[utoipa::path(
    post,
    path = "/api/change_password",
    request_body = ChangePasswordRequest,
    responses(
            (status = 200, description = "Change password successful", body = [String]),
            (status = 400, description = "Missing bearer token header"),
            (status = 403, description = "Failed by wrong credentials or other reasons")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn change_password_handler(mut db: DB, body: ChangePasswordRequest, uid: String) -> WebResult<impl Reply> {
    if body.password != body.retyped_password { 
        return Err(reject::custom(WrongCredentialsError));
    }
    let u_id: i64 = uid.parse::<i64>().map_err(|_| reject::custom(DatabaseError))?;
    let mut user_dto = db.get_user_dto(u_id).map_err(|_| reject::custom(DatabaseError))?;
    let old_password_hash = PasswordHash::new(&user_dto.pwd).map_err(|_| reject::custom(DatabaseError))?;
    if !Argon2::default().verify_password(&body.old_password.into_bytes(), &old_password_hash).is_ok() {
        return Err(reject::custom(WrongCredentialsError));
    }
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default().hash_password(&body.password.into_bytes(), &salt).map_err(|_| reject::custom(DatabaseError))?;
    user_dto.pwd = password_hash.to_string();
    match db.update_user(user_dto) {
        Ok(_) => Ok("Success"),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    delete,
    path = "/api/users/{id}",
    responses(
            (status = 200, description = "Delete user successful", body = [String]),
            (status = 400, description = "Missing bearer token header")
    ),
    params(
        ("id" = i64, Path, description = "user id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn delete_user_handler(user_id: i64, mut db: DB, _uid: String) -> WebResult<impl Reply> {
    match db.delete_user(user_id) {
        Ok(_) => Ok("Success"),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    get,
    path = "/api/products",
    responses(
            (status = 200, description = "Get all products", body = [Vec<ProductDTO>]),
            (status = 400, description = "Missing bearer token header")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn products_handler(mut db: DB, _uid: String) -> WebResult<impl Reply> {
    match db.get_products() {
        Ok(products) => Ok(reply::json(&products)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    get,
    path = "/api/products/{id}",
    responses(
        (status = 200, description = "Get product by id", body = [ProductDTO]),
        (status = 400, description = "Missing bearer token header")
    ),
    params(
        ("id", Path, description = "product id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn product_handler(product_id: i64, mut db: DB, _uid: String) -> WebResult<impl Reply> {
    match db.get_product(product_id) {
        Ok(product) => Ok(reply::json(&product)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    post,
    path = "/api/products",
    request_body = AddProductDTO,
    responses(
            (status = 200, description = "Product added", body = [ProductDTO]),
            (status = 400, description = "Missing bearer token header")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn add_product_handler(mut db: DB, body: AddProductDTO,  _uid: String) -> WebResult<impl Reply> {
    if body.name.is_empty() || body.price < 0.0 || body.amount < 0 { 
        return Err(reject::custom(DatabaseError))
    }
    match db.create_product(body) {
        Ok(product_dto) => Ok(reply::json(&product_dto)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    patch,
    path = "/api/products/{id}",
    request_body = ProductDTO,
    responses(
            (status = 200, description = "Update product successful", body = [ProductDTO]),
            (status = 400, description = "Missing bearer token header")
    ),
    params(
        ("id", Path, description = "product id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn update_product_handler(product_id: i64, mut db: DB, body: ProductDTO, _uid: String) -> WebResult<impl Reply> {
    if product_id != body.id || body.name.is_empty() || body.price < 0.0 || body.amount < 0 {
        return Err(reject::custom(DatabaseError))
    }
    match db.update_product(body) {
        Ok(product_dto) => Ok(reply::json(&product_dto)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    delete,
    path = "/api/products/{id}",
    responses(
            (status = 200, description = "Delete product successful", body = [String]),
            (status = 400, description = "Missing bearer token header")
    ),
    params(
        ("id" = i64, Path, description = "product id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn delete_product_handler(product_id: i64, mut db: DB, _uid: String) -> WebResult<impl Reply> {
    match db.delete_product(product_id) {
        Ok(_) => Ok("Success"),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    get,
    path = "/api/carts/{id}",
    responses(
        (status = 200, description = "Get user cart by id", body = [Vec<CartEntryDTO>]),
        (status = 400, description = "Missing bearer token header"),
        (status = 401, description = "No permissions")
    ),
    params(
        ("id", Path, description = "user id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn user_cart_handler(user_id: i64, mut db: DB, uid: String) -> WebResult<impl Reply> {
    if user_id != uid.parse::<i64>().map_err(|_| reject::custom(DatabaseError))? {
        return Err(reject::custom(NoPermissionError));
    }
    match db.get_cart(user_id) {
        Ok(entries) => Ok(reply::json(&entries)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    post,
    path = "/api/carts",
    request_body = AddCartEntryDTO,
    responses(
        (status = 200, description = "Cart entry added", body = [CartEntryDTO]),
        (status = 400, description = "Missing bearer token header"),
        (status = 401, description = "No permissions")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn add_cart_entry_handler(mut db: DB, body: AddCartEntryDTO,  uid: String) -> WebResult<impl Reply> {
    if body.user_id != uid.parse::<i64>().map_err(|_| reject::custom(DatabaseError))? {
        return Err(reject::custom(NoPermissionError));
    }
    if body.amount < 1 { 
        return Err(reject::custom(DatabaseError));
    }
    match db.add_cart_entry(body) {
        Ok(cart_entry) => Ok(reply::json(&cart_entry)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    delete,
    path = "/api/carts/{id}",
    responses(
        (status = 200, description = "Delete cart entry successful", body = [String]),
        (status = 400, description = "Missing bearer token header"),
        (status = 401, description = "No permissions")
    ),
    params(
        ("id" = i64, Path, description = "cart entry id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn delete_cart_entry_handler(cart_entry_id: i64, mut db: DB, uid: String) -> WebResult<impl Reply> {
    let old_entry = db.get_cart_entry(cart_entry_id).map_err(|_| reject::custom(DatabaseError))?;
    if old_entry.user_id != uid.parse::<i64>().map_err(|_| reject::custom(DatabaseError))? {
        return Err(reject::custom(NoPermissionError));
    }
    match db.delete_cart_entry(cart_entry_id) {
        Ok(_) => Ok("Success"),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}

#[utoipa::path(
    patch,
    path = "/api/carts/{id}",
    request_body = CartEntryDTO,
    responses(
        (status = 200, description = "Update cart entry successful", body = [CartEntryDTO]),
        (status = 400, description = "Missing bearer token header"),
        (status = 401, description = "No permissions")
    ),
    params(
        ("id", Path, description = "cart entry id")
    ),
    security(
        ("auth_token" = [])
    )
)]
pub async fn update_cart_handler(cart_entry_id: i64, mut db: DB, body: CartEntryDTO, uid: String) -> WebResult<impl Reply> {
    if cart_entry_id != body.id {
        return Err(reject::custom(DatabaseError))
    }
    let mut old_entry = db.get_cart_entry(cart_entry_id).map_err(|_| reject::custom(DatabaseError))?;
    old_entry.amount = body.amount;
    if old_entry.user_id != body.user_id || old_entry.product_id != body.product_id {
        return Err(reject::custom(DatabaseError))
    }
    if old_entry.user_id != uid.parse::<i64>().map_err(|_| reject::custom(DatabaseError))? {
        return Err(reject::custom(NoPermissionError));
    }
    if body.amount < 1 {
        return match db.delete_cart_entry(cart_entry_id) {
            Ok(_) => Ok(reply::json(&old_entry)),
            Err(_) => Err(reject::custom(DatabaseError))
        }
    }
    match db.update_cart_entry(body) {
        Ok(cart_entry_dto) => Ok(reply::json(&cart_entry_dto)),
        Err(_) => Err(reject::custom(DatabaseError))
    }
}