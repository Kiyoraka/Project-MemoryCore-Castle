# Making pictures, video, music, voice and sound on your own graphics card

This guide is for members who want their companion to make media **on their own computer**, with no key
and no bill: still pictures, short video clips (with lip-sync), songs, voice lines and sound effects. It
describes one working setup, tested over about a month of real projects (an animated stop-motion series,
a vertical drama series, music videos and product videos). The numbers are what we measured on that one
computer; yours will differ.

Castle itself already speaks to two local tools: **ComfyUI** for pictures (Settings > Connect > ComfyUI)
and **VoiceStudio** for voice (Settings > Companion > Local voice). Everything else here runs outside
Castle: your companion writes and runs small scripts for it from a Claude Code session, the same way it
runs any other command.

## The computer we used

| Part | What we have | Why it matters |
|---|---|---|
| Graphics card | NVIDIA RTX 3080 Ti, **12 GB** | 12 GB is the floor for everything below. A 10 GB card (the plain RTX 3080) was not tested. |
| System memory | **128 GB** | The big models (14B video, ACE-Step XL) only fit on 12 GB because pieces of them wait in normal memory. With 32 GB or less, expect the 14B video and the XL music model to fail or crawl; the small models still work. |
| Processor | AMD Ryzen 9 5900X | Mixing, encoding and sound effects run here, never on the card. |
| Disk | A second drive for models | The models below take about **235 GB**. |
| System | Windows 11, NVIDIA driver 621 | |

## The tools

