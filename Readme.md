# Rust CRUD API

This is a simple rust application that perform crud operation, for the learing purpose I created.

### Operation:

In this application, The API's perform following operations:
- Insert
- Update
- Get items
- Delete
- Get sinle item

### Why I created this?

The simple agenda is - learning, learning, and more learning. 

I want to create my own backend. So that, I can connect it with cross-platform applications such as an **Android, or Native [Flutter, React-Native]**. If you want to use this as a backend, You'r welcome.

## Installation

I assume that you already setup a rust environments. Now, it's time to focus on work, Let's move and clone the repo.

```shell
# create a folder
mkdir my-rust-api
cd my-rust-api
```

```shell
git clone https://github.com/PremDanej/my-rust-api.git
```

### Schema

I'm using a postgres database. Let's create a new table **items** using following query:

```postgres
CREATE TABLE IF NOT EXISTS items (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL
);
```

### Add .env file


Create `.env` in your folder and setup environment accordingly.

```properties
DATABASE_URL=postgres://username:password@localhost:YOUR_PORT/DATABASE_NAME
RUST_LOG=my_rust_api=debug,tower_http=debug,sqlx=warn
PORT_ADDRESS=0.0.0.0:8000
```

example:
```properties
DATABASE_URL=postgres://postgres:root@localhost:3600/my_rust_api
RUST_LOG=my_rust_api=debug,tower_http=debug,sqlx=warn
PORT_ADDRESS=0.0.0.0:8000
```

### Build & Run

Now, everything is perfect. Let's take a final step by building the project.

```shell
cargo build 
cargo run
```  