//! CSV ingestion with explicit options and immutable source metadata.
//! Hashes identify bytes; they do not prove authenticity or lawful source.

use chrono::{DateTime, Utc};
use senior_data_provenance::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const DEFAULT_MAX_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvOptions {
    pub delimiter: u8,
    pub has_header: bool,
    pub encoding: String,
    pub max_bytes: u64,
}

impl Default for CsvOptions {
    fn default() -> Self {
        Self {
            delimiter: b',',
            has_header: true,
            encoding: "utf-8".into(),
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMetadata {
    pub source_id: Uuid,
    pub path: PathBuf,
    pub bytes: u64,
    pub row_count: usize,
    pub column_count: usize,
    pub delimiter: String,
    pub encoding: String,
    pub has_header: bool,
    pub sha256: String,
    pub headers: Vec<String>,
    pub captured_at: DateTime<Utc>,
}

#[derive(Debug)]
pub enum IngestError {
    PathNotFound(PathBuf),
    NotAFile(PathBuf),
    SizeExceeded {
        size: u64,
        limit: u64,
    },
    InvalidEncoding(String),
    Io(std::io::Error),
    Parse(String),
    InconsistentColumns {
        row: usize,
        expected: usize,
        got: usize,
    },
    EmptySource,
}

impl std::fmt::Display for IngestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IngestError::PathNotFound(p) => write!(f, "path not found: {}", p.display()),
            IngestError::NotAFile(p) => write!(f, "not a regular file: {}", p.display()),
            IngestError::SizeExceeded { size, limit } => {
                write!(f, "file size {size} exceeds limit {limit}")
            }
            IngestError::InvalidEncoding(e) => write!(f, "unsupported encoding: {e}"),
            IngestError::Io(e) => write!(f, "io error: {e}"),
            IngestError::Parse(m) => write!(f, "parse error: {m}"),
            IngestError::InconsistentColumns { row, expected, got } => {
                write!(f, "row {row} has {got} columns, expected {expected}")
            }
            IngestError::EmptySource => write!(f, "source contains no rows"),
        }
    }
}

impl std::error::Error for IngestError {}

#[derive(Debug)]
pub struct Ingested {
    pub metadata: SourceMetadata,
    pub records: Vec<Vec<String>>,
}

/// Ingest a CSV file into memory with explicit options.
/// The source is read once; `path` is canonicalised so the metadata records the real location.
pub fn ingest_csv(path: &Path, opts: &CsvOptions) -> Result<Ingested, IngestError> {
    if !path.exists() {
        return Err(IngestError::PathNotFound(path.to_path_buf()));
    }
    let metadata = fs::metadata(path).map_err(IngestError::Io)?;
    if !metadata.is_file() {
        return Err(IngestError::NotAFile(path.to_path_buf()));
    }
    let size = metadata.len();
    if size > opts.max_bytes {
        return Err(IngestError::SizeExceeded {
            size,
            limit: opts.max_bytes,
        });
    }
    let enc = opts.encoding.to_ascii_lowercase();
    if enc != "utf-8" && enc != "utf8" {
        return Err(IngestError::InvalidEncoding(opts.encoding.clone()));
    }

    let bytes = fs::read(path).map_err(IngestError::Io)?;
    let sha256 = sha256_hex(&bytes);
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(opts.delimiter)
        .has_headers(opts.has_header)
        .flexible(false)
        .from_reader(bytes.as_slice());

    let headers: Vec<String> = if opts.has_header {
        rdr.headers()
            .map_err(|e| IngestError::Parse(e.to_string()))?
            .iter()
            .map(|h| h.to_string())
            .collect()
    } else {
        Vec::new()
    };

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut expected_cols: Option<usize> = (!headers.is_empty()).then_some(headers.len());

    for (i, res) in rdr.records().enumerate() {
        let rec = res.map_err(|e| match e.kind() {
            csv::ErrorKind::UnequalLengths {
                expected_len, len, ..
            } => IngestError::InconsistentColumns {
                row: i + 1,
                expected: *expected_len as usize,
                got: *len as usize,
            },
            _ => IngestError::Parse(e.to_string()),
        })?;
        let row: Vec<String> = rec.iter().map(|s| s.to_string()).collect();
        match expected_cols {
            None => expected_cols = Some(row.len()),
            Some(n) if n != row.len() => {
                return Err(IngestError::InconsistentColumns {
                    row: i + 1,
                    expected: n,
                    got: row.len(),
                });
            }
            _ => {}
        }
        records.push(row);
    }

    let column_count = expected_cols.unwrap_or(0);
    if column_count == 0 || (records.is_empty() && headers.is_empty()) {
        return Err(IngestError::EmptySource);
    }

    let effective_headers = if headers.is_empty() {
        (0..column_count).map(|i| format!("col_{i}")).collect()
    } else {
        headers
    };

    let source = SourceMetadata {
        source_id: Uuid::new_v4(),
        path: canonical,
        bytes: size,
        row_count: records.len(),
        column_count,
        delimiter: (opts.delimiter as char).to_string(),
        encoding: "utf-8".into(),
        has_header: opts.has_header,
        sha256,
        headers: effective_headers,
        captured_at: Utc::now(),
    };

    Ok(Ingested {
        metadata: source,
        records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_tmp(name: &str, body: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("senior-data_ingest_{name}_{}.csv", Uuid::new_v4()));
        let mut f = fs::File::create(&p).unwrap();
        f.write_all(body.as_bytes()).unwrap();
        p
    }

    #[test]
    fn ingests_simple_csv_with_header() {
        let p = write_tmp("ok", "id,name\n1,ada\n2,lin\n");
        let out = ingest_csv(&p, &CsvOptions::default()).unwrap();
        assert_eq!(out.metadata.row_count, 2);
        assert_eq!(out.metadata.column_count, 2);
        assert_eq!(out.metadata.headers, vec!["id", "name"]);
        assert_eq!(out.records[1][1], "lin");
        assert_eq!(out.metadata.sha256.len(), 64);
        let _ = fs::remove_file(p);
    }

    #[test]
    fn rejects_oversize_file() {
        let p = write_tmp("big", "a,b\n1,2\n");
        let opts = CsvOptions {
            max_bytes: 1,
            ..CsvOptions::default()
        };
        assert!(matches!(
            ingest_csv(&p, &opts),
            Err(IngestError::SizeExceeded { .. })
        ));
        let _ = fs::remove_file(p);
    }

    #[test]
    fn rejects_missing_path() {
        let err = ingest_csv(Path::new("does_not_exist.csv"), &CsvOptions::default()).unwrap_err();
        assert!(matches!(err, IngestError::PathNotFound(_)));
    }

    #[test]
    fn rejects_inconsistent_columns() {
        let p = write_tmp("bad", "a,b\n1,2\n3\n");
        let err = ingest_csv(&p, &CsvOptions::default()).unwrap_err();
        assert!(matches!(err, IngestError::InconsistentColumns { .. }));
        let _ = fs::remove_file(p);
    }

    #[test]
    fn rejects_non_utf8_encoding_request() {
        let p = write_tmp("enc", "a,b\n1,2\n");
        let opts = CsvOptions {
            encoding: "latin-1".into(),
            ..CsvOptions::default()
        };
        assert!(matches!(
            ingest_csv(&p, &opts),
            Err(IngestError::InvalidEncoding(_))
        ));
        let _ = fs::remove_file(p);
    }
}
