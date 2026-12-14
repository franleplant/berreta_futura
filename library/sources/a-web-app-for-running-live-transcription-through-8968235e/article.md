# A web app for running live transcription through Cohere Transcribe 2
By Simon Willison · Simon Willison's Weblog · 2026-12-07

Cohere [released their new Transcribe 2 family](https://cohere.com/blog/transcribe-2) of speech-to-text models this morning—two models, one full-sized and one “nano” variant, both under the Apache 2.0 license. I had Claude Opus 5.5 help build a web app for exercising the models which upgrades them to handle live transcription.

The new models score well on [the Hugging Face OpenASR leaderboard](https://huggingface.co/spaces/hf-audio/open_asr_leaderboard). The [full model](https://huggingface.co/CohereLabs/cohere-transcribe-2.0/tree/main) is 4.32GB while [the Nano model](https://huggingface.co/CohereLabs/cohere-transcribe-2.0-nano/tree/main) is just 933MB. Cohere are running [a live demo here](https://huggingface.co/spaces/CohereLabs/cohere-transcribe-2.0).

I read about the new models on my phone this morning, and since I have [Claude Code Remote Control](https://code.claude.com/docs/en/remote-control) configured I kicked off a remote session on my MacBook Pro to have Claude install the model and figure out how to run it.

After some iteration—almost all of it through my phone, previewing the app via [Tailscale](https://tailscale.com)—I had something that worked really well.

The code is at [simonw/cohere-transcribe-ui](https://github.com/simonw/cohere-transcribe-ui). The app lets you upload audio, or record from a microphone to transcribe audio against either of the two models (or both of them at once).

![Screenshot of a web app interface for audio transcription. Heading: "Cohere Transcribe 2". Subheading: "Cohere Transcribe 2 · running locally on mps". A dashed-border drop zone reads "Drop an audio or video file here" with three buttons: "Choose file", "Record from microphone", "Live transcription". Below are controls: "Model" dropdown set to "Nano (450M)", "Language" dropdown set to "Auto-detect", "Mode" dropdown set to "Verbatim (keep fillers)", a checked checkbox labeled "Word timestamps", a blue "Transcribe" button, and a greyed-out "Compare models" button.](media/001.png)

The best feature is the **live transcription** mode, which displays results directly as you talk.

Live transcription isn’t supported directly by the models, but Claude Opus 5.5 figured out we could detect small pauses in the audio and process everything from the starting point to that pause, then continually re-process the clip as it grows longer up to a cap of 20 seconds.

Here’s [a video demo](https://www.youtube.com/watch?v=Zru_YHvgCFM) showing that in action. The UI occasionally has to replace a word—“ocean” becoming “oceonography” for example—when the extended audio clip reveals that the original guess was incorrect.

[A web UI for the Cohere Transcribe 2 speech to text models](https://www.youtube.com/watch?v=Zru_YHvgCFM)

**Update 8th December 2026**: Robert Wittams [got a quantized version of Nano](https://robert.wittams.com/posts/earshot/) working in WebAssembly, so now you can [run live transcription directly in your browser](https://huggingface.co/spaces/rjwittams/earshot).
