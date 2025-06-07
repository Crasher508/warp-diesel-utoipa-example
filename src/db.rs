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
    use crate::models::{AddCartEntryDTO, AddProductDTO, AddUserRoleDTO, ProductDTO, RegisterUserDTO, Role};
    use crate::PgPool;

    static INIT: Once = Once::new();
    static POOL: Mutex<Option<Pool<ConnectionManager<PgConnection>>>> = Mutex::new(None);
    pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

    fn get_test_db() -> DB {
        let pool = get_pool();
        let connection = pool.get().expect("Connection unavailable");
        DB::new(connection)
    }
    
    pub fn get_pool() -> PgPool {
        INIT.call_once(|| {
            let database_url = env::var("DATABASE_URL").expect("DATABASE_URL env not set");
            let manager = ConnectionManager::<PgConnection>::new(database_url);
            let pool = Pool::new(manager).expect("Postgres connection pool could not be created");

            let mut connection = pool.get().expect("Connection unavailable");
            connection.revert_all_migrations(MIGRATIONS).expect("Can not clear database");
            connection.run_pending_migrations(MIGRATIONS).expect("Can not run migrations");

            *POOL.lock().unwrap() = Some(pool.clone());
        });
        POOL.lock().expect("Pool not available").clone().expect("Can not get Pool")
    }

    #[test]
    fn test_database_initial_setup() {
        let mut db = get_test_db();
        assert_eq!(db.get_users().expect("Can not get users").len(), 1, "Admin user should exist");
    }

    #[test]
    fn test_create_user() {
        let mut db = get_test_db();
        let register_user_dto = RegisterUserDTO {
            name: String::from("Tester"),
            email: String::from("tester@mail.de"),
            pwd: String::from("1234"),
            active: true,
        };
        let new_user = db.create_user(register_user_dto.clone()).expect("Can not create user");
        assert_eq!(new_user.name, register_user_dto.name);
        assert_eq!(new_user.email, register_user_dto.email);
    }

    #[test]
    fn test_delete_user() {
        let mut db = get_test_db();
        let register_user_dto = RegisterUserDTO {
            name: String::from("TesterDelete"),
            email: String::from("testerdel@mail.de"),
            pwd: String::from("1234"),
            active: true,
        };
        let new_user = db.create_user(register_user_dto.clone()).expect("Can not create user");
        assert_eq!(db.delete_user(new_user.id).expect("Can not delete user"), 1);
    }

    #[test]
    fn test_update_user() {
        let mut db = get_test_db();
        let register_user_dto = RegisterUserDTO {
            name: String::from("TesterUpdate"),
            email: String::from("testerup@mail.de"),
            pwd: String::from("1234"),
            active: true,
        };
        let mut user_dto = db.create_user(register_user_dto.clone()).expect("Can not create user");
        user_dto.name = String::from("TesterUpdate2");
        let user = db.update_user(user_dto).expect("Can not update user");
        assert_eq!(user.name, "TesterUpdate2");
    }

    #[test]
    fn test_user_roles() {
        let mut db = get_test_db();
        let register_user_dto = RegisterUserDTO {
            name: String::from("TesterRoles"),
            email: String::from("testerol@mail.de"),
            pwd: String::from("1234"),
            active: true,
        };
        let user_dto = db.create_user(register_user_dto.clone()).expect("Can not create user");
        let add_role_dto = AddUserRoleDTO {
            user_id: user_dto.id,
            role: Role::User,
        };
        let role_dto = db.create_user_role(add_role_dto).expect("Can not give role to user");
        assert!(db.get_user(user_dto).expect("Can not get user").roles.contains(&Role::User));
        assert_eq!(db.delete_user_role(role_dto).expect("Can not remove user role"), 1);
    }

    #[test]
    fn test_product_lifecycle() {
        let mut db = get_test_db();
        let add_product_dto = AddProductDTO {
            name: String::from("Club Mate"),
            description: String::from("Club Mate, 500ml"),
            price: 1.20,
            amount: 1,
        };
        let mut product_dto = db.create_product(add_product_dto.clone()).expect("Can not create product");
        assert_eq!(product_dto.name, add_product_dto.name);
        assert_eq!(product_dto.price, add_product_dto.price);
        assert_eq!(
          db.get_products().expect("Can not get products").iter()
              .filter(|product| product.name == "Club Mate").collect::<Vec<&ProductDTO>>().len(),
          1
        );
        product_dto.price = 1.50;
        let updated_product_dto = db.update_product(product_dto.clone()).expect("Can not update product");
        assert_eq!(updated_product_dto.price, product_dto.price);
        assert_eq!(db.delete_product(updated_product_dto.id).expect("Can not delete product"), 1);
    }

    #[test]
    fn test_user_cart() {
        let mut db = get_test_db();
        let register_user_dto = RegisterUserDTO {
            name: String::from("TesterShopping"),
            email: String::from("testercart@mail.de"),
            pwd: String::from("1234"),
            active: true,
        };
        let user_dto = db.create_user(register_user_dto.clone()).expect("Can not create user");
        let add_role_dto = AddUserRoleDTO {
            user_id: user_dto.id,
            role: Role::User,
        };
        db.create_user_role(add_role_dto).expect("Can not give role to user");
        let add_product_dto = AddProductDTO {
            name: String::from("Cactus"),
            description: String::from("Dangerous cactus, 10cm spikes"),
            price: 20.0,
            amount: 1,
        };
        let product_dto = db.create_product(add_product_dto).expect("Can not create product");
        let add_cart_entry = AddCartEntryDTO {
            user_id: user_dto.id,
            product_id: product_dto.id,
            amount: 1,
        };
        let mut cart_entry_dto = db.add_cart_entry(add_cart_entry).expect("Can not create user cart entry");
        assert_eq!(cart_entry_dto.amount, 1);
        cart_entry_dto.amount = 3;
        let updated_cart_entry_dto = db.update_cart_entry(cart_entry_dto).expect("Can not update user cart entry");
        assert_eq!(updated_cart_entry_dto.amount, 3);
        assert_eq!(db.delete_cart_entry(updated_cart_entry_dto.id).expect("Can not delete user cart entry"), 1);
    }
}