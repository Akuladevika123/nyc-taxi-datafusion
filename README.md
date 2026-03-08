# Rust NYC Taxi Data Analysis

This project analyzes NYC Yellow Taxi trip data using Rust and DataFusion.

Dataset source:
https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page

The program loads the Parquet dataset and performs aggregations.

Aggregation 1:
Trips and revenue by pickup month
- Trip count
- Total revenue
- Average fare

Aggregation 2:
Tip behavior by payment type
- Trip count
- Average tip
- Tip rate

Run the program using:

cargo run

The output screenshot is stored in the screenshots folder.