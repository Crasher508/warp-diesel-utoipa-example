use std::convert::Infallible;
use std::sync::Arc;
use crate::{error::Error, models::Role, WebResult};
use chrono::prelude::Utc;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use warp::{
    filters::header::headers_cloned,
    http::header::{HeaderMap, HeaderValue, AUTHORIZATION},
    reject, Filter, Rejection,
};

pub const BEARER: &str = "Bearer ";

#[derive(Debug, Deserialize, Serialize)]
struct Claims {
    sub: String,
    roles: String,
    exp: usize,
}

pub fn with_secret(jwt_secret: Arc<Vec<u8>>) -> impl Filter<Extract = (Arc<Vec<u8>>,), Error = Infallible> + Clone {
    warp::any().map(move || jwt_secret.clone())
}

pub fn with_auth(roles: Vec<Role>, jwt_secret: Arc<Vec<u8>>) -> impl Filter<Extract = (String,), Error = Rejection> + Clone {
    headers_cloned()
        .map(move |headers: HeaderMap<HeaderValue>| (roles.clone(), headers))
        .and(with_secret(jwt_secret))
        .and_then(authorize)
}

/**
 * Generating JWT Token, 10 minutes valid
 */
pub fn create_jwt(uid: &str, roles: Vec<Role>, jwt_secret: Arc<Vec<u8>>) -> Result<String, Error> {
    let expiration = Utc::now()
        .checked_add_signed(chrono::Duration::seconds(600))
        .expect("valid timestamp")
        .timestamp();

    let claims = Claims {
        sub: uid.to_owned(),
        roles: roles.iter().map(|role| role.to_string()).collect::<Vec<String>>().join(";"),
        exp: expiration as usize,
    };
    let header = Header::new(Algorithm::HS512);
    encode(&header, &claims, &EncodingKey::from_secret(&jwt_secret))
        .map_err(|_| Error::JWTTokenCreationError)
}

async fn authorize((roles, headers): (Vec<Role>, HeaderMap<HeaderValue>), jwt_secret: Arc<Vec<u8>>) -> WebResult<String> {
    match jwt_from_header(&headers) {
        Ok(jwt) => {
            let decoded = decode::<Claims>(
                &jwt,
                &DecodingKey::from_secret(&jwt_secret),
                &Validation::new(Algorithm::HS512),
            )
            .map_err(|_| reject::custom(Error::JWTTokenError))?;
            let user_roles: Vec<Role> = if decoded.claims.roles.is_empty() { 
                Vec::new() 
            } else {
                decoded.claims.roles.split(";").map(|role| Role::from_str(role)).collect() 
            };
            let count = roles.iter().filter(|role| { user_roles.contains(role) }).count();
            if count < 1 {
                return Err(reject::custom(Error::NoPermissionError));
            }
            Ok(decoded.claims.sub)
        }
        Err(e) => Err(reject::custom(e)),
    }
}

fn jwt_from_header(headers: &HeaderMap<HeaderValue>) -> Result<String, Error> {
    let header = match headers.get(AUTHORIZATION) {
        Some(v) => v,
        None => return Err(Error::NoAuthHeaderError),
    };
    let auth_header = match std::str::from_utf8(header.as_bytes()) {
        Ok(v) => v,
        Err(_) => return Err(Error::NoAuthHeaderError),
    };
    if !auth_header.starts_with(BEARER) {
        return Err(Error::InvalidAuthHeaderError);
    }
    Ok(auth_header.trim_start_matches(BEARER).to_owned())
}
