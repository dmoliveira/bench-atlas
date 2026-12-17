# 🗺️ Machine learning dataset field guide

[Browse and search ↗]({{ base }}) · [Download recipes](DOWNLOADS.md) · [Evaluation rules](BENCHMARKS.md) · [JSON catalogue](docs/manifest.json)

Choose a report for the source, steward, splits, task design, statistics and related work. ↑ means higher is better; ↓ means lower is better.

| Report | Domain | Task | Scale | Metric | Access |
|---|---|---|---|---|---|
{% for d in datasets -%}
| [{{ d.name }}](docs/datasets/{{ d.id }}/) | {{ d.domain }} | {{ d.task }} | {{ d.size }} | {{ d.metric }} | {% if d.native %}Rust · {{ d.native.files|total_bytes|bytes }}{% else %}{{ d.download.access }}{% endif %} |
{% endfor %}
