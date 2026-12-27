# senior-data-ingest — without vs. with

**Task:** Load `tutorials/household-energy/data/meter.csv` and record where the data came from.

## Without the skill

```
> Please load meter.csv.
I've loaded meter.csv. It has 10 rows about household meter readings.
```

Missing: path, encoding, size guard, content hash. Nobody can later prove this analysis was run on *that* file.

## With `senior-data-ingest`

Actual output of `senior-data ingest --path tutorials/household-energy/data/meter.csv` (see `tutorials/household-energy/outputs/01-ingest.json`):

```json
{
  "bytes": 350,
  "row_count": 10,
  "column_count": 4,
  "delimiter": ",",
  "has_header": true,
  "encoding": "utf-8",
  "sha256": "7b8f5f9aaa6c6a835c95be1d2a3a3cab3044bdabebdf09fc22996f2bb939721b",
  "source_id": "<uuid>",
  "captured_at": "<ISO-8601>"
}
```

Canonical path, size, UTF-8 check, SHA-256 fingerprint, immutable `SourceMetadata`. Every downstream artifact carries this `source_id` so a reviewer can re-ingest and confirm byte-for-byte reproducibility. A 2 GiB file would be rejected by the 50 MiB default guard before the model ever sees it.
