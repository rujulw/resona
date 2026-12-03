# 0004 python insights learner with exported tree inference

- status: accepted
- date: 2026-12-02

## context
automatic picks (US-INS-01 to US-INS-04) come from a small explainable model trained on the
listener's own history. the learning side follows the ezr family of algorithms by tim menzies
(mit licensed): running stats, distance-based clustering, small regression trees, and active
learning that labels few examples. the reference implementation, `ezr.py`, is python. choosing
the next track has to stay under 50 ms (NFR-03), and memory during playback has to stay under
300 MB (NFR-05).

## decision
training runs in a short-lived python process; inference runs in rust. resona's own
implementation of the ezr algorithms lives in `insights/` as a uv project, with `ezr.py`
vendored under `insights/tests/reference/` as a test oracle. the learner reads a pick table
exported by rust, writes the trained tree to `model.json`, and exits. rust loads that file and
walks the tree for each pick.

## alternatives
- **everything in rust.** one language and no sidecar, but the learner could no longer be diff
  tested against the reference on the same csv, and experiments (new features, new splits)
  would cost a rebuild each time.
- **a resident python service.** no spawn cost per retrain, but an idle interpreter would sit
  in memory for the whole session and count against NFR-05.
- **python embedded in the app through pyo3.** no separate process, but the interpreter would
  live inside the app process, and a crash in the learner would take playback with it.
- **an onnx runtime for inference.** a general format for exported models, but a tree of a few
  dozen nodes needs about fifty lines to walk, not a runtime.

## consequences
- **latency:** a pick is a walk from root to leaf, a few comparisons, so almost all of the 50 ms
  budget goes to the queries that build the candidate rows. retraining takes seconds, runs off
  the playback path, and the old model keeps answering until the new file is written.
- **memory:** nothing python is resident during playback. the learner's memory exists only while
  a retrain runs and is freed when the process exits.
- **size:** the bundled interpreter adds tens of megabytes to the app download. if packaging
  fails, the learner ships as a cli instead (risk R-04), and picks still work from the last
  exported model.
- `model.json` is the contract between the two sides, so its schema is versioned and both sides
  test against the same fixture.
