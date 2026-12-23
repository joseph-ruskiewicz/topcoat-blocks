//! Switch accessible panels with arrow keys and Home or End.
pub const JS: &str = include_str!("../assets/tabs.js");
pub const CSS: &str = include_str!("../assets/tabs.css");
#[derive(Clone, Debug)]
pub struct Tabs<T = String> {
    pub items: Vec<(String, T)>,
    pub active: usize,
}
impl Tabs {
    pub fn new(items: &[(&str, &str)], active: usize) -> Option<Self> {
        (active < items.len() && items.iter().all(|(label, _)| !label.trim().is_empty())).then(
            || Self {
                items: items
                    .iter()
                    .map(|(a, b)| (a.to_string(), b.to_string()))
                    .collect(),
                active,
            },
        )
    }
}
impl<T> Tabs<T> {
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.active = index;
        true
    }
}
#[test]
fn selection() {
    assert!(Tabs::new(&[], 0).is_none());
    let mut m = Tabs::new(&[("One", "A"), ("Two", "B")], 0).unwrap();
    assert!(m.select(1));
    assert!(!m.select(3));
    assert_eq!(m.active, 1);
}
