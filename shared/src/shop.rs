//! The rules of shops that the server and the client must agree on.

/// How many different things a shelf holds.
pub const SHOP_SLOTS: usize = 40;
/// What shops take and pay in.
pub const CURRENCY_KEY: &str = "item.scrip";
/// Beats each missing one of a shop's own line takes to come back, unless the shop says otherwise.
pub const RESTOCK_BEATS: u32 = 50;
/// Beats each one over what a shop keeps stays before it is cleared away, unless the shop says otherwise.
pub const CLEAR_BEATS: u32 = 100;

/// What a shop asks for one of something worth `value`.
pub fn buy_price(value: u32) -> u32 {
    value
}

/// What a buy-back counter asks for one of something worth `value`, at `times` the usual price. Never free.
pub fn buy_back_price(value: u32, times: u32) -> u32 {
    buy_price(value).max(1).saturating_mul(times)
}

/// What a shop pays for one. Nothing means it will not buy.
pub fn sell_price(value: u32) -> u32 {
    value / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shop_sells_at_value_and_pays_half_rounded_down() {
        for (value, pays) in [(0, 0), (1, 0), (2, 1), (3, 1), (u32::MAX, u32::MAX / 2)] {
            assert_eq!(buy_price(value), value);
            assert_eq!(sell_price(value), pays);
        }
    }

    #[test]
    fn selling_back_never_makes_money() {
        for value in 0..200 {
            assert!(sell_price(value) <= buy_price(value));
        }
    }
}
