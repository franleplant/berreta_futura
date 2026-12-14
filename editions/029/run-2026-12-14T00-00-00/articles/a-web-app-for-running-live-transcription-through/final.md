---
source_ids:
- a-web-app-for-running-live-transcription-through-8968235e
content_mode: article
label: ARTICLE
---

Cohere released Transcribe 2 this morning: two speech-to-text models, one full-sized and one "nano", both Apache 2.0. I had Claude Opus 5.5 help build a web app that upgrades them to handle live transcription, mostly from my phone. The trick: transcribe up to each pause, then keep re-processing the growing clip, up to 20 seconds.

## The models

They score well on [the Hugging Face OpenASR leaderboard](https://huggingface.co/spaces/hf-audio/open_asr_leaderboard). The full model is 4.32GB; Nano is 933MB. Cohere run [a live demo](https://huggingface.co/spaces/CohereLabs/cohere-transcribe-2.0).

## How it got built

I read the news on my phone and used [Claude Code Remote Control](https://code.claude.com/docs/en/remote-control) to start a session on my MacBook Pro, asking Claude to install the model and work out how to run it. Almost all the iteration happened on my phone, previewing the app over Tailscale.

The code is at [simonw/cohere-transcribe-ui](https://github.com/simonw/cohere-transcribe-ui). You can upload audio or record from a microphone, and run either model or both at once.

## Live transcription

This is the best feature. The models don't support it directly. Claude Opus 5.5 figured out we could detect small pauses, transcribe everything from the start up to that pause, then keep re-processing the clip as it grows, capped at 20 seconds.

The cost is that a word sometimes changes after it appears. In [the video demo](https://www.youtube.com/watch?v=Zru_YHvgCFM), "ocean" becomes "oceonography" once the longer clip shows the first guess was wrong.

## Update, 8th December 2026

Robert Wittams [got a quantized Nano running in WebAssembly](https://robert.wittams.com/posts/earshot/), so you can now [run live transcription in your browser](https://huggingface.co/spaces/rjwittams/earshot).
