use std::{fs, path::Path};

use bytes::Bytes;

use serde::{Deserialize, Serialize};

pub const MAGIC: &[u8; 16] = b"MINI_BUNDLE\0\0\0\0\0";
const FORMAT_VERSION: u32 = 1;
pub const MAX_MANIFEST_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_PAYLOAD_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub entrypoint: String,
    pub payload_sha256: String,
    pub payload_size: u64,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub path: String,
    #[serde(flatten)]
    pub kind: EntryKind,
    pub mode: u32,
    pub mtime: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EntryKind {
    File { offset: u64, size: u64 },
    Dir,
    Symlink { target: String },
}

pub struct Bundle {
    pub manifest: Manifest,
    pub payloads: Bytes,
}

pub fn pack_dir(root_dir: &Path, entrypoint: &str) -> anyhow::Result<Vec<u8>> {
    let root = fs::canonicalize(root_dir)?;
    Ok(vec![])
}
