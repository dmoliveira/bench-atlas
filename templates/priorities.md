# 🧪 Implementation queue

Workloads are ranked within five phases. Run `make access` to check your cache and account requirements in the same order. A full check covers every byte of the selected edition. A registry pin has a published checksum and a live endpoint check. See [download instructions and transfer limits](DOWNLOADS.md).

| Rank | Phase | Dataset | Suggested baseline | Acquisition | Local reference |
|---:|---|---|---|---|---|
{% for d in datasets -%}
| {{ d.download.rank }} | {{ d.phase }} | [{{ d.name }}](docs/datasets/{{ d.id }}/) | {{ d.download.baseline }} | {% if d.native %}{% if d.download.status == 'registry pin' %}Registry pin{% else %}Full check{% endif %}{% else %}{{ d.download.access }}{% endif %} | {% if d.id in scores %}{{ scores[d.id].models|length }} Rust baselines{% if d.result %} · {{ d.result.model }} (Python){% endif %}{% elif d.result %}{{ d.result.model }}{% elif d.id == 'ames' %}Fixture only{% else %}Pending{% endif %} |
{% endfor %}
## Synthetic specifications

These {{ synthetic|length }} planned experiments are distinct from the provider catalogue. Match random streams (PCG64, seeds 42, 43, 44), start with the smallest case, and budget for copies and outputs before scaling.

| ID | Test | Levels | Generation | Validation |
|---|---|---|---|---|
{% for s in synthetic -%}
| {{ s.id }} | {{ s.family }} | {{ s.levels }} | {{ s.generator }} | {{ s.validation }} |
{% endfor %}
