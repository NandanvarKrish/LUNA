# PHASE 3 VALIDATION AUTHORIZATION PLAN

> **Date:** 2026-12-18 | **Status:** `PROPOSED` (Awaiting Explicit Owner Authorization)  
> **Context:** `DEC-026` approved & preserved (`Parakeet TDT 0.6B v3 INT8` STT primary, `Faster-Whisper Base` STT fallback, Direct `OmniVoice` reapable worker TTS primary, macOS `AVSpeechSynthesizer` TTS fallback; `VoiceStudio.app` excluded). `OQ-11` & `OQ-12` remain `OPEN`; Phase 3 is **CONDITIONALLY GATED**; Offline Lock remains `ON`.  
> **Scope:** Planning-only authorization blueprint. **Zero packages installed, zero models downloaded, zero mic audio recorded, zero production code/manifests modified.**

---

## 1. Dependency and Asset Inventory (Isolated `sidecar/.venv-voice-bench` Only)

### 1.1 `Silero VAD`

| Attribute | Verified Detail |
|---|---|
| **Exact Package & Version** | `silero-vad==6.3` (PyPI latest as of 2026-12-18) |
| **Model Asset & Source** | `silero_vad.onnx` (bundled in `silero-vad` wheel / `https://github.com/snakers4/silero-vad`) |
| **Download Size & Disk Footprint** | ~`2 MB` (`silero_vad.onnx` ~1.8–2.2 MB; total wheel < 5 MB) |
| **Runtime Dependencies** | `onnxruntime` (`1.32.0` already installed in `sidecar/.venv-voice-bench`) or `torch` (`2.16.0` already installed) |
| **License** | **MIT** |
| **Installation Command** | `sidecar/.venv-voice-bench/bin/pip install silero-vad==6.3` |
| **Cache Location** | `sidecar/.venv-voice-bench/lib/python3.12/site-packages/silero_vad/data/` |
| **Potential Conflicts** | None expected; reuses existing `onnxruntime==1.32.0` and `numpy==2.5.5` in isolated venv. |

### 1.2 `openWakeWord`

| Attribute | Verified Detail |
|---|---|
| **Exact Package & Version** | `openwakeword==0.6.0` (PyPI latest as of 2026-12-18) |
| **Model Assets & Source** | Pre-trained `.onnx` wake-word + `melspectrogram.onnx` + `embedding_model.onnx` (`https://github.com/dscripka/openWakeWord/releases`) |
| **Download Size & Disk Footprint** | ~`15–25 MB` total (mel-spectrogram + embedding ONNX ~10–15 MB + 1–2 wake-word `.onnx` files ~1–2 MB each) |
| **Runtime Dependencies** | `onnxruntime` (already installed), `scipy` / `scikit-learn` (already installed), `tqdm` |
| **License** | **Library:** `Apache-2.0`; **Pre-trained Models:** **`CC BY-NC-SA 4.0`** (NonCommercial-ShareAlike — requires custom-trained model before commercial LUNA distribution) |
| **Installation Command** | `sidecar/.venv-voice-bench/bin/pip install openwakeword==0.6.0` + `openwakeword.utils.download_models()` (requires temporary network exception) |
| **Cache Location** | `sidecar/.venv-voice-bench/lib/python3.12/site-packages/openwakeword/resources/models/` |
| **Potential Conflicts** | Check `openwakeword` `numpy`/`scipy` upper bounds against `numpy==2.5.5` / `scipy==1.18.1` before installing; pre-trained `CC BY-NC-SA 4.0` models are for **non-commercial benchmark use only**. |

---

## 2. Local Microphone Dataset Preparation Protocol (`≥ 20` Utterances on MacBook Air M5)

> **Constraint:** Do **not** access the microphone or record audio until explicitly authorized.

1. **Recording Procedure:**
   - Capture locally via macOS built-in microphone (`16 kHz`, `16-bit` mono PCM `.wav`) into a gitignored scratch folder (`sidecar/.venv-voice-bench/mic_dataset/`).
   - Keep `Offline Lock = ON` during capture and transcription; no cloud upload or external storage.