| Job | Tool | Model | Size on disk | Licence (check before selling anything) |
|---|---|---|---|---|
| Still pictures, same face every time | [Wan2GP](https://github.com/deepbeepmeep/Wan2GP) | FLUX.2 klein 4B (+ its text encoder) | about 13 GB | Apache 2.0 (model) |
| Video from a picture | Wan2GP | Wan 2.2 image-to-video 14B (int8, high + low), with the 4-step Lightning add-on | about 40 GB with the text encoder and lip-sync parts | Apache 2.0 (Wan 2.2); check each add-on |
| Quick video drafts | Wan2GP | Wan 2.2 5B (int8) | about 8 GB, sharing the text encoder | Apache 2.0 |
| Lip-sync to a voice line | Wan2GP | Wan 2.1 MultiTalk module + wav2vec | included above | check the model card |
| Swap a person in real footage | Wan2GP | Wan 2.2 Animate 14B (int8) + relighting add-on | about 23 GB | check the model card |
| Songs with singing | [ACE-Step 1.5](https://github.com/ace-step/ACE-Step-1.5) | turbo (2B) and XL-turbo | 28 GB both | MIT |
| Voice lines | [VoiceStudio](https://github.com/debpalash/VoiceStudio) | VoxCPM2 | about 10 GB with its Python | Apache 2.0, commercial use allowed |
| Voice lines (personal only) | VoiceStudio | OmniVoice | about 19 GB | **CC-BY-NC: never on a monetised channel or a client job** |
| Checking spoken words | faster-whisper | Whisper large-v3 | about 3 GB | MIT |
| Sound effects | Python + numpy | none (made from code) | none | your own |
| Cutting, mixing, finishing | ffmpeg | none | none | |

Read each tool's code before you install it, install from a fixed commit, and turn off anything that
updates itself. A model's licence and its code's licence can differ.

## Times we measured (RTX 3080 Ti, 128 GB)

| What | Settings | Time |
|---|---|---|
| One still picture, 1024 x 1536 | FLUX.2 klein 4B, with reference pictures | about 35 s with loading, 8 to 10 s after |
| 5 s silent clip, 720 x 1280 | Wan 2.2 14B, 4 steps, int8 | 7 to 10 min |
| 10 s clip, 704 x 1280 | Wan 2.2 5B, fast mode | about 3.5 min |
| 3 to 5 s talking clip with lip-sync | 14B + MultiTalk, 8 steps | 30 to 100 min |
| 4.8 s person swap | Animate 14B, 4 steps | about 17 min |
| 44 s song take | ACE-Step XL-turbo, full precision, offloading on | 2 to 3 min |
| 10 s of speech | VoxCPM2, 32 steps | about 50 s |

A one-minute drama episode (about ten shots, two of them lip-synced) took **2 to 3 hours** overnight.
The first one, with lip-sync on every talking line, took most of a day.

## The order we work in

1. **Pictures first.** Make one reference sheet per character (full body, not only a face: a face-only
   reference made adults look like children in wide shots). Then make one still per shot with FLUX.2 klein,
   passing the character sheet as a reference.
2. **Check every still at full size** before animating it. Small previews hid a second person, a hat that
   should not be there, and an extra hand. A bad still costs 10 minutes of animation; a bad still caught
   early costs 10 seconds.
3. **Voices next**, before the video, because lip-sync shots need the finished line. Make 3 or 4 takes of
   each line with different seeds, and let Whisper check the words (and the language) of each take.
4. **Animate.** Silent shots on the 4-step setting. Lip-sync only for the few lines where the face must be
   seen speaking; every other line plays as voice-over on a silent shot.
5. **Music last**, once you know the length, so the turn in the music can land on the right moment.
6. **Finish with ffmpeg**: cut, captions, sound effects, music ducked under the voices, loudness.

## What we learned

**One job on the card at a time.** Running the music model (11.8 of 12 GB) while a browser rendered frames
and ffmpeg encoded on the card reset the graphics driver three times in one morning. After a reset, one
screen stayed black until the NVIDIA overlay window was hidden. Finish one job, check `nvidia-smi`, then
start the next.

**Keep models off the system drive.** Put them on a second drive and leave a link (`mklink /J`) where each
tool expects them, so nothing needs reconfiguring. And never let a script print progress in a tight loop
into a log file: one did, and filled the system drive with a 287 GB log.

**Full precision beats squeezed.** ACE-Step XL in int8 sounded noticeably worse ("doubled", like an echo)
than full precision with offloading to system memory. If your memory allows it, offload instead of
squeezing.

**Video prompts invite what they name.** "Looks towards someone off camera" made a stranger walk into the
frame. "Bare head" made a character bald. A close-up of an object grew hands until the prompt said
"nothing touching it, no hands, no arms". An empty room got a figure until it said "completely empty of
people, no figure". Describe what should be there, and say plainly what must not be.

**Stable shots.**
- One speaker per shot, facing the camera; everyone else keeps their mouth closed.
- Keep lip-sync lines short (under about 2 seconds) so they fit one generation window.
- Use a slow push or a still camera. Following the action makes puppets shake and makes some viewers
  feel sick.
- The 4-step Lightning add-on with NAG fixed extra hands and kept the lighting of the still.
- Giving the last frame as well as the first keeps a shot from drifting.
- Wan2GP returns one file per window on long clips; the **last** file is the whole clip.

**Pictures with text.** No model drew product packaging correctly: brand names came out misspelled.
Generate the people and the scene, and put the real packaging or logo in afterwards as a picture.

**Voices.** A cloned voice can lean towards another accent; Whisper's language guess is a useful check.
A designed voice can come out higher than intended, so measure the pitch before choosing it. To change how
a word is stressed, spell it the way it sounds in the text you send.

**Sound effects from code.** Bells, thuds, rain, steps and whooshes made in numpy need no library and carry
no licence question. Measure each one against the music before mixing: one synthetic tyre noise ended up
louder than the voices.

**Loudness.** Set a fixed gain to about -15 LUFS and finish with a fast limiter. One-pass `loudnorm` made
the music pump.

**Your companion cannot hear.** It can measure loudness, pitch and timing, and read back words with
Whisper, but you are the only one who can say whether it sounds right. Listen to every take.

## Using it with your companion

Ask in Chat as usual ("make a 5-second clip of this picture"). Your companion writes a small job script
for the tool, runs it in the background, and tells you where the file is. Two habits keep this safe:
have it tell you the time a job will take before it starts, and have it stop the job it started (not
another one) if you change your mind.
