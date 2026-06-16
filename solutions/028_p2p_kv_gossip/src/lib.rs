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
    values: HashMap<String, VersionedValue>,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, message: GossipMessage) -> bool {
        let should_update = self
            .values
            .get(&message.key)
            .map(|current| message.version > current.version)
            .unwrap_or(true);

        if should_update {
            self.values.insert(
                message.key,
                VersionedValue {
                    value: message.value,
                    version: message.version,
                    origin_peer: message.origin_peer,
                },
            );
        }

        should_update
    }

    pub fn get(&self, key: &str) -> Option<&VersionedValue> {
        self.values.get(key)
    }
}
