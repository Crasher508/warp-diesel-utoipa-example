use std::fmt;
use std::io::Write;
use diesel::{deserialize, serialize, AsChangeset, AsExpression, FromSqlRow, Insertable, Queryable, Selectable};
use diesel::deserialize::FromSql;
use diesel::pg::{Pg, PgValue};
use diesel::serialize::{IsNull, Output, ToSql};
use diesel::sql_types::Text;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub pwd: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub pwd: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    pub token: String,
}

#[derive(Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub password: String,
    pub retyped_password: String,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct User {
    pub uid: String,
    pub email: String,
    pub name: String,
    pub roles: Vec<Role>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = crate::schema::users)]
pub struct RegisterUserDTO {
    pub name: String,
    pub email: String,
    pub pwd: String,
    pub active: bool,
}

#[derive(Deserialize, Queryable, Selectable, Insertable, Debug, Clone)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct UserDTO {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub pwd: String,
    pub active: bool,
}

#[derive(Insertable, Debug, Clone)]
#[diesel(table_name = crate::schema::user_roles)]
pub struct AddUserRoleDTO {
    pub user_id: i64,
    pub role: Role,
}

#[derive(Queryable, Selectable, Insertable, Debug, Clone)]
#[diesel(table_name = crate::schema::user_roles)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct UserRoleDTO {
    pub id: i64,
    pub user_id: i64,
    pub role: Role,
}

#[derive(Serialize, Deserialize, Debug, Copy, Clone, PartialEq, AsExpression, FromSqlRow, ToSchema)]
#[diesel(sql_type = Text)]
pub enum Role {
    User,
    Admin,
}

impl Role {
    pub fn from_str(role: &str) -> Role {
        match role {
            "Admin" => Role::Admin,
            _ => Role::User,
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::User => write!(f, "User"),
            Role::Admin => write!(f, "Admin"),
        }
    }
}

impl ToSql<Text, Pg> for Role {
    fn to_sql(&self, out: &mut Output<Pg>) -> serialize::Result {
        match *self {
            Role::Admin => out.write_all(b"ADMIN")?,
            Role::User => out.write_all(b"USER")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<Text, Pg> for Role {
    fn from_sql(bytes: PgValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"ADMIN" => Ok(Role::Admin),
            b"USER" => Ok(Role::User),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize, ToSchema)]
#[diesel(table_name = crate::schema::products)]
pub struct AddProductDTO {
    pub name: String,
    pub description: String,
    pub price: f64,
    pub amount: i32
}

#[derive(Queryable, Selectable, AsChangeset, Serialize, Deserialize, ToSchema, Debug, Clone)]
#[diesel(table_name = crate::schema::products)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ProductDTO {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub amount: i32
}

#[derive(Insertable, Deserialize, ToSchema, Debug, Clone)]
#[diesel(table_name = crate::schema::user_cart_entries)]
pub struct AddCartEntryDTO {
    pub user_id: i64,
    pub product_id: i64,
    pub amount: i32
}

#[derive(Queryable, Selectable, AsChangeset, Serialize, Deserialize, ToSchema, Debug, Clone)]
#[diesel(table_name = crate::schema::user_cart_entries)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct CartEntryDTO {
    pub id: i64,
    pub user_id: i64,
    pub product_id: i64,
    pub amount: i32
}