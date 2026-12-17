# 🗺️ Machine learning dataset field guide

[Browse and search ↗]({{ base }}) · [Illustrated field map]({{ base }}field-map.svg) · [Download recipes](DOWNLOADS.md) · [Evaluation rules](BENCHMARKS.md) · [JSON catalogue](docs/manifest.json)

Choose a report for the source, steward, splits, task design, statistics and related work. ↑ means higher is better; ↓ means lower is better.

| Report | Domain | Task | Scale | Metric | Access |
|---|---|---|---|---|---|
{% for d in datasets -%}
| <img src="docs/datasets/{{ d.id }}/thumb.webp" alt="" width="38" align="middle"> [{{ d.name }}](docs/datasets/{{ d.id }}/) | {{ d.domain }} | {{ d.task }} | {{ d.size }} | {{ d.metric }} | {% if d.native %}Rust · {{ d.native.files|total_bytes|bytes }}{% else %}{{ d.download.access }}{% endif %} |
{% endfor %}
