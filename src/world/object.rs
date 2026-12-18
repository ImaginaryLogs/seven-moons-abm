//! Things that exist in the world apart from any dwarf's state: meals that spoil,
//! houses that outlive their owners, and a berry patch that can be emptied.

/// Ticks a meal stays good.
pub const SHELF_LIFE: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Meal { age: u32 },
    House { condition: f32 },
    Patch { stock: u32, capacity: u32, regrow: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectId(u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Object {
    pub id: ObjectId,
    pub kind: Kind,
    /// `None` when it belongs to nobody.
    pub owner: Option<usize>,
}

/// Every object, oldest first.
#[derive(Debug, Clone, Default)]
pub struct Objects {
    all: Vec<Object>,
    next_id: u32,
}

impl Objects {
    pub fn add(&mut self, kind: Kind, owner: Option<usize>) -> ObjectId {
        let id = ObjectId(self.next_id);
        self.next_id += 1;
        self.all.push(Object { id, kind, owner });
        id
    }

    pub fn iter(&self) -> impl Iterator<Item = &Object> {
        self.all.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Object> {
        self.all.iter_mut()
    }

    pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut Object> {
        self.all.iter_mut().find(|o| o.id == id)
    }

    pub fn meals(&self, owner: usize) -> u32 {
        self.all
            .iter()
            .filter(|o| o.owner == Some(owner) && matches!(o.kind, Kind::Meal { .. }))
            .count() as u32
    }

    /// Remove `owner`'s oldest meal. False if it has none.
    pub fn take_meal(&mut self, owner: usize) -> bool {
        let oldest = self
            .all
            .iter()
            .position(|o| o.owner == Some(owner) && matches!(o.kind, Kind::Meal { .. }));
        oldest.map(|i| self.all.remove(i)).is_some()
    }

    /// Age every meal by a tick and remove the spoiled ones, returning the owner
    /// of each. Unowned houses weather, and vanish when nothing is left.
    pub fn weather(&mut self) -> Vec<usize> {
        let mut spoiled = Vec::new();
        self.all.retain_mut(|o| match &mut o.kind {
            Kind::Meal { age } => {
                *age += 1;
                let good = *age < SHELF_LIFE;
                if !good {
                    spoiled.extend(o.owner);
                }
                good
            }
            Kind::House { condition } => {
                if o.owner.is_none() {
                    *condition -= 0.01;
                }
                *condition > 0.0 || o.owner.is_some()
            }
            Kind::Patch {
                stock,
                capacity,
                regrow,
            } => {
                *stock = (*stock + *regrow).min(*capacity);
                true
            }
        });
        spoiled
    }

    /// Units left in the patch, or `None` if there is no patch (food is unlimited).
    pub fn patch_stock(&self) -> Option<u32> {
        self.all.iter().find_map(|o| match o.kind {
            Kind::Patch { stock, .. } => Some(stock),
            _ => None,
        })
    }

    /// Take up to `wanted` units from the patch, returning how many were got.
    pub fn harvest(&mut self, wanted: u32) -> u32 {
        let patch = self.all.iter_mut().find_map(|o| match &mut o.kind {
            Kind::Patch { stock, .. } => Some(stock),
            _ => None,
        });
        match patch {
            Some(stock) => {
                let got = wanted.min(*stock);
                *stock -= got;
                got
            }
            None => wanted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meal_spoils_after_its_shelf_life() {
        let mut things = Objects::default();
        things.add(Kind::Meal { age: 0 }, Some(2));
        for _ in 0..SHELF_LIFE - 1 {
            assert!(things.weather().is_empty());
        }
        assert_eq!(things.weather(), [2]);
        assert_eq!(things.meals(2), 0);
    }

    #[test]
    fn a_patch_empties_and_regrows_up_to_its_capacity() {
        let mut things = Objects::default();
        assert_eq!(things.harvest(5), 5);
        things.add(
            Kind::Patch {
                stock: 3,
                capacity: 4,
                regrow: 2,
            },
            None,
        );
        assert_eq!((things.harvest(2), things.harvest(2), things.harvest(2)), (2, 1, 0));
        for _ in 0..5 {
            things.weather();
        }
        assert_eq!(things.patch_stock(), Some(4));
    }

    #[test]
    fn an_abandoned_house_falls_down_and_an_owned_one_stays() {
        let mut things = Objects::default();
        things.add(Kind::House { condition: 0.015 }, None);
        things.add(Kind::House { condition: 0.0 }, Some(0));
        things.weather();
        things.weather();
        assert_eq!(things.iter().count(), 1);
    }
}
