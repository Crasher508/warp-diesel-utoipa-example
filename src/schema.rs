// @generated automatically by Diesel CLI.

diesel::table! {
    products (id) {
        id -> Int8,
        name -> Varchar,
        description -> Text,
        price -> Float8,
        amount -> Int4,
    }
}

diesel::table! {
    user_cart_entries (id) {
        id -> Int8,
        user_id -> Int8,
        product_id -> Int8,
        amount -> Int4,
    }
}

diesel::table! {
    user_roles (id) {
        id -> Int8,
        user_id -> Int8,
        role -> Text,
    }
}

diesel::table! {
    users (id) {
        id -> Int8,
        name -> Varchar,
        email -> Varchar,
        pwd -> Text,
        active -> Bool,
    }
}

diesel::joinable!(user_cart_entries -> products (product_id));
diesel::joinable!(user_cart_entries -> users (user_id));
diesel::joinable!(user_roles -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    products,
    user_cart_entries,
    user_roles,
    users,
);
