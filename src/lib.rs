pub mod assembly;
pub mod error;
// pub mod machine;

pub mod prelude {
    pub use crate::assembly::*;
    pub use stem_winding::prelude::*;
}

mod private {
    pub trait Sealed {}
}

#[cfg(feature = "caching")]
fn cached<K, V, C>(
    key: K,
    cache: Option<&C>,
    get: impl FnOnce(&C, &K) -> Option<V>,
    insert: impl FnOnce(&C, K, V),
    calculate: impl FnOnce() -> V,
) -> V
where
    V: Clone,
{
    if let Some(cache) = cache {
        if let Some(cached) = get(cache, &key) {
            return cached;
        }

        let result = calculate();
        insert(cache, key, result.clone());
        result
    } else {
        calculate()
    }
}
