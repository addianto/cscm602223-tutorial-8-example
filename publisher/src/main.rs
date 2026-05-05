use borsh::{BorshDeserialize, BorshSerialize};
use crosstown_bus::{CrosstownBus, HandleError, MessageHandler};

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct UserCreatedEventMessage {
    pub user_id: String,
    pub user_name: String,
}

pub struct UserCreatedHandler;

impl MessageHandler<UserCreatedEventMessage> for UserCreatedHandler {
    fn handle(&self, message: Box<UserCreatedEventMessage>) -> Result<(), HandleError> {
        println!("Message received on handler 1: {:?}", message);
        Ok(())
    }
}

fn main() {
    let mut publisher = match CrosstownBus::new_publisher("amqp://guest:guest@localhost:5672".to_owned()) {
        Ok(publisher) => publisher,
        Err(err) => {
            eprintln!("Failed to connect to AMQP broker at localhost:5672: {err}");
            eprintln!("Start RabbitMQ first, then run this publisher again.");
            return;
        }
    };

    if let Err(err) = publisher.send(
        "user_created".to_owned(),
        UserCreatedEventMessage {
            user_id: "1".to_owned(),
            user_name: "Alice".to_owned(),
        },
    ) {
        eprintln!("Failed to publish first user_created event: {err}");
        return;
    }

    if let Err(err) = publisher.send(
        "user_created".to_owned(),
        UserCreatedEventMessage {
            user_id: "2".to_owned(),
            user_name: "Bob".to_owned(),
        },
    ) {
        eprintln!("Failed to publish second user_created event: {err}");
    }
}
