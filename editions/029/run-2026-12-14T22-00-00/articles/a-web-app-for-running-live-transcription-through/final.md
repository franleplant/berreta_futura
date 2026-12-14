---
source_ids:
- a-web-app-for-running-live-transcription-through-8968235e
content_mode: brief
label: BRIEF
---

I had Claude Opus 5.5 help build a web app that upgrades Cohere’s new Transcribe 2 speech-to-text models, released this morning in full and “nano” sizes under Apache 2.0, to handle live transcription. Live transcription isn’t supported directly by the models, so Claude figured out we could detect small pauses, process everything up to each pause, then keep re-processing the growing clip up to a cap of 20 seconds. Results appear as you talk. Occasionally a word gets replaced, “ocean” becoming “oceonography”, when the longer clip reveals the original guess was incorrect. The code is at simonw/cohere-transcribe-ui. Update, 8th December: Robert Wittams got a quantized Nano working in WebAssembly, so you can now run live transcription directly in your browser.
