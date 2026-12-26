use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum UnreadableRecord {
    #[error("malformed {record}: {source}")]
    Malformed {
        record: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("unknown {record} format version {version}")]
    UnknownFormatVersion { record: &'static str, version: u32 },
}

#[derive(Deserialize)]
struct FormatVersion {
    format_version: u32,
}

pub trait VersionedRecord: Serialize + DeserializeOwned {
    const NAME: &'static str;
    const READABLE_FORMAT_VERSIONS: &'static [u32];

    fn from_json(json: &[u8]) -> Result<Self, UnreadableRecord> {
        let malformed = |source| UnreadableRecord::Malformed {
            record: Self::NAME,
            source,
        };
        let FormatVersion { format_version } = serde_json::from_slice(json).map_err(malformed)?;
        if !Self::READABLE_FORMAT_VERSIONS.contains(&format_version) {
            return Err(UnreadableRecord::UnknownFormatVersion {
                record: Self::NAME,
                version: format_version,
            });
        }
        serde_json::from_slice(json).map_err(malformed)
    }

    fn to_json(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}
