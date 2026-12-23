fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_core::Reader;
use fjell_registry::Registry;
use fjell_types::{Item, Key, Result};
struct Fixed(Option<Item>);
impl Reader for Fixed {
    fn get(&mut self, _: &Key) -> Result<Option<Item>> {
        Ok(self.0.clone())
    }
}
#[test]
fn dispatch_and_reject_mismatches() -> Result<()> {
    let mut reg = Registry::default();
    let entry = &rows()[2];
    let coord = &["entry", "statement", "account"];
    assert!(reg.get(entry.key()).is_err());
    reg.register(coord, Fixed(Some(entry.clone())))?;
    reg.register(&["entry", "report"], Fixed(None))?;
    assert!(reg.register(coord, Fixed(None)).is_err());
    assert!(reg.register(&[], Fixed(None)).is_err());
    assert!(reg.register(&["!"], Fixed(None)).is_err());
    assert_eq!(reg.get(entry.key())?, Some(entry.clone()));
    assert!(
        reg.get(&Key::new("report", 1)?.child("entry", 0)?)?
            .is_none()
    );
    let foreign = Key::new("account", "acct-8")?
        .child("statement", "2026-11")?
        .child("entry", 0)?;
    assert!(reg.get(&foreign).is_err());
    Ok(())
}
