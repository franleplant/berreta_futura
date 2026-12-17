# A web app for running live transcription through Cohere Transcribe 2

Berreta Futura · 2026-12-14 · BRIEF · Simon Willison

[Article](https://berreta.franleplant.com/029/a-web-app-for-running-live-transcription-through/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

I had Claude Opus 5.5 help build a web app that upgrades Cohere’s new Transcribe 2 speech-to-text models, released this morning in full and “nano” sizes under Apache 2.0, to handle live transcription. Live transcription isn’t supported directly by the models, so Claude figured out we could detect small pauses, process everything up to each pause, then keep re-processing the growing clip up to a cap of 20 seconds. Results appear as you talk. Occasionally a word gets replaced, “ocean” becoming “oceonography”, when the longer clip reveals the original guess was incorrect. The code is at simonw/cohere-transcribe-ui. Update, 8th December: Robert Wittams got a quantized Nano working in WebAssembly, so you can now run live transcription directly in your browser.

## Original sources

- [A web app for running live transcription through Cohere Transcribe 2](https://simonwillison.net/2026/Dec/7/transcribe-2/) · 2026-12-07
