---
name: video-explainer
description: Give an explainer video a Russian voice, so that the viewer listens and watches instead of reading captions. Use whenever you make a video explainer (.mp4) of an idea or a result, or are asked to voice one.
---

# A video explainer with a voice

The voice says what a caption would have said; the picture keeps only its own labels, numbers and code. Reading captions
and watching a diagram at once is hard (owner, 2026-12-23), so never draw as text what the voice says.

Work in this order:

1. Write the lines, one per change of the picture, in a file: `SECONDS | text`. Any growing numbers will do for the
   seconds, the next step sets them.

       0.9  | Перед нами исходники ви эс код. Что заденет правка одной функции?
       11.1 | Для этого рофл следит за каждым значением в программе.

2. `python3 .claude/skills/video-explainer/voice.py lines.txt > timed.txt` writes the same lines with the seconds at which
   each starts when they are spoken one after another. Lay the scenes out by those.
3. Make the video without sound and without captions. Draw it in the look the owner chose: copy neon/example.html and
   read neon/README.md; `node neon/film.cjs scenes.html timed.txt silent.mp4` films it. Look at a few frames before
   making them all.
4. `python3 .claude/skills/video-explainer/voice.py timed.txt video.mp4 out.mp4` lays the voice over it.
   Give the same `--voice` as in step 2. Where a line is longer than its scene, the scene is slowed to fit, so an existing
   video can be voiced without its sources.
   `TOO SHORT A SCENE` means it became noticeably sluggish: shorten the line or lengthen the scene.

The tone (owner, 2026-12-24): a live talk to friends, or an essay, not a report. Informal, with irony and honest surprise,
and it says aloud what we do not know: «Что при этом отвалится? А хрен его знает! Вот это мы и хотим выяснить». Ask the
question the viewer would ask, then answer it. The facts and the numbers stay exact, whatever the tone.

Lines for the ear:

- One thought a sentence, short. Two or three sentences a scene. Exclamation and question marks steer the intonation.
- Digits, Latin letters and signs are misread, so the script refuses them. Write `семьдесят девять секунд`, `ви эс код`,
  `рофл`; the exact number and name stay in the picture.
- Always write `ё`. Where a word can be read two ways, put `+` before the stressed vowel for the quick voice (`все мест+а`);
  the actor ignores the mark, so choose another word for it.
- You cannot hear the result. Have a speech recogniser write it down (`faster-whisper`, model `medium`) and compare. A line
  heard wrong is reworded or, with the actor, spoken anew by `--again N`. It does not catch a wrong stress.

Two voices:

- **The quick one**, by default: a light woman's voice for everyday explainers, ten seconds for a two-minute video. It is
  Silero v5.6, CC BY-NC: for explaining, not for the site, an advertisement or anything sold.
- **The actor**, `--voice FILE`: alive and emotional, for a video the owner will watch when there is time to make it well.
  For a video to publish the owner records the speech: give them the text, fit the scenes to what they send. It speaks like the recording in FILE and takes over its manner: five to fifteen seconds of clean speech
  without music, the exact words in a `.txt` of the same name beside it. The model is VoxCPM2, Apache-2.0.

The actor takes about five seconds of a four-core cloud machine for each second of speech, about ten minutes for a
two-minute video: run it in the background. End the recording at the end of a sentence with a quarter of a second of
silence after it: cut right after a word, that word is heard at the start of every line. A line once spoken is kept in
~/.cache/rofl/voice, and only a changed one is spoken again. Before recording anyone, have their consent; before using a
recording made by another service, read its terms: Suno forbids giving its output to other models.

The first run installs the voice, a minute for the quick one, a few minutes and 7 GB for the actor. No key, no payment, and
the text stays on the machine.
