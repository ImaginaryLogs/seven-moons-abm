//! A noticeboard where dwarves sell to each other. It only records offers and
//! deals: `World` moves the coins, so none are ever made or destroyed here.

/// Fixed for now; letting sellers set it comes later.
pub const PRICE: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Good {
    /// Food caught beyond what the forager ate.
    Meal,
    /// A builder's work on someone else's shelter.
    Repair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfferId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    pub id: OfferId,
    pub seller: usize,
    pub good: Good,
    pub qty: u32,
    pub price: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deal {
    pub buyer: usize,
    pub seller: usize,
    pub good: Good,
    pub price: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketError {
    EmptyOffer,
    NoSuchOffer,
    OwnOffer,
}

impl std::fmt::Display for MarketError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyOffer => write!(f, "an offer needs at least one unit"),
            Self::NoSuchOffer => write!(f, "no such offer"),
            Self::OwnOffer => write!(f, "a dwarf cannot buy from itself"),
        }
    }
}

impl std::error::Error for MarketError {}

pub trait Market {
    fn post(
        &mut self,
        seller: usize,
        good: Good,
        qty: u32,
        price: u32,
    ) -> Result<OfferId, MarketError>;
    fn offers(&self) -> &[Offer];
    /// Buy one unit.
    fn take(&mut self, buyer: usize, offer: OfferId) -> Result<Deal, MarketError>;
}

#[derive(Debug, Clone, Default)]
pub struct Noticeboard {
    offers: Vec<Offer>,
    next_id: u32,
}

impl Market for Noticeboard {
    /// A seller's offers of one good at one price are kept as a single offer.
    fn post(
        &mut self,
        seller: usize,
        good: Good,
        qty: u32,
        price: u32,
    ) -> Result<OfferId, MarketError> {
        if qty == 0 {
            return Err(MarketError::EmptyOffer);
        }
        let same = self
            .offers
            .iter_mut()
            .find(|o| o.seller == seller && o.good == good && o.price == price);
        if let Some(o) = same {
            o.qty += qty;
            return Ok(o.id);
        }
        let id = OfferId(self.next_id);
        self.next_id += 1;
        self.offers.push(Offer {
            id,
            seller,
            good,
            qty,
            price,
        });
        Ok(id)
    }

    fn offers(&self) -> &[Offer] {
        &self.offers
    }

    fn take(&mut self, buyer: usize, offer: OfferId) -> Result<Deal, MarketError> {
        let i = self
            .offers
            .iter()
            .position(|o| o.id == offer)
            .ok_or(MarketError::NoSuchOffer)?;
        let o = self.offers[i];
        if o.seller == buyer {
            return Err(MarketError::OwnOffer);
        }
        self.offers[i].qty -= 1;
        if self.offers[i].qty == 0 {
            self.offers.remove(i);
        }
        Ok(Deal {
            buyer,
            seller: o.seller,
            good: o.good,
            price: o.price,
        })
    }
}

impl Noticeboard {
    /// The offer `buyer` would take: the cheapest, then the seller it trusts most,
    /// then the oldest.
    pub fn best(&self, buyer: usize, good: Good, trust: impl Fn(usize) -> f32) -> Option<OfferId> {
        self.offers
            .iter()
            .filter(|o| o.good == good && o.seller != buyer)
            .min_by(|a, b| {
                a.price
                    .cmp(&b.price)
                    .then_with(|| trust(b.seller).total_cmp(&trust(a.seller)))
                    .then_with(|| a.id.0.cmp(&b.id.0))
            })
            .map(|o| o.id)
    }

    /// Remove up to `n` units of `seller`'s `good`, without a sale.
    pub fn withdraw(&mut self, seller: usize, good: Good, mut n: u32) {
        for o in &mut self.offers {
            if o.seller == seller && o.good == good {
                let gone = n.min(o.qty);
                o.qty -= gone;
                n -= gone;
            }
        }
        self.offers.retain(|o| o.qty > 0);
    }

    /// Units of `good` that `seller` has on offer.
    pub fn stock(&self, seller: usize, good: Good) -> u32 {
        self.offers
            .iter()
            .filter(|o| o.seller == seller && o.good == good)
            .map(|o| o.qty)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taking_the_last_unit_removes_the_offer() {
        let mut board = Noticeboard::default();
        let id = board.post(0, Good::Meal, 2, PRICE).unwrap();
        assert_eq!(board.take(1, id).unwrap().seller, 0);
        assert_eq!(board.stock(0, Good::Meal), 1);
        board.take(1, id).unwrap();
        assert!(board.offers().is_empty());
        assert_eq!(board.take(1, id), Err(MarketError::NoSuchOffer));
    }

    #[test]
    fn nobody_buys_from_itself_or_posts_nothing() {
        let mut board = Noticeboard::default();
        assert_eq!(board.post(0, Good::Meal, 0, PRICE), Err(MarketError::EmptyOffer));
        let id = board.post(0, Good::Meal, 1, PRICE).unwrap();
        assert_eq!(board.take(0, id), Err(MarketError::OwnOffer));
        assert_eq!(board.best(0, Good::Meal, |_| 0.0), None);
    }

    #[test]
    fn the_best_offer_is_cheapest_then_most_trusted() {
        let mut board = Noticeboard::default();
        let dear = board.post(1, Good::Meal, 1, PRICE + 1).unwrap();
        let stranger = board.post(2, Good::Meal, 1, PRICE).unwrap();
        let friend = board.post(3, Good::Meal, 1, PRICE).unwrap();
        let trust = |s| if s == 3 { 0.8 } else { 0.0 };
        assert_eq!(board.best(0, Good::Meal, trust), Some(friend));
        assert_eq!(board.best(0, Good::Meal, |_| 0.0), Some(stranger));
        assert_ne!(Some(dear), board.best(0, Good::Meal, trust));
    }
}
