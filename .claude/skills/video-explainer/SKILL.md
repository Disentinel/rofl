---
name: video-explainer
description: Give an explainer video a Russian voice, so that the viewer listens and watches instead of reading captions. Use whenever you make a video explainer (.mp4) of an idea or a result, or are asked to voice one.
---

# A video explainer with a voice

The voice says what a caption would have said; the picture keeps only its own labels, numbers and code. Reading captions
and watching a diagram at once is hard (owner, 2026-12-23), so never draw as text what the voice says.

Work in this order:

1. Write the lines, one per change of the picture, in a file: `SECONDS | text`, the second at which that change starts.

       0.9  | Перед нами исходники ви эс код. Что заденет правка одной функции?
       11.1 | Для этого рофл следит за каждым значением в программе.

2. `python3 .claude/skills/video-explainer/voice.py lines.txt` prints how long each line lasts. Give each scene at least
   that long, and put the right seconds into the file.
3. Make the video without sound and without captions. The cheap way: a page with a canvas and a function `draw(t)` that
   draws the whole picture at second `t`, a Playwright script that steps `t` and saves `toDataURL('image/jpeg')`, and
   ffmpeg over the frames. Look at a few frames before making them all.
4. `python3 .claude/skills/video-explainer/voice.py lines.txt video.mp4 out.mp4` lays the voice over it. Where a line is
   longer than its scene, the scene is slowed to fit, so an existing video can be voiced without its sources.
   `TOO SHORT A SCENE` means it became noticeably sluggish: shorten the line or lengthen the scene.

Lines for the ear:

- One thought a sentence, in plain words. Two sentences a scene are enough.
- The voice skips digits and Latin letters, so the script refuses them. Write `семьдесят девять секунд`, `ви эс код`,
  `рофл`; the exact number and name stay in the picture.
- The voice places stress itself. Where a word can be read two ways, put `+` before the stressed vowel: `все мест+а`.
- You cannot hear the result. Have a speech recogniser write it down (`faster-whisper`, model `small`) and compare: a word
  it heard wrong is usually said unclearly. It does not catch a wrong stress.

`--voice` is `xenia` (default), `kseniya`, `baya`, `eugene` or `aidar`; the last two are men. The first run in a
container installs the voice into ~/.cache/rofl/voice in about a minute and about 1 GB of disk. No key, no payment, and
the text stays on the machine.

The voice is Silero v5.6, licensed CC BY-NC: for explaining inside the project. A video for the site, an advertisement or
anything sold needs another voice or a licence from Silero; ask the owner.
