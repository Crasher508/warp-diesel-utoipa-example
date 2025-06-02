use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, PooledConnection};
use diesel::result::Error;
use crate::models::{AddCartEntryDTO, AddProductDTO, AddUserRoleDTO, CartEntryDTO, ProductDTO, RegisterUserDTO, Role, User, UserDTO, UserRoleDTO};

type PooledPg = PooledConnection<ConnectionManager<PgConnection>>;

pub struct DB {
    connection: PooledPg,
}

impl DB {

    pub fn new(connection: PooledPg) -> DB {
        DB {connection}
    }


    //user
    pub fn create_user(&mut self, user_dto: RegisterUserDTO) -> Result<UserDTO, Error> {
        use super::schema::users;

        diesel::insert_into(users::table)
            .values(&user_dto)
            .returning(UserDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn delete_user(&mut self, u_id: i64) -> Result<usize, Error> {
        use super::schema::users::dsl::*;

        let deleted = diesel::delete(users.filter(id.eq(u_id)))
            .execute(&mut self.connection)
            .map_err(|err| {
                err
            })?;

        if deleted == 0 {
            return Err(Error::NotFound)
        }
        Ok(deleted)
    }

    pub fn get_user_dto_by_email(&mut self, u_email: String) -> Result<UserDTO, Error> {
        use super::schema::users::dsl::*;

        let results = users
            .filter(email.eq(u_email))
            .select(UserDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            });

        self.map_single(results)
    }

    pub fn get_user_dto(&mut self, u_id: i64) -> Result<UserDTO, Error> {
        use super::schema::users::dsl::*;

        let results = users
            .filter(id.eq(u_id))
            .select(UserDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            });

        self.map_single(results)
    }

    fn map_single<T: Clone>(&mut self, results: Result<Vec<T>, Error>) -> Result<T, Error> {
        match results {
            Ok(res) => {
                if res.len() != 1 {
                    return Err(Error::NotFound);
                }
                match res.first() {
                    Some(dto) => Ok(dto.clone()),
                    None => Err(Error::NotFound)
                }
            },
            Err(err) => Err(err)
        }
    }

    pub fn get_user(&mut self, user_dto: UserDTO) -> Result<User, Error> {
        match self.get_user_roles(user_dto.id) {
            Ok(roles) => {
                let stringifier_uid = format!("{}", user_dto.id);
                Ok(User {
                    uid: stringifier_uid,
                    email: user_dto.email,
                    name: user_dto.name,
                    roles: roles.iter().map(|user_role_dto| user_role_dto.role).collect::<Vec<Role>>(),
                })
            },
            Err(err) => Err(err)
        }
    }

