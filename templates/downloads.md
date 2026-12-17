# 📦 Dataset downloads, splits and statistics

[Quickstart](START_HERE.md) · [All reports](DATASETS.md) · [Evaluation](BENCHMARKS.md) · [Manifest](docs/manifest.json)

All {{ datasets|length }} entries have Rust acquisition commands. {{ native }} have public SHA-256 pins, {{ competitions }} use Kaggle competition access and one uses a licensed Microsoft download. Run `make plan ID=bike` before `make download ID=bike`, then `make verify ID=bike`. The default cap is 128 MiB per workload. Sizes exclude dependencies, extraction and prepared data. Each report describes the selected edition or subset.

Use `make prepare ID=bike` for local CSVs, schema and ordered split IDs. There are [{{ profiles|length }} native profiles](docs/profiles.json) and [{{ scores|length }} workloads with Rust baselines](docs/rust-results.json).

Run `make inventory ID=imdb` to count classes and detect exact input matches before preprocessing. [{{ inventories|length }} source inventories](docs/source-inventories.json) cover text and vision archives.

## Small downloads

`make plan-sample ID=all` lists the [development samples](START_HERE.md#small-downloads). Use `make sample ID=higgs` and `make verify-sample ID=higgs` for the smallest. Full downloads and samples are verified separately.

| Dataset | Input | Contents |
|---|---:|---|
{% for d in datasets if d.native and d.native.sample is defined -%}
| [{{ d.name }}](docs/datasets/{{ d.id }}/) · `{{ d.id }}` | {{ d.native.sample.bytes|bytes }} | {{ d.native.sample.description }} |
{% endfor %}
## Account and provider access

`make access` lists all 50 entries in rank order. `make check-access GROUP=kaggle` checks the eight competition downloads with a [local token](START_HERE.md#kaggle-competitions). Check the rules for each competition in your account. A token alone does not grant permission. The first download records a local SHA-256 after checking the archive; `make verify ID=ames` checks it offline. Keep the original ZIP, credentials and blind test data private.

`make check-access GROUP=all` probes each endpoint in order. `make download-all` continues past blocked entries and returns a failure if any were missed. For larger archives use the indicated `MAX_MIB` for that ID. `make verify ID=all` requires all 50 editions locally.

For [MSLR-WEB10K](START_HERE.md#microsoft-research), review the Microsoft licence. Use an authorised OneDrive download URL in `MSLR_WEB10K_URL` or place the original ZIP in `data/mslr/MSLR-WEB10K.zip`.

## How to read the evidence

**Measured** means a local file or table was inspected. **Header checked** and **File manifest checked** refer to provider metadata. A registry pin uses an upstream hash and size. {{ verified }} of the {{ native }} pinned editions have also passed full local hash checks. The {{ runs }} original score records are available in [results.json](docs/results.json).
{% for d in datasets %}
## {{ d.download.rank }} · [{{ d.name }}](docs/datasets/{{ d.id }}/) (`{{ d.id }}`)

[Source]({{ d.source }}) · [Statistics](docs/datasets/{{ d.id }}/stats.json) · {{ d.download.evidence }}

- **Access:** {% if d.native %}{{ d.native.provider }} · Rust · {{ d.native.files|total_bytes|bytes }}{% if d.download.status == 'registry pin' %} · registry pin{% endif %}{% else %}{{ d.download.access }} · {{ d.download.transfer }}{% endif %}
- **Structure:** {{ d.download.shape }}
- **Split:** {{ d.download.split }}
- **Summary:** {{ d.download.stat }}
- **Evaluation:** {{ d.metric }} · {{ d.protocol }}{% if d.download.competition is defined %}
- **Account:** [Competition rules](https://www.kaggle.com/competitions/{{ d.download.competition }}/rules) · `KAGGLE_API_TOKEN`{% endif %}{% if d.id == 'ames' %}
- **Optional reference export:** `make ames-train` checks both partitions and saves only the labelled `train.csv` for the [Python reference](START_HERE.md#kaggle-competitions).{% endif %}

```sh
{% if d.native -%}
make plan ID={{ d.id }}
{{ d.download.command|first_line }}
make verify ID={{ d.id }}{% if d.id in inventories %}
make inventory ID={{ d.id }}{% endif %}{% if d.id in profiles %}
make prepare ID={{ d.id }}{% endif %}{% if d.id in scores %}
make reproduce ID={{ d.id }}{% endif %}
{%- else -%}
{{ d.download.command }}
{%- endif %}
```
{% endfor %}
