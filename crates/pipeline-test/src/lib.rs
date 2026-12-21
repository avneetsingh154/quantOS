use risk_core::{OrderIntent, RiskEngine, RiskReject};
use ringbuf::SpscRing;
use std::thread;

pub fn run_pipeline(intents: &[OrderIntent], engine: &mut RiskEngine) -> Vec<Result<(), RiskReject>> {
    let ring: &'static SpscRing<OrderIntent, 1024> = Box::leak(Box::new(SpscRing::new()));
    let slice = intents.to_vec();

    let producer = thread::spawn(move || {
        for intent in slice {
            let mut item = intent;
            while let Err(returned) = ring.try_push(item) {
                item = returned;
                std::hint::spin_loop();
            }
        }
    });

    let mut results = Vec::with_capacity(intents.len());
    while results.len() < intents.len() {
        if let Some(intent) = ring.try_pop() {
            results.push(engine.check_and_reserve(intent));
        } else {
            std::hint::spin_loop();
        }
    }

    producer.join().expect("producer thread panicked");
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ringbuf_feeds_risk_engine_deterministically() {
        let mut engine = RiskEngine {
            max_order_qty: 100,
            max_abs_position: 150,
            position: 0,
        };

        let stream = [
            OrderIntent { symbol_id: 1, qty: 80, price_ticks: 10_000 },
            OrderIntent { symbol_id: 1, qty: 120, price_ticks: 10_010 },
            OrderIntent { symbol_id: 1, qty: 70, price_ticks: 10_005 },
            OrderIntent { symbol_id: 1, qty: 50, price_ticks: 10_000 },
        ];

        let results = run_pipeline(&stream, &mut engine);
        assert_eq!(
            results,
            vec![
                Ok(()),
                Err(RiskReject::ExceedsMaxOrderSize),
                Ok(()),
                Err(RiskReject::ExceedsPositionCap),
            ]
        );
        assert_eq!(engine.position, 150);
    }
}