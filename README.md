# Merkle Tree Root Computation in Rust 🌳

Merkle trees are a foundational data structure in cryptography, blockchain, and distributed systems. They allow efficient and secure verification of data integrity. In this project, we implement a **Merkle tree root computation in Rust** using **SHA3–256** as the underlying hash function.

---

## 📖 What is a Merkle Tree?

A **Merkle tree** is a binary tree where:
- Each **leaf node** is the cryptographic hash of some data.
- Each **internal node** is the hash of its child nodes’ concatenated hashes.
- The **Merkle root** is the single hash value representing the entire dataset.

This structure allows:
- Efficient proof of inclusion for any leaf node  
- No need to store or transmit the entire dataset  

---

## 🛠️ Implementation Overview

This project focuses on:

1. **Hashing nodes**  
   - Representing and handling 256-bit hashes.  
   - Formatting, comparing, and serializing hashes.  

2. **Computing hashes of input data**  
   - Using **SHA3–256** as the hash function.  

3. **Building the Merkle root**  
   - Pairing nodes and computing parent hashes.  
   - Repeating until a single hash remains (the Merkle root).  

---

## 📂 Key Components

- **Hash struct**: Represents a 256-bit hash and provides utility functions.  
- **compute_hash**: Computes the SHA3–256 hash of input data.  
- **compute_root**: Iteratively reduces a list of leaf nodes into a single Merkle root.  
- **compute_hash_tree_branch**: Combines two child hashes into a parent hash.  

---
