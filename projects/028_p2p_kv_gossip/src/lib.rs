use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GossipMessage {
    pub key: String,
    pub value: String,
    pub version: u64,
    pub origin_peer: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedValue {
    pub value: String,
    pub version: u64,
    pub origin_peer: String,
}

#[derive(Debug, Default, Clone)]
pub struct KvStore {
    _values: HashMap<String, VersionedValue>,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, _message: GossipMessage) -> bool {
        todo!("apply a newer gossip message")
    }

    pub fn get(&self, _key: &str) -> Option<&VersionedValue> {
        todo!("return the latest value for the key")
    }
}
