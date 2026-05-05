use borsh::{BorshDeserialize, BorshSerialize};
use crosstown_bus::{CrosstownBus, HandleError, MessageHandler};
use std::{env, thread, time};

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct UserCreatedEventMessage {
    pub user_id: String,
    pub user_name: String,
}

pub struct UserCreatedHandler;

impl MessageHandler<UserCreatedEventMessage> for UserCreatedHandler {
    fn handle(&self, message: Box<UserCreatedEventMessage>) -> Result<(), HandleError> {
        let ten_millis = time::Duration::from_millis(1000);
        let now = time::Instant::now();
        
        // thread::sleep(ten_millis);

        println!("[Burhan - Subscriber] Message received: {:?}", message);
        Ok(())
    }
}

fn main() {
    let amqp_url = env::var("AMQP_URL").unwrap_or_else(|_| "amqp://guest:guest@localhost:5672".to_owned());

    let listener = match CrosstownBus::new_subscriber(amqp_url.clone()) {
        Ok(subscriber) => subscriber,
        Err(err) => {
            eprintln!("Failed to connect to AMQP broker at {amqp_url}: {err}");
            eprintln!("Start RabbitMQ first, then run this subscriber again.");
            return;
        }
    };

    if let Err(err) = listener.subscribe(
        "user_created".to_owned(),
        UserCreatedHandler {},
        crosstown_bus::QueueProperties {
            auto_delete: false,
            durable: false,
            use_dead_letter: true,
            consume_queue_name: Some("tutorial8".to_owned()),
        },
    ) {
        eprintln!("Failed to start subscriber: {err}");
        return;
    }

    loop {
        thread::park();
    }
}
