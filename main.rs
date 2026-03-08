
      use datafusion::arrow::util::pretty::print_batches;
use datafusion::prelude::*;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();

    // Register parquet file directly as SQL table
    ctx.register_parquet(
        "trips",
        "data/yellow_tripdata_2025-01.parquet",
        ParquetReadOptions::default(),
    )
    .await?;

    println!("\nChecking columns first...\n");

    let preview = ctx.sql("SELECT * FROM trips LIMIT 5").await?;
    let preview_batches = preview.collect().await?;
    print_batches(&preview_batches)?;

    println!("\nAggregation 1: Trips and revenue by month\n");

    let result1 = ctx
        .sql(
            r#"
            SELECT
                EXTRACT(MONTH FROM tpep_pickup_datetime) AS month,
                COUNT(*) AS trip_count,
                SUM(total_amount) AS total_revenue,
                AVG(fare_amount) AS avg_fare
            FROM trips
            GROUP BY month
            ORDER BY month
            "#,
        )
        .await?;

    let batches1 = result1.collect().await?;
    print_batches(&batches1)?;

    println!("\nAggregation 2: Tip behavior by payment type\n");

    let result2 = ctx
        .sql(
            r#"
            SELECT
                payment_type,
                COUNT(*) AS trip_count,
                AVG(tip_amount) AS avg_tip,
                SUM(tip_amount) / SUM(total_amount) AS tip_rate
            FROM trips
            GROUP BY payment_type
            ORDER BY trip_count DESC
            "#,
        )
        .await?;

    let batches2 = result2.collect().await?;
    print_batches(&batches2)?;

    println!("\nAll aggregations completed successfully.");

    Ok(())
} 