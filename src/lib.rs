//! Provider-neutral conditional object replacement and in-memory reference backend.
//! No persistence or real network access is implied by MemoryStore.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version(pub String);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub version: Version,
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    Absent,
    Match(Version),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    PreconditionFailed,
    Exhausted,
    Backend(String),
}

pub trait ObjectStore {
    fn get(&self, key: &str) -> Result<Option<Object>, Error>;
    /// An implementation must evaluate the precondition atomically with the write.
    /// Callers must treat versions as opaque and scoped to the key and provider.
    fn put(&mut self, key: &str, bytes: Vec<u8>, condition: Condition) -> Result<Version, Error>;
}

#[derive(Default)]
pub struct MemoryStore {
    objects: BTreeMap<String, Object>,
    sequence: u64,
}
impl ObjectStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<Object>, Error> {
        Ok(self.objects.get(key).cloned())
    }
    fn put(&mut self, key: &str, bytes: Vec<u8>, condition: Condition) -> Result<Version, Error> {
        match (&condition, self.objects.get(key)) {
            (Condition::Absent, None) => {}
            (Condition::Match(expected), Some(value)) if expected == &value.version => {}
            _ => return Err(Error::PreconditionFailed),
        }
        let sequence = self.sequence.checked_add(1).ok_or(Error::Exhausted)?;
        let version = Version(sequence.to_string());
        self.objects.insert(
            key.to_owned(),
            Object {
                version: version.clone(),
                bytes,
            },
        );
        self.sequence = sequence;
        Ok(version)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_manifest_cannot_replace_new_manifest() {
        let mut s = MemoryStore::default();
        let v1 = s.put("manifest", vec![1], Condition::Absent).unwrap();
        let v2 = s
            .put("manifest", vec![2], Condition::Match(v1.clone()))
            .unwrap();
        assert_ne!(v1, v2);
        assert_eq!(
            s.put("manifest", vec![3], Condition::Match(v1)),
            Err(Error::PreconditionFailed)
        );
        assert_eq!(s.get("manifest").unwrap().unwrap().bytes, vec![2]);
    }
    #[test]
    fn create_if_absent_and_missing_match() {
        let mut s = MemoryStore::default();
        let v = s.put("immutable", vec![1], Condition::Absent).unwrap();
        assert_eq!(
            s.put("immutable", vec![2], Condition::Absent),
            Err(Error::PreconditionFailed)
        );
        assert_eq!(
            s.put("missing", vec![2], Condition::Match(v)),
            Err(Error::PreconditionFailed)
        );
        assert_eq!(s.get("immutable").unwrap().unwrap().bytes, vec![1]);
    }
    #[test]
    fn version_not_reused_when_content_matches() {
        let mut s = MemoryStore::default();
        let a = s.put("key", vec![1], Condition::Absent).unwrap();
        let b = s.put("key", vec![2], Condition::Match(a.clone())).unwrap();
        let c = s.put("key", vec![1], Condition::Match(b)).unwrap();
        assert_ne!(a, c);
        assert_eq!(
            s.put("key", vec![9], Condition::Match(a)),
            Err(Error::PreconditionFailed)
        );
    }
}
