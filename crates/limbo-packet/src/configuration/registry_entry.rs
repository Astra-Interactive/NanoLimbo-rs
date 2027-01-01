use valence_nbt::Value;

/// One entry of a registry: its key, and the value describing it when the server
/// overrides what the client's own data pack already has. Not always a compound: the
/// `block_transformer` registry of 26.3 describes its entries with lists.
pub struct RegistryEntry<'a> {
    pub name: &'a str,
    pub element: Option<&'a Value>,
}
