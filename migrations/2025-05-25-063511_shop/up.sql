CREATE TABLE users (
    id BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    name VARCHAR NOT NULL UNIQUE,
    email VARCHAR NOT NULL UNIQUE,
    pwd TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE TABLE user_roles (
    id BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role TEXT NOT NULL
);
INSERT INTO users (name, email, pwd, active)
VALUES ('admin', 'admin@example.de', '$argon2id$v=19$m=19456,t=2,p=1$9r6GZb9HejjbjBKca0yTKQ$tD0M1izScQFEMdVys6uwx83ujmIgiaEY1Ct97n2VlmM', true);
INSERT INTO user_roles (user_id, role) VALUES (1, 'ADMIN');
