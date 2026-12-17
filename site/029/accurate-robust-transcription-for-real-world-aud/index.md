# Accurate, robust transcription for real-world audio

Berreta Futura · 2026-12-14 · MODEL CARD · Parisa Haghani, Anton Beckerman

[Article](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [Accuracy](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#section-accuracy)
- [What each model does](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#section-what-each-model-does)
- [Early results](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#section-early-results)
- [Availability and price](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#section-availability-and-price)

We're launching two speech-to-text models. Gemini Transcribe Live 1 is built for real-time streaming: voice agents and live phone calls, including 8kHz telephony, across 88 languages. Gemini Transcribe 1 is built for pre-recorded audio up to 8 hours long, with word-level timestamps and up to 8 speakers on recordings under 15 minutes, across 93 languages. Both deliver higher accuracy than our previous transcription models and accept up to 1,000 custom terms. Developers and businesses can use them today through Google AI Studio and the Gemini API.

## Accuracy

Transcription quality shows up in the details: a drug name spelled correctly, an account number captured in the right order, a reply understood through background noise.

- **Voice Arena:** Live 1 ranks #1 for streaming on word error rate (WER) and entity accuracy, and #3 for pre-recorded audio.
- **Artificial Analysis:** Live 1 reaches 2.6% streaming WER (#3 overall). Transcribe 1 reaches 2.2% non-streaming WER, down from 2.6%.
- **Noise (SVQ, 12 locales):** Live 1 leads competitors and stays close to its clean-speech accuracy.
- **Languages:** On FLEURS, 19 of 25 major languages fall below 5% WER/CER. On Voice Arena, Live 1 tops WER and entity accuracy across all seven evaluated accents. Both models return language tags automatically.

## What each model does

**Live 1** handles compressed phone audio, background chatter and callers who answer in a word or two. It keeps up with rapid turn-taking without cutting speakers off early, and captures spoken alphanumeric account codes.

**Transcribe 1** handles up to 8 hours of continuous audio, ~30% faster than Gemini 3.5 Transcribe, with word-level timestamps. It separates up to 8 speakers, but only on recordings under 15 minutes.

**Both** take up to 1,000 domain terms per request, spelling them correctly when spoken and leaving them out when not. In finance, law and customer support, one misspelled term can change the meaning of a record.

## Early results

Pipecat, Agora, LiveKit and Stream are already integrating Live 1. Early access teams report:

- **vivo:** 40%+ lower latency and a 30% relative reduction in error rate.
- **withVR:** a 4.0% median error rate across 51 languages, beating Chirp 3 in 35 of the 51.
- **Fonos:** accuracy up 30%, audiobook QC processing time cut by more than half.

## Availability and price

- **Developers:** Gemini API and Google AI Studio, today.
- **Enterprises:** generally available in Gemini for business.
- **Consumers:** the Gemini app and YouTube automatic captions today; rolling out on Chrome and Google Antigravity.

The free tier costs nothing, and its data is used to improve our products; paid-tier data isn't. Paid rates are estimated, based on 25 audio tokens per second in and 175 text tokens per minute out:

| Model | Blended rate |
|---|---|
| Gemini Transcribe 1 | ~$0.19 per hour |
| Gemini Transcribe Live 1 | ~$0.38 per hour |

Figure · [a benchmark chart showing Voice Arena Streaming for Gemini Transcribe Live 1](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#figure-figure-1)

Figure · [a benchmark chart for Artificial Analysis Streaming Accuracy](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#figure-figure-2)

Figure · [a benchmark chart showing Artificial Analysis Batch Accuracy](https://berreta.franleplant.com/029/accurate-robust-transcription-for-real-world-aud/#figure-figure-3)

## Original sources

- [Accurate, robust transcription for real-world audio](https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-transcribe-1/) · 2026-12-10
