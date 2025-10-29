# Gem No. 3 - Sqlx
 
 > By Austin Bonander and many Contributers.

- [`Sqlx`](https://docs.rs/sqlx_wasi/latest/sqlx/) - Write compile-time checked SQL queries in Rust.

- Easy access to sqlite, postgres and more
- Compile time checks of SQL Queries.
- Support for CI with `cargo sqlx prepare`:
  - Check-in the generated offline files,
  - This allows the CI to check sql queries without connecting to a DB.
- Database Migration Support

Let's explore the code...