# Make your own desktop pet

You do not need to be a programmer. You make a few pictures with an image generator and type a few commands. The pet is your own animal. Hanım and Refik are only the worked example.

There is one main way: **one picture and one message per page**. A page is one drawing that holds several movements. A clip is one movement, such as walking. A frame is one drawing inside a clip.

You need an image generator that accepts an attached picture and a text message. The examples used Google Gemini. You also need photos of your animal. Read [privacy](07-privacy.md) before you upload them. The finished pet runs in the Windows app or the Android live wallpaper.

## The commands

Every command below starts with `python3`. On Windows type `python` instead. If that does not work, type `py`. Type each command in a terminal (a window for typing commands) that is open in the project folder. The examples use the name `Pamuk`. Use your own.

### 1. Install Python

Get Python 3.10 or newer from [python.org](https://www.python.org/downloads/). On Windows, tick **Add python.exe to PATH** in the installer. Then install three packages (add-ons that the tools use):

```
python3 -m pip install pillow numpy scipy
```

You should see `Successfully installed`, or `Requirement already satisfied`. If you see `externally-managed-environment`, make a private Python for this project. Run `python3 -m venv ~/pet-python`, then use `~/pet-python/bin/python` wherever this guide says `python3`.

### 2. Get the project

On the [project page](https://github.com/etiyar/My-fellows) click **Code**, then **Download ZIP**. Extract it. Open a terminal in the extracted folder. On Windows, click the address bar of the folder, type `cmd` and press Enter. On a Mac, type `cd ` in Terminal, drag the folder onto the window and press Enter.

```
python3 kod/araclar/new_pet.py list
```

You should see kinds of characters and their clips. If Python says it cannot open the file, the terminal is in the wrong folder. If a later command says `No module named`, repeat step 1.

### 3. Start your character

```
python3 kod/araclar/new_pet.py new "Pamuk" --kind cat --identity "cream tabby, torn left ear, green eyes" --asymmetric
```

`--kind` is `cat` (or any similar four legged animal), `dog`, `dragon`, `two_legs` or `object`. `--identity` describes colours and marks, and which side they are on. Add `--asymmetric` if a mark is on one side only. For a dog or a large animal, `--sitting-cm 75` sets the real height of the sitting animal.

```
Ready: pamuk
Next: python3 kod/araclar/new_pet.py page pamuk look
(To draw single clips instead of pages, see .../uretim/promptlar/pamuk/TODO.md)
```

`pamuk` is the **key**: the short name in all file names. You do not need `TODO.md`. It belongs to [another way](08-other-ways.md). If the tool cannot make a key from your name, add `--key yourname`.

An `object` or `two_legs` character has one page, `basic`, instead of the pages `start`, `rest` and `held` below.

### 4. Make the look

```
python3 kod/araclar/new_pet.py page pamuk look
```

```
wrote: .../uretim/promptlar/pamuk/page_look.txt
Send your photos and the message to your image generator. Save its result as uretim/ham/pamuk_look.jpeg
```

This first page has a message only. Attach your photos, paste the text of `page_look.txt`, and save the result as `uretim/ham/pamuk_look.jpeg`. A `.png` file works too. Judge it with [Chapter 1](01-look-sheet.md). If you do not recognise your animal, ask again and change one thing.

### 5. Draw the first page

```
python3 kod/araclar/new_pet.py page pamuk start
```

```
wrote: .../uretim/promptlar/pamuk/page_start.png
wrote: .../uretim/promptlar/pamuk/page_start.txt
Send the picture and the message to your image generator. Save its result as uretim/ham/pamuk_page_start.jpeg
```

Attach `page_start.png`, paste the text of `page_start.txt`, and save the result under the name that the command prints. If it says `Make the look sheet first`, the file from step 4 is missing or has another name. Turn on "File name extensions" in Windows to catch names such as `.jpeg.jpeg`.

### 6. Process it

```
python3 kod/araclar/new_pet.py process pamuk
```

```
pamuk sit_breath: 96x96 x2
...
processed: oturma_nefes, oturma_goz_kirpma, don, kalk, yurume
not drawn yet: yawn, stretch, ...
...
```

`processed` lists the clips that worked. `not drawn yet` names clips that you have not drawn. That is normal now. A `NOTE` is for your information. For `SKIPPED` or `WARNING` lines, see [Chapter 3](03-process.md).

### 7. Look at the result

Open the moving pictures in `uretim/taslak/`, one per clip, such as `pamuk_yurume_sag_onizleme.gif`. In file names `sag` is right, `sol` is left and `onizleme` is preview. Check that it is your animal, that nothing is cut off and that nothing jumps. If a row is bad, [redo it](02-pages.md#redo-a-bad-row).

### 8. Add the other two pages

Repeat steps 5 to 7 with `rest`, then with `held`:

```
python3 kod/araclar/new_pet.py page pamuk rest
python3 kod/araclar/new_pet.py page pamuk held
```

After `start` your character already lives on the desktop. You can stop there, go to step 9, and add the rest later. [Chapter 2](02-pages.md) lists all pages.

### 9. Make one file

```
python3 kod/araclar/new_pet.py export pamuk
```

```
wrote: .../pamuk.karakter
```

The file lands in the project folder. If it says `not packed yet`, step 6 did not process any clip.

### 10. Put it in the app

Get the app from [Releases](https://github.com/etiyar/My-fellows/releases/latest). In Windows, open the settings from the icon next to the clock and drag `pamuk.karakter` onto the window. Your pet appears within seconds. If it does not, read the message in the settings window. [Chapter 5](05-run.md) has other ways, including Android.

## Folder names

Some names in the project are Turkish.

| Name | What is in it |
|---|---|
| `uretim/promptlar/` | messages and pictures to give the image generator |
| `uretim/ham/` | the raw pictures that you bring back |
| `uretim/onayli/` | cut frames and the pet file |
| `uretim/taslak/` | previews |
| `kediler/` | finished characters ("cats") |
| `rehber/` | this guide |

Clip names such as `yurume` (walk) are in [Chapter 6](06-clip-list.md).

## Chapters

| | |
|---|---|
| [1](01-look-sheet.md) | The look sheet |
| [2](02-pages.md) | The pages |
| [3](03-process.md) | Processing and checking |
| [4](04-pet-file.md) | The pet file |
| [5](05-run.md) | Run it |
| [6](06-clip-list.md) | Clip list |
| [7](07-privacy.md) | Privacy |
| [8](08-other-ways.md) | Appendix: other ways |
| [9](09-curriculum.md) | The movement curriculum |
| [10](10-size.md) | Size |
| [11](11-lessons.md) | What we learned |
| [12](12-objects.md) | Objects |

## Good to know

- The image generator is the unreliable part. Expect two or three tries per page. Read [what we learned](11-lessons.md).
- With an AI assistant, point it at [`SKILL.md`](../SKILL.md). It runs this guide as a conversation.
- The notes for Hanım and Refik are in `uretim/promptlar/` (Turkish, with English messages inside). Design decisions are in `docs/`.
