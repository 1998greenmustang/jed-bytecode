use std::marker::PhantomData;

trait CustomHash {
    fn hash(&self) -> u64;
}
impl<T: CustomHash> CustomHash for &T {
    fn hash(&self) -> u64 {
        (*self).hash()
    }
}

impl CustomHash for &[u8] {
    fn hash(&self) -> u64 {
        const A: u64 = 5;
        const INITIAL: u64 = 0;
        let mut h = INITIAL;
        for x in self.into_iter() {
            h = (h * A) + Into::<u64>::into(*x);
        }
        return h;
    }
}
struct VariableLengthKeyHashMap<K: CustomHash, V> {
    entries: Vec<V>,
    key_type: PhantomData<K>,
}

impl<K, V> VariableLengthKeyHashMap<K, V>
where
    K: CustomHash,
{
    fn new() -> Self {
        Self {
            entries: vec![],
            key_type: PhantomData,
        }
    }

    fn insert(key: K, value: V) {}
}

#[cfg(test)]
mod tests {
    use crate::VariableLengthKeyHashMap;

    #[test]
    fn create() {
        let map: VariableLengthKeyHashMap<&[u8], u8> = VariableLengthKeyHashMap::new();
    }
}
