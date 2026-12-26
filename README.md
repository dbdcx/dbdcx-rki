<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>RKI: Health Surveillance in Germany</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The data that the Robert Koch Institute publishes
about infections in Germany: viruses in wastewater, reported cases, consultations, emergency departments and intensive
care. [More](docs/rki.md).

```sql
SELECT * FROM rki_wastewater() LIMIT 10
```

```sh
bazel build //:rki   # bazel-bin/rki.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