    pub fn get_user_dtos(&mut self) -> Result<Vec<UserDTO>, Error> {
        use super::schema::users::dsl::*;

        users
            .select(UserDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn get_users(&mut self) -> Result<Vec<User>, Error> {
        let user_dtos = self.get_user_dtos()?;
        let mut users = Vec::new();
        for user_dto in user_dtos {
            let user = self.get_user(user_dto.clone())?;
            users.push(user);
        }
        Ok(users)
    }

    pub fn update_user(&mut self, user: UserDTO) -> Result<UserDTO, Error> {
        use super::schema::users::dsl::*;

        diesel::update(users)
            .filter(id.eq(user.id))
            .set((
                name.eq(user.name),
                email.eq(user.email),
                pwd.eq(user.pwd),
                active.eq(user.active)
            )).returning(UserDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn create_user_role(&mut self, user_role_dto: AddUserRoleDTO) -> Result<UserRoleDTO, Error> {
        use super::schema::user_roles;

        diesel::insert_into(user_roles::table)
            .values(&user_role_dto)
            .returning(UserRoleDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn delete_user_role(&mut self, user_role_dto: UserRoleDTO) -> Result<usize, Error> {
        use super::schema::user_roles::dsl::*;

        let deleted = diesel::delete(user_roles.filter(id.eq(user_role_dto.id)))
            .execute(&mut self.connection)
            .map_err(|err| {
                err
            })?;

        if deleted == 0 {
            return Err(Error::NotFound)
        }
        Ok(deleted)
    }

    pub fn get_user_roles(&mut self, u_id: i64) -> Result<Vec<UserRoleDTO>, Error> {
        use super::schema::user_roles::dsl::*;

        user_roles
            .filter(user_id.eq(u_id))
            .select(UserRoleDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    //inventory
    pub fn create_product(&mut self, product_dto: AddProductDTO) -> Result<ProductDTO, Error> {
        use super::schema::products;

        diesel::insert_into(products::table)
            .values(&product_dto)
            .returning(ProductDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn get_product(&mut self, product_id: i64) -> Result<ProductDTO, Error> {
        use super::schema::products::dsl::*;

        let results = products
            .filter(id.eq(product_id))
            .select(ProductDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            });

        self.map_single(results)
    }

    pub fn get_products(&mut self) -> Result<Vec<ProductDTO>, Error> {
        use super::schema::products::dsl::*;

        products
            .select(ProductDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn update_product(&mut self, product_dto: ProductDTO) -> Result<ProductDTO, Error> {
        use super::schema::products::dsl::*;

        diesel::update(products)
            .filter(id.eq(product_dto.id))
            .set(product_dto)
            .returning(ProductDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn delete_product(&mut self, product_id: i64) -> Result<usize, Error> {
        use super::schema::products::dsl::*;

        let deleted = diesel::delete(products.filter(id.eq(product_id)))
            .execute(&mut self.connection)
            .map_err(|err| {
                err
            })?;

        if deleted == 0 {
            return Err(Error::NotFound)
        }
        Ok(deleted)
    }

    //cart
    pub fn get_cart(&mut self, u_id: i64) -> Result<Vec<CartEntryDTO>, Error> {
        use super::schema::user_cart_entries::dsl::*;

        user_cart_entries
            .filter(user_id.eq(u_id))
            .select(CartEntryDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn add_cart_entry(&mut self, cart_entry_dto: AddCartEntryDTO) -> Result<CartEntryDTO, Error> {
        use super::schema::user_cart_entries;

        diesel::insert_into(user_cart_entries::table)
            .values(&cart_entry_dto)
            .returning(CartEntryDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn delete_cart_entry(&mut self, e_id: i64) -> Result<usize, Error> {
        use super::schema::user_cart_entries::dsl::*;

        let deleted = diesel::delete(user_cart_entries.filter(id.eq(e_id)))
            .execute(&mut self.connection)
            .map_err(|err| {
                err
            })?;

        if deleted == 0 {
            return Err(Error::NotFound)
        }
        Ok(deleted)
    }

    pub fn update_cart_entry(&mut self, cart_entry_dto: CartEntryDTO) -> Result<CartEntryDTO, Error> {
        use super::schema::user_cart_entries::dsl::*;

        diesel::update(user_cart_entries)
            .filter(id.eq(cart_entry_dto.id))
            .set(cart_entry_dto)
            .returning(CartEntryDTO::as_returning())
            .get_result(&mut self.connection)
            .map_err(|err| {
                err
            })
    }

    pub fn get_cart_entry(&mut self, cart_entry_id: i64) -> Result<CartEntryDTO, Error> {
        use super::schema::user_cart_entries::dsl::*;

        let results = user_cart_entries
            .filter(id.eq(cart_entry_id))
            .select(CartEntryDTO::as_select())
            .load(&mut self.connection)
            .map_err(|err| {
                err
            });

        self.map_single(results)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::env;
    use std::sync::{Mutex, Once};
    use diesel::PgConnection;
    use diesel::r2d2::{ConnectionManager, Pool};
    use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
    use crate::db::DB;

    static INIT: Once = Once::new();
    static POOL: Mutex<Option<Pool<ConnectionManager<PgConnection>>>> = Mutex::new(None);
    pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

    fn setup_test_db() -> DB {
        INIT.call_once(|| {
            let database_url = env::var("DATABASE_URL").expect("DATABASE_URL env not set");
            let manager = ConnectionManager::<PgConnection>::new(database_url);
            let pool = Pool::new(manager).expect("Postgres connection pool could not be created");

            let mut connection = pool.get().expect("Connection unavailable");
            connection.run_pending_migrations(MIGRATIONS).expect("Can not run migrations");

            *POOL.lock().unwrap() = Some(pool.clone());
        });
        let pool = POOL.lock().expect("Pool not available").clone().expect("Can not get Pool");
        let connection = pool.get().expect("Connection unavailable");
        DB::new(connection)
    }

    #[test]
    fn test_database_connection() {
        let mut db = setup_test_db();

        assert_eq!(db.get_users().expect("Can not get users").len(), 1);
    }

    #[test]
    fn test_database_connection_again() {
        let mut db = setup_test_db();

        assert_eq!(db.get_users().expect("Can not get users").len(), 1);
    }
}