use serde::{Deserialize, Serialize};

use crate::db::models::Category;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryUnit {
    #[serde(flatten)]
    pub category: Category,
    pub path: String,
}

impl From<Category> for CategoryUnit {
    fn from(category: Category) -> Self {
        let path = format!("./sentences/{}.json", category.key);
        Self { category, path }
    }
}

pub type CategoryUnitCollection = Vec<CategoryUnit>;

pub trait ImportFrom<T> {
    fn import_from(value: T) -> Self;
}

impl ImportFrom<Vec<Category>> for CategoryUnitCollection {
    fn import_from(categories: Vec<Category>) -> Self {
        categories.into_iter().map(CategoryUnit::from).collect()
    }
}
