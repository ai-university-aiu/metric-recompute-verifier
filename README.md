<h1 align="center">Metric Recompute Verifier</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache-2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Reads stored predictions and a metric claim, recomputes the number under every known variant, and names the one that reproduces it.</strong></p>

---

## The problem

"AUC 0.93" or "macro F1 0.678" hides choices: how classes are averaged, which of two macro F1 formulas is used, which class is positive, where the threshold is, and how tied scores count. Without those choices and the predictions, the number cannot be checked.

## What it does

```
cargo build --release
B=target/release/metric_recompute_verifier
$B check --predictions conformance/cases/underspecified_macro_f1/predictions.csv \
         --claim conformance/cases/underspecified_macro_f1/claim.json --output_format text
$B variants --predictions predictions.csv --metric f1
$B self_test
```

A claim is one flat JSON object:

```json
{"metric": "f1", "value": 0.678, "averaging": "macro", "formula": "score_of_class_means"}
```

Predictions are CSV, JSON or Parquet (Snappy, gzip, Zstandard or no compression; Brotli and LZ4 are refused) with a `label` column and a `prediction` column, a `score` column, or `score_<class>` columns.

| Verdict | Meaning | Exit |
|---|---|---|
| `verified` | every choice that matters is named and the number is reproduced | 0 |
| `matches_other_variant` | only a variant that disagrees with the claim gives the number | 1 |
| `no_variant_matches` | no known variant gives the number (this does not say the number is wrong) | 1 |
| `underspecified` | a choice that changes the answer is missing, and is named | 1 |
| `data_hash_mismatch` | the claim names different predictions | 1 |

Naming `positive_class` names binary averaging, so `averaging` is not asked for again.

Other exit codes: 2 configuration or schema error, 3 unreadable input or location, 4 internal error.

Metrics: accuracy, precision, recall, f1, roc_auc, pr_auc. The claim fields and variants are listed in [the Specification](docs/2_Specification_v4.txt), and the JSON schemas are in `schemas/`.

## Cloud storage (optional)

The default build is local only. `cargo build --release --features cloud_storage` adds `gs://`, `s3://` and `abfss://` locations through the open source `object_store` crate.

| Platform | Tested against | Read | Write | Real cloud |
|---|---|---|---|---|
| Local files | Linux | yes | yes | not needed |
| Amazon S3 | moto emulator | yes | yes | untested |
| Azure Blob | Azurite emulator, blob endpoint only | yes | yes | untested |
| Google Cloud Storage | fake-gcs-server emulator | yes | untested | untested |

No cloud platform is claimed as supported, because no real cloud was used.

## Tests

`cargo test` runs 43 tests. `cargo test --all-features` runs 49, of which 3 emulator tests only print a skip note unless `EMULATOR_TESTS=1`. All passed, and `cargo clippy --all-targets --all-features` reported no warnings. Expected values were worked by hand and the tests do not compare them with another metrics library. In a separate hand trial on real local files, scikit-learn's value was among the tool's variants in every case tried.

## Not built

Regression, ranking and multilabel metrics, sample weights, a threshold search, a web service and client libraries. macOS and Windows are untested. See [Completion](docs/6_Completion_v4.txt).

## Documents

[Definition](docs/1_Definition_v1.txt) · [Specification](docs/2_Specification_v4.txt) · [Pseudocode](docs/3_Pseudocode_v3.txt) · [Architecture](docs/4_Architecture_v1.txt) · [Refinement](docs/5_Refinement_v4.txt) · [Completion](docs/6_Completion_v4.txt) · [Demonstration](docs/7_Demonstration_v2.txt) · [Paper](paper/metric_recompute_verifier_paper_v3.txt)

Related work: mlscorecheck, AllMetrics, heri-stat and falsify each do a neighbouring job. The exact gap is recorded in [the Definition](docs/1_Definition_v1.txt).

## License

Apache-2.0. See [LICENSE](LICENSE). Rules of the family: [CONSTITUTION.md](CONSTITUTION.md).
