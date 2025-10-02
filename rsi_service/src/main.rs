use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::config::ClientConfig;
use rdkafka::Message;
use serde::{Deserialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct Trade {
    token_address: String,
    price_in_sol: f64,
    block_time: i64,
}

fn calculate_rsi(prices: &[f64]) -> f64 {
    if prices.len() < 14 { return 50.0; }

    let mut gains = 0.0;
    let mut losses = 0.0;

    for i in 1..prices.len() {
        let diff = prices[i] - prices[i - 1];
        if diff >= 0.0 {
            gains += diff;
        } else {
            losses -= diff;
        }
    }

    let rs = if losses == 0.0 { gains } else { gains / losses };
    100.0 - (100.0 / (1.0 + rs))
}

#[tokio::main]
async fn main() {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "rsi-service")
        .set("bootstrap.servers", "localhost:9092")
        .create()
        .expect("Consumer creation failed");

    consumer.subscribe(&["trade-data"]).expect("Can't subscribe");

    let mut token_prices: HashMap<String, Vec<f64>> = HashMap::new();

    loop {
        match consumer.recv().await {
            Ok(msg) => {
                if let Some(payload) = msg.payload_view::<str>() {
                    if let Ok(trade) = serde_json::from_str::<Trade>(payload) {
                        let prices = token_prices.entry(trade.token_address.clone()).or_default();
                        prices.push(trade.price_in_sol);
                        if prices.len() > 14 { prices.remove(0); }

                        let rsi = calculate_rsi(prices);
                        println!("Token: {}, RSI: {}", trade.token_address, rsi);
                    }
                }
            }
            Err(e) => println!("Error: {:?}", e),
        }
    }
}
