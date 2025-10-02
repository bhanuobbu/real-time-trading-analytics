import csv
import json
import os
from confluent_kafka import Producer

BROKER = os.getenv("BROKER", "localhost:9092")
TOPIC = os.getenv("TOPIC", "trade-data")

producer = Producer({"bootstrap.servers": BROKER})

with open("trades_data.csv", "r") as f:
    reader = csv.DictReader(f)
    for row in reader:
        message = json.dumps(row)
        producer.produce(TOPIC, value=message)
        print(f"Sent: {message}")
    producer.flush()
