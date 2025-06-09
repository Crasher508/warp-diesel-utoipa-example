# Shop-Backend

## Database
```bash
docker run -d --name warp-postgres -p 5432:5432 --rm 
-e POSTGRES_PASSWORD=warp -e PGDATA=/var/lib/postgresql/data/pgdata 
-v /path...:/var/lib/postgresql/data
-v ./create-database.sql:/docker-entrypoint-initdb.d/create_database.sql postgres
```

## Setup & run
Default user created by migrations: {email: "admin@example.de", pwd: "admin"}
```bash
cargo build
export $(cat .env | xargs)
diesel database setup
cargo run
```

## Documentation:
- Swagger: http://localhost:8000/swagger-ui/
- OpenAPI doc: http://localhost:8000/api-doc.json

## Tests
```bash
export $(cat .test-env | xargs)
cargo test
```

## Side eye:
- zupzup/rust-jwt-example
- psql -h localhost -p 5432 -U postgres

## ToDo's
- rate limiting
- dockerization