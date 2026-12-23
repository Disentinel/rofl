#!/usr/bin/env python3
"""A Russian voice over a video; SKILL.md says how to use it.

voice.py LINES                   the same lines with the seconds they start at when spoken, to lay the scenes out by
voice.py LINES VIDEO OUT.mp4     the voice laid over the video, a scene slowed where the line is longer
"""
import argparse, hashlib, os, re, subprocess, sys, venv, wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
CACHE = Path.home() / '.cache/rofl/voice'
TORCH = 'https://download.pytorch.org/whl/cpu'
QUICK = 'https://models.silero.ai/models/tts/ru/v5_6_ru.pt'
QUICK_SHA256 = '04cc9b1d08ce38bcaa9d02c488d80d3e6806d17f7eaa7c95982f36a3cbf50b2e'
ACTOR = 'openbmb/VoxCPM2'
ACTOR_REVISION = '7936080b41163874f38610f46f438e2c0757f9fd'
RATE = 48000
PAUSE = 0.4
TOO_SLOW = 1.8


def set_up(name, packages, fetch):
    home = CACHE / name
    python, ready = home / 'venv/bin/python', home / 'ready'
    if not ready.exists():
        print(f'first run here: installing the {name} voice', file=sys.stderr)
        venv.create(home / 'venv', with_pip=True, clear=True)
        pip = [python, '-m', 'pip', 'install', '-q', '--disable-pip-version-check']
        subprocess.run([*pip, 'torch==2.11.*', 'torchaudio==2.11.*', '--index-url', TORCH], check=True)
        subprocess.run([*pip, *packages], check=True)
        fetch(home)
        ready.touch()
    if Path(sys.prefix) != home / 'venv':
        os.execv(python, [python, *sys.argv])
    return home / 'model'


def fetch_quick(home):
    subprocess.run(['curl', '-sSfL', '--retry', '5', '--retry-all-errors', '-o', home / 'model', QUICK], check=True)
    if hashlib.sha256((home / 'model').read_bytes()).hexdigest() != QUICK_SHA256:
        sys.exit(f'{QUICK} is not the model this script was checked with')


def fetch_actor(home):
    subprocess.run([home / 'venv/bin/hf', 'download', ACTOR, '--revision', ACTOR_REVISION, '--local-dir', home / 'model'],
                   check=True, stdout=subprocess.DEVNULL)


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
            sys.exit(f'{path}:{n}: the voice misreads {", ".join(mute)}: write it in Russian words')
        lines.append((float(at), text.strip()))
    if lines != sorted(lines, key=lambda line: line[0]):
        sys.exit(f'{path}: the lines are not in the order of their times')
    return lines


def speak_quickly(lines):
    weights = set_up('quick', ['numpy'], fetch_quick)
    import torch
    model = torch.package.PackageImporter(weights).load_pickle('tts_models', 'model')
    return [model.apply_tts(text=text, speaker='xenia', sample_rate=RATE) for _, text in lines]


def speak_as(voice, lines, again):
    """Each line in the voice of the recording `voice`, whose words are in the .txt beside it. A line is kept once spoken."""
    weights = set_up('actor', ['voxcpm==2.0.3', 'soundfile'], fetch_actor)
    import soundfile, torch
    said = voice.with_suffix('.txt').read_text().strip()
    takes = CACHE / 'takes' / hashlib.sha256(voice.read_bytes() + said.encode()).hexdigest()[:16]
    takes.mkdir(parents=True, exist_ok=True)
    model, spoken = None, []
    for n, (_, text) in enumerate(lines, 1):
        take = takes / f'{hashlib.sha256(text.encode()).hexdigest()[:16]}.wav'
        if n in again or not take.exists():
            if model is None:
                from voxcpm import VoxCPM
                model = VoxCPM.from_pretrained(str(weights), load_denoiser=False, optimize=False)
            print(f'line {n} of {len(lines)}', file=sys.stderr)
            sound = model.generate(text=text.replace('+', ''), reference_wav_path=str(voice), prompt_wav_path=str(voice), prompt_text=said)
            soundfile.write(take, sound, model.tts_model.sample_rate)
        sound, rate = soundfile.read(take, dtype='float32')
        assert rate == RATE, f'{take}: {rate} Hz'
        spoken.append(torch.from_numpy(sound))
    return spoken


def lay_over(lines, spoken, video, out):
    import torch
    probe = ['ffprobe', '-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=r_frame_rate:format=duration',
             '-of', 'default=nw=1:nk=1', video]
    fps, duration = subprocess.run(probe, check=True, capture_output=True, text=True).stdout.split()
    ends = [at for at, _ in lines[1:]] + [float(duration)]
    if lines[-1][0] >= float(duration):
        sys.exit(f'the last line starts at {lines[-1][0]} s, the video ends at {duration} s')

    clock, retime, starts, picture = lines[0][0], 'T', [], ['-c:v', 'copy']
    for (at, text), sound, end in zip(lines, spoken, ends):
        scene, line = end - at, len(sound) / RATE + PAUSE
        slow = line / scene if line > scene + 0.02 else 1
        starts.append(clock)
        retime = f'if(lt(T,{at}),{retime},{clock}+(T-{at})*{slow})'
        note = '  TOO SHORT A SCENE' if slow > TOO_SLOW else ''
        print(f'{clock:6.1f} s  scene {scene:4.1f} s  line {line:4.1f} s  slowed x{slow:.2f}{note}  {text}')
        clock += scene * slow
        if slow > 1:
            picture = ['-c:v', 'libx264', '-crf', '18', '-pix_fmt', 'yuv420p']
    if picture != ['-c:v', 'copy']:
        picture += ['-vf', f"setpts='({retime})/TB',fps={fps}"]

    track = torch.zeros(round(clock * RATE))
    for start, sound in zip(starts, spoken):
        i = round(start * RATE)
        track[i:i + len(sound)] = sound[:len(track) - i]
    wav = Path(out).with_suffix('.voice.wav')
    with wave.open(str(wav), 'wb') as f:
        f.setparams((1, 2, RATE, 0, 'NONE', ''))
        f.writeframes((track.clamp(-1, 1) * 32767).short().numpy().tobytes())
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', video, '-i', wav, '-map', '0:v:0', '-map', '1:a',
                    *picture, '-af', 'loudnorm=I=-16:TP=-1.5', '-ar', str(RATE), '-c:a', 'aac', '-b:a', '128k',
                    '-t', str(clock), '-movflags', '+faststart', out], check=True)
    wav.unlink()


args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
args.add_argument('lines')
args.add_argument('video', nargs='?')
args.add_argument('out', nargs='?')
args.add_argument('--voice', type=Path, help='a recording to speak like, its words in a .txt beside it; slow, and alive')
args.add_argument('--again', type=int, nargs='+', default=[], metavar='N', help='with --voice: speak these lines anew')
args = args.parse_args()
if args.video and not args.out:
    sys.exit('name the file to write: voice.py LINES VIDEO OUT.mp4')
lines = read_lines(args.lines)
spoken = speak_as(args.voice, lines, args.again) if args.voice else speak_quickly(lines)
if args.video:
    lay_over(lines, spoken, args.video, args.out)
else:
    clock = 0.8
    for (_, text), sound in zip(lines, spoken):
        print(f'{clock:.2f} | {text}')
        clock += len(sound) / RATE + PAUSE
