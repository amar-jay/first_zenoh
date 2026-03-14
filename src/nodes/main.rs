use clap::{Parser, ValueEnum};
use nanoid::nanoid;
use zenoh::{bytes::Encoding, config::WhatAmI, session};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, ValueEnum)]
enum ZenohType {
	Subscribe,
	Publish,
	Push,
	Pull,
	Query,
	Reply
}
/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Whether to subscribe or publish
    #[arg(long="type", value_enum, default_value_t = ZenohType::Subscribe)]
    _type: ZenohType,

    /// Message to send
    #[arg(short, long)]
    message: Option<String>,

		/// Topic to publish/subscribe to
		#[arg(short, long)]
		topic: Option<String>,

		/// Whether to perform scouting		
		#[arg(short, long, default_value_t = false)]
		scouting: bool,


		/// print available topics
		#[arg(long, default_value_t = false)]
		topics: bool,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let session = zenoh::open(zenoh::Config::default()).await.unwrap();
		println!("Session established: {session:?}");
		
		if cli.scouting {
			scouting().await;
		} else if cli.topics {
			topics(&session).await;
		} else {
			match cli._type {
				ZenohType::Subscribe => subscribe(&session, &cli).await,
				ZenohType::Publish => publish(&session, &cli).await,
				ZenohType::Query => query(&session, &cli).await,
				ZenohType::Reply => reply(&session, &cli).await,
				_ => ()
			}
		}


    session.close().await.unwrap();
}

#[derive(Serialize, Deserialize, Debug)]
struct Message {
		id: String,
		text: String,
}

async fn publish(session: &zenoh::Session, cli: &Cli) {
		if let (Some(topic), Some(message)) = (&cli.topic, &cli.message) {
			let publisher = session.declare_publisher(topic).await.unwrap();
			println!("Publisher declared for topic: {}", topic);

			let msg = Message {
					id: nanoid!(),
					text: message.to_string(),
			};
			let mut bytes = Vec::new();
			ciborium::ser::into_writer(&msg, &mut bytes).unwrap();
			publisher
				.put(bytes)
				.encoding(Encoding::APPLICATION_CBOR)
				.await
				.unwrap();

			println!("Published CBOR message");
		} else {
			eprintln!("Invalid topic or message.");
		}
}
async fn subscribe(session: &zenoh::Session, cli: &Cli) {
		let topic = cli.topic.as_ref().expect("value must exist");
    let subscriber = session.declare_subscriber(topic).await;
		let subscriber = subscriber.unwrap_or_else(|e| panic!("Failed to declare subscriber for topic '{}': {:?}", topic, e));

		// Declare liveliness token so other nodes can discover this topic
		let _liveliness = session.liveliness().declare_token(topic).await;

    println!("Subscribed to '{}'. Waiting for messages...", topic);

		while let Ok(sample) = subscriber.recv_async().await {
              if *sample.encoding() == Encoding::APPLICATION_CBOR {
                  let payload = sample.payload();
                  let bytes: Vec<u8> = payload.to_bytes().into();

								if let Ok(msg) = ciborium::de::from_reader::<Message, _>(bytes.as_slice()) {
											println!("Received: {:?}", msg);
								} else {
									eprintln!("Failed to decode CBOR payload");
										}
							} else {
                  println!("Received non-CBOR: {:?}", sample.payload());
              }
		}
}

async fn push(session: &zenoh::Session, cli: &Cli) {

}

async fn pull(session: &zenoh::Session, cli: &Cli) {

}

async fn reply(session: &zenoh::Session, cli: &Cli) {
	  let topic = cli.topic.clone().unwrap_or("translate/turkish/hello".to_string());
    let queryable = session.declare_queryable(&topic).await.unwrap();
    while let Ok(query) = queryable.recv_async().await {
        query.reply(&topic, "merhaba").await.unwrap();
    }
}

async fn query(session: &zenoh::Session, cli: &Cli) {
	  let topic = cli.topic.clone().unwrap_or("translate/turkish/hello".to_string());
    let replies = session.get(topic).await.unwrap();
    while let Ok(reply) = replies.recv_async().await {
        println!(">> Received {:?}", reply.result());
    }
}

async fn topics(session: &zenoh::Session) {
    println!("Discovering active topics in the network...");

    let replies = match session.liveliness().get("**").await {
        Ok(r) => r,
        Err(err) => {
            eprintln!("Failed to query liveliness tokens: {:?}", err);
            return;
        }
    };

    let mut active_topics = std::collections::HashSet::new();

    // The stream will naturally end when all known nodes have replied.
    while let Ok(reply) = replies.recv_async().await {
        if let Ok(sample) = reply.result() {
            let topic = sample.key_expr().to_string();
            active_topics.insert(topic);
        }
    }

    if active_topics.is_empty() {
        println!("Done. No active topics currently found.");
    } else {
        println!("Done. Found {} active topics:", active_topics.len());
        for topic in &active_topics {
            println!("  - {topic}");
        }
    }
}

async fn scouting()  {
	let scouts = zenoh::scouting::scout(WhatAmI::Peer | WhatAmI::Router, zenoh::Config::default()).await.unwrap();
	let mut unique_zids: std::collections::HashSet<_> = scouts.iter().map(|s| s.zid()).collect();
		println!("Found {:?}", unique_zids.len());
	loop {
		let hello = scouts.recv().unwrap();
		unique_zids.insert(hello.zid());
		println!("Found {} unique ids. id: {:?}", unique_zids.len(), hello.zid());
	}
}

