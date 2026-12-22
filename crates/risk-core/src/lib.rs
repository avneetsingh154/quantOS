#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderIntent {
    pub symbol_id: u32,
    pub qty: i64,
    pub price_ticks: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskReject {
    InvalidQty,
    ExceedsMaxOrderSize,
    ExceedsPositionCap,
}

pub struct RiskEngine {
    pub max_order_qty: i64,
    pub max_abs_position: i64,
    pub position: i64,
}

impl RiskEngine {
    pub fn check_and_reserve(&mut self, intent: OrderIntent) -> Result<(), RiskReject> {
        if intent.qty <= 0 {
            return Err(RiskReject::InvalidQty);
        }
        if intent.qty > self.max_order_qty {
            return Err(RiskReject::ExceedsMaxOrderSize);
        }
        let next_pos = self.position.saturating_add(intent.qty);
        if next_pos.abs() > self.max_abs_position {
            return Err(RiskReject::ExceedsPositionCap);
        }
        self.position = next_pos;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_matches_expected_decisions() {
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

        let results: Vec<_> = stream.iter().map(|i| engine.check_and_reserve(*i)).collect();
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

    #[test]
    fn boundary_values_are_accepted() {
        let mut engine = RiskEngine {
            max_order_qty: 100,
            max_abs_position: 150,
            position: 50,
        };

        assert_eq!(
            engine.check_and_reserve(OrderIntent {
                symbol_id: 1,
                qty: 100,
                price_ticks: 10_000,
            }),
            Ok(())
        );
        assert_eq!(engine.position, 150);

        let mut exact_order_limit = RiskEngine {
            max_order_qty: 100,
            max_abs_position: 150,
            position: 0,
        };
        assert_eq!(
            exact_order_limit.check_and_reserve(OrderIntent {
                symbol_id: 1,
                qty: 100,
                price_ticks: 10_000,
            }),
            Ok(())
        );
        assert_eq!(exact_order_limit.position, 100);
    }

    #[test]
    fn rejected_orders_do_not_change_position() {
        let cases = [
            (
                RiskEngine {
                    max_order_qty: 100,
                    max_abs_position: 150,
                    position: 0,
                },
                OrderIntent { symbol_id: 1, qty: 0, price_ticks: 10_000 },
                RiskReject::InvalidQty,
            ),
            (
                RiskEngine {
                    max_order_qty: 100,
                    max_abs_position: 150,
                    position: 0,
                },
                OrderIntent { symbol_id: 1, qty: -1, price_ticks: 10_000 },
                RiskReject::InvalidQty,
            ),
            (
                RiskEngine {
                    max_order_qty: 100,
                    max_abs_position: 150,
                    position: 0,
                },
                OrderIntent { symbol_id: 1, qty: 101, price_ticks: 10_000 },
                RiskReject::ExceedsMaxOrderSize,
            ),
            (
                RiskEngine {
                    max_order_qty: 100,
                    max_abs_position: 150,
                    position: 150,
                },
                OrderIntent { symbol_id: 1, qty: 1, price_ticks: 10_000 },
                RiskReject::ExceedsPositionCap,
            ),
        ];

        for (mut engine, intent, expected) in cases {
            let original_position = engine.position;
            assert_eq!(engine.check_and_reserve(intent), Err(expected));
            assert_eq!(engine.position, original_position);
        }
    }

    #[test]
    fn exact_limits_and_saturating_position_are_safe() {
        let mut engine = RiskEngine {
            max_order_qty: 100,
            max_abs_position: 150,
            position: 50,
        };
        engine.position = i64::MAX;
        assert_eq!(
            engine.check_and_reserve(OrderIntent {
                symbol_id: 1,
                qty: 1,
                price_ticks: 10_000,
            }),
            Err(RiskReject::ExceedsPositionCap)
        );
        assert_eq!(engine.position, i64::MAX);
    }
}
