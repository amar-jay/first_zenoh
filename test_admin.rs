use zenoh::prelude::r#async::*;
#[tokio::main]
async fn main() {
    let session = zenoh::open(zenoh::Config::default()).await.unwrap();
    let replies = session.get("@/**").await.unwrap();
    while let Ok(reply) = replies.recv_async().await {
        if let Ok(sample) = reply.sample {
            println!("Admin Key: {}", sample.key_expr());
            println!("  Value: {}", sample.value());
        }
    }
}
