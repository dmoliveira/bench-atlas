{{ d.research.overview }}

**Steward & edition:** {{ d.research.steward }} · [Original source]({{ d.source }})

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | {{ d.domain }} · {{ d.task }} |
| Scale | {{ d.size }} |
| Structure | {{ d.download.shape }} |
| Split | {{ d.download.split }} |
| Primary metric | {{ d.metric }} · {% if '↑' in d.metric %}higher is better{% else %}lower is better{% endif %} |
{% if d.download.missing is defined -%}
| Missing cells | {{ d.download.missing }} |
| Repeated rows | {{ d.download.duplicates }} |
{% endif -%}
| Source evidence | {{ d.download.evidence }} |

{{ d.download.stat }}
{% if d.download.missing is defined %}
Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.
{% endif %}
## 🔬 How to evaluate

{{ d.protocol }}

{{ d.research.design }}
{% if d.result %}
### Reference results

| Run | Model | Training | Test | {{ d.result.metric }} |
|---|---|---:|---:|---:|
| Linux x86_64 | {{ d.result.model }} | {{ d.result.train }} | {{ d.result.test }} | {{ d.result.score|score }} |
{% if mac -%}
| macOS arm64 | {{ mac.model }} | {{ mac.train }} | {{ mac.test }} | {{ mac.score|score }} |
{% endif %}
{% if d.result.model == 'Extra Trees' -%}
scikit-learn {{ d.result.sklearn }} · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. {% if d.id in ['cancer', 'cover', 'bank'] %}Stratified 80/20 holdout with seed 42.{% elif d.id in ['housing','concrete'] %}Random 80/20 holdout with seed 42.{% elif d.id == 'fashion' %}Official partitions; each pixel is a predictor.{% else %}Chronological holdout, first 80% for training subject to the ordering constraints above.{% endif %}
{%- else -%}
Deterministic item means with a global fallback on the official u1 partition.
{%- endif %}

These are single reference runs. See the [comparison protocol and reproduction limits]({{ repo }}/blob/main/BENCHMARKS.md) before comparing results across environments.
{% else %}
No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.
{% endif %}
**Suggested comparison:** {{ d.download.baseline }}. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation
{% if d.native %}
{% set size = d.native.files|total_bytes %}
[{{ d.native.provider }} · terms and attribution]({{ d.native.terms }}) · {{ size|bytes }} before extraction. Revision: `{{ d.native.revision }}`.

From the repository root with Rust and Make:

```sh
make plan ID={{ d.id }}
make download ID={{ d.id }}{% if size > 134217728 %} MAX_MIB={{ (size + 1048575) // 1048576 }}{% endif %}
make verify ID={{ d.id }}
```

Cache directory: `data/raw/{{ d.id }}/{{ d.native.revision }}/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

{% for name, file in d.native.files|items -%}
- [{{ name }}]({{ file.url }}) · {{ file.bytes }} bytes · SHA-256 `{{ file.sha256 }}`
{% endfor %}
{% if d.result -%}
For the optional Python reference{% if d.id == 'cancer' %} (uses scikit-learn's bundled copy){% endif %}:

```sh
make setup-reference
make reference ID={{ d.id }}
make compare GROUP={{ d.id }}
```

The labelled CSV splits and score are written to `out/{{ d.id }}/`.
{% endif %}
{% else %}
**{{ d.download.access }}** · {{ d.download.transfer }}. Review the [provider's access conditions]({{ d.source }}) before following this recipe. {% if d.download.access == 'Kaggle competition' %}Use your Kaggle account and check the file list before downloading. Keep labels and competition archives local.{% endif %}

```{% if d.id not in ['mslr','mvtec','coco'] %}sh{% else %}text{% endif %}
{{ d.download.command }}
```
{% endif %}
## 📚 Sources and related work

- [{{ d.research.reading }}]({{ d.research.url }})
{% if d.download.reference not in [d.source, d.research.url] -%}
- [Statistics and edition reference · {{ d.download.reference|host }}]({{ d.download.reference }})
{% endif -%}
{% for url in d.download.links if url not in [d.source, d.research.url, d.download.reference] -%}
- [Related resource · {{ url|host }}]({{ url }})
{% endfor -%}
- [SDK, access notes and troubleshooting]({{ repo }}/blob/main/START_HERE.md)
