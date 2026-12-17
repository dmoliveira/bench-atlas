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
{% if profile -%}
### Measured train and test partitions

**{{ profile.split }}{% if profile.seed %} · seed {{ profile.seed }}{% endif %}.** Response: {{ profile.target_unit }}.

| Statistic | Training | Test |
|---|---:|---:|
| Observations | {{ profile.train.target.rows }} | {{ profile.test.target.rows }} |
{% if profile.train.window -%}
| Time window | {{ profile.train.window }} | {{ profile.test.window }} |
{% endif -%}
{% if profile.groups is defined -%}
| Participants | {{ profile.groups.train }} | {{ profile.groups.test }} |
{% endif -%}
{% if d.id in ['cancer','bank','fraud'] -%}
| Positive cases | {{ profile.train.target.counts['1'] }} | {{ profile.test.target.counts['1'] }} |
| Positive rate | {{ profile.train.target.mean|percent }} | {{ profile.test.target.mean|percent }} |
{% elif d.id in ['cover','fashion','har'] -%}
{% for label,count in profile.train.target.counts|items -%}
| {% if d.download.classes is defined %}{{ label }} · {{ d.download.classes[label] }}{% else %}Class {{ label }}{% endif %} | {{ count }} | {{ profile.test.target.counts[label] }} |
{% endfor -%}
{% else -%}
| Target mean | {{ profile.train.target.mean|decimal }} | {{ profile.test.target.mean|decimal }} |
| Population standard deviation | {{ profile.train.target.standard_deviation|decimal }} | {{ profile.test.target.standard_deviation|decimal }} |
| Target range | {{ profile.train.target.min|decimal }} – {{ profile.train.target.max|decimal }} | {{ profile.test.target.min|decimal }} – {{ profile.test.target.max|decimal }} |
{% endif -%}
| CSV bytes | {{ profile.train.csv_bytes }} | {{ profile.test.csv_bytes }} |

**Split checks:** {{ profile.shared_row_ids }} shared source row IDs · {% if profile.groups is defined %}{{ profile.groups.shared }} shared participants · {% endif %}{{ profile.test_rows_matching_training }} test rows with an identical training row after projection. {% if profile.reference_check is defined %}[Compared {{ profile.reference_check.cells }} ordered cells against the Mac reference]({{ repo }}/blob/main/BENCHMARKS.md#native-split-audit). {% endif %}[Statistics and split fingerprints](stats.json).

{% endif -%}
## 🔬 How to evaluate

{{ d.protocol }}

{{ d.research.design }}
{% if scores %}
### Rust baseline results

{% if d.id == 'har' -%}
We scored all 2,947 windows from nine unseen participants. The primary score pools windows before computing macro-F1. The last column gives each participant equal weight by averaging their six-class macro-F1 scores.

| Model | Macro-F1 ↑ | Accuracy ↑ | Mean per participant ↑ |
|---|---:|---:|---:|
{% for m in scores.models -%}
| {{ m.model }} | {{ m.score|score }} | {{ m.accuracy|score }} | {{ m.participant_macro_f1.mean|score }} |
{% endfor %}
Standardising the source features reduced the nearest-centroid score. Ridge classified 2,834 windows correctly. Its participant-level macro-F1 ranged from {{ scores.models[-1].participant_macro_f1.min|decimal }} to {{ scores.models[-1].participant_macro_f1.max|decimal }}.

#### Ridge errors by activity

Rows are the true activities. Columns 1–6 are the predictions, in the same order. Of 113 errors, 60 were sitting classified as standing and 19 were the reverse.

| Activity | 1 | 2 | 3 | 4 | 5 | 6 | F1 |
|---|---:|---:|---:|---:|---:|---:|---:|
{% set ridge = scores.models[-1] -%}
{% for row in ridge.confusion -%}
| {{ loop.index }} · {{ d.download.classes[loop.index|string] }} | {{ row|join(' | ') }} | {{ ridge.classes[loop.index0].f1|decimal }} |
{% endfor %}
[{{ literature.reported.citation }}]({{ literature.source }}) reports {{ literature.reported.reported_accuracy }} accuracy with a Gaussian-kernel SVM tuned by ten-fold cross-validation. From the authors’ confusion matrix we calculated {{ literature.derived.correct }} correct predictions and a macro-F1 of {{ literature.derived.macro_f1|score }}. The training budgets differ, and aggregate counts cannot identify which windows the two classifiers got wrong together.
{% elif d.id == 'movies' -%}
| Model | RMSE ↓ | MAE ↓ |
|---|---:|---:|
{% for m in scores.models -%}
| {{ m.model }} | {{ m.score|score }} | {{ m.mae|score }} |
{% endfor %}
The training set contains ratings for {{ scores.models[1].training_items }} films. The item-mean model used the training global mean for {{ scores.models[1].unseen_item_ratings }} test ratings of unseen films. It reduced RMSE by 10.42% relative to predicting the same mean for every rating. Its RMSE agrees with both Python reference scores within 3 × 10⁻¹⁵.
{% endif %}
Run `make reproduce ID={{ d.id }}` to check the split hashes and scores against this {{ scores.platform }} run. [Methods and limits]({{ repo }}/blob/main/BENCHMARKS.md#rust-baselines) · [Full diagnostics](stats.json).
{% endif -%}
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
{% elif not scores %}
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
{% if profile -%}
make prepare ID={{ d.id }}
{% endif -%}
{% if scores -%}
make reproduce ID={{ d.id }}
{% endif -%}
```

Cache directory: `data/raw/{{ d.id }}/{{ d.native.revision }}/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

{% for name, file in d.native.files|items -%}
- [{{ name }}]({{ file.url }}) · {{ file.bytes }} bytes · SHA-256 `{{ file.sha256 }}`
{% endfor %}
{% if profile -%}
The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/{{ d.id }}/{{ d.native.revision }}/`. `make profile ID={{ d.id }}` computes statistics without exporting data.

{% if profile.groups is defined -%}
`train.groups` and `test.groups` align one participant ID per window with the CSVs. Use these files for grouping and diagnostics only.

{% endif -%}
{% endif -%}
{% if d.result -%}
For the optional Python reference{% if d.id == 'cancer' %} (uses scikit-learn's bundled copy){% endif %}:

```sh
make setup-reference
make reference ID={{ d.id }}
{% if profile -%}
make parity ID={{ d.id }}
{% endif -%}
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
