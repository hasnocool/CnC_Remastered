//! Signed 32-bit alliance bitfield from the original map-editor House model.
//!
//! The source stores IDs 0 through 31 in an `Int32`. Bit 31 is therefore a
//! valid alliance and makes the exposed value negative. Enumeration is always
//! ascending by house ID, independent of the sign of the stored value.

use std::fmt;

/// Error returned when an alliance ID is outside the source-supported range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidAllyId {
    pub id: i32,
}

impl fmt::Display for InvalidAllyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "alliance ID {} is outside 0..=31", self.id)
    }
}

impl std::error::Error for InvalidAllyId {}

/// Source-compatible signed 32-bit alliance mask.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct AlliesMask {
    value: i32,
}

impl AlliesMask {
    /// Constructs directly from the raw signed mask without normalization.
    pub const fn new(value: i32) -> Self {
        Self { value }
    }

    /// Returns the raw signed 32-bit value.
    pub const fn value(self) -> i32 {
        self.value
    }

    /// Sets an alliance bit. IDs outside 0 through 31 are rejected.
    pub fn set(&mut self, id: i32) -> Result<(), InvalidAllyId> {
        let bit = bit_for(id)?;
        self.value = (self.value as u32 | bit) as i32;
        Ok(())
    }

    /// Clears an alliance bit. IDs outside 0 through 31 are rejected.
    pub fn clear(&mut self, id: i32) -> Result<(), InvalidAllyId> {
        let bit = bit_for(id)?;
        self.value = (self.value as u32 & !bit) as i32;
        Ok(())
    }

    /// Enumerates set IDs from 0 to 31, matching the source iterator order.
    pub fn iter(self) -> AlliesMaskIter {
        AlliesMaskIter {
            remaining: self.value as u32,
            next_id: 0,
        }
    }
}

fn bit_for(id: i32) -> Result<u32, InvalidAllyId> {
    if !(0..=31).contains(&id) {
        return Err(InvalidAllyId { id });
    }
    Ok(1_u32 << (id as u32))
}

/// Iterator over set alliance IDs in ascending order.
#[derive(Debug, Clone)]
pub struct AlliesMaskIter {
    remaining: u32,
    next_id: u8,
}

impl Iterator for AlliesMaskIter {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        while self.next_id < 32 {
            let id = self.next_id;
            self.next_id += 1;
            let bit = 1_u32 << id;
            if self.remaining & bit != 0 {
                self.remaining &= !bit;
                return Some(i32::from(id));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let count = self.remaining.count_ones() as usize;
        (count, Some(count))
    }
}

impl ExactSizeIterator for AlliesMaskIter {}

impl IntoIterator for AlliesMask {
    type Item = i32;
    type IntoIter = AlliesMaskIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::{AlliesMask, InvalidAllyId};

    #[test]
    fn preserves_raw_signed_mask_and_bit_31() {
        let mut mask = AlliesMask::new(0);
        mask.set(31).unwrap();
        assert_eq!(mask.value(), i32::MIN);
        assert_eq!(mask.iter().collect::<Vec<_>>(), vec![31]);
    }

    #[test]
    fn enumerates_all_set_bits_in_ascending_order() {
        let mask = AlliesMask::new(i32::MIN | 0b10101);
        assert_eq!(mask.iter().collect::<Vec<_>>(), vec![0, 2, 4, 31]);
    }

    #[test]
    fn set_and_clear_match_signed_bit_pattern() {
        let mut mask = AlliesMask::new(0);
        mask.set(0).unwrap();
        mask.set(30).unwrap();
        mask.set(31).unwrap();
        assert_eq!(mask.value(), i32::MIN | (1_i32 << 30) | 1);
        mask.clear(30).unwrap();
        assert_eq!(mask.iter().collect::<Vec<_>>(), vec![0, 31]);
    }

    #[test]
    fn exact_size_hint_tracks_remaining_items() {
        let mut iter = AlliesMask::new(0b10101).iter();
        assert_eq!(iter.len(), 3);
        assert_eq!(iter.next(), Some(0));
        assert_eq!(iter.len(), 2);
        assert_eq!(iter.next(), Some(2));
        assert_eq!(iter.len(), 1);
        assert_eq!(iter.next(), Some(4));
        assert_eq!(iter.len(), 0);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn constructor_does_not_normalize_unknown_bits() {
        let raw = -1_i32;
        let mask = AlliesMask::new(raw);
        assert_eq!(mask.value(), raw);
        assert_eq!(mask.iter().collect::<Vec<_>>(), (0..32).collect::<Vec<_>>());
    }

    #[test]
    fn rejects_ids_outside_source_range_without_mutating_mask() {
        for id in [-1, 32, i32::MIN, i32::MAX] {
            let mut mask = AlliesMask::new(0x1234);
            assert_eq!(mask.set(id), Err(InvalidAllyId { id }));
            assert_eq!(mask.clear(id), Err(InvalidAllyId { id }));
            assert_eq!(mask.value(), 0x1234);
        }
    }
}
