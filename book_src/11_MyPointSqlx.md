# Gem No. 3 - Sqlx
 
 > By Austin Bonander and many Contributers.

 ```rust
 sqlx::query!("SELECT id, xx, y FROM points ORDER BY id")
 ```

 ```shell
 error: error returned from database: (code: 1) no such column: xx
   --> d_mypoint_sqlx/src/main.rs:100:24
    |
100 |     let updated_rows = sqlx::query!("SELECT id, xx, y FROM points ORDER BY id")
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: this error originates in the macro `$crate::sqlx_macros::expand_query` which comes from the expansion of the macro `sqlx::query` (in Nightly builds, run with -Z macro-backtrace for more info)
 ```

