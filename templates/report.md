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
{% if d.id in ['news','imdb'] -%}
Repeated rows count additional copies of an identical **text and target** pair in the labelled splits. {% if d.id == 'news' %}A cleaned post with no text is an observed empty string. It stays in the evaluation.{% else %}The 50,000 unlabelled reviews are excluded from this count and all model fitting.{% endif %}
{% else -%}
Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.
{% endif -%}
{% endif %}
{% if inventory -%}
### Measured source inventory

{% set parts = inventory.partitions -%}
{% set inputs = inventory.content -%}
| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
{% for name in ['train','test','unlabelled','all'] if name in parts -%}
| {{ name|capitalize }} | {{ parts[name].records|integer }} | {{ parts[name].distinct_inputs|integer }} | {{ parts[name].payload_bytes|integer }} |
{% endfor %}
We compared SHA-256 digests of {% if d.id in ['imdb','news'] %}the original text bytes before cleaning{% else %}the original pixel values{% endif %}, excluding labels. {% if inputs.extra_copies == 0 %}All {{ inputs.distinct_inputs|integer }} inputs are distinct.{% else %}Across all partitions, {{ inputs.extra_copies|integer }} records repeat an input. {% if inputs.inputs_with_conflicting_labels == 0 %}No identical inputs have conflicting labels.{% else %}{{ inputs.inputs_with_conflicting_labels|integer }} inputs have conflicting labels.{% endif %}{% endif %} [Audit method]({{ repo }}/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

{% if d.id == 'imdb' -%}
**Two kinds of overlap.** {{ inputs.overlap.test_records_matching_train }} of the 25,000 test texts also occur in labelled training, and {{ inputs.overlap.test_records_matching_unlabelled }} occur in the unlabelled pool. No test text matches both. The release README describes disjoint movies, but the supplied URL lists share one film ID: {{ inventory.measurements.train_reviews_of_shared_films }} training and {{ inventory.measurements.test_reviews_of_shared_films }} test reviews. A common film need not imply a common review.

{% elif d.id == 'news' -%}
{% set clean = inventory.after_cleaning -%}
{% set matched = clean.content.overlap.test_records_matching_train -%}
**What changes after cleaning?** Removing headers, footers and quotations leaves {{ clean.blank_train }} training posts and {{ clean.blank_test }} test posts blank. Of the {{ matched }} test posts that now match training, {{ matched - clean.nonblank_test_records_matching_train }} are blank and {{ clean.nonblank_test_records_matching_train }} contain text. Across both splits, {{ clean.content.inputs_with_conflicting_labels }} distinct cleaned inputs have more than one topic label. A blank post provides no textual evidence of its topic.

The Rust cleaner matched the [{{ d.download.cleaning_reference.library }} implementation]({{ d.download.cleaning_reference.url }}) on all 18,846 documents. See the [matched comparison]({{ repo }}/blob/main/BENCHMARKS.md#newsgroups-cleaning) for the digest method and scoring rule.

{% elif d.id == 'cifar' -%}
**Near-duplicates need a different check.** [Barz and Denzler](https://arxiv.org/abs/1902.00423) used feature similarity and visual review to find 286 duplicate test images in training and 39 within test (3.25% combined). Small crops and colour changes can escape exact pixel matching.

{% endif -%}
{% if 'all' in parts -%}
| Label | Images |
|---|---:|
{% for label,n in parts.all.counts|items -%}
| {{ label }} | {{ n|integer }} |
{% endfor %}
{% elif not profile -%}
| Class | Training | Test |
|---|---:|---:|
{% for label,n in parts.train.counts|items -%}
| {{ label }} | {{ n|integer }} | {{ parts.test.counts[label]|integer }} |
{% endfor %}
{% endif -%}
{% endif -%}
{% if profile -%}
{% if profile.class_names is defined -%}
**Prepared splits:** {{ profile.split }}. The splits share no source row IDs. {% if d.id == 'news' %}Of the {{ matched }} test posts matching a cleaned training input, {{ profile.test_rows_matching_training }} also match its topic label.{% else %}All {{ profile.test_rows_matching_training }} test reviews matching training text also match its label.{% endif %} [Split fingerprints](stats.json).

{% else -%}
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
{% endif -%}
## 🔬 How to evaluate

{{ d.protocol }}

{{ d.research.design }}
{% if d.id == 'imdb' %}
**Published comparisons:** [Maas et al., Table 2]({{ d.research.url }}) report 87.80% accuracy with binary bag-of-words features and 88.89% with their full model, additional unlabelled reviews and bag-of-words features. [Wang and Manning, Table 3](https://aclanthology.org/P12-2018/) report 91.22% with NB-SVM and bigrams. Match the feature and supervision choices before comparing scores.
{% elif d.id == 'news' %}
**Historical context:** [Lang’s NewsWeeder paper (1995)](https://doi.org/10.1016/B978-1-55860-377-6.50048-7) studied filtering netnews for a reader. Predicting the discussion group of a post is a separate task.
{% elif d.id == 'cifar' %}
**Published comparisons:** the [Toronto baseline]({{ d.source }}) reports 18% test error without augmentation and 11% with it. [He et al., §4.2 and Table 6](https://arxiv.org/abs/1512.03385) report 6.61% mean test error (standard deviation 0.16 percentage points) for five ResNet-110 runs with random crops and flips. That corresponds to 93.39% mean accuracy. Their best run reached 6.43% error.
{% endif -%}
{% if scores %}
### Rust baseline results

{% if d.id == 'digits' -%}
{% set paired = scores.paired -%}
**Does the choice of starting centres matter?** We standardised the 64 pixel columns across all {{ scores.rows|integer }} images. For each method and seed, we kept the fit with the lowest inertia (sum of squared distances to the nearest centre) out of {{ scores.restarts }} restarts. Only then did we compare clusters with digit labels using adjusted Rand index (ARI). This measures agreement on the images being clustered, not prediction on new writers.

| Initialisation | Seed 0 ARI | Mean ARI ↑ | SD across seeds | Mean inertia ↓ |
|---|---:|---:|---:|---:|
{% for m in scores.models -%}
{% set first = m.runs[0] -%}
| {{ m.model }} | {{ first.restarts[first.winner - 1].ari|score }} | {{ m.score|score }} | {{ m.population_sd|score }} | {{ m.mean_inertia|decimal }} |
{% endfor %}
Random initialisation won at seed 0. Across {{ scores.seeds }} paired seeds, k-means++ scored higher on {{ paired.plus_plus_higher_ari }} and random on {{ paired.random_higher_ari }}. The mean ARI difference (k-means++ minus random) was {{ paired.mean_ari_difference|score }}, with a population SD of {{ paired.population_sd|score }}. This small average advantage varied substantially by seed.

![Paired ARI scores for seeds 0–29. Random leads at seed zero; k-means++ leads on 17 seeds.](ari.svg)

**Does lower inertia mean better digit agreement?** The methods ranked in opposite orders on {{ paired.opposite_rankings }} of {{ scores.seeds }} seeds. Even within a method, allowing four starts instead of taking the first sometimes reduced ARI.

| Initialisation | First fit mean ARI | Selected mean ARI | Higher / lower / equal vs first |
|---|---:|---:|---:|
{% for m in scores.models -%}
| {{ m.model }} | {{ m.first_mean_ari|score }} | {{ m.score|score }} | {{ m.improved_over_first }} / {{ m.worse_than_first }} / {{ scores.seeds - m.improved_over_first - m.worse_than_first }} |
{% endfor %}
All {{ scores.seeds * scores.restarts * 2 }} partitions matched an independent scikit-learn 1.8.0 run after renumbering clusters by first appearance. [Verification hashes](../../digits-crosscheck.json) · [Per-restart scores](stats.json) · [Open the chart](ari.svg).
{% elif d.id in ['news','imdb'] -%}
{% set linear = scores.models[-1] -%}
{% set news = d.id == 'news' -%}
We scored all {{ scores.test_rows|integer }} test {% if news %}posts across 20 topics{% else %}reviews{% endif %}. The last column rescores the same predictions on {{ linear.sensitivity.rows|integer }} {% if news %}posts that are nonblank after cleaning{% else %}reviews without an exact text match in labelled training{% endif %}.

| Model | Correct | {{ scores.metric }} ↑ | {% if news %}Nonblank macro-F1{% else %}Unmatched accuracy{% endif %} ↑ |
|---|---:|---:|---:|
{% for m in scores.models -%}
| {{ m.model }} | {{ m.correct|integer }} | {{ m.score|score }} | {% if news %}{{ m.sensitivity.macro_f1|score }}{% else %}{{ m.sensitivity.accuracy|score }}{% endif %} |
{% endfor %}
{% if news -%}
{% set raw = linear.unfiltered -%}
**What did cleaning change?** With headers, signatures and quotes retained, the same linear SVM procedure scored {{ raw.macro_f1|score }} macro-F1. We refitted the vocabulary and classifier on the same training posts. The unfiltered model alone got {{ raw.correct_only_unfiltered|integer }} posts right, while the cleaned model alone got {{ raw.correct_only_cleaned }} right. Metadata and quoted replies can identify a topic.

**Do blank posts explain the gap?** On the same {{ linear.sensitivity.rows|integer }} nonblank posts, the unfiltered model still scored {{ raw.sensitivity.macro_f1|score }} versus {{ linear.sensitivity.macro_f1|score }} after cleaning. Of {{ linear.vocabulary.zero_test }} test posts with no terms in the cleaned {{ linear.vocabulary.terms|integer }}-term vocabulary, {{ inventory.after_cleaning.blank_test }} were blank. The other {{ linear.vocabulary.zero_test - inventory.after_cleaning.blank_test }} stay in the nonblank comparison.
{% else -%}
**How much did exact matches matter?** Logistic regression got {{ linear.correct - linear.sensitivity.correct }} of {{ inventory.content.overlap.test_records_matching_train }} matching reviews right. Removing these reviews from scoring reduced accuracy by {{ ((linear.accuracy - linear.sensitivity.accuracy) * 100)|score }} percentage points. We kept the model and its {{ linear.vocabulary.terms|integer }}-term training vocabulary fixed. Retraining on deduplicated data would answer a different question.
{% endif %}
**{{ linear.model }} by class** · labels are assigned alphabetically from training directories, starting at 1.

| ID | Class | Train | Test | Precision | Recall | F1 |
|---:|---|---:|---:|---:|---:|---:|
{% for c in linear.classes -%}
{% set key = c.label|string -%}
| {{ c.label }} | {{ profile.class_names[key] }} | {{ profile.train.target.counts[key]|integer }} | {{ c.support|integer }} | {{ c.precision|decimal }} | {{ c.recall|decimal }} | {{ c.f1|decimal }} |
{% endfor %}
We independently checked the ordered predictions, retained test IDs and both confusion matrices for each model against a scikit-learn 1.8.0 run. [Verification hashes](../../text-crosscheck.json) · [Fitting and scoring rules]({{ repo }}/blob/main/BENCHMARKS.md#text-classification).
{% elif d.id == 'har' -%}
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
{% if d.id == 'digits' -%}
Run `make reproduce ID=digits` to check all seeds, restarts, scores and assignment hashes against this {{ scores.platform }} run. [Clustering protocol]({{ repo }}/blob/main/BENCHMARKS.md#digits-clustering).
{% else -%}
Run `make reproduce ID={{ d.id }}` to check the split hashes and scores against this {{ scores.platform }} run. [Methods and limits]({{ repo }}/blob/main/BENCHMARKS.md#rust-baselines) · [Full diagnostics](stats.json).
{% endif -%}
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
{% if d.id == 'news' -%}
**Next comparison:** Strip headers, footers and quotations one at a time. Use the same posts and classifier settings to isolate the effect of each rule.
{% elif d.id == 'imdb' -%}
**Next comparison:** Add bigrams to the training vocabulary. Keep the labelled split and classifier fixed to isolate the effect of the features.
{% elif d.id == 'digits' -%}
**Next comparison:** Repeat the same seeds and restart budget on unscaled intensities to isolate the effect of standardisation.
{% else -%}
**Suggested comparison:** {{ d.download.baseline }}. Select hyperparameters without using the final evaluation labels.
{% endif %}
## 📦 Access and preparation
{% if d.native %}
{% set size = d.native.files|total_bytes %}
[{{ d.native.provider }} · terms and attribution]({{ d.native.terms }}) · {{ size|bytes }} before extraction. Revision: `{{ d.native.revision }}`.{% if d.download.status == 'registry pin' %}

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.{% endif %}{% if d.native.sample is defined %}

### Small download · {{ d.native.sample.bytes|bytes }}

{{ d.native.sample.description }}

```sh
make sample ID={{ d.id }}
make verify-sample ID={{ d.id }}
```

Sample directory: `data/samples/{{ d.id }}/{{ d.native.revision }}/{{ d.native.sample.name }}/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works]({{ repo }}/blob/main/START_HERE.md#small-downloads).

### Full edition · {{ size|bytes }}{% endif %}

From the repository root with Rust and Make:

```sh
make plan ID={{ d.id }}
{{ d.download.command|first_line }}
make verify ID={{ d.id }}
{% if inventory -%}
make inventory ID={{ d.id }}
{% endif -%}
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
{% if d.native.verification is defined -%}
**Integrity check:** {{ d.native.verification.note }} [Verification source]({{ d.native.verification.url }}).

{% endif -%}
{% if profile -%}
The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/{{ d.id }}/{{ d.native.revision }}/`. `make profile ID={{ d.id }}` computes statistics without exporting data.

{% if profile.class_names is defined -%}
Use a CSV reader that preserves multiline UTF-8 fields. The columns are `text,target`, with the target dictionary in `labels.json`. {% if d.id == 'news' %}Only cleaned text is exported. Preserve empty strings instead of interpreting them as missing values.{% else %}The text preserves the provider's original markup. Filenames, ratings and film URLs are excluded.{% endif %}

{% endif -%}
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
{% elif d.download.competition is defined %}
**Kaggle competition.** Review the [competition rules](https://www.kaggle.com/competitions/{{ d.download.competition }}/rules) in your own account. Configure `KAGGLE_API_TOKEN` [locally]({{ repo }}/blob/main/START_HERE.md#kaggle-competitions). Check access to the archive before downloading. If the probe reports a larger size, append the displayed `MAX_MIB` setting to the download command.

```sh
{{ d.download.command }}
```

The Rust downloader keeps the original ZIP in `data/raw/{{ d.id }}/kaggle/`. To import a ZIP you already obtained from Kaggle, put it in `data/{{ d.id }}/{{ d.download.competition }}.zip` before running `make download ID={{ d.id }}`. The first local receipt records its SHA-256. The verification step rechecks those bytes offline. A successful transfer does not establish a benchmark score or redistribution rights.
{% if d.id == 'ames' %}
For the optional Python reference, `make ames-train` checks the labelled and blind feature columns, row counts, IDs and positive prices. It saves only the original labelled `train.csv` in `data/ames/`. Run `make reference ID=ames` after [setting up the reference environment]({{ repo }}/blob/main/START_HERE.md#6-compare-with-the-python-reference).
{% endif -%}
{% else %}
**{{ d.download.access }}** · {{ d.download.transfer }}. Review the [Microsoft agreement and file list]({{ d.source }}). Once authorised, set `MSLR_WEB10K_URL` locally to a direct OneDrive download link or save the original ZIP to `data/mslr/MSLR-WEB10K.zip`.

```sh
{{ d.download.command }}
```

The downloader checks Microsoft's MD5 `97c5d4e7c171e475c91d7031e4fd8e79`, validates the archive members and records a local SHA-256 in `data/raw/mslr/web10k/`.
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
