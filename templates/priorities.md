# 🧪 Implementation queue

Workloads are ranked within five phases. Acquisition, preparation and model results are separate milestones. A provider recipe can require an account or a specialist SDK.

| Rank | Phase | Dataset | Suggested baseline | Acquisition | Local reference |
|---:|---|---|---|---|---|
{% for d in datasets -%}
| {{ d.download.rank }} | {{ d.phase }} | [{{ d.name }}](docs/datasets/{{ d.id }}/) | {{ d.download.baseline }} | {% if d.native %}Rust{% else %}{{ d.download.access }}{% endif %} | {% if d.id in scores %}{{ scores[d.id].models|length }} Rust baselines{% if d.result %} · {{ d.result.model }} (Python){% endif %}{% elif d.result %}{{ d.result.model }}{% elif d.id == 'ames' %}Fixture only{% else %}Pending{% endif %} |
{% endfor %}
## Synthetic specifications

These {{ synthetic|length }} planned experiments are distinct from the provider catalogue. Match random streams (PCG64, seeds 42, 43, 44), start with the smallest case, and budget for copies and outputs before scaling.

| ID | Test | Levels | Generation | Validation |
|---|---|---|---|---|
{% for s in synthetic -%}
| {{ s.id }} | {{ s.family }} | {{ s.levels }} | {{ s.generator }} | {{ s.validation }} |
{% endfor %}
