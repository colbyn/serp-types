pub mod cli;

#[tokio::main]
async fn main() {
    cli::CommandLineInterface::load().run().await;
}
