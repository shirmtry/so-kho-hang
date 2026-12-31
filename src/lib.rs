#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub qty: f64,
    pub cost: f64,
    pub min: f64,
}

impl Item {
    pub fn low(&self) -> bool {
        self.qty <= self.min
    }
    pub fn value(&self) -> f64 {
        self.qty * self.cost
    }
}

pub fn totals(items: &[Item]) -> (f64, f64) {
    items.iter().fold((0., 0.), |(qty, value), item| {
        (qty + item.qty, value + item.value())
    })
}

pub fn matching<'a>(items: &'a [Item], search: &str) -> Vec<&'a Item> {
    let term = search.trim().to_lowercase();
    items
        .iter()
        .filter(|item| item.name.to_lowercase().contains(&term))
        .collect()
}

pub enum Change {
    Add,
    Subtract,
    Delete,
}

pub fn apply(items: &mut Vec<Item>, id: u64, action: Change) {
    let Some(i) = items.iter().position(|item| item.id == id) else {
        return;
    };
    match action {
        Change::Add => items[i].qty += 1.,
        Change::Subtract => items[i].qty = (items[i].qty - 1.).max(0.),
        Change::Delete => {
            items.remove(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<Item> {
        serde_json::from_str(
            r#"[
            {"id":1,"name":"Áo Sơ Mi","qty":2,"cost":50000,"min":2},
            {"id":2,"name":"Vải","qty":1.5,"cost":30000,"min":1}
        ]"#,
        )
        .unwrap()
    }
    #[test]
    fn search_is_case_insensitive_and_does_not_change_totals() {
        let items = sample();
        assert_eq!(matching(&items, " ÁO sƠ ")[0].id, 1);
        assert_eq!(totals(&items), (3.5, 145_000.));
    }
    #[test]
    fn alerts_at_threshold_and_keeps_stock_nonnegative() {
        let mut items = sample();
        assert!(items[0].low());
        apply(&mut items, 1, Change::Add);
        assert!(!items[0].low());
        for _ in 0..4 {
            apply(&mut items, 1, Change::Subtract);
        }
        assert_eq!(items[0].qty, 0.);
    }
    #[test]
    fn removing_one_item_preserves_others() {
        let mut items = sample();
        apply(&mut items, 42, Change::Delete);
        assert_eq!(items.len(), 2);
        apply(&mut items, 1, Change::Delete);
        assert_eq!(totals(&items), (1.5, 45_000.));
    }
}
