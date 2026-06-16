use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, Clone)]
pub struct Cache<K, V> {
    _items: HashMap<K, V>,
}

impl<K, V> Default for Cache<K, V> {
    fn default() -> Self {
        Self {
            _items: HashMap::new(),
        }
    }
}

impl<K, V> Cache<K, V>
where
    K: Eq + Hash,
{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, _key: K, _value: V) -> Option<V> {
        todo!("insert a cache entry")
    }

    pub fn get(&self, _key: &K) -> Option<&V> {
        todo!("return a borrowed cached value")
    }

    pub fn get_or_insert_with(&mut self, _key: K, _build: impl FnOnce() -> V) -> &V {
        todo!("return an existing value or insert a lazily built one")
    }

    pub fn len(&self) -> usize {
        todo!("return the number of cache entries")
    }

    pub fn is_empty(&self) -> bool {
        todo!("return true when the cache is empty")
    }
}
