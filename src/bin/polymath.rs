//! Binary entry point for the Polymath service.
//!
//! This binary runs the Polymath web service that processes search queries,
//! retrieves relevant content, and performs semantic chunking and embedding operations.

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    polymath::run().await
}