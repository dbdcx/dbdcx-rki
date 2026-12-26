# rki

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The data that the Robert Koch Institute publishes
about infections in Germany: viruses in wastewater, reported cases, consultations, emergency departments and intensive
care.

| Function | |
| --- | --- |
| [`rki_wastewater`](#rki_wastewater) | Viral load in the wastewater of treatment plants |
| [`rki_wastewater_germany`](#rki_wastewater_germany) | Viral load in wastewater, weekly for all of Germany |
| [`rki_influenza`](#rki_influenza) | Laboratory-confirmed influenza cases by week, state and age |
| [`rki_covid19`](#rki_covid19) | COVID-19 cases by week, state and age |
| [`rki_rsv`](#rki_rsv) | RSV cases by week, state and age |
| [`rki_respiratory_consultations`](#rki_respiratory_consultations) | Doctor visits for acute respiratory illness by week, state and age |
| [`rki_severe_respiratory_admissions`](#rki_severe_respiratory_admissions) | Hospital admissions for severe acute respiratory illness by week and age |
| [`rki_grippeweb`](#rki_grippeweb) | Respiratory illness that people report themselves in GrippeWeb |
| [`rki_emergency_departments`](#rki_emergency_departments) | Share of syndromes among the patients of emergency departments by day |
| [`rki_intensive_care`](#rki_intensive_care) | Intensive care beds by day |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://raw.githubusercontent.com`. The source allows requests from
other origins (CORS), so browsers can read it, and needs no key.

## Functions

### rki_wastewater

`rki_wastewater()`: Viral load in the wastewater of treatment plants.

```sql
SELECT * FROM rki_wastewater() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `site` | varchar | Place of the treatment plant. |
| `state` | varchar | Abbreviation of the state, e.g. NW. |
| `date` | date | Day on which the 24 hours of the sample began. |
| `virus` | varchar | The virus, e.g. SARS-CoV-2 or Influenza A. |
| `viral_load` | double | Gene copies per liter. |
| `viral_load_normalized` | double | Gene copies per liter, normalized by the flow. |
| `smoothed` | double | Value of the smoothed curve. |
| `smoothed_upper` | double | Upper bound of the 95% confidence interval of the curve. |
| `smoothed_lower` | double | Lower bound of the 95% confidence interval of the curve. |
| `population` | bigint | People connected to the plant. |
| `laboratory_changed` | varchar | Whether the laboratory or its methods changed, `ja` or `nein`. |
| `below_limit` | varchar | Whether at least half of the measured genes are below the limit of quantification, `ja` or `nein`. |

### rki_wastewater_germany

`rki_wastewater_germany()`: Viral load in wastewater, weekly for all of Germany.

```sql
SELECT * FROM rki_wastewater_germany() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `date` | date | The Wednesday that ends the week. |
| `virus` | varchar | The virus, e.g. SARS-CoV-2 or Influenza A. |
| `sites` | bigint | Treatment plants with data. |
| `population_share` | double | Share of the population connected to them, 0 to 1. |
| `viral_load` | double | Gene copies per liter, weighted by the population. |
| `viral_load_normalized` | double | The same, normalized by the flow. |
| `smoothed` | double | Value of the smoothed curve. |
| `smoothed_upper` | double | Upper bound of the 95% confidence interval of the curve. |
| `smoothed_lower` | double | Lower bound of the 95% confidence interval of the curve. |

### rki_influenza

`rki_influenza()`: Laboratory-confirmed influenza cases by week, state and age.

```sql
SELECT * FROM rki_influenza() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `week` | varchar | Week of the report, ISO 8601, e.g. 2026-W51. |
| `region` | varchar | Germany (Deutschland) or a state. |
| `region_id` | varchar | Official number of the state, 00 for Germany. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `cases` | bigint | Reported cases. |
| `incidence` | double | Cases per 100,000 people. |

### rki_covid19

`rki_covid19()`: COVID-19 cases by week, state and age.

```sql
SELECT * FROM rki_covid19() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `week` | varchar | Week of the report, ISO 8601, e.g. 2026-W51. |
| `region` | varchar | Germany (Deutschland) or a state. |
| `region_id` | varchar | Official number of the state, 00 for Germany. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `cases` | bigint | Reported cases. |
| `incidence` | double | Cases per 100,000 people. |

### rki_rsv

`rki_rsv()`: RSV cases by week, state and age.

```sql
SELECT * FROM rki_rsv() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `week` | varchar | Week of the report, ISO 8601, e.g. 2026-W51. |
| `region` | varchar | Germany (Deutschland) or a state. |
| `region_id` | varchar | Official number of the state, 00 for Germany. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `cases` | bigint | Reported cases. |
| `incidence` | double | Cases per 100,000 people. |

### rki_respiratory_consultations

`rki_respiratory_consultations()`: Doctor visits for acute respiratory illness by week, state and age.

```sql
SELECT * FROM rki_respiratory_consultations() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `season` | varchar | Season, e.g. 2026/27. |
| `week` | varchar | Week, ISO 8601, e.g. 2026-W51. |
| `region` | varchar | Germany (Bundesweit) or a state. |
| `region_id` | varchar | Number of the state, 0 for Germany. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `incidence` | double | Visits per 100,000 people. |

### rki_severe_respiratory_admissions

`rki_severe_respiratory_admissions()`: Hospital admissions for severe acute respiratory illness by week and age.

```sql
SELECT * FROM rki_severe_respiratory_admissions() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `season` | varchar | Season, e.g. 2026/27. |
| `week` | varchar | Week, ISO 8601, e.g. 2026-W51. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `diagnosis` | varchar | The illness, `Gesamt` for all. |
| `incidence` | double | Admissions per 100,000 people. |

### rki_grippeweb

`rki_grippeweb()`: Respiratory illness that people report themselves in GrippeWeb.

```sql
SELECT * FROM rki_grippeweb() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `season` | varchar | Season, e.g. 2026/27. |
| `week` | varchar | Week, ISO 8601, e.g. 2026-W51. |
| `region` | varchar | Germany (Bundesweit) or a part of it. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `illness` | varchar | ARE, acute respiratory illness, or ILI, influenza-like illness. |
| `reports` | bigint | People who reported. |
| `incidence` | double | Ill people per 100,000. |

### rki_emergency_departments

`rki_emergency_departments()`: Share of syndromes among the patients of emergency departments by day.

```sql
SELECT * FROM rki_emergency_departments() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `date` | date | Day. |
| `department_type` | varchar | Type of the departments: `all`, `central` or `pediatric`. |
| `age_group` | varchar | Ages in years, 00+ for all. |
| `syndrome` | varchar | The syndrome: ARI, SARI, ILI, COVID, RSV, GI or HEAT. |
| `share` | double | Patients with the syndrome, percent. |
| `share_7_days` | double | Moving average over 7 days, percent. |
| `expected` | double | Expected share, percent. |
| `expected_lower` | double | Lower bound of the 80% prediction interval. |
| `expected_upper` | double | Upper bound of the 80% prediction interval. |
| `departments` | bigint | Departments with data. |

### rki_intensive_care

`rki_intensive_care(level => …)`: Intensive care beds by day.

```sql
SELECT * FROM rki_intensive_care('germany') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `level` | varchar | state | `state` for rows per state, of adults only, or `germany`, which also has children |

| Column | Type | |
| --- | --- | --- |
| `date` | date | Day. |
| `region_id` | varchar | Official number of the state, 00 for Germany. |
| `region` | varchar | The state or Germany (Deutschland). |
| `care_group` | varchar | Adults (Erwachsene) or children (Kinder), who are only in the rows for Germany. |
| `care_subgroup` | varchar | `ERWACHSENE`, or for children `NICU` (newborns) or `PICU`. |
| `units` | bigint | Units that reported. |
| `beds_occupied` | bigint | Beds that are occupied or planned for the day. |
| `beds_free` | bigint | Free beds that can be operated. |
| `beds_reserve` | bigint | Beds that could be set up within 7 days. |
| `ventilation_free` | bigint | Free places with invasive ventilation. |
| `operating_normally` | bigint | Units in regular operation. |
| `operating_partly_restricted` | bigint | Units in partly restricted operation. |
| `operating_restricted` | bigint | Units in restricted operation. |
| `operating_unknown` | bigint | Units that did not say. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request reads the whole file, which is parsed while it arrives. A `LIMIT` ends the download early. `NA` is NULL.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:rki` builds `bazel-bin/rki.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The data:

| Source | License | Attribution |
| --- | --- | --- |
| [RKI on GitHub](https://github.com/robert-koch-institut) | CC BY 4.0 | Robert Koch-Institut (RKI) |
