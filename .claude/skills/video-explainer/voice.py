#!/usr/bin/env python3
"""A Russian voice over a video; SKILL.md says how to use it.

voice.py LINES                   the length of each line, to lay the scenes out by
voice.py LINES VIDEO OUT.mp4     the voice laid over the video, a scene slowed where the line is longer
"""
import argparse, hashlib, os, re, subprocess, sys, venv, wave
from pathlib import Path

CACHE = Path.home() / '.cache/rofl/voice'
MODEL = CACHE / 'v5_6_ru.pt'
URL = 'https://models.silero.ai/models/tts/ru/v5_6_ru.pt'
SHA256 = '04cc9b1d08ce38bcaa9d02c488d80d3e6806d17f7eaa7c95982f36a3cbf50b2e'
RATE = 48000
PAUSE = 0.4
TOO_SLOW = 1.8


def set_up():
    python = CACHE / 'venv/bin/python'
    ready = CACHE / 'ready'
    if not ready.exists():
        print('first run here: installing the voice, about a minute', file=sys.stderr)
        venv.create(CACHE / 'venv', with_pip=True, clear=True)
        pip = [python, '-m', 'pip', 'install', '-q', '--disable-pip-version-check']
        subprocess.run([*pip, 'torch', '--index-url', 'https://download.pytorch.org/whl/cpu'], check=True)
        subprocess.run([*pip, 'numpy'], check=True)
        subprocess.run(['curl', '-sSfL', '--retry', '5', '--retry-all-errors', '-o', MODEL, URL], check=True)
        if hashlib.sha256(MODEL.read_bytes()).hexdigest() != SHA256:
            sys.exit(f'{URL} is not the model this script was checked with')
        ready.touch()
    if Path(sys.prefix) != CACHE / 'venv':
        os.execv(python, [python, *sys.argv])


def read_lines(path):
    lines = []
    for n, raw in enumerate(Path(path).read_text().splitlines(), 1):
        if not raw.strip() or raw.startswith('#'):
            continue
        at, bar, text = raw.partition('|')
        if not bar:
            sys.exit(f'{path}:{n}: expected "SECONDS | text"')
        mute = re.findall(r'[0-9A-Za-z%№≈×→]+', text)
        if mute:
            sys.exit(f'{path}:{n}: the voice skips {", ".join(mute)}: write it in Russian words')
        lines.append((float(at), text.strip()))
    if lines != sorted(lines, key=lambda line: line[0]):
        sys.exit(f'{path}: the lines are not in the order of their times')
    return lines


def speak(lines, voice):
    import torch
    model = torch.package.PackageImporter(MODEL).load_pickle('tts_models', 'model')
    return [model.apply_tts(text=text, speaker=voice, sample_rate=RATE) for _, text in lines]


def lay_over(lines, spoken, video, out):
    import torch
    probe = ['ffprobe', '-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=r_frame_rate:format=duration',
             '-of', 'default=nw=1:nk=1', video]
    fps, duration = subprocess.run(probe, check=True, capture_output=True, text=True).stdout.split()
    ends = [at for at, _ in lines[1:]] + [float(duration)]
    if lines[-1][0] >= float(duration):
        sys.exit(f'the last line starts at {lines[-1][0]} s, the video ends at {duration} s')

    clock, retime, starts = lines[0][0], 'T', []
    for (at, text), sound, end in zip(lines, spoken, ends):
        scene, line = end - at, len(sound) / RATE + PAUSE
        slow = max(1, line / scene)
        starts.append(clock)
        retime = f'if(lt(T,{at}),{retime},{clock}+(T-{at})*{slow})'
        note = '  TOO SHORT A SCENE' if slow > TOO_SLOW else ''
        print(f'{clock:6.1f} s  scene {scene:4.1f} s  line {line:4.1f} s  slowed x{slow:.2f}{note}  {text}')
        clock += scene * slow

    track = torch.zeros(round(clock * RATE))
    for start, sound in zip(starts, spoken):
        i = round(start * RATE)
        track[i:i + len(sound)] = sound[:len(track) - i]
    wav = Path(out).with_suffix('.voice.wav')
    with wave.open(str(wav), 'wb') as f:
        f.setparams((1, 2, RATE, 0, 'NONE', ''))
        f.writeframes((track.clamp(-1, 1) * 32767).short().numpy().tobytes())
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', video, '-i', wav, '-map', '0:v:0', '-map', '1:a',
                    '-vf', f"setpts='({retime})/TB',fps={fps}", '-af', 'loudnorm=I=-16:TP=-1.5', '-ar', str(RATE),
                    '-c:v', 'libx264', '-crf', '20', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '128k',
                    '-t', str(clock), '-movflags', '+faststart', out], check=True)
    wav.unlink()


args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
args.add_argument('lines')
args.add_argument('video', nargs='?')
args.add_argument('out', nargs='?')
args.add_argument('--voice', default='xenia', choices=['xenia', 'kseniya', 'baya', 'eugene', 'aidar'])
args = args.parse_args()
if args.video and not args.out:
    sys.exit('name the file to write: voice.py LINES VIDEO OUT.mp4')
lines = read_lines(args.lines)
set_up()
spoken = speak(lines, args.voice)
if args.video:
    lay_over(lines, spoken, args.video, args.out)
else:
    for (_, text), sound in zip(lines, spoken):
        print(f'{len(sound) / RATE + PAUSE:5.1f} s  {text}')
