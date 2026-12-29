use crate::domain::{Category, PendingUpdate};

pub fn classify(pkg: &PendingUpdate) -> Category {
    let name = pkg.name.to_lowercase();
    if name.contains("kernel") { return Category::Kernel; }
    if name.contains("nvidia") || name.contains("akmod") { return Category::Nvidia; }
    // простая эвристика: security если имя содержит sec
    if name.contains("security") { return Category::Security; }
    // major/minor по версии — упрощённо minor
    Category::Minor
}

pub fn selected_updates(updates: &[PendingUpdate], only: &[String]) -> Vec<PendingUpdate> {
    if only.is_empty() { return updates.to_vec(); }
    updates.iter().filter(|u| only.contains(&u.name)).cloned().collect()
}
