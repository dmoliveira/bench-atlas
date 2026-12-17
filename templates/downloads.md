# 📦 Dataset downloads, splits and statistics

[Quickstart](START_HERE.md) · [All reports](DATASETS.md) · [Evaluation](BENCHMARKS.md) · [Manifest](docs/manifest.json)

`make help` lists the commands. The {{ native }} **Rust** entries have pinned original files. Run `make plan ID=bike` before `make download ID=bike`, then `make verify ID=bike`. The default cap is 128 MiB per workload. Sizes exclude dependencies, extraction and prepared data. The reports link to the original provider and describe one specific edition.

Use `make prepare ID=bike` for local CSVs, schema and ordered split IDs. There are [{{ profiles|length }} native profiles](docs/profiles.json) and [{{ scores|length }} workloads with Rust baselines](docs/rust-results.json).

Run `make inventory ID=imdb` to count classes and detect exact input matches before preprocessing. [{{ inventories|length }} source inventories](docs/source-inventories.json) cover text and vision archives.

## Account and provider access

`make access` lists all 50 entries in rank order. `make check-access GROUP=kaggle` checks the eight competition downloads with a [local token](START_HERE.md#kaggle-competitions). Check the rules for each competition in your account. A token alone does not grant permission. The first download records a local SHA-256 after checking the archive; `make verify ID=ames` checks it offline. Keep the original ZIP, credentials and blind test data private.

`make download-all` tries each workload in order, continues past blocked entries and returns a failure if any were missed. Review the per-dataset transfer limit before increasing it. `make verify ID=all` checks what you have locally.

## How to read the evidence

**Measured** means a local file or table was inspected. **Header checked** and **File manifest checked** refer to provider metadata. Other figures are reported by the linked sources. A verified download confirms bytes, not a trained model. The {{ runs }} original score records are available in [results.json](docs/results.json).
{% for d in datasets %}
## {{ d.download.rank }} · [{{ d.name }}](docs/datasets/{{ d.id }}/) (`{{ d.id }}`)

[Source]({{ d.source }}) · [Statistics](docs/datasets/{{ d.id }}/stats.json) · {{ d.download.evidence }}

- **Access:** {% if d.native %}{{ d.native.provider }} · Rust · {{ d.native.files|total_bytes|bytes }}{% else %}{{ d.download.access }} · {{ d.download.transfer }}{% endif %}
- **Structure:** {{ d.download.shape }}
- **Split:** {{ d.download.split }}
- **Summary:** {{ d.download.stat }}
- **Evaluation:** {{ d.metric }} · {{ d.protocol }}{% if d.download.competition is defined %}
- **Account:** [Competition rules](https://www.kaggle.com/competitions/{{ d.download.competition }}/rules) · `KAGGLE_API_TOKEN`{% endif %}

```{% if d.id not in ['mslr','mvtec','coco'] or d.native %}sh{% else %}text{% endif %}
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
