use dwight_plugin_hello::Hello;

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    dwight_sdk::serve(Hello).await
}