2. **Required Utterance Categories (Minimum 20 Utterances):**
   - **Short Desktop Commands (6 utterances):** e.g., *"Open Terminal"*, *"Pause music"*, *"Check battery level"*, *"Search my notes"*, *"Start a timer for five minutes"*, *"Hide Luna"*.
   - **Conversational / Multi-Clause Queries (6 utterances):** natural 8–18 word questions and multi-step requests.
   - **Technical / Code & App Vocabulary (4 utterances):** e.g., *"Run cargo test in src-tauri"*, *"Query SQLite FTS5 memories"*, *"Switch model to qwen3:8b"*.
   - **Wake-Word + Command & Negative Controls (4+ clips):** `"Hey Luna"` / target wake phrase + 10 minutes of ambient non-wake speech/silence for false-trigger testing.
3. **Ground-Truth Transcription Process:** Owner/engineer manually verifies exact verbatim text for every `.wav` clip into `mic_dataset/trans.txt` (same format as `test_wavs/trans.txt`) before running WER.
4. **Background Noise & SNR Test Conditions:**
   - **Condition A:** Quiet room (~35–40 dBA, natural M5 mic).
   - **Condition B:** Ambient room/fan/keyboard noise (~50–55 dBA, natural M5 mic).
   - **Condition C:** Deterministic synthetic AWGN (`+15 dB` and `+5 dB` SNR) applied in-memory for controlled regression.
5. **Evaluation Metrics:** Normalized WER (`jiwer`), end-to-end latency, RTF, peak RSS, and endpointing cut-off errors.
6. **Privacy Safeguards:** Stored exclusively in local gitignored directory (`mic_dataset/`), never committed to Git, never transmitted off-device, and deleted after validation sign-off if requested by owner.

---

## 3. Reproducible Benchmark Plan & Proposed Pass/Fail Criteria

> **Note:** All thresholds below are **`PROPOSED`** validation targets, not approved product decisions.

| Subsystem | Reproducible Test | Proposed Pass/Fail Criteria (`PROPOSED`) |
|---|---|---|
| **STT (`Parakeet` & `Faster-Whisper Base`)** | Offline `HF_HUB_OFFLINE=1` pass over ≥ 20 mic utterances (Clean + Ambient Noise) | Primary `Parakeet` WER `≤ 5%` clean / `≤ 10%` ambient; RTF `≤ 0.15`; 10x RSS drift `≤ 50 MB` |
| **`Silero VAD`** | Stream 16 kHz 30 ms frames across mic dataset + silence/keyboard clips | Speech detection recall `≥ 95%`; endpointing latency `≤ 600 ms`; false-speech rate `< 1 / 10 min`; RSS `< 100 MB` |
| **`openWakeWord`** | Stream 16 kHz 80 ms frames across wake utterances + 30 min ambient non-wake audio | Wake detection latency `≤ 350 ms`; false-trigger rate `≤ 1 / 12 hr` (0 in 30 min test); idle CPU `< 3%` on M5; measurable battery drain note |
| **10-Iteration Stability** | 10 consecutive cold/warm cycles of VAD → STT → TTS (`AVSpeechSynthesizer` / `OmniVoice`) | `0` crashes, `0` unbounded RSS growth, peak combined RAM within 16 GB budget (`DEC-010`) |

---

## 4. Licensing and Distribution Policy Review

| Distribution Strategy | `Parakeet` (`CC BY 4.0` + `Apache-2.0`) | `OmniVoice` Tokenizer (`Boson Higgs Audio 2`) | `openWakeWord` Models (`CC BY-NC-SA 4.0`) |
|---|---|---|---|
| **Option A: Bundle in LUNA `.dmg`** | Requires shipping `CC BY 4.0` `LICENSE` + NVIDIA attribution `NOTICE` (~640 MB) | Requires Boson + Meta Llama 3 UI/docs attribution, `Notice` files, Section 2 AAU check (~3.1 GB) | **Blocked for commercial use** (`CC BY-NC-SA 4.0` pre-trained weights); requires custom-trained weights |
| **Option B: User-Managed Local Cache** | Avoids `.dmg` redistribution; still document NVIDIA credit | Avoids `.dmg` weight bundling; legal review needed on Section 1.b.i UI/docs attribution | Safe for local dev/testing; custom wake-word still needed for commercial |
| **Option C: Optional Model Packs** | Cleanest UX: core `.dmg` stays `MIT` (`Faster-Whisper Base` + `AVSpeechSynthesizer`), packs show license & `NOTICE` | Explicit opt-in pack acceptance + UI/docs notice | Core ships PTT + `Silero VAD` (`MIT`); wake-word pack requires custom non-NC weights |

