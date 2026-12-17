# 📦 Dataset downloads, splits and statistics

[Quickstart](START_HERE.md) · [All reports](DATASETS.md) · [Evaluation](BENCHMARKS.md) · [Manifest](docs/manifest.json)

`make help` lists the commands. The {{ native }} **Rust** entries have pinned original files. Run `make plan ID=bike` before `make download ID=bike`, then `make verify ID=bike`. The default cap is 128 MiB per workload. Sizes exclude dependencies, extraction and prepared data. The reports link to the original provider and describe one specific edition.

Use `make prepare ID=bike` for local CSVs, schema and ordered split IDs. There are [{{ profiles|length }} native profiles](docs/profiles.json) and [{{ scores|length }} workloads with Rust baselines](docs/rust-results.json).

Run `make inventory ID=imdb` to count classes and detect exact input matches before preprocessing. [{{ inventories|length }} source inventories](docs/source-inventories.json) cover text and vision archives.

## Account and provider access

Use the official Kaggle CLI with `kaggle auth login` locally and check each competition's terms. Inspect the file list first. Account access and permission to redistribute are distinct. If verifying a pinned archive manually, keep the outer ZIP. Never publish credentials or private test labels.

## How to read the evidence

**Measured** means a local file or table was inspected. **Header checked** and **File manifest checked** refer to provider metadata. Other figures are reported by the linked sources. A verified download confirms bytes, not a trained model. The {{ runs }} original score records are available in [results.json](docs/results.json).
{% for d in datasets %}
## {{ d.download.rank }} · [{{ d.name }}](docs/datasets/{{ d.id }}/) (`{{ d.id }}`)

[Source]({{ d.source }}) · [Statistics](docs/datasets/{{ d.id }}/stats.json) · {{ d.download.evidence }}

- **Access:** {% if d.native %}{{ d.native.provider }} · Rust · {{ d.native.files|total_bytes|bytes }}{% else %}{{ d.download.access }} · {{ d.download.transfer }}{% endif %}
- **Structure:** {{ d.download.shape }}
- **Split:** {{ d.download.split }}
- **Summary:** {{ d.download.stat }}
- **Evaluation:** {{ d.metric }} · {{ d.protocol }}

```{% if d.id not in ['mslr','mvtec','coco'] %}sh{% else %}text{% endif %}
{% if d.native -%}
make plan ID={{ d.id }}
make download ID={{ d.id }}{% if d.native.files|total_bytes > 134217728 %} MAX_MIB={{ (d.native.files|total_bytes + 1048575) // 1048576 }}{% endif %}
make verify ID={{ d.id }}{% if d.id in inventories %}
make inventory ID={{ d.id }}{% endif %}{% if d.id in profiles %}
make prepare ID={{ d.id }}{% endif %}{% if d.id in scores %}
make reproduce ID={{ d.id }}{% endif %}
{%- else -%}
{{ d.download.command }}
{%- endif %}
```
{% endfor %}
