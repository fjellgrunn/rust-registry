//! Route each Fjell key to a reader registered for its entire type path.
#![forbid(unsafe_code)]

use fjell_core::Reader;
use fjell_types::{Error, Item, Key, Result, check, kind};
use fjell_validation::validate_result;
use std::collections::HashMap;
#[derive(Default)]
pub struct Registry<'a>(HashMap<Vec<String>, Box<dyn Reader + 'a>>);
impl<'a> Registry<'a> {
    pub fn register(&mut self, coordinate: &[&str], reader: impl Reader + 'a) -> Result<()> {
        check((1..=6).contains(&coordinate.len()), "invalid coordinate")?;
        for kt in coordinate {
            kind(kt)?;
        }
        let types: Vec<_> = coordinate.iter().map(|s| s.to_string()).collect();
        check(!self.0.contains_key(&types), "already registered")?;
        self.0.insert(types, Box::new(reader));
        Ok(())
    }
}
impl Reader for Registry<'_> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let mut types = vec![key.kt().to_owned()];
        types.extend(key.loc().iter().map(|l| l.kt.clone()));
        let reader = self
            .0
            .get_mut(&types)
            .ok_or(Error::Invalid("unknown coordinate"))?;
        let item = reader.get(key)?;
        validate_result(key, item.as_ref())?;
        Ok(item)
    }
}