**Outstanding Legal Questions (No Unsupported Legal Conclusions):**
1. Under **Boson Higgs Audio 2 Community License** Section 1.b.i, does Option B (user-cached weights) still trigger UI/documentation attribution (*"Built with Higgs Materials..."*) and Section 2 commercial AAU limits if LUNA invokes `OmniVoice`?
2. What exact `NOTICE` text and attribution placement satisfies **CC BY 4.0** for `nvidia/parakeet-tdt-0.6b-v3`?
3. For **openWakeWord**, confirm whether Phase 3 will use custom-trained permissive wake-word weights instead of `CC BY-NC-SA 4.0` pre-trained assets for any commercial distribution.

---

## 5. Authorization Summary Table

| Proposed Action | Exact Packages / Assets | Exact Source URLs | Est. Disk Footprint | License | Files / Dirs Affected | Mic Permission? | Explicit User Auth? |
|---|---|---|---|---|---|---|---|
| **1. Install `silero-vad`** | `silero-vad==6.3` (`silero_vad.onnx`) | `https://pypi.org/project/silero-vad/` / `https://github.com/snakers4/silero-vad` | **`7.9 MB`** (measured) | **MIT** | `sidecar/.venv-voice-bench/` only | No | **COMPLETED (Stage 1 Auth 2026-12-18)** — see [PHASE3_SILERO_VAD_VALIDATION_REPORT.md](./PHASE3_SILERO_VAD_VALIDATION_REPORT.md) |
| **2. Install `openwakeword` + bench models** | `openwakeword==0.6.0` + `.onnx` mel/emb/wake assets | `https://pypi.org/project/openwakeword/` / `https://github.com/dscripka/openWakeWord` | ~`25 MB` | Code: `Apache-2.0`; Pre-trained: **`CC BY-NC-SA 4.0`** | `sidecar/.venv-voice-bench/` only | No | **Yes** |
| **3. Record ≥ 20 M5 Mic Utterances** | Local 16 kHz mono `.wav` + `trans.txt` | Local macOS Microphone | ~`15–30 MB` | User-owned local test data | `sidecar/.venv-voice-bench/mic_dataset/` (gitignored) | **Yes** | **Yes** |
| **4. Run VAD/Wake/Mic Benchmarks** | Existing `Parakeet`, `Faster-Whisper Base`, `silero-vad`, `openwakeword` | Local cache + `mic_dataset/` | `0 MB` | N/A | `LUNA AI Brain/` report only | No (uses #3 WAVs) | **Yes** |
| **5. Legal / Distribution Sign-Off** | `Parakeet` (`CC BY 4.0`), `OmniVoice` (`Boson Higgs Audio 2`), `openWakeWord` | Upstream `LICENSE` files | `0 MB` | `CC BY 4.0` / `Boson` / `CC BY-NC-SA 4.0` | `DECISION_LOG.md`, `OPEN_QUESTIONS.md` | No | **Yes (Owner/Legal)** |

---

## 6. Related Documentation

- [PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md](./PHASE3_PRE_IMPLEMENTATION_VALIDATION_REPORT.md) — Current validation results & blockers.
- [PHASE3_VOICE_GATE_REVIEW.md](./PHASE3_VOICE_GATE_REVIEW.md) — `DEC-026` owner selections & license review.
- [OPEN_QUESTIONS.md](../19_Decisions_and_Planning/OPEN_QUESTIONS.md) — `OQ-11`, `OQ-12`, `OQ-13`.
- [DEVELOPMENT_ROADMAP.md](../16_Development_Roadmap/DEVELOPMENT_ROADMAP.md) — Phase 3 status & gates.
