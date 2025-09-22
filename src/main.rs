use std::fmt;
use sha3::{Digest, Sha3_256};

const HASH_SIZE: usize = 32;

#[derive(Clone)]
pub struct Hash([u8; HASH_SIZE]);

impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{:02X}", byte)?;
        }
        Ok(())
    }
}

impl Hash {
    pub fn new(data: [u8; HASH_SIZE]) -> Hash {
        Hash(data)
    }

    pub fn new_empty() -> Hash {
        Hash([0; HASH_SIZE])
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }


    pub fn to_hex_string(&self) -> String {
        self.0.iter().map(|byte| format!("{:02x}", byte)).collect()
    }


    pub fn from_bytes(bytes: &[u8]) -> Result<Hash, &'static str> {
        if bytes.len() != HASH_SIZE {
            return Err("Invalid hash length");
        }
        let mut hash = [0u8; HASH_SIZE];
        hash.copy_from_slice(bytes);
        Ok(Hash(hash))
    }

    pub fn compute_hash(data: &[u8]) -> Hash {

        let mut hasher = Sha3_256::new();
        hasher.update(data);
        let sha3_256_hash = hasher.finalize();

        let mut hash = [0u8; 32];
        hash.copy_from_slice(&sha3_256_hash);
        Hash(hash)
    }
}

pub fn compute_root(hashes: &[Hash]) -> Hash {
    let mut nodes: Vec<Hash> = hashes.to_vec();
    let mut length = nodes.len();

    while length > 1 {
        let mut i = 0;
        while i < length {
            let left = &nodes[i];
            let right = if i + 1 < length { &nodes[i + 1] } else { &nodes[i] };
            nodes[i / 2] = *compute_hash_tree_branch(left, right);
            i += 2;
        }
        length = (length + 1) / 2;
    }

    nodes[0].clone()
}

fn compute_hash_tree_branch(left: &Hash, right: &Hash) -> Box<Hash> {
    let mut hash_concat: [u8; HASH_SIZE * 2] = [0; HASH_SIZE * 2];
    hash_concat[..HASH_SIZE].copy_from_slice(left.as_bytes());
    hash_concat[HASH_SIZE..].copy_from_slice(right.as_bytes());
    let result = Hash::compute_hash(&hash_concat);
    Box::new(result)
}

fn main() {
    let data = vec![
        b"Block 1".to_vec(),
        b"Block 2".to_vec(),
        b"Block 3".to_vec(),
        b"Block 4".to_vec(),
    ];
    let leaf_hashes: Vec<Hash> = data.into_iter()
        .map(|d| Hash::compute_hash(&d))
        .collect();

    let merkle_root = compute_root(&leaf_hashes);

    println!("Merkle Root: {:?}", merkle_root);
    println!("Merkle Root (Hex): {}", merkle_root.to_hex_string());
}