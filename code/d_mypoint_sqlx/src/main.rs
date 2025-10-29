use sqlx::SqlitePool;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy)]
pub struct MyPoint {
    id: Option<i64>,
    x: f64,
    y: f64,
}

impl MyPoint {
    fn new(x: f64, y: f64) -> Self {
        Self { id: None, x, y }
    }

    fn with_id(id: i64, x: f64, y: f64) -> Self {
        Self { id: Some(id), x, y }
    }
}

impl std::fmt::Display for MyPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.id {
            Some(id) => write!(f, "MyPoint(id: {}, x: {}, y: {})", id, self.x, self.y),
            None => write!(f, "MyPoint(x: {}, y: {})", self.x, self.y),
        }
    }
}

fn wait_for_enter(message: &str) {
    print!("{}", message);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let db_url = "sqlite://mypoints.db";

    println!("SQLx MyPoint Demo with Compile-Time Checked Queries");
    println!("====================================================\n");
    // Connect to database
    let pool = SqlitePool::connect(db_url).await?;
    println!("Connected to SQLite database\n");

    // Generate list of three points
    let points = vec![
        MyPoint::new(1.5, 2.3),
        MyPoint::new(4.2, -1.7),
        MyPoint::new(0.0, 5.8),
    ];

    println!("Generated points to insert:");
    for point in &points {
        println!("  {}", point);
    }
    println!();

    // Insert points into database using compile-time checked queries
    println!("Inserting points into database...");
    for point in &points {
        sqlx::query!("INSERT INTO points (x, y) VALUES (?, ?)", point.x, point.y)
            .execute(&pool)
            .await?;
    }
    println!("Inserted {} points\n", points.len());

    // Show content of database using compile-time checked query
    println!("Current database content:");
    let rows = sqlx::query!("SELECT id, x, y FROM points ORDER BY id")
        .fetch_all(&pool)
        .await?;

    for row in &rows {
        let point = MyPoint::with_id(row.id, row.x, row.y);
        println!("  {}", point);
    }
    println!();

    wait_for_enter("CHECKPOINT - Press Enter to continue...");

    // Remove one point (the middle one) using compile-time checked query
    if let Some(middle_row) = rows.get(1) {
        let point_to_remove = MyPoint::with_id(middle_row.id, middle_row.x, middle_row.y);
        println!("Removing point: {}", point_to_remove);

        sqlx::query!("DELETE FROM points WHERE id = ?", middle_row.id)
            .execute(&pool)
            .await?;

        println!("Point removed\n");
    }

    // Show updated database content
    println!("Updated database content:");
    let updated_rows = sqlx::query!("SELECT id, x, y FROM points ORDER BY id")
        .fetch_all(&pool)
        .await?;

    if updated_rows.is_empty() {
        println!("  No points remaining in database");
    } else {
        for row in &updated_rows {
            let point = MyPoint::with_id(row.id, row.x, row.y);
            println!("  {}", point);
        }
    }
    println!();

    wait_for_enter("CHECKPOINT - Press Enter to continue...");

    // Drop the database
    println!("Clear database...");
    sqlx::query!("DELETE FROM points").execute(&pool).await?;

     // Close the connection
    pool.close().await;

    println!("\nProgram completed!");
    Ok(())
}
