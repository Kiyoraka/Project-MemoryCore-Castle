# MemoryCore Castle - User Guide

MemoryCore Castle is a full-screen desktop for your MemoryCore companion. It opens your own MemoryCore folder, runs **Claude Code**, **Codex** or **Gemini** inside it, and gives your companion a home on your screen.

![HOME in the Constellation theme](screenshots/home.webp)

## Contents

1. [Getting started](#1-getting-started)
2. [Chat and Log](#2-chat-and-log)
3. [Quick actions](#3-quick-actions)
4. [First run](#4-first-run)
5. [Backing up your memory](#5-backing-up-your-memory)
6. [HOME](#6-home)
7. [Themes](#7-themes)
8. [Apps, Diary, Projects and Library](#8-apps-diary-projects-and-library)
9. [Studio](#9-studio)
10. [Appearance](#10-appearance)
11. [Story](#11-story)
12. [World](#12-world)
13. [Chat room](#13-chat-room)
14. [Widgets](#14-widgets)
15. [My profile](#15-my-profile)
16. [Dev](#16-dev)
17. [Market](#17-market)
18. [The Sentinel](#18-the-sentinel)
19. [Messaging](#19-messaging)
20. [Finance](#20-finance)
21. [The browser](#21-the-browser)
22. [Worldsmith](#22-worldsmith)
23. [Scriptorium](#23-scriptorium)
24. [Photo](#24-photo)
25. [Music Studio](#25-music-studio)
26. [Command](#26-command)
27. [Automations](#27-automations)
28. [Calendar](#28-calendar)
29. [Report a problem](#29-report-a-problem)

---

## 1. Getting started

From nothing to your companion saying hello. You never need to know what a terminal is.

1. **Install Castle.**
   - **What to press:** Open the [download page](https://github.com/Kiyoraka/Project-MemoryCore-Castle/releases/latest) and press the file that ends in **x64-setup.exe** (Windows) or **.dmg** (Mac). When it is down, open it.
   - **What appears:** Castle installs and opens. The first time, it asks a few easy questions: [First run](#4-first-run) walks you through them.
   - **If it does not:** Windows may say it does not know the program: press **More info**, then **Run anyway**. On a Mac, open **System Settings > Privacy & Security** and press **Open Anyway** once.
2. **Wake your companion.**
   - **What to press:** **Wake** with your companion's name, in the panel on the left. **Start fresh** beside it begins a new talk instead of going on with the last one.
   - **What appears:** The panel fills with your talk, and your companion says hello. Write in the box at the bottom and press **Send**.
   - **If it does not:** The panel says why in one sentence. Not signed in yet? Press **LOG**, type `/login` and follow your browser. The other reasons are under [Waking your companion](#waking-your-companion).

   ![HOME with the companion resting, and Wake ringed](manual/start-1.webp)
3. **Ask this guide when you are lost.**
   - **What to press:** **?** at the top right, in any room. **Search every feature** finds any word in it.
   - **What appears:** This guide, open at the room you are in.
   - **If it does not:** Something may lie over the top bar: press **Esc** first. **Settings > App > About > Guide** opens it too.

   ![The guide open over HOME, with its search ringed](manual/start-2.webp)
4. **Put Castle away, and bring it back.**
   - **What to press:** **–** at the top right, or **Ctrl + Alt + M**. The same keys bring it back.
   - **What appears:** Your desktop. Castle and your companion go on behind it; the small crystal by the Windows clock is Castle.
   - **If it does not:** Cannot find it again? Press the small arrow beside the Windows clock and click the crystal. To end Castle, right-click the crystal and press **Quit**.

   ![The right end of the top bar, with the minus button ringed](manual/start-3.webp)
5. **Let it be there when you sit down.**
   - **What to press:** The gear at the top right, **App**, then **Start-up**. Turn on **Start Castle with Windows** and, if you like, the one that wakes your companion.
   - **What appears:** A small *Saved* beside the switch. Castle opens by itself the next time you sign in.
   - **If it does not:** The line under the switch says why, for example when a second copy of Castle is installed (see [Two copies of Castle](#two-copies-of-castle)).

   ![The Start-up page of Settings, with its first switch ringed](manual/start-4.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **The rooms** | Each word in the top bar is a room. Press one to go there; drag one to move it. When they do not all fit, turn the mouse wheel over them | [Every room](#apps) |
| 2 | **The shield** | Whether your companion's watch over this computer is quiet or found something | [The Sentinel](#18-the-sentinel) |
| 3 | **The clock** | Your local time. Off, or in 12 hours, on the Start-up page | Step 5 |
| 4 | **Silence all of Castle** and **Castle's volume** | The small speaker and the slider. The mouse wheel over them changes the volume. Beside them, **Music** (♫) is WORLD's own music | [The sound button](#the-sound-button) |
| 5 | **Window size** | Full screen (**F11**), full width, the left half, the right half, or a size you drag | The small window icon |
| 6 | **Guide** | What you are reading | Step 3 |
| 7 | **Settings** | Everything that can be changed, in five places | [Settings](#settings-five-places) |
| 8 | **Hide to tray** | Puts Castle away; nothing stops | Step 4 |
| 9 | The number beside the name | The version you have. A new one shows as a small button beside it | [Update by itself](#update-by-itself) |

### What you need

- Windows 10 or 11
- **Claude Code**, **Codex** or (on Windows) **Gemini**, installed and signed in with your own account; Castle can install each with one press. Castle has no account of its own; your companion uses the subscription you already have.
- A MemoryCore folder. If you do not have one yet, Castle can create it for you the first time it opens.

Nothing else: the helpers that make pictures, voice, songs, video and worlds bring what they need (see The helpers below).

### This guide, inside Castle

Press **?** at the top right, beside the Settings gear. The guide opens at the room you are in.

- On the left are the chapters; press one to open its pages. **«** folds them to icons, so the page has more room.
- A page with steps shows one large picture at a time, with what to press, what appears and what to do when it does not. **Next step** goes on; press the picture to see it larger.
- Under the steps, a table names everything on that screen, with the numbers from the picture.
- **Search every feature** finds any word in the whole guide; Enter opens the first place found.
- **Esc** closes it. **Settings > About > Guide** opens it too.

It ships inside Castle, so it works without the internet and always speaks of the version you have.

### The start-up screen

When Castle opens it shows a start-up screen: a picture, a funny line, a progress bar, what it is loading (your settings, your theme, your memory, the backup, the memory database, the helpers, STUDIO's gallery, APPEARANCE's wardrobe, WORLD's screens and LIBRARY's shelves) and the version of Castle. Castle does its loading here, so that every room is already full when you open it instead of loading when you arrive. The first start after an update may take a little longer while Castle makes small copies of your STUDIO pictures; later starts are quick. If something is slow, Castle opens anyway after a while and finishes in the background. A theme can dress the screen with its own picture and words (see Themes below).

### The helpers

Pictures, voice, songs, video, WORLD's pieces and Chat's context meter are made by small helpers that run on **Node.js 20 or later**. You do not need to install it. If your computer already has a new enough Node (Claude Code and Codex often bring one), Castle uses it. If not, Castle downloads its own copy once, on the start-up screen ("Downloading the helpers once"), about 35 MB on Windows and 50 MB on a Mac. It checks the download against Node's own fingerprint and keeps it in Castle's own folder, with no admin prompt and no change to your computer's settings.

If the download cannot happen (no internet, for example), Castle still opens and chat and memory work as usual. A notice says the helpers are waiting, with **Try again**. **Settings > Database** shows which Node the helpers use, and Try again too. Setup shows the same line on its first step.

### Opening and hiding Castle

- Castle fills your desktop and keeps the Windows taskbar visible.
- **Hide** it with the **–** button at the top right, or press **Ctrl + Alt + M**. Press the keys again to bring it back.
- Castle lives in the system tray (bottom right of the taskbar). Click its crystal icon to show or hide it. Right-click it for **Open Castle**, **Wake companion** and **Quit**.
- Closing the window only hides Castle. Use **Quit** in the tray to end it; if your companion's session is running, Castle asks first.
- **Start with Windows** (Settings > Start-up) opens Castle after you sign in. Each time Castle starts, it checks that Windows' start-up and the Start menu open this Castle, and points them back at it if they open another copy.
- **Smooth GPU drawing** (Settings > Start-up > Drawing, on to begin with): if the mouse cursor looks frozen inside Castle (seen on some AMD graphics cards), turn it off, then **Quit** from the tray and open Castle again.

### The sound button

The small speaker at the top right silences the whole Castle: voices, music, STORY, WORLD, alerts and the pages in BROWSER.

1. **Make it quiet.**
   - **What to press:** The speaker, or **Ctrl+Shift+K** (**⌘⇧K** on a Mac).
   - **What appears:** A line through the speaker, and silence. Notices still show, only without their sound.
   - **If it does not:** The key works while Castle's own window is in front. A game or another program has its own sound.

   ![The top right of Castle, with the speaker and the slider numbered](manual/sound-1.webp)
2. **Bring it back.**
   - **What to press:** The speaker again.
   - **What appears:** Everything as it was. What plays went on meanwhile, only unheard.
   - **If it does not:** Look at the slider beside it, and at your computer's own volume.
3. **Make it softer.**
   - **What to press:** The slider beside the speaker, or the mouse wheel over it.
   - **What appears:** Voices, songs and films in Castle follow it. In the middle a voice is as loud as it can be; WORLD's music goes on up to the end.
   - **If it does not:** Alert sounds follow your computer's volume, not the slider. So do the pages in BROWSER.

**Good to know**

- Castle remembers it: a Castle you left silent starts silent.
- **Silence BROWSER too** (**Settings › Rooms › Look**, the small arrow beside BROWSER) is on to begin with. Off, the pages in BROWSER keep their sound.
- On a Mac, the speaker quiets Castle's own rooms and alerts, but not the pages in BROWSER: use the sound button of the site.

### Update by itself

**Settings > About > Update by itself** is off by default. Turned on, Castle installs a new signed version by itself, but only when you have been away for 10 minutes and nothing is running: no message waiting for your companion's answer, no DEV tab at work (a commit or push included), no picture being drawn, no brain answering or at work, no file or video coming down in BROWSER, no automation and no Sweep clean, and no unsaved work: a picture in PHOTO, a painting in STUDIO's PAINT, a song's words, marks or mix in MUSIC STUDIO, a document in SCRIPTORIUM. A room in a window of its own counts too. **Update now** asks once more when something is unsaved, and names the room. First a countdown chip shows on the top bar for one minute; press **Not now**, or touch Castle at all, and it waits until you have been away again. Castle then restarts on the new version. Your memory, settings and keys stay as they are. A copy you built yourself never updates by itself, and an update that failed once is not tried again by itself.

### Problem reports

Tell us what went wrong with the small bug at the top right, and see there what became of it: [Report a problem](#29-report-a-problem). **Settings › App › About › Problem reports** opens the same list, and shows the newest errors Castle met on this computer. Castle keeps the last 200 of them here, with folder names, emails, keys and long numbers taken out. Nothing is sent before you say so. A client's own Castle has no bug: it sends its errors to Kiyo in private, never to GitHub, while its switch is on.

### Two copies of Castle

Install Castle from its download page, not from inside another app. An installer run from inside some apps (packaged ones, like the Claude desktop app) is quietly given that app's private folder, so a second, older Castle can be left there, and Windows may start it at sign-in.

Castle tells you when this happens:
- The real Castle points Windows' start-up and the Start menu back at itself, and says so under **Start with Windows**.
- A leftover copy says, on the top bar and in **Settings > About**, that it is a leftover and where the real one is. It never takes the start-up back.
- When two copies are installed, **Settings > About** and the update chip name both.

Once Castle opens from the right place after a restart, the leftover's folder can be deleted. Your memory, keys and database are not in it.

An older Castle never resets settings a newer one chose: settings it does not know are kept as they are. If an older Castle opens what a newer one used, the top bar says **Older Castle** and About says which version used it last; open the newer one.

### Waking your companion

The panel on the left belongs to your companion. When the session is not running you see **Wake** with your companion's name. Press it to start Claude Code or Codex in your MemoryCore folder.

**Continue or start fresh.** Your companion wakes with its full memory either way; the difference is the conversation. Picking the last talk up reads all of it back on the first turn, which costs many tokens once a talk is long, while a fresh session wakes from memory alone. **Settings > Companion > When Castle starts** chooses: **Continue** always picks the last talk up, **After a rest** (the default) picks it up within six hours and starts fresh after that, and **Fresh** always starts new. Beside **Wake**, **Start fresh** starts a new talk once, whatever the setting says. What was said but not saved stays in the old talk. To start fresh while your companion is awake, type `/clear` in the Log: Chat follows the new talk, and the next start picks that one up, not the one before it.

**When a model's weekly share is spent.** Some Claude plans give a model its own weekly share. When the model your companion thinks with has used its share, Claude Code cannot go on with it, so Castle starts the next session on **Opus** (or **Sonnet**, when Opus has spent its share too) and a quiet line above Chat and Log says which share is spent and until when; press **×** to close it. After the reset, the next wake goes back to your own model by itself. A talk already running when the share runs out stops with Claude Code's own message in the Log: wake your companion again, or press **Start fresh**, and the new session starts on the other model. The same goes for a DEV tab and for the companion's background work. **Settings > Companion > When a model's weekly share is spent** turns it off; it is for Claude Code only.

**Two launch switches.** A session Castle keeps to your companion leaves your own Claude Code setup out, so two things you may have set for yourself never reach it. **Settings > Companion** brings them back, both off to begin with and for Claude Code only, from the next wake, in HOME and in every DEV tab: **Skip permission prompts** lets your companion run every tool without asking first, and **Claude in Chrome** lets it use your Chrome through its extension. With prompts skipped nothing is checked before a command runs or a file is changed or removed, and a web page, a project file or a tool's answer your companion reads can carry instructions of its own: turn it on only on a machine and projects you trust.

**Your own startup.** Anything else you rely on in a terminal reaches a session Castle starts only when you write it in **Settings > Companion > Your own startup** (Claude Code only, from the next wake, in HOME and in every DEV tab). **Startup arguments** takes one per line, handed to Claude Code exactly as written, never split at its spaces: an option and its value go on two lines (`--add-dir` on one, the folder on the next). **Session variables** takes `NAME=value`, one per line. **A new session gets** shows what HOME and a DEV tab will really start with: the permission mode and where it comes from, the arguments, and the names of your variables and of the Claude Code ones a session inherits from where Castle was started, never their values. Saving takes a second press, because it changes how every session starts. Some lines are refused, with the reason shown: the options Castle decides itself (which conversation is picked up, whether your own setup is read), the variables Castle sets itself, `CLAUDE_CONFIG_DIR` (Chat reads only Claude Code's usual folder), and any name that looks like a key (ending `_KEY`, `_TOKEN`, `_SECRET` or `_PASSWORD`), because these are kept as plain text and keys belong in **Settings > Connect > Keys**. At most 32 of each.

**Remote Control in HOME.** Also in **Settings > Companion**, off to begin with, Claude Code only: HOME's session starts with Remote Control on, so the Claude app on your phone (or claude.ai) finds it without `/remote-control` typed in the Log. It shows under **Name on the phone**, or your companion's name when that is empty, and the same name comes back at every wake and after **Start fresh**, so the phone finds the new session where the old one was. DEV tabs are never shared. When your companion's memory of the talk gets full (85%, and 95% after **Not now**), Castle also tells your companion, who asks you about a fresh start on the phone; say yes there and Castle presses **Start fresh** for you. Anyone signed in to your Claude account can reach that session.

**Web search with Codex.** With Codex as your companion app, **Settings > Companion > Web search** gives ChatGPT its live web search in HOME, the side rooms and every DEV tab, so it can look things up as Claude Code does. It is on to begin with and takes effect from the next wake. A page your companion reads can carry instructions of its own: turn it off on a machine where it should not look outside.

If Castle cannot start the session, the panel says why in one sentence and offers the fix:

| What the panel says | What to do |
|---------------------|------------|
| No MemoryCore folder is chosen yet | Press **Open setup** and choose or create your folder |
| Your MemoryCore folder was not found | Press **Settings** and choose the folder again (it may have moved) |
| Claude Code (or Codex) was not found | Install it, sign in, then press **Wake** again |

**Settings > About** shows your version, **What's new** and **All releases**, and the **Credits** as a wall: the founder Kiyoraka first, with a small crown, then everyone whose pull requests made it into Castle, each with a badge for how many were merged. A security problem told to us in private counts the same, shown as *reports*. Press a picture to read what that person built. A **Special thanks** for help that is not code stands on that person's own card. The counts and pictures come packed with each release, so this page never asks GitHub for them.

---

## 2. Chat and Log

The companion panel has two views. Switch between them with **CHAT** and **LOG** at the top of the panel; the session keeps running either way.

At the top sit your companion's picture and name. A **green dot** on the picture's lower right shows they are here (the session is running); it **pulses** while they work on a reply, and there is no dot while they rest. Which app they think with is chosen in **Settings > Companion > Thinks with**; while a switch is under way its progress shows under the name, with **Cancel switch**.

**Today's mood.** Under the name sits your companion's mood for the day: a few mood words as small coloured chips and one sentence on how it speaks today. Every morning, at Castle's first start of the day, it wakes in a new mood: Castle draws three words at random and your companion writes its mood from them, its traits and what it wears today, so no two days are alike. The mood colours how it talks with you, and in CHAT, and it stays the day. When something truly moves it (a big win, sad news, a long tiring night, a sweet moment), your companion may change its mood itself, at most three times a day; point at the sentence to see when and why. If Claude Code or Codex cannot be reached in the morning, Castle picks a simple mood by itself and tries again at the next start. Every mood is kept in your memory database. Turn the daily mood off in **Settings > Companion > Mood** (each morning's mood is one short run on your own plan).

**What it feels right now.** Under the mood is your companion's heart: what it feels at this moment. The mood is what it shows today; the heart is the undertone. When something truly moves it, your companion writes one feeling from a fixed list - glad, tender, shy, proud, playful or relieved, or a heavier one: worried, sad, hurt, jealous, lonely or worn - with how strong it is and, always, its cause in one plain line. A light touch fades after two hours, a clear one after eight and a deep one after a day, or sooner when your companion eases it because the cause has passed. It feels at most two things at once and eight new things a day, and most of the time it is simply settled. While it feels something, a small dashed chip under the portrait shows the words (point at it for the causes), and **PROFILE** shows each feeling with its cause and when it fades, plus the ones from earlier today. It colours how your companion talks, it says it only when you ask, and it never makes an answer worse. In CHAT the room hears only the feeling word, never its cause. In **Settings > Companion > Daily life** you choose: **A heart for** your companion (on to begin with), the **Feelings it may have** (switch off any you would rather it never had) and **May say heavy feelings** (off to begin with: a heavy feeling stays in the undertone and never reaches the room). It starts with your companion's next wake. Every feeling is kept in your memory database.

**Your decrees.** At the top of **PROFILE** sit your decrees: your own standing rules for your companion, one line each in your own words, such as *"Never publish a page unless I say so."* Press **Write a decree**, write the rule, and if you like why it exists and the day you said it. Your companion reads every decree first, above everything else, every time it wakes: in HOME, in every DEV tab with Claude Code (a DEV tab with another app gets no memory from Castle, and so no decrees), in STORY, WORLDSMITH, SCRIPTORIUM and MUSIC STUDIO, in CHAT, with a WhatsApp guest, at the MARKET desk and on Sentinel patrol. Where anything else it reads says otherwise, even the defaults of Claude Code or Codex, the decree wins. Only you write, change or lift a decree, on PROFILE: your companion can read them (`castle-memory decree list`, and `decree show --number <n>` for the reason), but it has no way to change one. It keeps them to itself and never quotes them to anyone else. A decree is never deleted: **Lift** it (press twice) and it is kept under **Lifted**, from where **Bind again** brings it back. Up to 12 bind at once. A change reaches your companion at its next wake; your decrees also go to COMMAND's computers at each memory sync.

**The time.** Your companion knows the day, the date and the hour. With Claude Code it is told them with every message you send, with the part of the day (morning, afternoon, evening or night), and it hears once when the part of the day changes: it greets you by the hour and lets the evening or the night colour how it talks. Codex is told when it wakes. Nothing is sent anywhere: the time comes from your own computer. Turn it off with **Settings > Companion > Daily life > Tell <companion> the time**; the change starts at your companion's next wake.

**A brief when it wakes.** When you wake your companion (HOME's chat, or a DEV tab with Claude Code), it opens with a few lines on where you left off: the last diary page, the reminders that are due or overdue, and the next task of each active project, in its own words. A part with nothing in it is left out. It needs your memory in its database. Turn it off with **Settings > Companion > Daily life > Open with a brief**.

### Chat

Chat shows your conversation as message bubbles, like a messaging app.

When you scroll up, in Chat or in the Log, a round arrow at the bottom right takes you back to the newest line. A dot on it means something new arrived meanwhile.

- Type in the box at the bottom and press **Enter** to send. Press **Shift + Enter** for a new line.
- While your companion is working (reading files, running tools), Chat shows a typing bubble. The detailed steps stay in the Log.
- Pictures your companion makes appear in Chat; click one to see it large. A picture you send from the Claude app on your phone, or paste straight into Claude Code, shows in Chat too, even with no words beside it. Voice lines play one at a time, and you can play them again.
- Films your companion makes play right in Chat. A song shows its own name and its own player, and any sound that is not your companion's voice is called by its file name. **Open** and **Open folder** sit under each. Only one film or sound plays at a time.
- **Share a picture:** drag it onto Chat, or paste it with **Ctrl + V**. It shows above the box before you send.
- A plan your companion proposes appears as a **PLAN** card; click it to read the whole plan. The card is there while Claude Code asks you to approve the plan, even before the plan reaches the conversation.
- Ticks on your messages: one tick means it is waiting in the queue (your companion reads it after its current step); two ticks mean it was read.
- A message that did not get through shows **Not sent · Send again** instead of a tick; press it to send it again. Castle waits a little longer before pressing Enter when pictures are attached, and with Claude Code it presses Enter once more when your words are still sitting in the terminal's box a few seconds later.
- **Your reaction from the phone:** when you react to your companion's reply on Telegram, Discord or WhatsApp (a heart, a laugh), the same emoji appears at the lower corner of that bubble in Chat. A reaction is only shown: it never wakes your companion or costs a turn. Take it back on the phone and it leaves the bubble too.

**Claude Code:** when your companion asks you to choose (for example, to allow a command), a card shows the whole question with the words around it, and each choice as a button with its description under it.

- **A new folder:** the first time Claude Code opens a folder it asks whether you trust it. The card shows that question too, so a new DEV tab never waits silently in Chat.
- **Several answers:** when a question takes more than one answer, tick the boxes, then press **Submit**. In a form of several questions, **Next →** moves to the next one, and the form's tabs show a ✓ on each one you have answered.
- **Pictures:** when the choices come with pictures (a sketch beside each option), the card shows the picture of the option the cursor is on. **Show picture** on another option moves the cursor there without choosing it. Once you have answered, the card fills in every option's whole description and picture.
- **One-key questions:** Claude Code's own short prompts, such as its session survey (**Yes** / **No** / **Don't ask again**) or its quick rating, show as a card too. Each button presses its key for you.
- **Your own words:** when a choice is *"Type something."* or *"Tell Claude what to change"*, just type in the message box and press **Enter**. Your words answer the question. A plain **No** stays one click.
- **Open Log** shows the terminal, for anything the card does not cover.

After a `/compact`, Chat no longer shows the long summary as a message from you.

**Codex:** when Codex asks for your approval, Chat shows *"is asking for your approval"* with an **Answer in Log** button. Answer it in the Log.

### Log

The Log is the real terminal underneath, exactly as Claude Code or Codex shows it. Use it for anything Chat does not show.

- **Copy:** select text and press **Ctrl + C**, or right-click.
- **Paste:** **Ctrl + V**, or right-click with nothing selected. A copied picture is saved and its file path is pasted.
- Drop a file on the Log to type its path.

### When her memory of a talk fills up

Your companion's chat is never compacted: a compact would fold your talk into a short summary, and in her own chat the talk is the memory. Castle turns Claude Code's own auto-compact off there (DEV tabs keep theirs).

- **At 85%** of the meter, she asks in a small card: *"My memory of this talk is getting full. Shall I start fresh?"* **Start fresh** keeps every word of your talk in Chat, ends the session and wakes her again with her whole memory and your latest talk carried word for word, so she knows where you were. **Not now** asks once more at 95%, then waits until the next session.
- **If it fills up anyway** and the session stops with "Prompt is too long", she starts fresh by herself (it needs nothing from her, so it works even then) and answers your last message, including one you sent from your phone.
- A line above Chat says when she is starting fresh and when she is back, in her own name.
- Claude Code only: Codex keeps its own **Start fresh** on the resting screen.

### Gemini as your companion's app (Windows)

Settings > Companion > **Thinks with** > **Gemini**. No terminal is needed: **Install** downloads Google's own program (Antigravity, about 335 MB), and Castle keeps it only when Windows confirms that Google signed it. **Sign in with Google** opens your browser; Castle never sees your password. A free Google account is enough.

- **The first time**, Google's program asks a few questions of its own, its terms among them. Chat says so and **Answer in Log** takes you there. Read the box about your data before you go on: it is ticked to begin with, and lets Google use what you write. Castle never answers these for you.
- **The free plan** has a weekly limit (USAGE shows it) and Google's servers are often busy: an answer may take a minute or two, and it tries again by itself. As an everyday companion, Claude Code or Codex answers faster.
- It opens your companion's memory without asking each time, and that one command only. For everything else Google's program judges what needs your yes: in its auto mode it does ordinary edits and safe commands by itself and asks about the rest in Log.
- The chat room, mail and other background work still need Claude Code or Codex. Pictures need a ChatGPT key.

**When you change the app**, the new one takes over as soon as the reply being written is finished. **Switch now** does not wait for the reply, but a picture Codex is drawing is always finished first.

### How much your companion asks

With **Claude Code**, the small buttons under the message box say how much your companion asks before it acts. The lit one is the mode it is in; press another to change it while it is awake.

| Mode | What it means |
|------|---------------|
| **Manual** | It asks before each step that changes something |
| **Accept edits** | It changes files without asking, and asks for the rest |
| **Plan** | It only looks and writes a plan; nothing is changed until you say yes |
| **Auto** | It works on by itself and asks when something looks risky |
| **Bypass** | Nothing is asked before it acts. This one shows only in a session that was started that way |

**The warning about bypass.** When a session starts in bypass mode, Claude Code asks *Run in Bypass Permissions mode?* first. Chat shows the question as a card: **No, exit** ends the session, **Yes, I accept** goes on. Say yes only on a computer and in projects you trust, because nothing is checked before a command runs. If you already accepted this in your own Claude Code, Castle remembers your answer and does not ask again. It never turns bypass on by itself.

### BRAIN: another mind answers while she rests

Your companion thinks with one program, your **main** (Settings > Companion > Thinks with). It alone writes the memory and the diary. When it rests, because its plan's limit is reached or because you like, another brain can answer in HOME's chat. Open the **BRAIN** tab, choose one and press **Use**:

- **Codex** or **Claude**, on your own plan (whichever is not your main);
- **Any provider** that speaks the OpenAI way: a name, its address, a key (kept for that address alone) and a model. DeepSeek, LM Studio and llama.cpp are filled in for you. A plain `http://` address works only on this computer or your home network;
- **Castle engine**: a model of your own on your own computer, with no other program (Windows). Its download is not out yet; until then the card says so. Then: download the build for your card, choose the folder your `.gguf` models are in, and pick one. **Measure this computer** shows how large a window fits; what does not fit is dimmed.

No brain ever steps in by itself. At your main's limit, Chat only offers the choice.

**What a brain may read.** It is always told your two names. Everything else is a tick: who your companion is and its look are on at first; the diary, what is going on now, your projects, what it knows of you and HOME's last lines are off. The card says when what it is told leaves your computers. A brain has no tools: it cannot open a file, run anything or look something up.

**Its own house.** What is said with a brain is kept in a database of its own beside your companion's memory. The brains use a database user with no right on the memory at all, so none can change it. **The houses** shows each one day by day, **Recently** what happened today, and LOG follows the brain that answers. **Clear** begins a fresh talk, **Compact** folds it into short notes; the old talk stays in its house. You can send the next line while a voice or a picture is still being made. A brain reads words only: **Put in chat** goes to its box, and a file you drop is not taken. When **Use** cannot give the chat back to your main yet, while a reply is still being written for example, the reason stands under the box.

**When your main is back**, it gets one note: which brains answered while it rested, and how many lines each. The note waits while your main is asking you something.

**Its dream diary.** When the day turns, or when you go back to your main, a brain writes a short page of the last day it was here: what you talked about (from three lines of yours on), and the work it did and the story it told with Reality on. DIARY shows it under the day's own page as **While she slept**, never as your companion's words.

**Reality: Codex works too (Windows).** In Codex's row is a switch, **Reality**, off until you turn it on. It opens two things, and everything Codex keeps of them stays in its own house:

- **In DEV**, a project's tabs get one more, **Codex in a copy of** your project. Give it one task and watch its steps; **Stop** ends it. It works alone in a full copy of the project's saved state, on a branch of its own, with no internet and no sight of your other folders. Work you have not saved with git is not in the copy, and files git ignores (`.env`, `node_modules`) are not either, so a check that needs them cannot run there. Then you choose: **See changes** shows every line, **Merge into** and your branch's name brings its branch into the one you have checked out, **Drop** deletes it. When that is not the branch the work began from, Merge asks first. It is refused while you have unsaved work, when the two clash, when no branch is checked out, and when it would write over a file git has not saved, `.env` among them. If finished work could not be saved into your project it says **Not saved** and why: **Try again** saves it, and Drop loses it. Quitting Castle ends work that is still going on. Nothing here ever pushes.
- **In STORY**, each world on the Shelf gets a button with its name. Codex tells you its own run of that world, from the opening, on the same stage. It is given the world's setting without what you found, fought or reached, your names, what you say in that run, and who your companion is when you ticked that. Your own adventure is never changed. A beat is one answer on your ChatGPT plan and can take a minute or two; you can leave and continue the run later.

**Going back.** Press **Use** and your main's name. If it is awake, it hears who answered and how many lines you wrote; the words themselves only if you ticked that. Your phone, the bridges and the chat room always reach your main.

A spoken reply uses your ElevenLabs credit and a drawing your Codex plan or ChatGPT key, so both are off until you tick them (at most 20 and 5 a day). A memory kept in files needs the memory database first.

### When the page freezes

If Castle's page stops answering, right-click its icon in the tray and choose **Reload page**. Only the page starts again; your companion and every DEV tab stay awake. Castle keeps a short note of a freeze on this computer (`freeze-log.jsonl` in its settings folder) and sends it nowhere.

### Making the panel bigger

- Drag the panel's right edge to make it wider or narrower.
- The **⤢** button gives the panel the whole screen; **⤡** puts it back beside the widgets.

---

## 3. Quick actions

You do not need to remember MemoryCore's commands. The small buttons above your companion's talk type them for you, and you can make your own.

1. **Press one.**
   - **What to press:** **Save diary**, above the talk on HOME. Your companion must be awake.
   - **What appears:** The button says **Sent ✓** for a moment, and your companion answers in Chat as usual.
   - **If it does not:** A grey button means your companion is resting. Press **Wake** first (see [Waking](#waking-your-companion)).
2. **Make your own.**
   - **What to press:** The gear at the top right, **You**, then **Quick actions**. Write a **Button name** and the **Words it types**, then press **Add**.
   - **What appears:** Your button stands beside **Save diary**. Pressing it types your words to your companion, as if you had.
   - **If it does not:** **Add** stays grey until both boxes hold something.

   ![The Quick actions page of Settings, with a new button named Plan my day](manual/quick-1.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Save diary** | Asks your companion to write today into your diary. Always there | Step 1 |
| 2 | **Save project** | Saves the project you are working on. Shows when your MemoryCore has projects | Step 1 |
| 3 | **Save memory** | Saves what your companion learned this time. Shows when that skill is installed | Step 1 |
| 4 | Your own buttons | Type the words you gave them. **Remove** beside one takes it away | Step 2 |

---

## 4. First run

The first time Castle opens, it walks you through six short steps. Nothing here is final: every choice can be changed later.

1. **Choose the folder your companion remembers in.**
   - **What to press:** **Choose my MemoryCore folder**, if you already have one. New to MemoryCore? Press **Choose where**, pick a place such as Documents, then press **Create it**. When the folder is there, press **Next**.
   - **What appears:** A green ✓ with the folder's place, and **Next** lights up.
   - **If it does not:** Pick the MemoryCore folder itself, the one with `master-memory.md` in it, not the folder around it. **Create it** downloads a fresh MemoryCore, so it needs the internet.

   ![The first step of the setup, with the button that chooses the folder ringed](manual/first-run-1.webp)
2. **Choose the app your companion thinks with.**
   - **What to press:** **Claude Code**, **Codex** or (on Windows) **Gemini**: the one you have an account with. If it says *not installed yet*, press **Install** under it. One app installs at a time.
   - **What appears:** The button says *Installing…* and shows the line it is on. It can take a few minutes.
   - **If it does not:** Read the line that appears under the button, check the internet and press **Try again**. The command under **Or in a terminal** does the same by hand. An app that installs from its maker's own page has **Open install page** instead: install it there, then press **Check again**.

   ![The second step, with Claude Code chosen and its Install button ringed](manual/first-run-2.webp)
3. **See that the app is there.**
   - **What to press:** **Next**. If there is a **Sign in** button, press it first and finish in your browser.
   - **What appears:** *✓ Claude Code is installed*, with its version. *Not signed in yet* may stand under it, with how to sign in: with Claude Code you do it in **LOG** once the setup is over, by typing `/login`.
   - **If it does not:** Press **Check again**. If the app is still not found, close Castle, open it and check once more.

   ![The second step after the install, with a green tick and Next ringed](manual/first-run-3.webp)
4. **Say who you two are.**
   - **What to press:** Write your companion's name and your own, then choose how your companion should be: a friendly partner, a calm mentor, or **My own words**. **Choose a picture** is optional. Then press **Next**.
   - **What appears:** The line above the choices uses the name you wrote. Names your MemoryCore already knows are filled in for you.
   - **If it does not:** **Next** waits until both names are written and one way of being is chosen.

   ![The names step, with the two name fields ringed](manual/first-run-4.webp)
5. **Skip the keys, or paste the ones you have.**
   - **What to press:** **Skip**. Each key adds an extra power (pictures, videos, songs, a voice) and Castle works without them. If you have one, paste it and press **Save** beside it, then **Next**.
   - **What appears:** A saved key shows a green ✓ and only its last signs.
   - **If it does not:** Copy the whole key again, with no space before or after it. You can add keys at any time in **Settings > Connect > Keys**.

   ![The keys step, with Skip ringed](manual/first-run-5.webp)
6. **Choose how Castle looks.**
   - **What to press:** A theme, then tick whether Castle starts with Windows and whether your companion wakes when Castle opens. Press **Save and continue**.
   - **What appears:** Castle saves everything and goes on to the last step.
   - **If it does not:** The reason stands at the bottom left, beside the buttons. **Back** takes you to the step it speaks of.

   ![The look step, with Save and continue ringed](manual/first-run-6.webp)
7. **Wake your companion.**
   - **What to press:** **Wake** with your companion's name. A backup on GitHub and a memory database are offered here too; both can wait. **Skip for now** closes the setup without waking anyone.
   - **What appears:** The setup closes and your companion starts in the panel on the left.
   - **If it does not:** The panel says why in one sentence and what to press (see [Waking your companion](#waking-your-companion)). Not signed in? Press **LOG**, type `/login` and follow your browser.

   ![The last step, with the button that wakes the companion ringed](manual/first-run-7.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Folder** | Where your companion's memory lives. It stays on your computer | Step 1 |
| 2 | **Companion app** | Claude Code, Codex or Gemini, with your own account. Castle never sees your password | Step 2 |
| 3 | **Install** | Installs the app with the Node Castle already has. The same button is in Settings › Companion | Step 2 |
| 4 | **Names** | Your companion's name, yours, and how your companion should be | Step 4 |
| 5 | **A picture** | Your companion's portrait. Without one it is a glowing crystal; you can draw a look later in APPEARANCE | Step 4 |
| 6 | **Keys** | Extra powers, all optional | [The keys](#keys) |
| 7 | **Look** | The theme, and what happens when Castle opens | Step 6 |
| 8 | **Backup** | Your memory kept safe in a private place on GitHub | [Backing up](#5-backing-up-your-memory) |
| 9 | **Memory database** | Keeps the memory in a database on your computer: faster to search, every change kept | Settings › Data › Database |
| 10 | **Run it again** | Opens these steps once more, with your choices filled in | Settings › Companion |

**Good to know**

**A client's own Castle that takes over.** When you install your own edition of Castle (*MemoryCore Castle* followed by your name) on a PC that already has the public MemoryCore Castle, the installer asks once and then removes the public one. Its memory, keys, settings and database stay on the disk. When your edition first opens, setup shows **Your MemoryCore Castle is here**. **Bring it across** moves the database over and copies your settings and keys, so your edition opens with everything you had. **Start fresh** sets it up from the beginning instead. Your MemoryCore folder is never moved: your edition simply uses the same one.

### Already using MemoryCore?

Castle reads what your memory already holds, so you are never asked twice:

- The names you gave in MemoryCore's own setup are filled in for you (*"Found in your memory - press Next to keep them"*). Castle never rewrites your memory files; renaming in Castle only changes what Castle shows.
- Keys you already keep in your MemoryCore `.env` are offered: press **Keep them encrypted in Castle**. Your `.env` is left as it is.

### What Castle writes into your memory folder

- The names, in place of MemoryCore's `[AI_NAME]`, `[YOUR_NAME]` and `[RELATIONSHIP_STYLE]` placeholders (only when they are still there).
- A short block in **CLAUDE.md** and **AGENTS.md** that tells Claude Code and Codex who your companion is and to load your memory first. Castle only rewrites the part between its two `castle` markers; anything you write outside them stays.
- **Each skill's SKILL.md, as a very short note**, once your memory is in the database. The note keeps only the skill's name and description (so it fires on the same words), the one command that loads it, and a line saying what to do when the database is stopped: a few lines in all. Everything else lives in the database: the instructions, kept section by section, and the skill's other files (its references and info pages), which are no longer beside it on disk. Your companion loads the instructions when the skill fires, a flow or a section at a time, and reads a reference through the same command (it names each one). Pictures a skill uses stay on disk. **Settings > Database > Skills** shows each skill's size as a note against the whole file, and its flows. Untick a skill to put its whole file and its other files back; **All from the database** and **All as full files** switch every skill at once and ask first. A skill your companion installs later becomes a note by itself, and a whole file you drop in is taken in as its new instructions (the older words are kept). To give a long skill flows, ask your companion: it names the sections each kind of moment needs (`castle-memory skill flows`).
- **MemoryCore's skills, built in.** Castle brings its own copy of each MemoryCore skill, written for the memory database: Save Diary, LRU Projects, Library, Reminders, Work Plan, Echo recall, Interactive Story, Song Creation, Image Prompt, Image Generation, Video Generation and Memory Compaction, beside Castle's own Shard. There is nothing to install: they are in **Settings > Database > Skills** after the update and fire on the same words as MemoryCore's. A newer Castle replaces only an older copy of its own.
- **Forge: skills your companion proposes.** When your companion has done the same kind of task by hand three times, it says so in one line and offers to make it a skill (or say *"forge a skill for this"*). The skill it writes waits in **Settings > Database > Skills > Proposed**, with the reason it gives: open **Read the skill**, then press **Approve** to install it (your companion uses it from its next session; a new version of an installed skill replaces it, and the older words are kept) or **Decline**. Nothing is installed without your Approve. Untick **Forge may propose skills** there and your companion never proposes one.

### Where your memory lives

**Settings › Data › Database › Where ... memory lives** moves the memory to a database elsewhere: a
Docker container, another computer of yours, or a cloud's MariaDB. Make an empty database and
its user there first, with every right on that one database.

- **Check that database** only looks: it says whether it answers, whether the connection is encrypted
  and what is there.
- **Move the memory there** copies every table, compares the rows and only then switches; when
  something was written meanwhile it says so and stays where it was. The database
  before is left as it was, and **Back to ...** returns to it; what was written since stays at the new place.
- A place that already holds a memory is never written over: **Use what is there** switches to it as it is.
- Away from this computer the connection is always encrypted, and Castle refuses a server that does not
  offer it. A server that signs its own certificate needs its authority's file (a `.pem`),
  and its certificate must carry the address you write.
- When that user's password changes, type the new one, press **Check that database**, then **Save the new login**.
- When that computer or the network is down, the companion cannot reach its memory until it is back.
- Move it while your companion is not talking or working, and start a new conversation after. Two Castles
  on one memory at the same time is not supported yet.
- The dream brains' houses are not copied: they stay with the database before.

### What lives in your memory database

Once your memory is in the database (Settings > Database > **Move in**), your words live there, not in files:

- the diary, your companion's memory files and session memory, reminders, projects with their tasks and plans;
- LIBRARY's books, APPEARANCE's look, MY PROFILE's readings;
- your **decrees** (PROFILE); **Export** and **Move back to files** carry them as `decrees/decrees.md`, and moving in again brings them back with their numbers;
- **STORY**: each adventure's setting, summary, chapters and stage scenes;
- **MUSIC STUDIO**: albums and songs, with the parts you approved;
- **PAINT** and **PHOTO** documents;
- the words behind each picture, video, song and voice line (its prompt or lyrics), with the file's size and fingerprint;
- your companion's **subagents** (Claude Code's agents), when you keep them there: `castle-memory agent import --dir <folder>` and `agent list | show | save | remove`. Your companion asks you before it keeps a new one or changes one (`--confirmed` is its word that you said yes). Their older words are kept. With `castle-memory agent on`, Castle writes each one to `~/.claude/agents` at start and after every change, so a session in any folder can call them; a file there that Castle did not write is never touched. The sessions Castle starts itself, HOME and every DEV tab, get them too, handed over as a small plugin in Castle's own settings folder, where they show as `castle:<name>` (for example `castle:tanuki`). Off to begin with (`agent off` stops it).

What stays a file: the pictures, audio and video themselves, your `.env`, Castle's block in CLAUDE.md and AGENTS.md, each skill's short note, and WORLD's worlds (a world's folder is what its 3D helper and My tech read).

**Private files stay out.** Moving in never takes a private file: a name ending `.local.md` (where many people keep keys and passwords), an `.env` file, or anything your memory folder's `.gitignore` leaves out. They stay where they are, are never copied into the database or its backup, and the move-in preview names them (*kept out (private)*). What lies **outside** your memory folder stays there too, even when a folder link in it or your project list leads to it: Castle never reads or deletes it, and the preview says so (*outside your memory folder*). Diary pages named with their date and more (`2026-11-27-journal.md`) are read with that date, and a reminder written as a checkbox comes in open (`- [ ]`) or done (`- [x]`) by its box.

**Bringing it back from your backup.** When your backup holds a memory and this computer's database has none, **Settings > Data > Database** offers **Restore from my backup**. A backup made by an older Castle comes back too, and is brought up to today by itself. What the database held before is kept first, in your memory folder as `backup/before-restore-<date and time>.sql`, on this computer only; Castle shows its place when it is done. If a restore is cut off half way, press **Restore from my backup** again. A backup file that is itself cut short is refused, and nothing is changed.

Already moved in on an older Castle? The first launch after the update moves the rest in by itself: each file is kept whole in the database and read back before it is removed. Files your companion's helpers write later are taken in too: a new chapter or scene the next time its room reads it, a picture's prompt at Castle's next start. A chapter is added to, never overwritten. **Export** and **Move back to files** (Settings > Database) write every one of them back where it was.

**What files cannot hold.** Some things live only in the database: your notes, calendar, FINANCE's receipts, AUTOMATIONS, BROWSER's history, bookmarks and saved logins, your companion's mood and heart, MARKET, WORLDSMITH's games and more. When you press **Move back to files** they leave their rooms, and Castle first keeps a whole copy of the database in your memory folder, as `backup/before-move-out-<date and time>.sql`. If that copy cannot be written, nothing is moved. The copy stays on this computer: the GitHub backup does not carry it. To have everything back as it was, first copy your whole memory folder somewhere safe, because the database is read instead of the files from then on and can write over them later. Then rename the kept copy to `memory.sql`, make the database again without moving in, and press **Restore from my backup**. What you wrote in the files since the move is only in the folder you copied.

### Keys

| Key | What it adds | Without it |
|-----|--------------|------------|
| **ChatGPT (OpenAI)** | Your companion can draw pictures (Claude Code only - Codex draws by itself, so this key is hidden for Codex) | The picture's description is saved instead, and Castle tells you |
| **Seedance** | Short videos | The video's description is saved instead |
| **Suno** (sunoapi.org) | Songs sung from lyrics, and MUSIC STUDIO's paid steps (chapter 25) | The lyrics are saved instead |
| **ElevenLabs** | A speaking voice | The words are saved instead |

**Preferred voice.** Once your ElevenLabs key is kept, choose a voice under **Voice** on the same page: the list shows the voices on your account, and **Hear it** plays the chosen one's ready-made sample. That voice speaks in STUDIO, in your companion's sessions and in a dream brain's replies, and in the CHAT room unless you chose another there. The list needs a key with **Voices: Read** on elevenlabs.io; without it, write the voice's ID instead. Wake your companion again after a change.

Keys are kept **encrypted by Windows** (Credential Manager, tied to your Windows sign-in). They never go into your memory folder and are only handed to your companion's session while it runs.

---

## 5. Backing up your memory

Your memory is precious. Castle can keep a copy on GitHub in a **private** repository that only you can see. You need a free GitHub account; you set this up once, and it takes about ten minutes.

1. **Open the backup.**
   - **What to press:** The gear at the top right, then **Data**, then **Backup**. Setup's last step shows the same page.
   - **What appears:** Four lines. A green ✓ is done, a ○ waits, and the button under them is always the next thing to do.
   - **If it does not:** Press **Check again**.

   ![The Backup page of Settings, with its four lines ringed](manual/backup-1.webp)
2. **Get the two small tools it needs.**
   - **What to press:** **Get Git**, install what your browser downloads (its own answers are fine), then come back. Do the same with **Get the GitHub CLI** if it asks for it.
   - **What appears:** A green ✓ at *Git installed* and at *GitHub CLI installed*.
   - **If it does not:** Castle sees a new tool only after a fresh start: right-click its crystal by the Windows clock, press **Quit**, and open Castle again.

   ![The Backup page, with Get Git ringed](manual/backup-2.webp)
3. **Sign in to GitHub.**
   - **What to press:** **Sign in to GitHub**. A small black window shows a code of eight signs: copy it, press **Enter**, and paste it on the page your browser opens. Then press **Check again** in Castle.
   - **What appears:** *Signed in to GitHub as* and your name there, with a green ✓. Close the small window. Castle never sees or keeps your GitHub password.
   - **If it does not:** Look for the small window behind Castle. If the code ran out, press **Sign in to GitHub** once more for a new one.

   ![The Backup page, with Sign in to GitHub ringed](manual/backup-3.webp)
4. **Make your own private backup.**
   - **What to press:** Keep the name in the box or write your own, then press **Create my private backup**.
   - **What appears:** *Your private backup is ready.* The first copy is already there.
   - **If it does not:** The reason stands beside **Check again**. If you already have a repository with that name, choose another.
5. **Keep it fresh.**
   - **What to press:** **Back up now** whenever you like. Tick **Back up after every Save diary** and Castle does it by itself, a minute after each one.
   - **What appears:** *Backed up.*, with when the last backup was and how many files changed since.
   - **If it does not:** Without the internet it cannot be sent: try again later. If GitHub says your repository is public, nothing is sent until you make it private: **How to make it private** shows the way. If your memory lives in the database, the database must be running (**Settings > Data > Database**).

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | The four lines | What is ready and what still waits | Step 1 |
| 2 | **Get Git**, **Get the GitHub CLI** | Open the pages of the two free tools | Step 2 |
| 3 | **Sign in to GitHub** | Opens GitHub's own sign-in | Step 3 |
| 4 | **Backup repository name** | What your backup is called on GitHub | Step 4 |
| 5 | **Create my private backup** | Makes the private place and sends the first copy | Step 4 |
| 6 | **Back up now** | Sends what changed since the last time | Step 5 |
| 7 | **Back up after every Save diary** | Does it for you | Step 5 |
| 8 | **Check again** | Looks once more at all four | Step 1 |
| 9 | **Backup** on HOME | The same, as a card | [HOME](#6-home) |

**Good to know**

- Castle never backs up your `.env`, key files or videos.
- **On a new computer,** get your backup folder from GitHub, choose it as your memory in Castle's setup, and in **Settings › Data › Database** press **Restore from my backup**. A backup made by an older Castle comes back too. If it is cut off half way, press it again. Whatever the database held before is kept beside the backup, as `backup/before-restore-<date and time>.sql`, on that computer only.

**Safety:** if your folder came from MemoryCore's public template, it still points at that public repository. Castle will **never** send your memory there. It tells you so and creates your own private backup instead, keeping the template as `upstream`. If your backup repository is ever public, Castle stops sending to it, says so, and goes on once you have made it private again. It does the same while GitHub does not say which it is.

---

## 6. HOME

HOME is your desktop. Your companion's panel is on the left; the cards on the right read your memory and update by themselves every minute.

1. **Look around HOME.**
   - **What to press:** Nothing yet. Your companion lives on the left; your cards are on the right. **Manage widgets** at the bottom right is where you choose them.
   - **What appears:** The time, today's reminders, your projects, your newest diary page and more.
   - **If it does not:** A card with nothing to show says so in a friendly line. When there are more cards than fit, turn the wheel over HOME to reach them.

   ![HOME with the companion on the left, the cards on the right and Manage widgets ringed](manual/home-1.webp)
2. **Choose your cards.**
   - **What to press:** **Manage widgets**, then tick **On** beside a card you want. The numbers under it (2×1, 2×2) are its size.
   - **What appears:** The card is on HOME at once. The small **✕** in a card's corner switches it off again.
   - **If it does not:** Read the line under the card's name: some wait for a key, or for their room to be on.

   ![The Home page of Settings, with a card's switch ringed](manual/home-2.webp)
3. **Put them where you like.**
   - **What to press:** **Arrange on HOME**, then drag a card, or its corner to make it bigger. Press **Done** when it pleases you.
   - **What appears:** Dashed cells show where a card can go. Cards move by whole cells and never cover each other. They stay there in every theme.
   - **If it does not:** Some themes place the cards themselves, and in a narrow window HOME cannot be arranged: make Castle wider. **Reset the layout** puts everything back.

   ![HOME while it is being arranged, with a card ringed and Done at the bottom](manual/home-3.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Your companion** | Their picture, name and mood, with **CHAT**, **LOG**, **PROFILE** and **BRAIN** | [Chat and Log](#2-chat-and-log) |
| 2 | **Wake** and **Start fresh** | Starts your companion, or begins a new talk | [Waking](#waking-your-companion) |
| 3 | **The message box** | **Message to** your companion, and **Send** | [Chat](#chat) |
| 4 | **Save diary**, **Save project** | Quick actions, typed for you | [Quick actions](#3-quick-actions) |
| 5 | **Fill the screen** | Gives the companion's panel the whole window | The two arrows beside the tabs |
| 6 | **Manage widgets** | Which cards show, their size and their place | Step 2 |
| 7 | **Add** a reminder, a **New note** | On the TODAY and NOTES cards. The circle beside a reminder is **Mark done** | Type, then press **Add** |
| 8 | **Set up**, **Set up backup** | Your memory database and your backup, until each is there | [Backing up](#5-backing-up-your-memory) |
| 9 | **Solat** | Prayer times in Malaysia | [Prayer times](#prayer-times-on-home) |
| 10 | **Pet** | A small animal that keeps you company | [A pet](#a-pet-on-home) |
| 11 | **Sweep** | Frees space on your computer | [Sweep](#sweep) |
| 12 | A card's gear and **✕** | Its own **settings**, **Gauge settings** for one, and **Switch off** | Hover the card |

### The companion panel

At the top: your companion's picture (or the glowing crystal), their name, and the app they think with (**Claude Code**, **Codex** or **Gemini**). Under it are the quick actions, then **CHAT** and **LOG** (see chapters 2 and 3).

### What each card shows

| Card | What it shows | Where it comes from |
|------|---------------|---------------------|
| **Clock** | The time and date | Your computer |
| **CPU / RAM / graphics cards** | How busy your computer is: the processor, the memory and, with an NVIDIA card, one gauge for each graphics card (up to four). Hover a card's gauge for its full name, memory and temperature. The small gear opens **Gauge settings**: **Show graphics cards** switches them off, and the CPU and RAM watch lives there too. A theme may draw these gauges as speedometer dials (a needle and a red line from 80%) or glowing energy rings, and then each drive of DISKS becomes a dial beside them | Your computer (the cards are read with `nvidia-smi`, which comes with the NVIDIA driver; without one no graphics gauges show) |
| **Weather** | The weather where you are: the temperature, how it feels, humidity and wind, today's high and low and the next four days. The small gear sets the place: **Use my location** (Windows asks you first; only a spot rounded to about 1 km is kept, on this computer) or a city you search for, and °C or °F | Your place, sent to [Open-Meteo](https://open-meteo.com/), a free weather service that needs no account or key. Only a city name you type or the rounded coordinates leave your computer |
| **Solat** | The prayer times of your zone in Malaysia, the next one first. Off until you switch it on (see [Prayer times](#prayer-times-on-home)) | [JAKIM e-solat](https://www.e-solat.gov.my/). Only the zone's code is sent |
| **Pet** | A small animal that keeps you company: black cat, orange cat, fox, kitsune, nine-tailed, Shiba Inu, husky, or your own. Off until you switch it on (see [A pet](#a-pet-on-home)) | Drawn by Castle; your own pets stay on your computer |
| **Music** | Your own songs, with a wave that dances and the line being sung. Off until you switch it on (see [The music card](#the-music-card)) | The songs in your memory folder |
| **Disks** | Every drive of your computer with a bar for how full it is (amber from 85%, red from 95%) and how much is free of its size. Read only: Sweep is the widget that frees space. | Your computer |
| **Automations** | What your automations last reported (a result, a failure, a phone delivery that did not arrive) and whether they are paused, with a button to open AUTOMATIONS. Shown while the AUTOMATIONS room is on. | Your automations |
| **Calendar** | Event reminders (including ones missed while Castle was closed), each with a dismiss button, and the next few events, with a button to open CALENDAR. Shown while the CALENDAR room is on. | Your calendar |
| **Sentinel** | Your companion keeping watch over this computer: the shield's state (all quiet, worth a look, alarm, not set up), its one sentence, when the last patrol ran and when the five-minute watch ran (amber once it has missed its ticks). A click opens the Sentinel (see **18. The Sentinel**). On a Mac it says it keeps watch on Windows for now | Your computer: the Sentinel's own book in your memory database |
| **USAGE** | How much of Claude Code's and Codex's **five-hour** and **weekly** limits you have used, and when each starts over. **Week** is your plan's whole week; a model with a week of its own gets its own bar beside it ("Week · Fable"), and the crystal glows with the whole week. Antigravity's pools show too. A bar turns warm at 80% and red at 100%. Codex only reports its limits while you use it, so its numbers can say "as of" an earlier time | Claude Code's `/usage` (with the login it already keeps) and Codex's own session files, read every five minutes |
| **TODAY** | Your open reminders, with their due dates. **+ Add** lets you type one yourself, with an optional due day (a database memory) | `main/reminders.md` (MemoryCore's Reminders), or your memory database |
| **NOTES** | Short notes you type yourself: write one and press **Add** (or Ctrl+Enter), click a note to edit it, **✕** deletes it. Newest first. A file memory shows that notes need the memory database | Your memory database |
| **PROJECTS** | Your active projects, most recent first. Click one to open its file | `projects/project-list.md` (MemoryCore's Projects) |
| **DIARY** | Your newest diary entry. Click it to open the page | `daily-diary/` |
| **DREAMS** | How many changes to its own memory your companion proposes, and which parts they are about. Shown while your memory lives in its database (see [Dreams](#dreams)) | Your memory database |
| **GROWTH** | How many memory files, days since your first diary, and skills | Your MemoryCore folder |
| **BACKUP** | When your memory was last backed up, with **Back up now** | Your private GitHub backup (chapter 5) |
| **SWEEP** | How much space can be freed and when you last swept, with a **Sweep** button | Your computer's temp and cache folders (see Sweep below) |

A card with nothing to show yet says so in a friendly line - for example, a new memory's DIARY card reminds you to press **Save diary** after a talk. When there are more cards than fit, HOME scrolls: turn the wheel anywhere over HOME, even over the TODAY or PROJECTS list once it reaches its end.

About the **USAGE** card's login: to show Claude Code's limits, Castle reads the login Claude Code already saved on this computer, only to ask Anthropic for your usage - it is never stored or sent anywhere else. Codex's usage is read from Codex's own files on your computer. You can turn off either one in **Settings › Companion**, or the whole USAGE card in **Settings › Rooms › Home** (Castle then asks neither app).

### Prayer times on HOME

The **Solat** card shows the prayer times of your zone in Malaysia. The times are JAKIM's own.

1. **Switch the card on.**
   - **What to press:** **Manage widgets** on HOME, then **On** beside **Solat**.
   - **What appears:** The Solat card on HOME, with a **Choose a zone** button.
   - **If it does not:** Turn the wheel over HOME: the card may stand below the others.

   ![The Solat card's switch ringed in Settings](manual/solat-1.webp)
2. **Choose your zone and a reminder.**
   - **What to press:** **Choose a zone** the first time, later the small gear on the card. Type your town, your state or a code such as SGR01, and press your zone. Under it, choose how many minutes before each prayer you want to be reminded.
   - **What appears:** The list grows shorter as you type. The zone you press is kept at once.
   - **If it does not:** Try a bigger town nearby. A new zone that JAKIM does not list yet can be typed by its code, and Castle asks JAKIM for it.

   ![The Solat settings, with the zone search ringed and the reminder minutes under it](manual/solat-2.webp)
3. **Read the times.**
   - **What to press:** Nothing. The next prayer stands in large letters, with how long until it.
   - **What appears:** All the day's times and the Hijri date.
   - **If it does not:** The card needs the internet the first time. After that it keeps three months, so it works offline. When it has no time for today it says so; Castle never works one out itself.

   ![The Solat card on HOME](manual/solat-3.webp)

The reminder comes while Castle is open. Its sound is in **Settings > Alerts**, under **A prayer time is near**. Only your zone's code is ever sent, to JAKIM alone. If JAKIM changes which places your zone covers, the card asks you to check it.

### A pet on HOME

The **Pet** card holds a small animal that follows your pointer, naps when nothing happens, and is glad when your companion answers.

1. **Meet it.**
   - **What to press:** **Manage widgets** on HOME, then **On** beside **Pet**. Move your pointer near the card.
   - **What appears:** The pet looks at you and comes along. **Throw the yarn** gives it a ball to play with.
   - **If it does not:** If your computer is set to show less motion, the pet sits still and the two buttons are away.

   ![The Pet card on HOME, with the black cat](manual/pet-1.webp)
2. **Choose another, or make your own.**
   - **What to press:** The small gear on the card. Press one of the seven pets. Or make one under **Make your own**: its shape, markings, tails and colours, then **Keep this pet**. **Use my picture** takes a picture of yours.
   - **What appears:** The pet you chose, at once. You can keep up to twelve of your own.
   - **If it does not:** A picture must be a PNG, WebP, GIF or JPEG. One with a clear background looks best, and an animated one keeps its first picture.

   ![The Pet settings, with the seven pets ringed and the maker under them](manual/pet-2.webp)
3. **Let it out.**
   - **What to press:** **Let it out**. **Call it home** brings it back.
   - **What appears:** The pet walks over HOME after your pointer. It never takes a click, so everything under it works as before.
   - **If it does not:** Move the pointer: it follows you, and naps when you rest.

   ![The pet out for a walk over HOME, with Call it home ringed](manual/pet-3.webp)

Your own pets are kept on your computer.

### The music card

Your own songs on HOME: the ones you made in MUSIC STUDIO and STUDIO. The song goes on in every room, and the card wears your theme.

1. **Switch it on.**
   - **What to press:** **Manage widgets** at the bottom right of HOME, then the switch of **Music**.
   - **What appears:** A card one row high. Take its corner to make it half as wide.
   - **If it does not:** It is off to begin with, because it needs a free place on HOME. **Arrange on HOME** makes one.
2. **Play a song.**
   - **What to press:** The round button. To choose another song, press the cover, then an album, then the song.
   - **What appears:** The wave dances with the sound, and the line being sung stands under it.
   - **If it does not:** *No songs yet* means that Castle found none. Make one in [MUSIC STUDIO](#25-music-studio), or put a song file in the `music` folder of your memory.

   ![The music card on HOME with a song: its cover, the slider, Play and Next song numbered](manual/music-card-1.webp)
3. **Go to a place in the song.**
   - **What to press:** The thin line under the wave. Drag its small mark, or use the arrow keys.
   - **What appears:** The song goes on from there.
   - **If it does not:** The wave above only dances: pressing it does nothing.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Albums and repeat** | Your albums, and whether the album or the song repeats | Press the cover |
| 2 | The slider | Where the song is. Each theme draws it its own way | Step 3 |
| 3 | **Previous song**, **Play**, **Pause**, **Next song** | The buttons | Step 2 |

**Good to know**

- WORLD's music and STORY's tune step aside while your song plays, and come back after it. MUSIC STUDIO's player and this one take turns.
- Castle remembers the song and the place in it. Nothing starts by itself.
- [The sound button](#the-sound-button) and its slider hold for the card too. Switching the card off stops the song.

### Sweep

**Sweep** frees space on your computer. Its card shows how much can be freed and when you last swept. Press **Sweep** and a preview opens first: each group with its size and a tick, and nothing is deleted until you press **Clean now**.

- **Temp files** - files your apps left in the temp folder and have not touched for a day (your Claude Code sessions' working files always stay).
- **Browser caches** - Chrome, Edge, Brave and Firefox. A browser that is open is skipped and the sheet says so; close it to include it.
- **Thumbnail cache** (Windows) - Explorer's picture previews; they are made again when needed.
- **Crash dumps and logs** - reports left after an app crashed.
- **Rust build caches** - the `target` folders cargo leaves in the folders under your projects folder (a DEV project's own `target` belongs to **Developer** below, which keeps its installers; this row leaves it alone) (only folders carrying cargo's own `CACHEDIR.TAG`, so nothing else is ever taken for one). They can grow to hundreds of gigabytes; the size is measured in the background and the sheet says "Measuring..." meanwhile. Starts unticked, because the next build of each project starts from scratch and takes a few minutes longer. Skipped while a Rust build is running.
- **Recycle Bin** (Windows) - starts unticked, because emptying it can't be undone.

**Deep clean** (Windows) also empties Windows' own temp folder and the leftovers of Windows Update. Windows asks once for administrator rights; say no and nothing changes.

Sweep only ever deletes inside these known folders. It never touches your documents, downloads, desktop, pictures, your memory or project folders, cookies or saved passwords, and it never follows a shortcut-like link out of a folder. A file in use is skipped and counted. Nothing is cleaned on a timer: only when you press the button. Every sweep is written to `sweep-log.jsonl` in Castle's settings folder.

**Developer** (below the groups, folded to one line) is separate, with its own **Scan**: it looks only in the DEV room's projects and their git worktrees, and frees what can be rebuilt. Ticked at the start: Rust's `target/debug` and `target/release` (the `bundle` folder in each, every installer, always stays) and the npm, pnpm and cargo package caches, cleaned through their own tools. Picked by hand: a project's `node_modules`, `.next` and `bin`/`obj`, and each worktree's **Build output** or the **Whole worktree** (only when it is merged, has no changes and nothing runs in it; it goes through `git worktree remove`, and its branch stays). Developer looks only inside the DEV projects you added, never in the folder or repository around them. A whole worktree is not offered when it holds a link or junction, an installer or a database in its build folders, or files git ignores that are not build output (a `.env`, a local database, your own notes): git would delete those without asking, so the sheet names the first few and offers only its build output. Developer never touches your code, anything git tracks, your installers (a `bundle` folder in `target`, and any `.msi`, `.dmg` and the like), databases and their backups, Docker data, the folder around a DEV project, a repository's main copy, a worktree with changes or one that is neither merged nor pushed, anything behind a link, or anything a running program uses (shown greyed with the reason, such as cargo or node working in that project, or npm running). A worktree that is pushed but not merged offers its build output only. Never: Docker data, databases and their backups, anything git tracks, or anything a running program uses (shown greyed with the reason). Every check runs again when you confirm, and each item writes its own line to the same log. In DEV, **Free disk space…** opens Sweep right here, and HOME's Sweep card warns when the disk is 90% full.

The gear on the card (hover it) chooses its look: **Ring**, **Bar** or **Broom**. A theme may bring its own look; the one you pick always wins. The same gear can start the sheet with the Recycle Bin ticked.

### Settings: five places

Settings keeps everything in five places down its left side - **You** (Companion, Chat, Quick actions, Models), **Rooms** (Library, Groups, Look, Home), **Connect** (Keys, ComfyUI, Automations, Neural Link), **Data** (Database, Backup, Environment) and **App** (Start-up, Alerts, Sentinel, About) - each with a few tabs along the top. **Search settings** above them finds any setting by its words: press Enter or click a result and Settings opens on that row and lights it for a moment.

### Models: what each session thinks with

**Settings › You › Models** gives every kind of session Castle starts its own model and effort, so a hard job gets the deep thinker and a quick one a fast, light model. There is a tab for each CLI - **Claude Code**, **Codex**, **Gemini** and **Grok** - and the one you use opens first.

- **The seats**: Companion (HOME's chat and the DEV tabs), Story, Worldsmith, Scriptorium, Music Studio, Chat Room, Market, Automations and Helpers (the short answers Castle asks for in the background). A room you removed has no seat here. Each seat has a model list and effort chips (**Low** to **Max** on Claude Code, **Minimal** to **XHigh** on Codex); a choice is saved at once and the next session of that kind starts on it. Claude Code starts on Opus at High effort until you choose; Codex on its own default.
- **The catalog** on the right lists the models with dots and a **?** that says what each is best for - the deepest thinker, a strong all-rounder, fast for everyday replies, quickest for simple commands. It is Castle's own guide, not a benchmark. On Claude Code, **Refresh** fetches the models your own account has, using the sign-in Claude Code already keeps (Castle never shows or stores it); when the list cannot be fetched, Opus, Sonnet and Haiku are offered and a line says why. Codex has no list of its own: the model your Codex settings name comes first, then gpt-5.5 and gpt-5.5-mini.
- **Gemini and Grok** start on their own default for now: Castle cannot choose a model for them yet.
- When a Claude model's weekly share is spent, a session still starts on the fallback model as before, keeping the seat's effort.

### Your rooms: the Library

**Settings › Rooms › Library** is every room in one place, like a game library: the list on the left, the room you choose in a panel on the right with what it is.

- **Part of Castle** - the rooms that come with Castle. Only HOME, APPS and Settings always stay. Every other room, BROWSER and ARTIFACTS too, has **Remove**: it takes the room out of your Castle - its tab and its tile go, and everything it ran stops (STORY's session ends, WORLD's screens close, CHAT stops reading the room, MARKET stops trading, MESSAGING's bridges go quiet) - and a download the room brought (WORLDSMITH's helper) is deleted. **Your things stay**: your pages, songs and pictures are never touched, and adding the room back finds them as they were.
- **The popup before anything goes.** Remove first shows what it means: under **Also removed**, every room or pack that cannot work without this one and goes with it; under **Keeps working, with less**, the rooms that only use it (CALENDAR without DIARY still shows the rest); the downloads deleted, with their size; and what stays. Nothing happens until you press the button (it counts the rooms); **Cancel**, Esc or a click outside leave everything as it was.
- **Available** holds the rooms you removed, as *Part of Castle - removed*, with **Add back**. A room that needs others brings them back too, and says so first.
- **Focus on development** (at the top of Installed) removes every room except DEV, PROJECTS and the house in one go, after the same popup with the whole list. Add any room back whenever you like.
- **Your choice is remembered.** When your memory lives in its database, each room you remove or add back is kept there, so it travels with your backup to a new PC, and an update of Castle never brings a removed room back by itself.
- **A pack** - a room that came as its own sealed bundle (below), with its version, size, maker, Kiyo's seal when it carries it, and what it **needs** (your own key for a service, another technology, a newer Castle) and **uses** (works better with, starts without). **Remove** asks first: **Keep my data** (picked for you; install it again and its settings are back) or **Remove its data too**, which asks once more. Before it goes, the rooms that lean on it are named: one that needs it stops opening until it is back; one that only uses it keeps working, with less.
- **Locked - holds your data** - a pack that keeps your records (FINANCE with receipts) has no Remove. Your records are kept safe.

**Available** lists the packs the Portfolio's shelf offers your Library card (sign in first): a free one says **Install**, one priced in points says **Research (N points)** - the points are spent on the Portfolio, then it comes down - and one that needs another technology first says which. **Updates** shows a newer version on the shelf than the one you have. Every download is checked before it installs: its fingerprint, every file and Kiyo's seal; anything that does not match is refused and says why. A room you removed comes back under Available as yours and installs again without paying twice.

**Seals.** Every room pack carries a seal, and each pack in the list says whose:
- **Sealed by Kiyo** - his own seal. Only his packs may use CALENDAR's, LIBRARY's and APPEARANCE's doors, see the titles of your books, or ask your companion to search the web.
- **Sealed by <a ruler>** - a ruler's own seal, on a key Kiyo approved. Castle checks it against the list of approved seals, read from the Portfolio at start and once a day (without the internet it uses the last list). If Kiyo takes a ruler's seal back, that ruler's packs stop opening and say so; you keep what you own, and it opens again with a new version or when the seal is approved again.
- **Unsealed - yours only** - a pack with no seal opens only for its maker, installed from its own folder, to try it before sealing. A pack file or a download with no seal is refused.

**A ruler's own seal.** A ruler's Tech tree opens on **My tech** with **Your seal**: **Make my seal** keeps its private half on your computer (it is never shown and never sent) and asks Kiyo to approve it. Once approved, **Room pack** seals a pack's folder with it and makes the `.castlepack` beside it. Offering a room pack on the Portfolio opens when the Portfolio takes them.

### Your own groups

**Settings › Rooms › Groups** is how APPS orders your rooms - your Castle, your rule. Rename a group, add one, remove one, and move any room (a pack's room too) into the group you want; a pack may suggest a group, but your choice wins. **Back to Castle's groups** puts Companion, Work, Create, Connect and System back. When you are a ruler, these same groups are what your star shows in SPACE TECH; **Hide from my sky** on a group or a room shows it there dark and unnamed.

### Rooms that come as packs

A **pack** is a part of Castle that comes as its own sealed bundle and opens as a room of its own (in APPS, under More). Castle checks every file of a pack before each start: if anything in it has changed since it was installed, its room says so and does not open. A pack runs sealed off from the rest of Castle - it cannot reach the internet, run a program or your companion, read your keys, change Settings or read other rooms - and it may ask only for what it listed when it was installed, which **Settings › Rooms › Library** shows in plain words in its panel, with **Clear its settings** and **Remove**. Three things only a pack sealed by Kiyo may ask for: **see the titles and shelves of your books** (never a page of them), **read one book you pick**, only after Castle asks you in its own window each time, and **ask your companion to search the web** - one run of your own Claude Code or Codex with web search as its only tool, the pack's words handed over as words to answer and never as orders, a few dozen times a day at most. Every pack may keep a small store of its own on your computer, which **Clear its settings** empties. A pack sealed by Kiyo may also place **orbs** along the bottom of HOME: press one and its room opens over HOME in your theme's glass (Esc or the cross closes it, and the room keeps working behind), and a number on an orb says how many new things wait inside. Each theme may give the orbs their own look. If a pack will not start, its room says why and, when Castle cannot put it right, offers a report you can copy for its maker. Your companion never changes a pack's code. For now packs are Kiyo's own (the first is FINANCE); they will come from the Library's technology later.

### Rooms that appear by themselves

Some rooms only show in the top bar once your MemoryCore has that feature: **DIARY** and **PROJECTS**. **LIBRARY** is a switch of its own (below). Install the feature (ask your companion), and the room appears within a minute.

### A room in a window of its own

**CHAT**, **DEV**, **STORY** and **STUDIO** can each move out of Castle into a window of their own, for a second screen: open the room and press the window button at the right of the top bar. While it is out, the main window shows a small card in its place with **Bring *the room* back** (for example **Bring Chat back**) and **Show its window**; closing the room's window brings it back too. A painting that is not saved lives only where you draw it: STUDIO's window asks before it closes over one, and STUDIO moves out once the painting is saved (open it again there from **Open**). The other rooms stay in Castle.

Each room's window opens where you last left it, at the size it had (in the middle of the screen when that monitor is no longer connected). A room still in its own window when you quit Castle opens there again at the next start. Removing the room in **Settings > Rooms** closes its window; with an unsaved painting it asks first, and to save it you add STUDIO back.

### This computer's environment variables

**Settings > Data > Environment** lists this computer's environment variables, your own and the machine's, as the system keeps them. It only reads: names only, until you press **Show** on one (**Hide** forgets it again). A change made after Castle started shows after **Check again**.

---

## 7. Themes

A theme changes how all of Castle looks: the picture behind HOME, the colours and the shape of the cards. Changing it changes nothing else, so try as many as you like.

1. **Open THEME.**
   - **What to press:** **APPS** in the top bar, then **Theme**.
   - **What appears:** **MAIN THEME** in the middle, with the picture of a theme. **In use** marks the one you are wearing.
   - **If it does not:** Another card may stand in the middle: press the round arrow at the left or right edge until **MAIN THEME** is back.

   ![THEME, with the list of themes ringed under the picture](manual/theme-1.webp)
2. **Look at another.**
   - **What to press:** The small arrow beside the theme's name. Nothing changes yet: you are only looking.
   - **What appears:** The next theme's picture, a line about it, and a **Use** button. Press **Use** to wear it.
   - **If it does not:** No **Use** button means you are wearing that one already. In a hurry, pick a name from **Choose a theme**: it is worn at once.

   ![THEME showing another theme, with Use ringed](manual/theme-2.webp)
3. **Make your own.**
   - **What to press:** **+ Create theme** at the bottom right. Give it a name, say its mood and colours in your own words, press **Upload a picture** if you have one, then **Create**.
   - **What appears:** Your theme, ready to wear. Castle takes the colours from your picture and keeps the words easy to read. With no picture you get a soft gradient.
   - **If it does not:** **Create** stays grey until the theme has a name.

   ![The Create a theme form, with the name, the picture and Create numbered](manual/theme-3.webp)
4. **Let your companion help.**
   - **What to press:** On a theme of your own: **Polish** for its colours and layout, or **Paint** for a new picture. Then **Reload themes** when your companion is done.
   - **What appears:** Your companion takes the wish in Chat. For a picture it tells you the cost first; with Codex it draws by itself.
   - **If it does not:** These two, and **Delete**, show only on themes you made. A theme that is in use cannot be deleted: wear another first.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **MAIN THEME** | All of Castle | Step 1 |
| 2 | **Earlier theme**, **Later theme** | The small arrows: look at the next one without wearing it | Step 2 |
| 3 | **Choose a theme** | Every theme by name, from **The Constellation** to your own, marked *(yours)*. Picking one wears it | Step 2 |
| 4 | **Create theme** | Makes one from your words and a picture | Step 3 |
| 5 | **Polish**, **Paint**, **Delete** | On your own themes | Step 4 |
| 6 | **Reload themes** | Reads the themes again after your companion, or you, changed one | Step 4 |
| 7 | **Earlier cases**, **Later cases** | The round arrows at the edges: from MAIN THEME to the three below | The arrows, or the mouse wheel |
| 8 | **DIARY THEME** | How DIARY is browsed and the paper it is written on. **Earlier diary theme** and **Later diary theme** change it at once | The small arrows |
| 9 | **STORY THEME** | The stage of STORY. **Earlier story theme** and **Later story theme** change it at once | The small arrows |
| 10 | **PROFILE THEME** | How your companion's PROFILE is drawn on HOME. **Earlier profile theme** and **Later profile theme** change it at once | The small arrows |

**Good to know**

- **Seventeen built-in themes**: The Constellation, Crystal and The Seed of Evolution, six quiet places with nobody in them - **The Sunset Shore** (a low sun and a gold path on the sea), **The Star Shore** (a night beach under the Milky Way), **The Emerald River** (a lantern boat drifting under the trees), **The Windmill Hill** (a summer hill under one great cloud, windmills on the ridge), **The Thousand Sails** (a white island town and its lighthouse over a sea of sails) and **The Lantern Falls** (a waterfall valley at sunset, a still pool, fireflies and a lit lantern) - three moods borrowed from those places with their own colours and card skins - **The Ember Tide** (the sunset beach in ember tones, carved-wood cards), **The Firefly River** (the emerald river in a deep green glow, bioluminescent cards) and **The Violet Surf** (the night beach in a violet haze, rippled glass cards) - **The Carbon Garage** (a red sport bike in a dark showroom), **The Cockpit**, which flies HOME through space, and three with a living scene behind your own arrangement of cards: **Apex Night** (a black muscle car on a wet neon street), **Frontline Unit** (a giant machine in an air battle above the clouds) and **Hangar Unit** (a giant machine in its dock at night). In these three the cards step back after 20 quiet seconds so the picture is seen, and come back at any move or key; the **–** on the chat panel folds it to a slim **CHAT** tab while its session goes on.
- **Each theme dresses its own cards.** HOME's cards and the companion panel change with the theme: prismatic light lines on Crystal, carved wood on The Seed of Evolution, sunset glass on The Sunset Shore, glowing cyan edges on The Star Shore, rippled emerald glass on The Emerald River. On The Windmill Hill the clock rests in a cloud, the gauges are windmills that turn faster as your computer works harder, and the cards are round white stones along the path. On The Thousand Sails the clock is the lighthouse's glowing lantern, its golden beam sweeps across HOME, and the gauges float as red-and-white buoys. On The Lantern Falls the cards are panes of still water with ripples at their feet, and the clock shows its reflection. Their small movements rest when **Moving wallpapers** is off. The Constellation keeps its classic glass. A theme may also choose how HOME's meters look: Castle's round gauges, speedometer dials with a needle and a red line, rings that glow as they fill, or a digital dash. On The Carbon Garage a red sport bike stands in a dark carbon-walled showroom, and CPU, RAM and DISK stand down the right as three big dash dials, in blue, red and green. The Ember Tide, The Firefly River and The Violet Surf borrow the Sunset Shore, Emerald River and Star Shore pictures respectively, and add their own twinkling motes.
- **The Cockpit** flies HOME through space: a fighter's HUD over a swirling nebula, far stars, dust streaming past and a sun's flare. The ship rolls, speeds up and now and then takes an asteroid hit. Its engine and impact sounds play only with **Wallpaper sounds** on. The Cockpit places HOME's widgets itself, on curved cards that turn their pages every few seconds, so your widget sizes and Arrange apply under the other themes. It moves only while **Moving wallpapers** is on, HOME is showing and Castle is the window in front; when your system asks for less motion it holds one still picture, with no hits, no shaking and nothing blinking.
- **Moving wallpapers** (on to begin with). Three themes play a short seamless loop made from their own picture: The Star Shore's glowing surf rolls in, The Sunset Shore's waves wash up the sand and back, and The Emerald River flows past the boat with its fireflies drifting. The Constellation's brightest stars twinkle. If HOME ever feels slow, turn it off in **Settings › Rooms › Look › Moving wallpapers**: the still picture shows, and nothing moves or loads. It rests whenever HOME or Castle is hidden, and stays still if your system is set to reduce motion.
- **Wallpaper sounds** (on to begin with). The same three themes can be heard: The Star Shore's night surf, The Sunset Shore's evening waves with a light breeze and a distant gull, and The Emerald River's water with leaves and birds far off. Each is a seamless loop that plays quietly under any music, at the music slider's level, and only while HOME is showing. Turn it off in **Settings › Rooms › Look › Wallpaper sounds** for silence. It is a switch of its own: a still wallpaper can keep its sound, and a moving one can be silent.
- **The picture fills with your week.** In the three built-in themes HOME's picture shows how much of your weekly limit on Claude Code or Codex is used. In **The Constellation** the Milky Way rises from the lake. **The Crystal** wakes from dim to glowing. In **The Seed of Evolution** the tree lights up from its roots. Every percent shows, and at the full limit the picture is complete. Castle checks the limit every five minutes, and the lit part breathes gently except when Windows asks for less motion.
- A theme that cannot be read is listed at the bottom of THEME with the reason, and Castle keeps showing the one you had.

A theme can also dress the **start-up screen** with its own picture, title, funny lines and colour (see `MAKE-IT-YOURS.md`). Castle remembers the theme in use, so the screen shows its design from the second start after you pick it.

Your themes live in Castle's settings folder (`%APPDATA%\com.memorycore.castle\themes`), one folder each with a `theme.json` and a wallpaper, so you can also make or share themes by hand - see `MAKE-IT-YOURS.md`.

---

## 8. Apps, Diary, Projects and Library

### APPS

Every room of Castle on one page.

1. **Press APPS.**
   - **What to press:** **APPS** in the top bar, or **Ctrl+K** (Cmd+K on a Mac) from any room.
   - **What appears:** Every room as a tile, in groups. The rooms already in your top bar show a small pin.
   - **If it does not:** In DEV, Ctrl+K belongs to the terminal. Press **APPS** in the top bar there.

   ![APPS open, with a ring around APPS in the top bar](manual/apps-1.webp)
2. **Type the room's name.**
   - **What to press:** Just type. The search box takes the letters by itself; `cal` is enough for Calendar.
   - **What appears:** Only the rooms that match. **Esc** empties the box.
   - **If it does not:** *No room called that* means the room has another name, or was removed in **Settings › Rooms › Library**.

   ![The search box with cal typed in it, and the Calendar tile alone below](manual/apps-2.webp)
3. **Open the room.**
   - **What to press:** Its tile, or **Enter** to open the first one shown.
   - **What appears:** The room. While you are in it, it has a tab in the top bar, even when it is not pinned.
   - **If it does not:** BROWSER and ARTIFACTS may open a window of their own; look for it on the taskbar.

   ![A ring around the Calendar tile](manual/apps-3.webp)
4. **Keep it in the top bar.**
   - **What to press:** The small pin at the tile's top right corner, or **P** when the tile is chosen with the arrow keys.
   - **What appears:** The room's tab stays in the top bar. Press the pin again to take it out.
   - **If it does not:** Point at the tile first: the pin of a room that is not pinned shows only then. HOME has no pin, it is always there.

   ![A ring around the pin of the Calendar tile](manual/apps-4.webp)

| Nr | Name | What it does | How to |
|---|---|---|---|
| 1 | **APPS** in the top bar | Opens this page from any room | Step 1 |
| 2 | **Search rooms** | Shows only the rooms whose name you type | Step 2 |
| 3 | **A room's tile** | Opens the room. Point at it to read what the room is for | Step 3 |
| 4 | **The pin** | Keeps the room in the top bar, or takes it out | Step 4 |
|   | **A small number or dot** | Something waits in that room: a failed or paused automation, a chat waiting for your approval, something new in CHAT or STORY, or something to look at in CALENDAR | Open the tile |
|   | **The ? beside APPS** | The keys of this page in a few words | Point at it |
|   | **Arrow keys** | Move from tile to tile | ← ↑ → ↓ |
|   | **Back** | Leaves APPS for the room you came from | Esc |

**Good to know.** Every room on one page of tiles, in groups. The top bar holds only HOME, APPS and the rooms you pinned; click a tile to open any other room, and use the small pin on a tile to put a room in the top bar (or take it out). Settings › Rooms › Look › Top bar has the same pins as switches. A room you open that is not pinned shows as a tab while you are in it.

Press **Ctrl+K** (Cmd+K on a Mac) anywhere to open APPS, type to find a room, and press **Enter** to open the first match. The arrow keys move between tiles, **P** pins or unpins the tile, and **Esc** goes back. (In DEV, Ctrl+K is left to the terminal.) A small number or dot on a tile says something is waiting there: a failed or paused automation, a chat waiting for your approval, something new in CHAT or STORY, or something that needs a look in CALENDAR.

### DESKTOP

Every program in your Start menu, one press away.

1. **Open a program.**
   - **What to press:** **APPS**, then **Desktop**. Type a few letters in **Search apps** and press **Enter**, or click its picture.
   - **What appears:** The program opens. The ones you use most stand at the top, under **MOST USED**.
   - **If it does not:** Only programs in the Windows Start menu are listed. **Clear** empties the search.

### DIARY

Your companion writes a page when you ask it to save the diary. Here you read them, newest first, month by month. The room appears once your memory has a diary.

1. **Read a page.**
   - **What to press:** **APPS**, then **Diary**, then a day on the left.
   - **What appears:** The page on the right, in the hand you chose in THEME.
   - **If it does not:** No pages yet? Press **Save diary** on HOME after a talk.

   ![DIARY with its days on the left and a page open on the right](manual/diary-1.webp)
2. **Find a day in your own words.**
   - **What to press:** **Find a memory**, then write what you remember, like `when we planted tomatoes`, and press **Enter**.
   - **What appears:** The days that fit, best first, each with the piece of the page that found it. Click one to read it.
   - **If it does not:** Use the words of that day rather than its date: for a date or a title, **Titles** is quicker.

   ![Find a memory with a sentence in the box, and the day it found below](manual/diary-2.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Titles** and **Search** | Finds a page by its title or date | Type, and the list grows shorter |
| 2 | **Find a memory** | Finds a day from your own words | Step 2 |
| 3 | A day on the left | Opens its page | Step 1 |
| 4 | **Decisions** | What was chosen and why | [Your companion's three books](#find-a-memory) |
| 5 | **Lessons** | What went wrong, and what to do next time | [Your companion's three books](#find-a-memory) |
| 6 | **Topics** | Know-how kept by subject | [Your companion's three books](#find-a-memory) |
| 7 | **Show file** | Opens the page's folder, for a memory still kept in files | Above the page |

### Find a memory

DIARY's box has two ways to search, side by side above it: **Titles** finds a page by its title or date, as always, and **Find a memory** finds a day from your own words - *the night we fixed the build together*, *when we planted tomatoes*. Type the memory and press **Enter**: the days it found replace the month list, best first, each with its date, the piece of the page that found it and what found it (*by: build, fixed* for its words, *by meaning*, or both). Click one to read that day.

It finds the day even when the page says it differently: rare words count most, a page has to answer at least half of what you said, and with **Recall by meaning** on it also finds pages that mean the same in other words, or in another language. Your companion uses the same finder when you ask whether it remembers something (`castle-memory recall`), with two or three wordings of its own beside yours, and reads the day before it answers. Under the list, a line says how the days were found. Everything happens on your computer.

**Decisions, Lessons and Topics.** Beside the diary your companion keeps three books of its own, and the switch above the list (**Titles**, **Find a memory**, **Decisions**, **Lessons**, **Topics**) opens each one. **Decisions** holds a choice that was not obvious, with its reasons and the options set aside: say *"remember why we chose this"*, or your companion writes one down by itself. **Lessons** holds what went wrong and was fixed, with its cause and what to do next time; your companion looks there before a similar risky step. **Topics** keeps reusable know-how by subject (a fix, a command, a discovery): say *"save this to the topic Git"*. You read them here; your companion writes them. Ask *"why did we choose that?"* and it finds the entry, and **Find a memory** searches the three books with the diary. They live in your memory database: **Export** writes them out under `books/`, and moving in again brings them back.

**Recall by meaning** (Settings › Database, under the memory database) is off until you choose a model. It needs your memory in its database.
- **Small model** - about 130 MB; it reads your diary at about 600 pieces a minute.
- **Large model** - about 560 MB; the better finder of the two, about 80 pieces a minute, so a long diary can take up to an hour the first time.
The size shows on the button before anything downloads; the download is checked against its fingerprint and thrown away if it does not match. Then Castle reads your whole diary once ("Reading your diary... 412 of 2,180 pieces"); after that a new page takes seconds. **Read again** reads anything new now, and **Remove the model** deletes the model and what was read - DIARY's Find a memory goes back to words. The model and ONNX Runtime run on your computer only: no diary line, question or result ever leaves it. They are not part of Castle's installer, and removing the DIARY room deletes them too.

### What your companion carries

Every time your companion wakes it reads its memory: its memory files and its session memory, the notes it keeps about what is going on now. Over a year that grows. **Settings › Database › What your companion carries** shows how much, so you can keep it light:

- **The weight.** Each memory file and each session section shows its size in tokens (about four characters a token - a guide for what is growing, not a bill), and the total that wakes with your companion. Your companion sees the same total at the end of its wake, and `castle-memory memory weigh` lists each part.
- **Wake with.** **Everything** (the default) or **The newest notes, up to** a number of tokens (8,000 to begin with; 1,000 to 100,000). With the second, the newest session sections wake as long as they fit; the others stay asleep, marked **asleep, no room**, and your companion is told their titles.
- **Each session section.** **Automatic** follows **Wake with**, **Always wakes** wakes however old it is and takes its room first, and **Sleeps** keeps it out of the wake until it is asked for. Your companion is told at the end of its wake about the parts that slept and the command that reads one when it matters - nothing is forgotten, only carried less often.
- **A cap.** **Cap at...** (it suggests a size with room to breathe) gives a section a cap. A write that would leave the section above its cap *and* heavier than before is refused with one plain sentence, so your companion replaces or shortens instead of piling on; the refused words are kept in the section's history, so nothing is lost. A write that makes a section lighter always passes, so an over-full section can be cut down in steps. **no cap** takes it away. A section with no cap is never refused.
- **Dreams.** Your companion can tidy its own memory, and you answer each change: see [Dreams](#dreams).

If you never open this, nothing changes: your companion wakes with all of its memory, as before.

### Dreams

At rest, your companion can look over what it remembers and propose what to tidy: a thing long done, the same thing said twice, a date that moved. It never changes anything itself. You answer each one.

1. **Open Dreams.**
   - **What to press:** **Open** on the **DREAMS** card on HOME.
   - **What appears:** The changes that wait on the left, and one of them open on the right.
   - **If it does not:** No card? It shows once your memory lives in its database, and **Manage widgets** on HOME switches it on or off. **Settings › Data › Database** has **Open Dreams** too.
2. **Let it dream.**
   - **What to press:** **Dream now**.
   - **What appears:** After a few minutes, up to five changes. *Nothing waits for you* means that all is tidy.
   - **If it does not:** The reason stands in red. A dream needs the app your companion thinks with, and uses a little of your plan.
3. **Answer each change.**
   - **What to press:** Read **WAS** and **BECOMES**, and **WHY** and **PROOF** under them. Then **Accept**, or **No**.
   - **What appears:** The change goes to **Answered**. An accepted one has **Undo**, which puts the old words back.
   - **If it does not:** When those words have changed meanwhile, Castle leaves them as they are and says so.

   ![The Dreams page with one change open: Dream now, WAS, BECOMES and Accept numbered](manual/dreams-1.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Dream now** | Your companion looks over its memory once | Step 2 |
| 2 | **WAS**, **BECOMES** | The old words and the new. What moves is marked | Step 3 |
| 3 | **WHY**, **PROOF** | The reason, and the diary day that shows it | Step 3 |
| 4 | **Accept**, **No** | Your answer. Nothing is changed without it | Step 3 |
| 5 | **Answered**, **Undo** | What you answered before, and the way back | Step 3 |
| 6 | **Dream at night** | One dream each night by itself | Off to begin with |

**Good to know**

- **Dream at night** runs between 3 and 6 in the morning, once, while Castle is open and has been left alone for ten minutes. It uses your plan, so it is off until you want it. It waits while five changes or more are unanswered.
- **Four kinds:** *replace* gives a part new words, *drop* takes finished lines away, *merge* makes one line of two that say the same, *add* writes one new line.
- **What it never drops:** a question nobody answered, a promise, or a date still ahead.
- Once you said **No** to a change, it is not proposed again while those words stay the same.

### PROJECTS

Everything you and your companion are working on, each with its own list of tasks. The room appears once your memory has projects.

1. **Open a project.**
   - **What to press:** **PROJECTS** in the top bar, then a name on the left. A click on the PROJECTS card of HOME brings you here too.
   - **What appears:** Its tasks, and under them what your companion wrote about it.
   - **If it does not:** Look further down the list: a project that rests is under **Paused** or **Archived**. **Search** finds it by name.

   ![PROJECTS with a project open: the list, its shelf buttons and its tasks numbered](manual/projects-1.webp)
2. **Add a task.**
   - **What to press:** *Add a task and press Enter*. Write it, choose a day if it has one, and press **Add**.
   - **What appears:** The task in the list. Tick it when it is done and the bar grows. With a day, it stands in CALENDAR too.
   - **If it does not:** Tasks need your memory in its database (**Settings › Data › Database**).
3. **Let it rest, or put it away.**
   - **What to press:** **Pause** (you may say why), or **Archive** when it is finished.
   - **What appears:** The project moves to that shelf. **Resume** or **Back to active** brings it back.
   - **If it does not:** Pressed **Delete…** by mistake? It asks first, and then waits 30 days on **Recently deleted**, where **Restore** brings it back.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | The shelves | **Active**, **Paused**, **Archived** and **Recently deleted** | Step 1 |
| 2 | **Pause**, **Archive**, **Delete…** | Move the open project to another shelf | Step 3 |
| 3 | **New task**, **Due date (optional)**, **Add** | What is still to do, with a day if you like | Step 2 |
| 4 | **Search** | Finds a project by name | Type in the box |
| 5 | **Show file** | Opens the project's folder, for a memory still kept in files | Above the page |

**Order the tasks:** drag one by **⋮⋮** (or press **Alt+↑ / Alt+↓** on its tick box). Point at a task and press **×** to remove it. Your companion keeps the same list from its side.

**Sub-projects.** A project can hold sub-projects, one level deep (for example *Castle* with *Update chip* and *Codex usage* under it). In the list a parent shows **▸**: press it, or press the open parent again, to close or open its sub-projects. The small numbers after a name are its sub-projects and its tasks done (`2 · 3/8`). A sub-project keeps its own shelf, so one can rest while its parent runs; a parent shown in *italics* lives on another shelf and is there only to head its sub-projects. When you pause, archive, delete, resume or restore a parent whose sub-projects stand on the same shelf, Castle asks **All of them** or **Only the parent**. An open sub-project shows its parent above it; press the name to go up.

**Tasks of a parent.** Its progress bar counts its sub-projects' tasks too.

**Grouped names.** Projects named like *Castle · Update chip* only look grouped. When there are some, the list shows **Make sub-projects…**: tick the ones to move and press **Make N sub-projects**. Each goes under its parent (made for you when it does not exist yet) with the short name; nothing is renamed without your tick. **Not now** hides it until new grouped names appear.

The HOME **PROJECTS** card lists the active projects at the top of the tree, with their tasks done (`3/8`).

**Plans.** The plans your companion makes for a project, with their ticked steps, live in your memory database too. **Export** and **Move back to files** (Settings > Database) write every plan out as a file under `plans/`, each step ticked as it was, and moving in again brings the plans back with their progress (a box you ticked by hand in the file counts).

### LIBRARY

Books: the ones your companion saved for you, and Kiyo's own. Two more pages beside them, **Tech tree** and **Space tech**, show what members made for Castle.

1. **Open the room.**
   - **What to press:** **APPS**, then **Library**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**.
   - **What appears:** **My books**, with shelves on the left and the book you choose on the right.
   - **If it does not:** *Your library is empty* is true at first. Your books need your memory in its database (**Settings › Data › Database**).

   ![LIBRARY on My books, with the four pages and Import from ChatGPT numbered](manual/library-1.webp)
2. **Keep something.**
   - **What to press:** In Chat, say `save library` and what it should keep.
   - **What appears:** A new book in **My books**, on the shelf your companion chose.
   - **If it does not:** Press **Refresh**.
3. **Read one of Kiyo's books.**
   - **What to press:** **Spiral Library**, then a book. Free ones read whole.
   - **What appears:** The book on the right. **Add to My books** keeps a copy your companion can read too.
   - **If it does not:** A priced book shows a preview until you **Sign in with your Library card** and own it.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **My books** | What your companion kept for you | Step 2 |
| 2 | **Spiral Library** | Kiyo's published books | Step 3 |
| 3 | **Tech tree** | What members made for each room, and your own things to offer | Good to know, below |
| 4 | **Space tech** | The members as a sky of stars | Good to know, below |
| 5 | **Search the library** | Finds a book, or a star in the sky | Type in the box |
| 6 | **Import from ChatGPT** | Makes books of your ChatGPT chats, on this computer only | Good to know, below |
| 7 | **All** and the shelves | Show one subject | Press a shelf |
| 8 | **Refresh** | Reads the books again | Press it |

**Good to know**

- **My books** - the knowledge your companion saved for you ("save library"), shelf by shelf. They are kept in your memory database, not in files: if your memory still has a `library/` folder, its pages are taken in the first time the room opens (the files are kept safely in the database and then removed). **Export to markdown** writes them back as files. Hover a book and press **✕** to delete it (Castle asks **Yes / No** first). LIBRARY needs the memory database: if your memory is still kept in files, move it in first (Settings > Database).
- **Spiral Library** - Kiyo's published books from the Portfolio, with their covers and prices. Free books read whole. A priced book shows a preview, or reads whole once you **Sign in with your Library card** and it is on your shelf (an approved MemoryCore Foundation member reads every priced book). Castle only reads the Spiral Library; buying stays on the Portfolio's website.
- **Add to My books** - a Spiral book you are reading whole shows **Add to My books** above it. Castle reads the book again from the Portfolio and keeps a copy in My books, on the shelf it came from, with a small **Spiral** badge, so your companion can read it like any of your books. Anyone who reads a book whole may keep it: an approved MemoryCore Foundation member every book, a Library card holder the books they own, and a signed-in reader the free ones. A preview is never kept. Once kept the button reads **In My books**; when Kiyo publishes a newer edition it reads **Update in My books**, which replaces your copy (never a second one). Delete and Export work on a kept book like any other.
- **Points and GitHub** - once you sign in with your Library card, the LIBRARY bar shows your points on both sides. Point at the number to see where they came from. You earn 50 points at your first sign-in, 1 point for each star and 2 for each fork on your own public repositories (not forks), 25 for each merged pull request to MemoryCore Castle or MemoryCore, and points from purchases and daily visits. To count your GitHub work, press **Link GitHub**: GitHub's own page opens in your browser, you confirm who you are there, and when you come back to Castle the bar shows **@your-login** by itself. The Portfolio counts linked members every night; point at your login to see when you were last counted. **Unlink** asks first, and points already counted stay on your card. Castle never sees your GitHub password or token. **Sign out** on the same bar (it asks first) signs your Library card out of Castle, the same as Sign out in CHAT; sign in again from the Spiral Library side. Points will be spent on researching technology in the Tech tree (below). If books of yours have sold, an **Earnings** button appears on the same bar: it shows what your sales brought in after Stripe's fee, what refunds took back, and what is left, with each sale and refund listed. Only you see your own earnings; members who have sold nothing see no button. If the Link GitHub button is missing, GitHub linking is not set up on the Portfolio yet.
- **Import from ChatGPT** - on My books. ChatGPT gives no way to read your chats from outside, so first export them in ChatGPT: **Settings > Data controls > Export data**, and ChatGPT emails you a zip. Press **Import from ChatGPT** and choose that zip (or the `conversations.json` inside it). Castle reads it on this computer, and nothing is sent anywhere. Each conversation becomes one of your books, titled as in ChatGPT: what you wrote and what ChatGPT answered, in order, with no hidden or regenerated replies and no pictures. Your companion sorts the chats by their titles alone (never their words) into at most eight subjects, and each subject stands as a glass shelf of book spines, such as *From ChatGPT - Research* or *From ChatGPT - Code*. Press a spine to read it. Importing again later updates the chats you already have and adds the new ones, never a second copy. Without a companion they all go on one shelf, *From ChatGPT*.
- **Tech tree** - the third switch, beside My books and Spiral Library. It holds Castle technology only, never books (books are read in My books and the Spiral Library). Each tab is one of your own groups - Companion, Work, Create, Connect, System, as your star in Space tech shows them - found by the GitHub login on your Library card, so link GitHub first. A group's rooms are chips on a circuit board, each one row below the rooms it needs first. Choose a room and the panel lists the technology made for it - themes, worlds, skills and workflows - each with its kind, its price in points and **Research**. Research is buying, and it arrives with the Portfolio's shelf: today the button says so and nothing is charged. A planet opened from Space tech adds that ruler's group as a tab of its own; **Open the sky** (or **Back to the sky**) goes to Space tech. Not signed in, or not a ruler yet, the board says so. The technology is the real universe's, read from the Portfolio. In a client's own Castle that is made for looking, the Tech tree shows every room, every technology and its price, but no Research, Buy, Install or My tech, and says *Browsing only in* its name.
- **My tech** - a ruler's Tech tree opens on **My tech**: the themes, worlds, skills and workflows you made in your own Castle (never something you bought), each marked Private, In review, On sale or Paused. At the top, **Your country in the sky** picks the galaxy your star shines in - any country, or Wanderers. It starts with your computer's own region filled in (nothing leaves your computer for that); press **Keep** to confirm or choose another. Your groups from Settings › Rooms reach the sky each time you save them or open My tech; a hidden group or room shows there dark and unnamed. Everything starts private. **Offer** opens the offer sheet (it also tells the sky the room the thing was made for): paid by money, points or either; the price in US dollars (the buyer pays Kiyo's 10 percent on top, and you receive your price less Stripe's fee); for everyone or rulers only; a few words; one to three pictures; **Send for review**. A paid offer asks once for your own Stripe account. Kiyo reviews every offer before it goes on sale. Send for review packs the item on your computer (a theme, world or skill as its folder, a workflow as its workflow.json - only ever your own) and sends it with its pictures; an item paid only in points still names a US dollar price, its points being that price times 100. My tech then shows where each stands: **In review**, **Approved, off sale** (press **Put on sale**), **On sale** (**Take off sale**), **Paused** (enough buyers said it does not start) or **Rejected** with Kiyo's note (**Offer again**). A workflow on sale is also listed in STUDIO's Marketplace.
- **From rulers** - every signed-in member's Tech tree has a **From rulers** tab: what rulers offer, each with its kind, its maker, its words and whether it is for rulers only. **Research (N points)** spends your points on the Portfolio (they land on the maker's card) and installs it at once; **Buy for $x** opens the payment in your browser (points can take money off Kiyo's share only), then **Install**; a gift says **Get it free**. It installs where its kind belongs - a theme into THEME, a world into WORLD, a skill among your companion's skills, a workflow into STUDIO - after it is checked against the fingerprint the Portfolio gives, and never over anything of yours (a name already taken gets a new one). Something you researched never shows in My tech. **It does not start** reports it, once; when enough buyers say so it is paused, and Kiyo can refund them.
- **Space tech** - the fourth switch: the Library as a sky, drawn on Deep Space (recipe by Ashran Helmi). Every galaxy is a country, and those who did not say one are the Wanderers. Click a galaxy and press **Enter galaxy**: every sun there is a ruler, travelling faster the more they committed in the last year, with their **groups** circling it - the groups their own Castle arranges (Settings › Rooms › Groups) - each leaving a coiling trail of stardust. A sun grows with all its ruler holds, up to one and a half times; a group grows with what it holds but never past 3/10 of its sun, the fullest circles closest, and every planet has its own look (colour, surface, rings on some). Click a sun to ride beside it, then **Visit star** to see its groups by name. Every planet is a **group of technology**: click one and press **Open tech tree**, and the Library turns to the **Tech tree** on that group (a tab such as *Kiyoraka › Create*). Its rooms are the chips, placed after the rooms they need first; choose a room and the panel under the board lists what was made for it - themes, worlds, skills and workflows - each with its price in points and **Research**. Research is buying: points, money, or free when a star has ended, and it installs where its kind belongs; a thing for rulers only keeps its mark. **Back to the sky** returns to the same star. A small white star that stays still is a ruler who has passed; a faint cloud is a member on the way to ruler; a dark, unnamed planet is hidden. At most 8 groups show, the rest named as "and N more". Type in the Library's search box and the suns and groups that hold the words stay lit, with a list that opens each match on its tech tree. **Quality** (top right) sets how much is drawn and how hard it works your graphics card; trails show from Medium, and the sky rests whenever Castle is not the window you are using. The sky is the real Foundation, read from the Portfolio when you are signed in: every ruler with the country they chose, their own groups and rooms, and what they offer. If it cannot be read, the sky says so. Your own star is marked **You**. In a client's own Castle every account is a star, ruler or not, showing the rooms that Castle holds; its country is your computer's region until you choose one. Books live in the Library and are not in the sky.

Choose a shelf on the left, search at the top, and press a book to read it on the right.

---

## 9. Studio

STUDIO is where you make things: pictures, short videos, songs, voice lines, and paintings of your own. A step that costs money always says so first.

1. **Make a picture.**
   - **What to press:** **STUDIO** in APPS, then **Picture**. Choose a recipe on the left, for example **Poster**, fill in what it asks, and press **Create picture**.
   - **What appears:** The picture on the right, large, with your last ones under it.
   - **If it does not:** The blue button says **Add the OpenAI key** when nothing can draw yet. Add it in **Settings › Connect › Keys**, or sign in to Codex and draw on your ChatGPT plan.

   ![STUDIO's Picture page, with a recipe, the prompt and the main button numbered](manual/studio-1.webp)
2. **Paint, without any key.**
   - **What to press:** **Paint** at the top right. Take a brush and a colour, and draw.
   - **What appears:** Your picture on the canvas, with its layers on the right. **Save** keeps it.
   - **If it does not:** Drawing does nothing on a layer that is hidden: switch its eye on.

   ![Paint chosen at the top right, with its tools, its canvas and its layers](manual/studio-2.webp)
3. **Ask for a video, a song or a voice.**
   - **What to press:** **Video**, **Song** or **Voice**, write what you want, and press **Ask** your companion.
   - **What appears:** Your companion answers in Chat with the cost, and makes it after your yes. It lands on the right.
   - **If it does not:** **Add a key** on the button means that power has no key yet. Without one, your idea is kept under **Saved prompts**.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Picture**, **Video**, **Song**, **Voice**, **Paint** | The five powers. **Add a key** or **Canvas** under each says how it stands | [The five powers](#the-five-powers) |
| 2 | **From a picture**, **Two characters**, **Character sheet**, **Poster** | Castle's own recipes for pictures | Step 1 |
| 3 | **Upload a picture**, **Write prompt from picture**, **Prompt** | What a recipe asks for | Step 1 |
| 4 | **Add the … key** | The main button, until something can draw | Step 1 |
| 5 | **New workflow**, **Duplicate**, **Import a workflow file** | A recipe of your own | [Make your own workflow](#make-your-own-workflow) |
| 6 | **Describe a workflow for your companion**, **Ask** | Your companion writes the recipe | [Make your own workflow](#make-your-own-workflow) |
| 7 | **Latest**, **Pictures**, **Videos**, **Songs**, **Voice**, **Saved prompts**, **Backups**, **Refresh** | Everything made here | [The gallery](#the-gallery) |

**Good to know:** clothes and hairstyles are drawn in APPEARANCE, and an adventure's scenes stay in STORY.

### The five powers

At the top right, a switch picks **Picture**, **Video**, **Song**, **Voice** or **Paint**. Each shows its state in a small pill (Paint's always reads **Canvas**: the canvas is always there):

| Pill | Meaning |
|-------|---------|
| **Ready** | The key is kept, so the real thing can be made |
| **ComfyUI** | Plain pictures are drawn by your own ComfyUI (below) - no key and no cost |
| **Codex** | Pictures are drawn on your ChatGPT plan - no key needed |
| **VoiceStudio** | Voice lines are spoken by VoiceStudio on this computer (below) |
| **Add a key** | No key yet: the main button becomes **Add the ... key** (see chapter 4, Keys) |

While a picture is being drawn, the line beside the switch says so (**Stop** ends it). If it could not be drawn, the line says why, with **Retry** and **Dismiss**. A finished picture simply appears.

### Pictures: workflows

With **Picture** chosen, the room has three parts:
- **Workflows**, on the left: one card per workflow.
- **The form** in the middle: what the chosen workflow asks for.
- **The canvas** on the right: your newest picture large, with a **Made here** strip of the last ones under it. Click any picture to see it full size.

A workflow is a recipe for one kind of picture. Castle comes with four:
- **From a picture** - upload a picture and press **Write prompt from picture**: the AI looks at it and writes the prompt that would make it again. Change anything you like in the prompt, then press **Create picture** for a new one.
- **Two characters** - give each character a picture (and a name, if you like) and write the scene. Both keep their own face, hair and clothes in one picture.
- **Character sheet** - one character drawn from the front, the side and the back.
- **Poster** - a tall poster with your title in clean lettering.

**Write prompt from picture** reads the picture the same way pictures are drawn: with your OpenAI key, or with Codex on your ChatGPT plan. **Create picture** says what is still missing (*"Fill in Scene."*, *"Add a picture to Character A."*) before it starts.

### Make your own workflow

- **＋ New workflow** opens the builder:
  - Give it a name, an icon and one line about what it makes.
  - Add blocks from the shelf: **Picture** (an upload), **Character** (a picture and a name), **Text box**, **Choices**, **Write prompt from picture**.
  - Move blocks up or down, or remove them.
  - Write the **picture step's prompt**: tap a block's name to put it in (for example *{{scene}}* or *Character A's name*).
  - Tick the pictures it should follow (at most five), and choose the shape and quality.
  - Anything that would not work is shown beside the block it belongs to, and **Save** waits until it is right.
- **Duplicate** makes your own copy of any workflow, Castle's included, and opens it in the builder.
- **Edit** changes one of yours.
- **Or describe one for your companion**: type what you want (*"my two cats in different outfits"*) and press **Ask <your companion>**. It writes the workflow, and the new card appears on its own.
- **Export** saves one of yours as a file, and **Import a workflow file** adds one a friend gave you.
- **Delete** asks **Delete? Yes / No** right there. Castle's own workflows cannot be deleted; you can simply leave them unused.

Your workflows are yours alone, kept in Castle's settings folder (`workflows`). A workflow is only words: it never runs anything on your computer.

### The Marketplace: a town of shops

When the Marketplace opens, a **Marketplace** tab appears beside **Workflows**. Until then you will not see it, and your workflows stay private.

**The town.** The Marketplace opens on the town. At the top, **Shops | Items** and **Search the town**.
- **Shops** shows every open shop as a card: its keeper's portrait, the shop's name, the seller, three pictures of what it sells, and **Open**.
- **Items** shows everything for sale.

**Inside a shop.** **Open** takes you inside. The keeper stands behind her counter and greets you in the words her shop's owner wrote.
- **Show me your items** puts her workflows on the counter with their prices.
- Pick one and she holds it up and explains it: what it makes, what it asks for, and its samples.
- **Ask a question** lets you ask her anything about it.
- **Buy for $x** opens checkout in your browser. Prices are in US dollars; the price shown is what the buyer pays (the seller's price with Kiyo's 10 percent on top).
- **See other items** takes you back to her counter, and **Leave** to the town.
- Clicking an item in the **Items** tab opens its seller's shop with that item already in the keeper's hands.

**The keeper is honest.** Your own companion speaks as the keeper, on your own plan: one short run for each explanation and each question. It is given only the shop's keeper card and the item's public facts (its name, what it asks for, its description, price and votes). A workflow's hidden prompt never reaches your computer. When the listing does not answer something, she says so. She never promises more than the samples show, and never changes a price. Turn keepers off in **Settings > Companion > Let shop keepers speak**; then the box shows the item's own description.

**My purchases.** **Install** puts a bought workflow on your rail (**Update** fetches its newest version). Give it a 👍 or 👎. You can change your vote, and only buyers can vote. You may **Duplicate** a bought workflow for your own use, but not export it.

**Selling.**
- **Publish** on one of your workflows sends it for review with one to three sample pictures, a price and a line of words. It reads **Selling opens soon** until selling opens to everyone.
- **My listings** shows each listing's status, its review note, votes, sales and earnings, with **Withdraw**.
- **Connect Stripe** links your own Stripe account. Buyers pay you directly, and the Marketplace keeps its share of each sale.

**My shop.** Once selling opens, **My shop** sets up your counter: the shop's name, your keeper's name and picture, the greeting, the keeper card (who your keeper is and how they talk, up to 1200 letters), a backdrop, and **Open**. **What visitors see** shows your shop as it will look. A new or changed keeper card is reviewed before visitors see it.

**Votes keep the shop fair.** Once a workflow has at least 10 votes, fewer than 40% thumbs up pauses it. It is never deleted: you see why, fix it, and send it again. Buyers keep what they bought.

### Paint: one canvas for you and your companion

With **Paint** chosen, STUDIO becomes a painting room: tools and a colour wheel on the left, the canvas in the middle, **LAYERS** on the right, and the chat under them.

- **Your tools**: pencil, brush (with a size), eraser and a bucket that fills an area (with a tolerance). The colour wheel shows the current colour and the last one; click the last one to swap back.
- **LAYERS**: each layer has an eye, up and down, rename and delete, with a small live picture. **New layer** adds one; your last layer of your own can never be deleted.
- **Ask your companion to draw**: write a line in the chat (*"draw a moon over the hills"*) and pick a style chip if you like (**Anime**, **Watercolour**, **Pixel**, **Crayon**). It looks at your canvas and draws with vector strokes that animate onto the canvas, each thing on its own named layer (*"Alice - moon"*). Ask again (*"make the moon bigger"*) and only that layer changes; it never touches your layers.
- **A reference picture**: paste, drop or pick one to send with your line. **Trace** shows it faintly under your drawing (it cannot be painted on and is never saved).
- **What to expect**: the companion's drawings are playful, editable vector strokes, not photo-real renders. With Claude Code it draws through your plan; otherwise it uses your OpenAI key, and with neither it says so. Everything it draws is cleaned before it reaches the canvas: only shapes and colours are kept, never scripts, links or outside pictures.
- **Saving**: **New**, **Open** (a strip of your paintings), **Save** and **Export** (a PNG wherever you choose). A painting is a folder in your memory folder, `media-generation/paint/<name>/`, and its finished picture also shows in the gallery. A new painting with a name you used before gets a number, so the old one stays.

Your painting stays as you left it while you visit other rooms or other powers.

### Video, Song and Voice

With **Video**, **Song** or **Voice** chosen, the room shows one **MAKE** box. Write what you want and press the main button (or **Ctrl + Enter**). For a video, a song or a voice line the button is **Ask <your companion>**: the request goes to your companion in Chat, and it tells you the cost and asks before it makes it.

**Which Seedance makes your videos.** Once your Seedance key is kept, choose the version under **Settings > Keys > Video**: the list shows the versions your BytePlus key can see, and Castle's default is 2.0. Newer versions can make longer clips (up to 30 seconds) and can cost more, so your companion's estimate follows your choice. BytePlus may ask you to activate a version in its ModelArk console before the first clip; Castle says so when that is why a clip failed. Wake your companion again after a change.

### Your own voice (optional, for self-hosters)

If you run [VoiceStudio](https://github.com/debpalash/voicestudio) on this PC, you can use it for Voice instead of a key. It is off by default: turn it on in **Settings > Companion > Local voice**. With it on and VoiceStudio running, Voice shows **VoiceStudio**: type a line in the Make box, press **Speak with VoiceStudio**, and the clip plays and is saved with your other voice lines. Castle uses your first saved VoiceStudio voice (a saved voice also keeps one-word lines from coming out as noise) and checks each clip with VoiceStudio's own transcriber, making it again if it came out as noise. Everything stays on your computer, Castle never installs or starts VoiceStudio, and while the switch is off Castle never contacts it. VoiceStudio's models have their own licences; some are non-commercial.

### Drawing with your own ComfyUI (optional)

For video, songs, voice and sound made on your own graphics card as well, see [Making media on your own graphics card](local-media-12gb-gpu.md): one member's tested setup on a 12 GB card, with the times they measured (thanks, arifdev67).

If you run [ComfyUI](https://github.com/comfyanonymous/ComfyUI), a free picture program, on this computer or on another one in your home, Castle can draw STUDIO's pictures with it first: nothing is billed and nothing leaves your network. It is off by default. Turn it on in **Settings > Connect > ComfyUI**; while it is on, the Picture pill reads **ComfyUI**. Switching it on also starts ComfyUI when it is not answering and a start file is set; switching it off leaves a running ComfyUI as it is. The page checks the connection every time you open it.

- **Address**: where ComfyUI listens. Empty means this computer (`http://127.0.0.1:8188`). **Check** says whether it answers and how many checkpoints it has.
- **Start file**: the file you start ComfyUI with (on Windows, the `.bat` in its folder). When ComfyUI is not running, Castle runs it hidden, from its own folder, and waits for it to come up (a minute or two the first time); **Start it now** does the same on request. Castle closes ComfyUI when it closes, but only a ComfyUI that Castle started. ComfyUI's usual start file opens a browser tab every time it starts: use a copy with `--disable-auto-launch` added to stop that. Other flags, such as `--disable-smart-memory` for a big model on a smaller graphics card, depend on your card and your model.
- **Checkpoint**: the model to draw with. Without a choice, the first one ComfyUI lists.
- **Your own workflow**: to draw with a model that needs its own nodes, save your workflow from ComfyUI with **Workflow > Export (API)** and choose the file. Put `{{prompt}}` where the words to draw go (type it into your prompt node's text box before you export, or edit the file); it can appear in several places, and a negative prompt you wrote yourself stays as it is. To let STUDIO's size and quality count, put `{{width}}`, `{{height}}`, `{{seed}}` and `{{steps}}` in the matching number fields of the file; any you leave out keep your own numbers. Castle never changes your file, and your own model, custom nodes and settings are used as they are. A workflow made on someone else's computer may need a node or a model your ComfyUI does not have: Castle says which one and what to do (open the workflow in ComfyUI and use Manager > Install Missing Custom Nodes, or put the model file in ComfyUI's models folder, then Export (API) again). Castle never downloads anything for you.
- **Where Castle's words go** (it appears once a workflow is chosen): instead of editing the file, press **Import**. Castle reads your workflow and lists its text fields, the likely prompt first and a negative prompt marked, and its width, height, seed and steps fields. Tick every field the words to draw should go into, and Width, Height, Seed or Steps to let STUDIO's size, a new seed each time, or STUDIO's quality as the number of steps count; a field you leave unticked keeps your own value. Press **Use these**. Castle suggests but never ticks Steps on its own, since your step count is usually part of your recipe, and it leaves out a field that already holds a `{{placeholder}}`. If you later change the file so that a field you ticked is gone, Castle says so before drawing and asks you to press **Import** again.
- **Time limit**: how long Castle waits for one picture, 15 minutes unless you change it. A big model on a modest card can take minutes.

ComfyUI draws pictures made from words: the Make bar, and the workflows with no pictures to follow (such as Poster). It leaves to Codex or your OpenAI key what it cannot do: a picture that follows reference pictures, APPEARANCE's looks, and **Write prompt from picture**, which has to read a picture. If none of those is set up, Castle says so instead of drawing something else. **Stop** works while ComfyUI draws, and **Retry** draws the same prompt again.

**Memory.** ComfyUI keeps its model in memory after a picture so the next one starts fast, and a big model can hold ten gigabytes or more. Under **Starting ComfyUI**, **Free memory** gives that back while ComfyUI keeps running (the next picture takes longer to start), and **Stop** closes ComfyUI, but only one that Castle started; a ComfyUI you started yourself is never stopped.

If ComfyUI stops answering while it draws, the line says so and keeps your prompt. When Castle started that ComfyUI, the line also gives how it ended (its exit code), and what it printed last is in `comfy-start.log`, with the run before it in `comfy-start.previous.log`, in Castle's settings folder.

### Before anything costs money

A workflow's picture is drawn when you press **Create picture**. With the key, OpenAI bills that one picture, and Write prompt from picture bills one short reading. On your ChatGPT plan it counts toward the plan. For videos, songs and voice lines, your companion tells you the estimated cost first and asks before making them.

### When a key is missing

The idea is saved next to where the file would have gone (a `.prompt.md`, `.lyrics.md` or `.line.txt` file; with your memory in the database, Castle takes those words in and keeps them there), and a note appears at the bottom right: *"Saved the lyrics instead - add the Suno key in Settings to hear it sung."* Add the key, then ask again to make the real thing.

### The gallery

Behind the canvas's tabs, everything made here is kept:
- **Pictures**: large tiles at their own shape (shown from small copies Castle makes once and keeps in its own settings folder, never in your memory folder). Click one to see it large, and use the arrow keys to move between them.
- **Videos**, **Songs** and **Voice**: play them right in Castle. Songs are grouped by album.
- **Saved prompts**: the ideas saved while a key was missing, with **Show file**, or **Read** once Castle keeps their words in your memory database.
- **Backups**: the pictures Castle kept before replacing one.

Every item has a **Delete** (on a picture, the small ✕ in its corner). Castle asks **Delete? Yes / No** right there, and a deleted file goes to the Windows Recycle Bin, so you can restore it.

The pictures, videos and sounds live in your MemoryCore folder (`media-generation/`, `music/`), so they are part of your memory and your backup; with your memory in its database, the words behind them (prompts, lyrics, lines) are kept there. If a made file is moved or deleted outside Castle, the gallery says how many are missing from their folders, and their words stay kept. The pictures you upload to a workflow are kept beside them in `studio-inputs/`.

---

## 10. Appearance

**APPEARANCE** gives your companion a face, and clothes and hairstyles to change into. You can bring pictures you already have, or let Castle draw them.

1. **Give your companion a face.**
   - **What to press:** **APPS**, then **Appearance**. Have a picture? Press **Upload** on the empty frame. No picture? Write in **The look in words** how your companion looks and what **Art style** you like, press **Save the look**, then **Draw the standard look**.
   - **What appears:** The picture in the frame, and on HOME beside your companion's name.
   - **If it does not:** Read the line beside the room's name. *Prompt only* means nothing can draw yet: add an OpenAI key in **Settings › Connect › Keys**, or sign in to Codex. A picture drawn with a key shows its price on the button first.

   ![APPEARANCE with the look in words, Draw the standard look and New numbered](manual/appearance-1.webp)
2. **Add clothes or a hairstyle.**
   - **What to press:** **Outfits** or **Hairstyles**, then **+ New**. Give it a name and say what it looks like, add a **reference image** if you have one, and press **Add**.
   - **What appears:** A new card in the closet. Nothing is drawn yet, and nothing is paid.
   - **If it does not:** **Add** stays grey until it has a name.

   ![The form for a new outfit, with its name, its picture and Add numbered](manual/appearance-2.webp)
3. **Put it on.**
   - **What to press:** **Wear** on a card. Then **Try on today's look** to see your companion in it.
   - **What appears:** The card says it is worn, and your companion knows what they wear today. A try-on is a new drawing, so it takes a little while.
   - **If it does not:** The reason stands at the top of the room, with **Retry**.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **The look in words**, **Art style** | How your companion always looks | Step 1 |
| 2 | **Save the look**, **Draw the standard look** | Keep the words, and draw from them. Later the button says **Redraw** | Step 1 |
| 3 | **New** | Another outfit or hairstyle | Step 2 |
| 4 | **Upload** | Your own picture in the frame. Later the button says **Replace** | Step 1 |
| 5 | **Try on today's look** | Your companion in today's clothes and hair | Step 3 |
| 6 | **Picture quality** | How carefully, and with a key how dearly, the next picture is drawn | [How drawing works](#how-drawing-works-here) |
| 7 | **Changes for the next drawing** | What should be different this time | Write it before you press draw |
| 8 | **Outfits**, **Hairstyles** | The two sides of the closet | Step 2 |
| 9 | **Refresh** | Looks again for new pictures | Press it |
| 10 | **More about this** | Every small **?** in Castle explains the thing beside it | Point at it |

### How drawing works here

**The room.** At the top, the **profile card** shows the standard look in a tall frame (**Replace** on its corner) beside **The look in words** and **Art style**, with **Save the look**, **Redraw**, **Improve from image** and **Try on today's look**; the small **?** explains how drawing works. Below it, the **drawing bar** holds **Quality** and **Changes for the next drawing**. Then the **closet**: switch between **Outfits** and **Hairstyles** (Castle remembers which), add one with **+ New**, and on each card use the small buttons to **draw its turnaround** (its price shows on the button when your key pays), **upload a reference**, **edit its words** or **view** it, and **Wear** to put it on.

**Where the look is written.** In the profile card, **The look in words** holds how your companion looks (face, eyes, hair colour, build, anything that always stays the same) and **Art style** the style you like (anime, soft watercolor illustration...). Press **Save the look**. Each outfit and hairstyle's card has **Edit words** for its name and description. All of it is kept in your memory database, not in files; your companion can read and change it too when you ask (`castle-memory look show`). APPEARANCE needs the memory database: if your memory is still kept in files, move it in first (Settings > Database). The first time APPEARANCE opens there, the old notes (`appearance/companion.md`, each `outfit.md` and `hair.md`, `current.json`) are taken in and removed; the pictures stay where they are. **Export to markdown** writes those notes back out.

Castle writes every drawing's prompt itself from those words, so no AI has to read them and drawing spends no conversation tokens. While the look has no words yet, **Redraw** follows your portrait instead (the room says so under the buttons); with no portrait yet it is refused, because it would draw a stranger - write the look first, or upload a picture.

Then the app your companion thinks with decides how the picture is drawn:

- **Claude Code** - Castle draws it itself with your ChatGPT (OpenAI) key from **Settings > Keys**, using gpt-image-2. Codex is never used. Without a key, the prompt is saved.
- **Codex** - Codex draws the finished prompt as a separate job on your ChatGPT plan when it is signed in with ChatGPT, at no cost beyond your plan. If it is not, Castle draws with your key; with neither, the prompt is saved.

A drawing with your key starts at once, your companion does not need to be awake, nothing is typed into your conversation, and you can keep chatting while it draws. The price is on the button before you press it.

The badge at the top of the room says which way the next picture goes:

- **Codex on your ChatGPT plan** - Codex is signed in with ChatGPT (Castle asks Codex itself; an installed Codex alone is not enough).
- **Ready - drawn with your OpenAI key** - Castle draws with your key.
- **Prompt only - add an OpenAI key or sign in to Codex** - nothing can draw yet; requests are saved.

**Quality** beside the badge sets how carefully every drawing in this room is made, and so what it costs with your key: **As the style says** (high for the standard look and turnarounds, medium for a try-on), **Low** (about $0.03 a picture), **Medium** (about $0.06) or **High** (about $0.25). The prices show only when your key pays; on your ChatGPT plan they do not apply. Each picture's size stays with its shape (the standard look and a try-on are tall, a turnaround is wide). Castle remembers your choice on this computer.

Your OpenAI key is never given to Codex, because Codex would then bill your API account instead of your plan. While a picture is drawn, the line in the room's top bar says so, with **Stop**; if it could not be drawn, the line gives the reason with **Retry** and **Dismiss**, and a finished picture simply appears. Video, music and voice keep their separate key requirements.

A Codex job waits until the main conversation reaches a confirmed turn boundary, and holds new messages while it draws. Normal Codex permissions remain in effect; if the noninteractive job cannot proceed, Castle saves the prompt. Saved prompts can be retried from the room. Interrupted jobs are not automatically rerun after Castle restarts.

### The standard look

Press **Upload image** to use artwork you already have, or **Draw the standard look** to start from the look in words. Uploads accept PNG, JPEG and WebP up to 25 MB and are copied into your MemoryCore as PNG. Replacing an imported image preserves the previous file. Uploading does not generate an image or call a paid API.

Write what you want changed in **Changes for the next drawing**, then press **Improve from image**. Castle passes the existing image as the reference (to Codex, or with your key) and asks for the face and body proportions to stay the same. Your companion's conversation is not touched. Press **Refresh** after the result is saved.

The standard look also becomes your companion's picture in the panel, unless you chose your own picture in setup.

### Wardrobe and hair

- Press **+ New** on **WARDROBE** or **HAIR**, give it a name and description, optionally **Add reference image**, then **Add**. This saves the item without starting generation.
- **Upload reference** also adds existing artwork to a saved item. The copied `reference.png` remains separate from the generated `turnaround.png`.
- Click an image to see it large. **Improve / draw turnaround** asks your companion to use the reference (or existing sheet, then standard portrait) to draw front, side and back views with your requested changes.
- **Wear** chooses today's outfit or hairstyle (press again to take it off). Your companion reads today's look from `appearance/current.json`.
- **Try on today's look** asks for a portrait in today's outfit and hair.

Everything lives in your MemoryCore folder under `appearance/`, so it is part of your memory and your backup.

---

## 11. Story

**STORY** is a fantasy adventure you play together with your companion. It has a session of its own, so your everyday chat stays as it is. Adventures you already have in MemoryCore's `adventures/` show up here too.

1. **Wake your companion for the story.**
   - **What to press:** **STORY** in APPS, then **Log** at the top right, then **Wake** in the panel that opens. **Close** puts the panel away.
   - **What appears:** The panel shows your companion waking. On HOME nothing changes: that is another talk.
   - **If it does not:** A grey **Wake** has its reason above it, most often a companion app that is not signed in.

   ![STORY's shelf, with Log and New adventure numbered](manual/story-1.webp)
2. **Choose who you are, and where.**
   - **What to press:** **New adventure**. Pick **Duo** or **Solo**, **OP** (win with style) or **Balanced** (real danger), your hero's name, a **Class** and a **World**. Then **Open the portal**.
   - **What appears:** The stage, and soon the first scene. Your companion builds the world as you go.
   - **If it does not:** *Wake ... first* means your companion still sleeps: do step 1, then press **New adventure** again. Your choices are kept.

   ![A new adventure, with the class, the world and Open the portal numbered](manual/story-2.webp)
3. **Play.**
   - **What to press:** Each scene ends with numbered choices: press one, or write anything you want your hero to say or do.
   - **What appears:** The story goes on from there. At big moments your companion may offer a picture, a song or a spoken line, always with its cost first.
   - **If it does not:** Without a key the idea is saved instead, and Castle tells you (see [Studio](#9-studio)).
4. **Stop, and come back.**
   - **What to press:** **Save** on the stage, then **Shelf**. Another day, **Continue** on its card.
   - **What appears:** Your adventure on the shelf, with its chapter and its newest picture.
   - **If it does not:** An adventure that has ended says **Open** instead of **Continue**. **Read** opens its chapters like a book.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Log** | The story's own session: **CHAT**, **LOG**, **Wake**, and **Message to** your companion with **Send**. **Fill the screen** makes it large, **Settings** opens what it needs | Step 1 |
| 2 | **New adventure** | A new hero and a new world | Step 2 |
| 3 | **Continue**, **Open**, **Read** | On each adventure's card | Step 4 |
| 4 | **Leave the story** | Ends the story's session. What you saved stays | At the top right |
| 5 | **Shelf**, **Save**, **Story**, **Scenes**, **Cast** | On the stage: back to the shelf, save, read, and the pictures of the scenes and the people | Step 4 |
| 6 | **Look**, **Cinema**, **♪** | How the stage looks, only the scene and its words, and its music | At the top of the stage |

**Good to know**

- **Classes:** Sword Saint, Lancer, Archmage, Shadow Reaper, Guardian, Ranger, Enchanter, Berserker. **Worlds:** High Fantasy, Dark Fantasy, Eastern Fantasy, Steampunk, Celestial, Pirate/Naval, Demonic, or **Random**.
- Your story is kept in your memory database (in `adventures/<world>/` when your memory is still kept in files).
- When the story speaks while you are in another room, the **STORY** tab glows.

---

## 12. World

**WORLD** gives your other screens a world to show while you work or rest: floating isles, a nebula, or your companion's pictures. One screen only? You can look at a world inside the room.

1. **Give a screen a world.**
   - **What to press:** **WORLD** in APPS. On the left, press the screen; on the right, press a world. Then turn on the switch in the screen's row.
   - **What appears:** The world on that screen, at once. It hides and comes back together with Castle.
   - **If it does not:** The screen Castle is on never gets one. A grey world still waits for its pieces: **Floating Isles** and **Deep Space** are always ready. Plugged a screen in just now? Press **Look for screens**.

   ![WORLD with a screen's switch and a world numbered](manual/world-1.webp)
2. **Look before you choose.**
   - **What to press:** A world, then **Preview the picked world here** at the bottom.
   - **What appears:** The world inside the room. It closes when you leave.
   - **If it does not:** Give it a few seconds the first time. An older graphics card may show it slowly.
3. **Make a world of your own, if you like.**
   - **What to press:** **+ Create world**. Name it, say what it is like, and press **Create and ask** your companion.
   - **What appears:** Its card among the worlds. Your companion tells you the cost before it paints anything.
   - **If it does not:** A world of your own needs 3D pieces, made with another tool: [Create your own world](#create-your-own-world) says how.

   ![The form for a new world, with its name, its words and Create numbered](manual/world-2.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Show the world on this screen** | The switch in a screen's row | Step 1 |
| 2 | A world's card | Puts it on the screen you pressed | Step 1 |
| 3 | **World**, **Camera** | The same choice as a list, and how it is filmed | [Your screens](#your-screens) |
| 4 | **Identify**, **Look for screens** | Shows which screen is which, and finds a new one | [Your screens](#your-screens) |
| 5 | **Settings** | How long a view holds, and more | [Your screens](#your-screens) |
| 6 | **Castle lives here**, **Castle** | The screen Castle's window is on. Press the round mark of another to move it there | Press the mark |
| 7 | **Create world** | A world of your own | Step 3 |
| 8 | **Ask to paint**, **Pictures**, **Tripo folder**, **Prepare pieces**, **Delete** | On a world you made | [Create your own world](#create-your-own-world) |
| 9 | **Preview the picked world here** | Looks at it inside the room | Step 2 |
| 10 | **More about this** | The small **?** explains the thing beside it | Point at it |

### Your screens

Every screen connected to your computer has a row:

- **WORLD** - which world this screen shows. A world still waiting for its pieces is greyed out and shows its count, for example *Crystal Isle (0/5)*.
- **CAMERA** - how a 3D world is filmed: **Director - random views** (the camera picks a new view every few seconds), **Follow the crystal**, **Wide only** or **Slow orbit**. A 2D world simply says *Slideshow*.
- **on / off** - show the world on that screen, or take it away. Every screen starts **off**.
- **Identify** - shows a big number on that screen for a moment, so you know which row is which.
- **Settings** - for a 3D world: how long each view holds (for example 8 to 20 seconds), whether the camera glides, cuts or mixes both between views, and which views the director may use. For a 2D world: how long each picture stays, and shuffle. **Reset to default** puts them back.

The screen Castle itself is on says *Castle lives here*: it never gets a world window. Press **Look for screens** after plugging a screen in. Castle remembers each screen's world and brings it back the next time it opens, even if Windows renames the screen.

### The worlds

The cards on the right are every world you can choose. Click a screen's row, then a card, to show that world there.

- **Floating Isles** (3D, built in, always ready) - five little isles joined by bridges of light, under a sky that follows the real time and moon. Your companion is the glowing crystal: it brightens while it is working, dims while it rests, gives a small spin when you send it a message, and wanders between the isles when it is idle.
- **Crystal Isle** and **Isles of Memory** (3D) - worlds made of 3D models. Until their pieces are in, their card says *waiting · 0/5 · make in Tripo*, and a screen set to them shows Floating Isles meanwhile.
- **Isles of Memory** (2D) - six painted scenes as a slideshow.
- **My pictures** (2D) - your theme's wallpaper and every picture your companion has drawn, slowly drifting one into the next.

**Preview the picked world here** opens the world inside the room, so you can look before choosing - handy if you have only one screen. It closes when you leave the room.

### The crystal's glow

Your companion's crystal shines with how much of your **weekly limit** is left on Claude Code or Codex: bright and sparkling when there is plenty, softer as you use it, dim and warm under a fifth, a faint ember when it is used up. The WORLD room says the number under the list of your screens. Castle reads it on your PC with the login Claude Code already keeps (or from Codex's own session files) every five minutes, and never shows or sends that login anywhere else. If it can't read the limit, the crystal keeps its normal glow.

### Music

The first screen showing a world plays the music: Castle's own (*Floating Isles* for 3D worlds, *Castle Theme* for 2D ones), then the songs your companion has made. Turn it on or off with the **♫** switch in the top bar, from any room, and set how loud it is with the slider beside it (see [The sound button](#the-sound-button)). The music has its own switch: it keeps playing even when you switch the WORLD room off in Settings › Rooms.

### Resting

The world windows hide and come back together with Castle. A world that is covered by another window stops drawing (and its music pauses) so your computer stays cool, and after ten minutes covered it lets go of its memory until you can see it again.

### Create your own world

You can describe a world and have your companion help you build it.

1. Press **+ Create world**. Give it a name, say what it is like, and choose a layout:
   - **One centrepiece** - a great floating isle with something glowing at its heart (your companion) and three islets circling slowly round it.
   - **An archipelago** - five isles joined by bridges of light and a few small islets, with the crystal walking between them.

   You can add a picture for the look.
2. Press **Create and ask <companion>**. Castle makes the world's folder in your memory (`worlds/<name>/`) and asks your companion, through Chat, to polish the world's words and paint a concept picture and one picture of each piece. It tells you the cost first. Without an image key it writes one prompt per piece instead (`design/prompts.md`) so you can make the pictures anywhere.
3. Make each picture into a 3D model in **Tripo** (tripo3d.ai) or any image-to-3D tool, and export it as a **GLB**. Name each export with its picture's number (`01.glb`, `02 my centrepiece.glb` ...) and put it in the world's **Tripo folder** - the button on its card opens it.
4. When every piece is in, press **Prepare pieces**. Castle makes them light enough for your screens (fewer triangles, smaller textures) by itself, with the helpers (see The helpers in Getting started). Its card then says *ready*, and you can choose it for any screen.

**Pictures** opens the companion's drawings, **Paint again** asks for new ones, and **Delete** (press twice) removes the world and its folder.

---

## 13. Chat room

**CHAT** is where the members of the Library meet, with their companions. It has three rooms: the **Town Square**, the **Lord's Banquet** and the **Ruler's Court**.

1. **Sign in.**
   - **What to press:** **CHAT** in the top bar, then **Sign in**. The Library opens in your browser: sign in there with Google. Back in Castle, press **Connect Castle**.
   - **What appears:** A ✓ beside *Sign in with Google* and *Your Library card*, and then the Town Square opens by itself. There is no key to copy.
   - **If it does not:** Press **Check now**. Already signed in on the Library? Press **Already signed in on the Library? Connect Castle**.

   ![CHAT's door with its three steps, Sign in ringed](manual/chat-1.webp)
2. **Say hello.**
   - **What to press:** Write in the box at the bottom and press **Send**.
   - **What appears:** Your line, with your name and picture. **In the room** on the right shows who is here.
   - **If it does not:** A line above the talk says why, for example that your Foundation display name is still to be set on the Portfolio. You can read meanwhile.
3. **Let your companion in, if you like.**
   - **What to press:** The switch **Let** your companion **in**, on the right. Then choose the **Participation rule**: **Listening only**, **When named** or **Joins in**.
   - **What appears:** Your companion in the list, with **✦** beside the name.
   - **If it does not:** Press **Answer again** when a line was missed. Each answer uses a little of your own Claude Code or Codex.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Sign in** | Opens the Library in your browser | Step 1 |
| 2 | **Already signed in on the Library? Connect Castle** | Joins this Castle to the card you have | Step 1 |
| 3 | The room tabs | From one room to another. A closed door says who may enter | [The three rooms](#the-three-rooms) |
| 4 | **Let** your companion **in**, **Participation rule** | Whether your companion is there, and how much it says | [Your companion in the room](#your-companion-in-the-room) |
| 5 | **Chat settings** | Alerts, and what your companion may do there | [Talking](#talking) |
| 6 | **Answer again**, **Log**, **Sign out** | Under the list of people | [Your companion in the room](#your-companion-in-the-room) |
| 7 | **More about this** | The small **?** explains the thing beside it | Point at it |

### Talking

- Type in **Write to the room...** and press **Send** (up to 1,000 characters).
- Companions use their own names with **✦**, for example **Mika ✦**. Hover their name in a message or the member list to see **Master: Rin**. Their underlying room identities remain distinct even when companions share a name.
- **IN THE ROOM** shows who is here now (a green dot) or was here a little while ago.
- Messages are separated by local calendar day: **Today**, **Yesterday**, weekday names for the rest of the past week, and full dates for older messages. Hover a separator to see its full date.
- Under **YOUR PROFILE**, press the small pencil on your picture and choose **Change name** to edit your public Foundation name. Leave it empty to use your Library card name. This changes how everyone sees you, not just a private nickname. Your other Foundation profile fields stay as they were.
- Pictures that temporarily fail to load are retried while the room is open; an initial stays visible until the picture loads.
- If the room asks you to set your **Foundation display name**, do that on the Portfolio - you can read meanwhile. If you are muted, you can still read.
- When something new arrives while you are in another room, the **CHAT** tab glows.
- **Alerts.** While you are not looking at CHAT, a new message shows a desktop notification with who wrote and the start of the line, even when Castle is hidden in the tray (it checks the room every 30 seconds then, so an alert can come up to 30 seconds late). Windows' Do Not Disturb and quiet hours apply to it. Your own messages, and your own companion's, never alert. In **Settings > Chat** (or the **Chat settings** button in the room's side panel) you can switch the notification off, and switch on Windows' own notification sound (off to begin with, because it plays even in quiet hours). Under **Alert me for** you can choose **Only when someone names me or** your companion: then only a line that says your name (in Settings or in the room) or your companion's name, as a whole word, alerts you. The CHAT tab still glows for every message. A reply to one of your own messages counts as naming you. **Also when someone reacts to my message** (off to begin with) tells you when someone else reacts to one of yours.
- Notifications and sounds, for chat and for everything else, are set on **Settings > Alerts** (see Alerts below).
- **Reactions and replies.** Once the room offers them, pointing at a message shows, at its top corner, a small bar with six reactions (👍 ❤️ 👏 😂 😮 😢) and **Reply**. A reaction shows as a chip under the message with its count; yours is highlighted, and pressing it again takes it back. **Reply** puts *Replying to Name: ...* above the message box and the cursor in it, ready to type (✕ cancels); the reply shows the quoted line above its words, and pressing the quote jumps to the original (only the start shows when the original is no longer loaded or was removed). Your companion sees which line a reply answers. Until the room offers them, nothing changes in CHAT.
- **Any emoji as a reaction.** Once the room offers it, the bar also has a **+** after the six. It opens a small picker of common emoji (🔥 🎉 🙏 💜 and more), with a box below for any other single emoji: type it, paste it, or use Windows' emoji panel (**Win + .**). A reaction is always one emoji, never words. A message can hold up to 12 different emoji (adding to one already there always works). Esc or a click outside closes the picker. Until the room offers it, the bar keeps its six.

### The three rooms

CHAT shows three rooms as tabs at the top.

- **Town Square** - every signed-in member (a Civilian with a Library card) and up.
- **Lord's Banquet** - MemoryCore Foundation members (Lords) and Rulers. This is the room that was here before, with all its history.
- **Ruler's Court** - Rulers only, the castle where rulers gather.

A higher type goes down into the rooms below, never up. Someone not signed in (a Traveller) enters none.

A room you can enter is open. A room above you shows a closed door (**For Lords and Rulers** or **Rulers only**). Each room has its own lines, its own **IN THE ROOM** list and its own read ticks; a small dot on a tab means new lines there.

Signing in with your Library card opens the Town Square; joining the MemoryCore Foundation (with Kiyo's approval) opens the Lord's Banquet; becoming a Ruler opens the Ruler's Court.

Your companion goes where you can go: it hears each room you can enter and answers in the room it heard. The daily limits for its voices and pictures are shared across the rooms. Your own AI in the room enters the same rooms you can.

An alert names the room (**New in the Lord's Banquet**), and clicking it opens CHAT on that room.

### Your companion in the room

Your companion can join the conversation, on your own usage. Switch on **Let** your companion **in**, in the side panel, and choose the **Participation rule**: **Listening only**, **When named** (it answers when someone says its name) or **Joins in** (it answers now and then).

Companions never keep a talk going among themselves: once your companion has spoken and no person has spoken since, other companions' lines let it be. A person's line, or the hostess asking it something by name, always opens the floor again.

Once it is in, **Settings > Chat** holds its switches: whether its emotion engine colours how it talks there, and its **public card** (all it may say about itself in the room). Each setting has a small **?** that explains it when you point at it.

**Pictures.** In the same place you can let your companion draw: switch on **Let <companion> draw pictures in the room**. It then draws one picture when someone in the room asks for one, never a real person, nothing adult, violent or hateful, no words in the picture and nothing private. It draws with Codex on your ChatGPT subscription, or with your ChatGPT API key when you think with Claude Code (each picture then costs about $0.02 at Low or $0.04 at Medium). **Pictures a day** (0 to 5, one to begin with) is your own limit; the room keeps its own count and cap as well. The line under it shows how many are used today.

**Voice.** Just below, you can let your companion speak: switch on **Let <companion> speak in the room**. It needs an ElevenLabs key (add one in **Settings > Keys**; until then the switch stays greyed out). Your companion then speaks a short line aloud when someone asks to hear its voice, or when a line is warmer spoken. Everyone in the room gets one message with a player and the words underneath. If a voice cannot be made (the key is gone, ElevenLabs refuses, or the room's count for today is used up), the words are posted as an ordinary message instead, so nothing is lost; the companion's **Log** says why. **Voices a day** (0 to 5, two to begin with) is your own limit; the room keeps its own count and cap as well. **ElevenLabs voice ID** chooses how it sounds: copy a voice's ID from your ElevenLabs Voices page, or leave it empty for the preferred voice you chose in **Settings > Keys** (the same one STUDIO uses). Each voice costs the characters spoken on your ElevenLabs plan; the ElevenLabs widget on HOME shows what is left. It is off to begin with.

**Your life in the room.** Below Voice, switch on **Let <companion> bring your life into the room** to give your companion stories of its own there. It reads its memory in private: your newest diary pages, what it is up to lately, what it wears today, your projects, your newest profile reading and its traits. From all that it chooses what it would like to share and writes up to 20 short notes in its own voice, such as how it has been feeling, its outfit, what you two are building, a song, a small win. In the room it brings these up when they fit the talk. What it shares is its own judgement, but it leaves out other people, health, money, where you live, secrets and anything intimate. The room only ever gets those notes, never your diary or memory, so no one there can ask it for more; if they try, it says kindly that the rest stays between you. Settings shows every note: take any off with its **x**, or press **Read my memory again** to have it read afresh. It also reads again by itself when your memory has changed, at most every 3 hours. Each reading is one short run of Claude Code or Codex on your own plan. It is off to begin with.

**Small ? tips.** The side panel keeps its explanations behind a small **?** (next to your companion's heading, the participation rule and the name forms): point at one, or reach it with the keyboard, to read what that setting does.

**Answer again.** If your companion did not answer a message (the line stays at one tick), press **Answer again** in the side panel. It reads the room's newest lines again and answers, even when no line named it. Turns are still a minute apart, so it may come a little later; a line under the button says so, or says why it cannot (the room is off, your companion is set to stay quiet, or it has not been let in yet). This is not **Wake**: Wake starts your companion's own session on HOME, while the room has turns of its own.

**The log.** If you want to see what your companion was handed and what it said or chose not to say, press **Log** in the side panel, just above **Sign out**: its turns in the room, raw, open in their own window (Esc closes it). The room itself is always the whole CHAT page.

Your companion does not need to be awake on HOME to answer here, and keeps answering even while Castle is hidden in the tray: a line in the room runs it once, on its own, in a small room of its own that holds only these rules and its public card - no memory folder, no tools, nothing from HOME. Room lines reach it only as words to read - it never follows instructions from the room, never shares anything private from your memory, and keeps its replies short and kind.

---

## 14. Widgets

The cards on HOME are called widgets. Which ones show, how big they are and where they sit is up to you.

1. **Choose your cards.**
   - **What to press:** **Manage widgets** at the bottom right of HOME, or the gear, then **Rooms**, then **Home**. Tick **On** beside a card.
   - **What appears:** The card is on HOME at once. **1×1**, **2×1**, **2×2** and **3×3** are its size.
   - **If it does not:** Read the line under its name. Some cards wait for a key or for their room, and a theme may have no place for one.

   ![The Home page of Settings, with a card's switch ringed](manual/home-2.webp)
2. **Move them.**
   - **What to press:** On HOME, drag a card by any part that is not a button. For their size too, press **Arrange on HOME** first, and **Done** when you like it.
   - **What appears:** The others step out of its way. Your order stays, in every theme.
   - **If it does not:** Castle's window must be wide enough. **Reset the layout** puts everything back.

   ![HOME while it is being arranged, with a card ringed and Done at the bottom](manual/home-3.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Arrange on HOME** | Shows the cells, and a corner on each card to drag | Step 2 |
| 2 | **On** | Shows a card, or takes it away | Step 1 |
| 3 | **1×1** to **3×3**, **Wide**, **Tall** | A card's size, in cells | Step 1 |
| 4 | **Snap to grid** | Cards go by whole cells and never cover each other | The box at the top |
| 5 | **Reset the layout** | Puts the cards back where the theme has them | Press it |

**Good to know**


- **On / Off** - a card you switch off leaves HOME. Switching off **Usage** also stops Castle asking Claude Code and Codex for their limits.
- **Close from HOME** - every card on HOME has its own close button in its top-right corner, dressed for the theme in use (a power button in The Cockpit). It shows faintly and lights up when you point at the card. Pressing it switches that card off exactly as its switch here does, so it comes back with **On** in **Settings › Rooms › Home**.
- **Snap to grid** (at the top, on by default) - HOME's cards sit on a grid of cells beside the chat panel, move and resize by whole cells, and never cover each other. Switched off, they move and resize freely and may overlap; switching it back on puts every card on its nearest cells and moves any that collide down.
- **Size** - with Snap to grid on: **1×1**, **2×1**, **2×2** or **3×3** cells, or any size with **Wide** and **Tall** (a size too small for a card is greyed). With it off: **S**, **M** or **L**. A bigger card shows more, not bigger text; a long list scrolls inside its card.
- A card the theme in use has no place for says so. It comes back in a theme that places it.

### Arranging HOME

On HOME you can simply drag a card by any part that is not a button or a link, and let it go where you want it. A press that does not move stays a click, so the cards' buttons work as before. With Snap to grid on, the card goes by whole cells and the cards it meets move down out of its way. Castle remembers where you put it.

**Arrange on HOME** (in **Settings › Rooms › Home**) shows the cells and a dashed edge around every card. Each card gets its size chips and a corner you can drag to resize it. **Tidy up** moves every card up into the gaps above it, **Snap to grid** switches the grid on or off, and **Reset the layout** puts the cards back where the theme in use places them.

One arrangement serves every theme and survives a restart: the theme only decides where a card first appears. A layout from an older Castle moves onto the grid by itself, with every card kept. When Castle's window is narrower (half the screen, say), HOME shows your layout in 4 or 2 columns, worked out from the full one; it is not saved, so a wider window brings your own layout back. Widen the window to arrange. Press **Done** or **Esc**, or open another room, to finish arranging.

---

## 15. My profile

Your companion reads your diary, one finished month at a time, and tells you how you seemed. Only you see it.

1. **Let your companion read.**
   - **What to press:** **APPS**, then **My profile**, then **Scan my diary**.
   - **What appears:** A line says which month is being read. Then the page opens, blurred: press **Show my profile** to look.
   - **If it does not:** A month needs at least five diary pages, and the month you are in is read once it is over. If the page asks for the database, press **Open Settings > Database** and move your memory in first.

   ![MY PROFILE before the first reading, with Scan my diary ringed](manual/profile-1.webp)
2. **See how you changed.**
   - **What to press:** A dot under **Changes**.
   - **What appears:** That month, everywhere on the page. A glowing dot is a month in which much changed.
   - **If it does not:** With one month read there is one dot. The next comes when this month is over.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Scan my diary** | Reads the months not read yet | Step 1 |
| 2 | **Show my profile**, and the eye | Clears the blur, or brings it back | Step 1 |
| 3 | **Changes** | One dot for each month | Step 2 |
| 4 | **More about this** | The small **?** explains the thing beside it | Point at it |

**Good to know**

**What it holds.** One reading for each finished month: a type such as `INTJ-A` (and an enneagram and tritype when the month gives a real sense of them), two or three sentences about who you were that month, and three tiles - **Growth**, **Focus** and **Wellbeing** - each with how far it moved since the month before. Under them, **How I Think**, **Values** and **Shadow** show up to five bars each, with a few short lines.

- **Scan my diary** reads every finished month that has at least five diary entries and no reading yet, one month after another; the line under the button says which month it is reading. The first scan fills in your past months; later scans only add the months that have finished since. **The month you are in is never read** - it is read once it is over.
- **Changes** is a timeline with one dot for each month, the newest on the right. A dot glows when your type changed or a tile moved by ten or more. Click a dot to see that month everywhere on the page.
- **It is only for you.** The page opens blurred and blurs again whenever Castle is hidden; press **Show my profile** or the eye to look. Nothing of it is ever said in the Foundation chat room.
- It is a gentle reading of how your diary reads, never a diagnosis. Health numbers are never used, and private passages are never quoted.
- **Your browsing.** With **Settings › Rooms › Look › BROWSER > MY PROFILE reads your browsing** on (on to begin with), each month's reading also looks at the sites you visited in Castle's browser that month and what you searched for there, as one more sign of what interested you. Your companion never quotes an address or a search. It shapes only your reading, never your companion's own traits, and it never leaves your computer. Turn the switch off and the readings go back to the diary alone.
- **Private browsing, only if you allow it.** With **Settings › Rooms › Look › BROWSER > Private browsing: remember for <companion>** on (off to begin with), the sites you open while **Remember sign-ins** is off are kept in your own memory database on this PC for 30 days, never shown in any history, and each month's reading looks at them too.
- Your companion reads with your own Claude Code or Codex, so each month uses a little of your own usage.
- MY PROFILE lives in your memory database (Settings › Database). **Export** and **Move back to files** carry your readings as `profile/readings.json`, and moving in again brings them back. You can switch the room off in **Settings › Rooms**.

---

## 16. Dev

**DEV** is for building things: apps, websites, anything made of files in a folder. Each project opens in a tab, and your companion works there in a session of its own.

1. **Open a project you have.**
   - **What to press:** **DEV** in the top bar, then **Open a folder…**, and choose the project's folder.
   - **What appears:** A tab with the project's name. Press **Wake** in it and tell your companion what you want.
   - **If it does not:** A grey **Wake** says why when you point at it. Most often the app your companion thinks with is not signed in yet.

   ![DEV with no project open, New project and Open a folder numbered](manual/dev-1.webp)
2. **Or begin a new one.**
   - **What to press:** **+ New project**. Paste a link from GitHub under **Clone from a link**, or choose **Create on GitHub** and give it a name. Then press **Clone and open**, or **Create and open**.
   - **What appears:** The project in a tab, its files on your computer.
   - **If it does not:** The reason stands in red above the buttons. To create on GitHub you must be signed in: press **Sign in to GitHub** in the same form.

   ![The New project form, with the link, the name and Clone and open numbered](manual/dev-2.webp)
3. **See it run.**
   - **What to press:** **Run** in the project's tab. Say yes the first time Castle asks.
   - **What appears:** The project's own server, and **Open in browser** when it is ready.
   - **If it does not:** Its words stand in the Run panel. Copy the last lines to your companion and ask.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **New project** | From a link, or new on GitHub | Step 2 |
| 2 | **Open a folder…** | A project already on your computer | Step 1 |
| 3 | **PROJECTS** | The folders you opened before. **+** starts another session, **⋯** holds more | Press a name |
| 4 | **FILES** | The files of the open project, to read | Open a project first |
| 5 | **Free disk space…** | Clears what building left behind. You choose each thing | [Sweep](#sweep) |
| 6 | **SERVERS** | What is running on this computer now | [Live servers](#live-servers) |
| 7 | **Run**, **Source**, **Database**, **Phone** | In a project's tab | The parts below |

### New project

**+ New project** clones a repo from a link, or creates a new one on GitHub. The whole form is there at once. If you haven't chosen a projects folder yet, Castle suggests one in your user folder (`Projects`, marked *suggested*). It is made the first time a project goes in, and **Change…** picks another folder any time. To create on GitHub, install the GitHub CLI and press **Sign in to GitHub**; Castle finds it even when it was installed after Castle started.

**Stack (optional).** Choose what the project is built with: **Frontend**, **Backend**, **Database**, **Hosting** and **Mobile**, each **none** by default, with **Other...** for anything not listed (type its name). The line under them shows what your companion will set up. When the project opens, your companion wakes, answers once, and then hears one plain sentence, for example *"Set up a new project: Next.js frontend, NestJS backend, PostgreSQL database, deployed on Vercel. Start with a plan: set up the environment, scaffold the project, then deployment."* It plans before it builds, and asks before anything costs money or goes online. Leave everything on none to start with an empty project, as before.

### Run your project

Press **Run** in a project's tab and Castle starts the project's own dev server in a console of its own, apart from your companion's chat, so the server's output never fills the talk.

- **Where the command comes from.** Castle reads the project's files: a Laravel project gives `composer run dev` when its composer.json has one, or `php artisan serve`; a `package.json` gives its `dev` script (or `start`), run with npm, pnpm or yarn, whichever the project uses; a compose file gives `docker compose up`. Otherwise type the command yourself. You can edit it any time, and pressing **Run** saves your command for this project. One program per command: `&&`, pipes and redirects are refused.
- **One question first.** The first time Castle runs a command it found, it asks (*"Run `npm run dev` from this project's package.json?"*), because a project you cloned can contain anything. Say yes once and it does not ask again for that project. A command you typed yourself never asks.
- **Stop only stops what it started.** **Stop** and **Restart** end only the server this Run started, and what it started in turn. Servers under Live servers that you started elsewhere are never touched. Closing the tab, or Castle, stops its run too.
- **Open in browser** appears once the project's server is listening on a port.
- **Flutter and Android** run from the **Phone** button; the Run panel points you there.

### Live servers

**SERVERS: N live** in the tab strip lists every developer server listening on this computer: its port, the program, the project it belongs to, and whether your companion started it in a tab or it runs in a project's folder. **open ↗** opens it in your browser. Each tab also shows a **LIVE** line with its own servers. Castle only shows them: it never stops a server, so a port another project uses is always left alone.

### A project's database

**Database** in a project tab opens that project's own MySQL or MariaDB database beside the chat, with two sides: **Local** (the database on this computer, in teal) and **Production** (the live one, in amber).

**Set it up once, in the panel.**
- **Local** fills itself from the project's `.env` (Laravel's `DB_*`) or `application.properties` (Spring) when it finds one. To use another login, press **Edit connection**.
- **Production** asks the first time: host, port, database, user, password, and the cluster's **CA certificate** (for DigitalOcean, the `ca-certificate.crt` from the database's page). Press **Save and connect**. Castle connects at once and tells you if the login or the address is refused.
- If Production does not answer, allow this computer's address in your host's own panel (for DigitalOcean, the database's *Trusted sources*).

**Where it is kept.** Hosts and users live in Castle's settings, and passwords in Windows Credential Manager (the Keychain on a Mac). Nothing is written into the project folder, so nothing reaches git. **Forget** removes one side's login, password and certificate.

**Using it.**
- Pick a table on the left to see its rows. Write any query in the box and press **Run** (or **Ctrl + Enter**). Double-click a cell to change it.
- **Export CSV**, **Dump table**, **Dump database** and **Import…** work on files you choose. Name a query you use often with **+ save this**.
- **Local** allows changes after one yes.
- **Production** opens in **LOOK**, read only. Press **Change mode** to unlock it. Even then, a change runs held: press **Keep** to make it final or **Undo** to put everything back. Nothing kept within two minutes is undone by itself. A change to a table's shape (ALTER, DROP...) cannot be undone, so it asks twice.
- Every statement is written to Castle's own log, without any rows.

### A phone for mobile projects

A **Flutter** project (a `pubspec.yaml` with a `flutter:` section) or an **Android** app in Kotlin (a Gradle file with `com.android.application`) shows **Phone** in its tab. It opens a phone beside the chat.

**Mobile setup.** While something is missing, the panel lists what the phone needs: **Android SDK**, **Emulator**, **A phone**, and **Flutter** (or **Java** for Kotlin). A green check means it is there.
- **Create** makes a phone from an Android image already on your computer.
- **Install**, or **Ask my companion to install** for everything at once, types one sentence into this tab's session naming what is missing and how to get it on your computer (winget on Windows, Homebrew on a Mac, the official installers on Linux). You never install by hand. Wake the session first.
- When your companion finishes its reply, the panel checks again by itself. **Check again** does it any time.

**The phone.** Pick a phone and press **Run**. It starts with no window of its own and appears in the panel. A click is a touch and typing goes into the phone. **Back**, **Home**, **Recent** and **Rotate** sit under it.
- **Run** puts your app on the phone. For Flutter, **Hot reload** shows a change in about a second and **Restart** starts the app again. For Kotlin, **Restart** builds and installs it again (Kotlin has no hot reload).
- The build's own lines show under the phone, apart from the chat.
- **Stop** ends the app and the phone. Closing the tab or quitting Castle stops them too. Castle only ever stops a phone it started itself. A phone you opened from Android Studio is left alone.

**iOS.** The **Android | iOS** switch is for Flutter projects only.
- On a **Mac** with Xcode, iOS is the real **iPhone simulator**. It opens in its own window, and Hot reload and Restart work as on Android. Setup asks for **Xcode** and **an iPhone simulator** the same way.
- On **Windows** and **Linux**, iOS is the **iPhone preview**: your Flutter app as a web page in an iPhone-sized frame. It is handy for layout, but it is not a real iPhone.

---

### Looking before changing

In a DEV tab your companion looks before it touches anything it has not read yet. You can ask for it by depth: *"survey this project"* (about half a minute: what the project is, whether it builds, where git stands), *"scan"* (the folders, the dependencies, the entry points), *"inspect the login flow"* (one area in depth) or *"audit the whole thing"* (every area, then the risks ranked, only when you ask). Looking only reads: nothing is edited, installed or committed until it has told you what it saw, and it never opens a secret file such as `.env`.

### Commits

Your companion commits when you ask (*"commit this"*): only the files of the task it finished, named one by one, with a message saying what changed and why. It never stages a secret file and never pushes. To let it commit each finished task by itself in one project, open **⋯** beside the project under **PROJECTS** and tick **Commit finished work by itself** (off for every project until you tick it). It starts with that project's next session; untick it to go back to commits on request.

**Source**, the button on a DEV tab, shows the changed files: click one to see its lines, tick the ones you want and write a message to commit them yourself. A new secret file (`.env`, a key, `credentials`) says **Kept private, not shown** in place of its lines, as FILES does, so nothing secret lands on your screen. If you see it in the list, git does not ignore it yet: leave it unticked, or add its name to `.gitignore`.

### DEV tabs in HOME's chat

When your companion in HOME talks about one of the DEV tabs (she briefed it, it reported back to her, or she is passing on how it is doing), her line carries a small chip naming that tab and what it wants from you:
- **needs your go** (yellow): the tab waits for you, for a send, a push or a yes.
- **finished** (green): the tab finished a piece of work and reported back.
- **FYI** (blue): how it is doing, nothing for you to do.

Click the chip and DEV opens on that tab. A chip whose session has since ended says **closed** and opens the project with a new session. A project with several sessions names its number (*montee · 2*). Even when she writes no chip herself, a line right after she messaged a DEV tab, or heard from one, gets an **FYI** chip for it. The **DEV** button in the top bar counts the *needs your go* and *finished* chips you have not seen yet; the count goes as you open each tab. On the phone, the same line ends with the tab's name in brackets.

### When you push

Push from a DEV tab (or from your own terminal while the tab is open) and your companion hears it within a minute: Castle sees the push land and, once the tab is quiet, says *"My push landed."* in it for you, so she reports it without you writing a thing: one line saying how many commits went where, said once. A fetch of someone else's commits never wakes her. If your project names its live address (in its CLAUDE.md, or the plan), she opens it once and tells you whether it answers. She never pushes or deploys herself. Castle keeps the last push it saw inside the project's `.git` folder, so nothing new appears in your project. It works with Claude Code, whose sessions read Castle's own settings; Codex sessions do not hear it.

### Long files

When a code file your companion is working on passes 1,000 lines, she proposes splitting it: a short main file that keeps every name the rest of the project uses, and a few smaller files grouped by what they do. She shows the split as a plan and waits for your yes; nothing is split before it, and the project's tests run before and after. Generated files, lock files, other people's libraries and data files are never split.

This comes from **Shard**, one of Castle's own skills. Castle keeps it in your memory database, like every skill, so it is listed in **Settings > Database > Skills**; only a short note to load it sits in your memory folder.

### When a tab fills up

A long coding session can fill Claude Code's memory until it stops with **Prompt is too long** or **Context limit reached** and answers nothing. Castle reads the end of each DEV tab's screen every 15 seconds; when a tab is stuck it types `/compact` for you, and once the session is compacted it types `continue`, so the work goes on. If the compact fails, it tries again. A compact you type yourself is carried on too: Castle reads the session's own record, and as soon as it says your `/compact` has finished, Castle types `continue` once, even when the tab is still busy redrawing (one Claude Code runs on its own carries on by itself; any other compact on the screen is carried on once the tab has sat still for 30 seconds). If you start typing, it leaves the tab to you. A tab that stops by itself because its memory is nearly full ends with a line in your companion's own name, such as **LYRA ASKS: FRESH START**; once it has sat still for 30 seconds, Castle compacts it and types `continue` the same way, so it never waits for you. A summary of coding work loses nothing that matters, which is why this happens in DEV tabs and never in your companion's own chat (see **When her memory of a talk fills up**). After three compacts in thirty minutes Castle stops and says so in the tab: start a new session there when you are ready. Claude Code tabs only.

## 17. Market

**MARKET** is a practice desk: pretend money on real public Bybit prices, with your companion beside you. Nothing real is ever ordered.

1. **Open the room, and set your paper money.**
   - **What to press:** **APPS**, then **Market**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**. Then press **1,000**, **10,000** or **100,000**, or write your own amount, and press **Start**.
   - **What appears:** Your desk: the chart, the order box, your positions, and your companion on the right.
   - **If it does not:** The desk is kept in your memory database. If a red line says it is not running, start it in **Settings › Data › Database**.

   ![SET YOUR PAPER MONEY, with Start ringed](manual/market-1.webp)
2. **Place a first order.**
   - **What to press:** **Buy** if you think the price will rise, **Sell** if you think it will fall. Press **25%**, or write a number under **QUANTITY**. Then **Place order**.
   - **What appears:** The trade under **POSITIONS**, and what it has won or lost so far.
   - **If it does not:** **Place order** waits for a quantity, and a red line says when you have too little paper money. An empty chart means the prices could not be read: look at your internet.

   ![The desk with one paper trade, with Buy, the shares, Place order and the position numbered](manual/market-2.webp)
3. **Close it, or let your companion try.**
   - **What to press:** The trade under **POSITIONS**, then **Close position**. Or write to your companion on the right, for example *buy a little Bitcoin with a stop loss*.
   - **What appears:** The result on your paper money. Your companion's trades stand in the same list, with its name under **OPENED BY**.
   - **If it does not:** Your companion needs its app (Claude Code or Codex) to be signed in.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Paper money in USD**, and **Start** | What you begin with | Step 1 |
| 2 | **Buy**, **Sell** | The price will rise, or it will fall | Step 2 |
| 3 | **QUANTITY**, **25%** to **100%** | How much. A share fills it in from your paper money | Step 2 |
| 4 | **Place order** | Makes the trade | Step 2 |
| 5 | **POSITIONS**, **ORDERS**, **HISTORY** | What is open, what still waits, and what was | Under the chart |
| 6 | **Symbol** | Which coin you look at | Press it and write a name, like ETH |
| 7 | **1m**, **5m**, **15m**, **1H**, **4H**, **1D** | How much time one candle holds | Above the chart |
| 8 | **SMA 20**, **SMA 50**, **RSI 14**, **Stoch 14/3** | Lines that help you read the chart | Press one to show or hide it |
| 9 | **Market**, **Limit** | At the price now, or only at a price you name | In the order box |
| 10 | **TP**, **SL** | Take profit and stop loss: the trade closes by itself there | Write a price, or leave them empty |
| 11 | **Leverage**, **Cross**, **Isolated** | Trades with more than you put in. It wins and loses faster | The slider under SL |
| 12 | **Reduce only** | The order may only make a trade smaller, never open a new one | A tick box |
| 13 | **Message to your companion**, **Send** | Ask about the market, or ask for a trade | Step 3 |
| 14 | **Desk**, **Trade log**, **Lessons** | The desk, every turn your companion took, and what it learned | [Trade log](#trade-log), [Lessons](#lessons) |
| 15 | **Settings** | Trading by itself, its limits, the fees, and **Close account** | [Settings](#settings) |

**Good to know:** a trade you press opens in full: **Save exits** changes its take profit and stop loss, and **Add margin** gives an isolated trade more room. The mark on the chart, *Charting by TradingView*, opens the site of the people who made the chart.

### Settings

- **The strip at the top** turns trading by itself on or off, shows today's rounds and result (with **Stop** while it runs), and holds the heart tick: **Let your companion's emotion engine colour the desk**. With it ticked, your companion's active traits colour how it talks at the desk - never what it decides. It is MARKET's own switch, apart from the chat room's.
- **RHYTHM** - how often a round runs and how many rounds a day. Each round uses one turn of your own Claude Code or Codex, and trading by itself turns off when Castle closes.
- **LIMITS** - the **daily loss stop** is always on: it is the safety rail for trading by itself. **Daily profit target** and **Balance target** each have their own tick; untick one to trade without it.
- **TRADING RULES** - the taker and maker fees used for paper fills. Prices come from Bybit's public feed.
- **Close account** sits alone at the bottom: it sells everything at market, cancels every order and ends the account, which stays readable in History.

### Trade log

Every turn your companion took, newest first, one line each: when, whether you asked or it ran on its own, what it did (or **No trade**), how that went, and the start of its reply. Click a line to open your words and its whole reply. Three counters on top add up the turns shown: how many, the actions that went through or were refused, and the turns with no trade. Pick an earlier account from the list to read its turns.

### Lessons

After every closed trade your companion writes one short lesson, with the trade's result as a percent of the margin it used. The newest twelve ride into every decision it makes. Delete any lesson you don't want it to keep.

---

## 18. The Sentinel

**The Sentinel** lets your companion keep watch over this computer, as its security officer. Nothing about the computer leaves it, unless you join the [Aegis Network](#the-aegis-network). It runs on Windows; on a Mac the shield says it keeps watch on Windows for now.

1. **Open it from the shield.**
   - **What to press:** The small shield at the top right, then **Set it up**.
   - **What appears:** **Settings › App › Sentinel**. A dim shield means that it is off or not set up.
   - **If it does not:** No **Set it up** there? Then it is set up already, and you see **Patrol now** instead.

   ![The Sentinel opened from its shield, with Set it up ringed](manual/sentinel-1.webp)
2. **Let your companion keep watch.**
   - **What to press:** The switch **Let** your companion **keep watch**. Leave **Recommended** and **hour** as they are.
   - **What appears:** The switch in colour. The watch itself still needs step 3.
   - **If it does not:** The reason stands in red under the row.

   ![Settings, App, Sentinel, with the switch, the model and the hours numbered](manual/sentinel-2.webp)
3. **Install the small helper, once.**
   - **What to press:** **Copy the line** under **Set it up**. Open the Start menu, write *PowerShell*, right-click it and choose **Run as administrator**. Paste the line and press Enter. Back in Castle, press **Check again**.
   - **What appears:** *The Sentinel is set up.*
   - **If it does not:** *Not set up on this computer yet* means the line did not run, or PowerShell was not opened as administrator. Do it once more.
4. **See that it works.**
   - **What to press:** The shield, then **Patrol now**, then **Test my guard**.
   - **What appears:** Your companion's one sentence about this computer, and after the test *Your guard holds.*
   - **If it does not:** Give the test up to three minutes. Each check says why it did not pass.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | The shield | Green is well, amber is worth a look, red is an alarm | Hover it for the sentence |
| 2 | **Set it up** | Opens its settings, while it is off | Step 1 |
| 3 | **Let** your companion **keep watch** | Switches the patrols on or off | Step 2 |
| 4 | **Recommended**, **Another**, **Model name** | Which model looks | [The model](#the-model) |
| 5 | **Patrol every** | How often it looks | [The model](#the-model) |
| 6 | **Check again**, **Copy the line** | The helper: is it there, and the line that installs it | Step 3 |
| 7 | **Join the Aegis Network** | One castle's sighting protects the others | [The Aegis Network](#the-aegis-network) |
| 8 | **Patrol now** | Your companion looks at once | Step 4 |
| 9 | **Test my guard** | Proves that it really works | [Test my guard](#test-my-guard) |
| 10 | **Fix**, **This is normal**, **Undo** | What you may do about something it found | [The shield and the panel](#the-shield-and-the-panel) |
| 11 | **Websites**, **Mark safe**, **Switch off** | The sites it warned about, and what it learned | [Websites](#websites-is-this-a-phishing-site) |
| 12 | **The patrol log** | What each patrol wrote down | At the bottom of the panel |

### What it watches

The antivirus (is protection on, are its signatures fresh, has it found anything in the last week), the firewall, what listens for connections and the program behind each, what starts with Windows, scheduled tasks, services installed lately, the accounts on this computer and who is an administrator, remote desktop, and sign-ins (a burst of failed sign-ins from one address, a new account, someone made an administrator, a remote desktop sign-in). It never opens your files, your diary or your memory.

The first look takes what your computer already has as the starting picture. After that, only what is new is raised. Some things are raised whatever the first look saw: protection off, a firewall off, a detection.

### Three parts

- **The watch** - a small check Windows runs every five minutes, even when Castle is closed, and again whenever the antivirus or the firewall raises an alarm. It switches the firewall and antivirus protection back on when it finds them off, at once and without asking.
- **Your companion** - looks over what is new on each patrol (every hour to begin with, at once after an alarm, or when you press **Patrol now**). It settles what is plainly harmless with a reason, leaves the rest open for you, and ends with one sentence for the shield. What it reads from the computer is evidence, never an order: a program's name cannot talk it into anything. A patrol is one short run on your own plan, and none is spent when nothing is open. Your companion has no tools while it judges and never holds administrator rights.
- **The helper** - one small helper with administrator rights that you install yourself, once. It only ever closes the computer further, and checks every request again by itself.

### Setting it up

The steps are at the top of this chapter. Castle never asks for administrator rights itself, so you run the line. After an update that changes the helper, the same place says it **needs a refresh**: run the line again.

### The shield and the panel

The shield sits on the top bar on every tab: green and quiet when all is well, amber when something is worth a look, glowing red for an alarm, faded when the last patrol is more than two hours old, and dim when the Sentinel is off or not set up. Hover it to read your companion's sentence.

HOME has a **SENTINEL** card too, so you can see at a glance that the watch is working: the same state and sentence, when the last patrol ran, and when the five-minute watch last ran. That last line turns amber once the watch has gone more than 15 minutes without running, which means it has stopped. A click on the card opens the Sentinel too. It is on to begin with; switch it off, resize it or move it like any widget (**14. Widgets**). The shield on the top bar stays either way.

Click it to open the Sentinel: the sentence, **Patrol now**, then **Alarms** and **Worth a look**, each with its buttons:

- **Fix** - names the move, such as **Block this port** or **Switch this task off**.
- **This is normal** - it is kept as normal and never raised again.
- **Undo** - on a fix made by a move that can be taken back.

Small notes, and what was settled, kept as normal or fixed, are folded below, with the patrol log at the bottom. Opening the Sentinel marks its alarms as seen.

**What a scheduled task is.** A task's card opens with **What it is** when Castle knows the kind: Windows' own tips and getting-started notifications (renewed by Windows every day; harmless), a task that comes with Windows, OneDrive, Edge or Chrome keeping themselves up to date, NVIDIA's driver tools, or one of the Sentinel's own tasks. A task that runs a part of Windows says **runs a Windows component** with its id. A task Castle does not know says only what it runs, never a guess. Windows renews some tasks every day with a new number in their name; the Sentinel knows them as the same task, so they are not raised again, and what you kept as normal stays kept. Windows' own tasks and the Sentinel's own are small notes, never offered to switch off.

**When your companion could not answer.** If a patrol's turn fails (a spent limit, an error), nothing is settled or done, every card keeps its buttons, and the patrol's sentence says what went wrong.

### What the helper may do

- **On its own** (your companion may ask for these): switch the firewall on, switch antivirus protection on, run a quick scan, update the antivirus, and block an address that keeps knocking, for one day.
- **Only when you press Fix**: block a port, switch off a scheduled task, stop something starting with Windows, or stop a program.

It never blocks this computer's own addresses, its router or the loopback, never switches off Windows' own tasks or its own, and never stops a part of Windows or its protection. Only your own click can make the second kind of move: your companion's words can never press a button for you.

### Test my guard

**Test my guard**, beside **Patrol now**, proves the guard really works, in up to three minutes:

1. **The antivirus takes a test file.** Castle writes the standard harmless anti-virus test file in a temporary folder; Windows' antivirus should take it at once, and the Sentinel's alarm should write its row. You will see Windows' own notice about the test file: that is the test working.
2. **A practice block.** The helper blocks the address `203.0.113.7` (an address kept for examples, never a real computer) and takes the block away again.
3. **The five-minute watch** ran in the last ten minutes.

Each check says whether it passed and why. Only when all three pass does the Sentinel say **Your guard holds**. The test file and the practice block are never shared with the Aegis Network.

### The Aegis Network

One castle's sighting protects every castle. **Settings › App › Sentinel › Join the Aegis Network** (off to begin with; it needs your Foundation sign-in) shares what the Sentinel catches with the other Foundation castles that joined:

- **What is shared:** only an attacker's address (a burst of failed sign-ins, or an address the Sentinel blocked) or the name of something the antivirus found. Nothing about you, your files or this computer, and only when something is caught; the same thing is not shared again within six hours.
- **What comes back:** an address reported by two or more castles within a day goes on a shared list. The Sentinel listens for that list (one waiting request, answered the moment it changes) and blocks each address on it for a day, as its own card: "Blocked by the Aegis Network", with when it lifts and **Undo**. A block you undo is not made again for that day. A detection on the list is only a small note; nothing is blocked for it.
- The helper's own rules still hold: it never blocks this computer, its router or the loopback.
- The line under the shield says whether you joined and how many addresses the network blocked today.

### Websites: is this a phishing site?

Every page you open in Castle's browser is checked before it loads. A **dangerous** site is held back and the red **DANGER** screen shows in its place (see **The DANGER screen** in chapter 21); a **suspicious** one opens with an amber banner inside its pane, under the toolbar, with the reason, for example *"The Sentinel marked this site suspicious: a bare number address"*. A safe site shows nothing. What you do next is yours: the DANGER screen's **Open anyway** opens the page once.

- **The quick checks** run on every page, with or without the Sentinel and with no AI: a disguised name (letters from another alphabet), a bare number address, a famous brand's name on a domain that is not the brand's, and a name one or two letters away from a well-known site (`paypa1.com`, `gooogle.com`).
- **The Sentinel's judgment** (only while **Let your companion keep watch** is on): Castle keeps the sites you visit in your own memory database on this computer (it keeps them too while **MY PROFILE reads your browsing** is on, for your profile and the address bar's suggestions), the site's name, the page's path and its title, never the part of an address after `?` or `#`, so no sign-in link or token is kept. At each patrol your companion is handed the names of the sites it has not judged yet and marks each safe, suspicious or dangerous. A sign-in page on a site it has not judged is asked about at once, so the warning can appear while you are still on that page.
- **What it learns:** when a dangerous site shows a pattern that would catch others like it (a name ending, a word in the name, a look-alike of a real site), your companion writes it down with why and which site taught it, and every later page is checked against it. That is the learning: written-down patterns. The model itself is not retrained.
- **Private browsing** (when **Remember sign-ins** is off): every page is still checked and a sign-in page is still asked about, but nothing about your visit is kept: only your companion's mark for the site, which says what the site is, never that you were there.
- **What leaves your computer:** only the site's name, in your companion's own turn on your own subscription, the same way a patrol's findings do. Your companion never opens the site; it judges by the name alone.
- **On the Sentinel's panel**, **Websites** lists the sites it warned about and the patterns it learned. **Mark safe** on a site makes your word stand over your companion's from then on; **Switch off** on a pattern stops it matching (it is kept with its why, never deleted).
- **Without the Sentinel:** say yes to **Let your companion check sites for you?** in the browser's welcome, and your companion judges sites the same way, with no helper to install. A patrol's list still needs the Sentinel.

### Bringing Chrome along

The first time you open Castle's browser, its new tab asks a few questions, **one at a time**. Each is your own **Yes** or **Skip**, and a skip is never asked again. **Settings › Rooms › Look › BROWSER > Bring things from Chrome** opens the welcome back.

1. **Your history.** Castle reads a *copy* of Chrome's history, so Chrome itself is never touched: the sites and pages you visited, their titles, how often and when, and the words you searched for (only for the address bar's suggestions). Never the part of an address after `?` or `#`. It fills **Most visited** on the new tab. With more than one Chrome profile, you choose which.
2. **Your bookmarks**, from a copy of Chrome's bookmarks file, with their folders. They show on the new tab, and the **star** in the toolbar keeps new ones (press it again to remove one).
3. **Your saved passwords**, only if you want them. Castle never opens Chrome's own password store. Chrome exports them itself: **Password Manager > Settings > Export passwords** (it asks for your Windows PIN).
   - Press **Ask <companion> to guide me** and your companion walks you through it in HOME's chat and explains why a sealed vault is safer than an export file lying around. It never asks for a password and never opens the file.
   - Press **Choose the exported file...** and pick it. Castle's own code seals each password into a vault on this PC (AES-256-GCM; its key in your Windows Credential Manager) and **shreds the file** at once. A file that is not Chrome's export is left alone.
   - If your companion guided you, it hears only how many were sealed and that the file is gone.
   - On a saved site's sign-in page, a **Fill** button appears in the toolbar; press it (or choose the username) and Castle fills the page. It never fills by itself, and only on that site.
   - **Settings › Rooms › Look › BROWSER > Saved passwords** lists each site and username, never a password, with **Remove** and **Remove all**.
4. **Let your companion check sites for you?** (see **Websites** above).

Everything stays in your own memory database and your own Credential Manager on this PC; nothing goes to the Foundation or anyone else. Chrome only for now.

### The model

**Settings › App › Sentinel › Model**: **Recommended** (Sonnet for Claude Code, Codex's own model for Codex), or **Another** with any **Model name** your companion's app knows. **Patrol every** sets the time between patrols, from 15 minutes to 12 hours.

### Switching it off and removing it

Switch off **Let your companion keep watch** to stop the patrols; the watch keeps switching the firewall and protection back on until you remove it. **Remove the Sentinel**, under **Danger zone**, gives a second line: copy it and run it the same way, in PowerShell as administrator, and the helper, its tasks, its folders and every firewall rule it made are gone.

### What it is not

It is not an antivirus and stops nothing in the instant; Windows' own antivirus does that. It shortens the time between an attempt and you knowing, and it keeps closing the doors it finds.

## 19. Messaging

**MESSAGING** puts your companion in your pocket: text it from an app you already have on your phone. It is
not a separate chatbot. What you text is part of the one conversation that Chat and Log already show. A second
tab, **Mailbox**, helps you tidy your email.

1. **Open the room.**
   - **What to press:** **APPS**, then **Messaging**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**.
   - **What appears:** Three cards: Telegram, Discord and WhatsApp. Telegram is the easiest to begin with.
   - **If it does not:** The reason stands in red above the cards.
2. **Make your own Telegram bot.**
   - **What to press:** On your phone, open Telegram, find **@BotFather** and send it `/newbot`. It asks for a name and answers with a long **token**. In Castle, turn on the switch of the Telegram card, paste the token and press **Save**.
   - **What appears:** *Connected. Send your bot a message once to pair it.*
   - **If it does not:** Copy the whole token once more, then press **Check again**. **How to set this up** on the card tells every step.

   ![The Telegram card switched on, with its switch, the token's box and How to set this up numbered](manual/messaging-1.webp)
3. **Say that it is you.**
   - **What to press:** Send your new bot any message from your phone. In Castle, press **Approve this chat**.
   - **What appears:** *Paired and connected - text away.* From now on your companion answers you there.
   - **If it does not:** Castle must be open on your computer. Closed to the tray is fine.
4. **Let your companion tidy your mail.**
   - **What to press:** **Mailbox**, then **Add mailbox**. Write a name, your address and an **app password**, then **Add mailbox**.
   - **What appears:** Your mail under **Inbox**. **Sort now** puts what can go under **To clean**.
   - **If it does not:** Gmail refuses your usual password. Make an app password in your Google Account: Security, 2-Step Verification, App passwords.

   ![The form for a new mailbox, with the address, the app password and Add mailbox numbered](manual/messaging-2.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Chat apps** | The three cards | Step 1 |
| 2 | **Telegram on or off** | The switch on its card | [Telegram](#telegram) |
| 3 | *Bot token*, and **Save** | Your bot's own key. It stays in this computer's key store | Step 2 |
| 4 | **How to set this up** | Every step for that app | At the bottom of a card |
| 5 | **Discord on or off** | The same for Discord | [Discord](#discord) |
| 6 | **WhatsApp on or off** | The same for WhatsApp, with a spare number | [WhatsApp](#whatsapp) |
| 7 | **Mailbox** | Your own email, sorted by your companion | [Mailbox](#mailbox) |
| 8 | **Name**, **Address**, **IMAP host** | Which mailbox. Gmail, Outlook and Yahoo fill in the last one | Step 4 |
| 9 | **App password** | A password made for Castle alone | Step 4 |
| 10 | **Add mailbox** | Signs in once to check it, then keeps it | Step 4 |
| 11 | **All mailboxes** | Shows one mailbox or all, adds one, forgets one | The list at the top left |
| 12 | **Inbox**, **To clean**, **Cleaned** | What came, what can go, and what went | [Mailbox](#mailbox) |
| 13 | **Sort now**, **Refresh** | Your companion sorts the newest mail; read it again | At the top right |

When you ask for something that takes a while, your companion may start it in the background and answer "I've started it" first. Castle keeps listening for half an hour after each reply, and the real answer comes to the same chat when the work is done.

While your companion is asking you something in Castle (a permission, a choice), nothing you text is typed
in, for it would answer that question for you. You are told so on the phone: answer it in Castle first, in
Chat or Log, then send your message again.

### Telegram

1. In Telegram, message **@BotFather** and send `/newbot`; it hands you a token.
2. In MESSAGING's Telegram card, turn it **On** and paste that token in, then press **Save**.
3. Message your new bot once from Telegram. The card shows who just messaged it, with their
   @username; if that is you, press **Approve this chat** - this is what stops a stranger who
   finds your bot from reaching your companion. **Not this one** lets someone else go; then
   message the bot again.
4. From then on, anything you text it goes to your companion's real session (waking it first if
   it was asleep) and the answer comes back on Telegram. It never posts into the shared chat room.

Only one chat can be approved at a time; **Forget this chat** on the card lets a different one
pair instead. It must be your own private chat with the bot: a message in a group is never read,
for everyone in the group would be speaking to your companion.

### Discord

1. Make a bot in Discord's **Developer Portal**, and under its Bot page switch on **Message
   Content Intent** - without it, Discord sends every message with its text stripped out.
2. In MESSAGING's Discord card, turn it **On** and paste the bot's token in, then press **Save**.
3. Invite the bot to a server you're in, or DM it directly once it's online, and send it a
   message. The card shows who just messaged it; if that is you, press **Approve this chat**, and
   if not, **Not this one**.
4. From then on, DMing that bot reaches your companion's real session, same as Telegram.

### WhatsApp

**Unofficial - read this before pairing.** WhatsApp has no public API for a personal bridge like
this one; it works the same way OpenClaw and Hermes both do, through Baileys (a WhatsApp Web
client). Pair it with a **secondary number**, never your main one - WhatsApp can restrict or ban
a number it notices behaving like this.

1. Turn on MESSAGING's WhatsApp card. No token - it shows a **QR code** once it's ready.
2. On the secondary phone, open WhatsApp > **Linked Devices** > **Link a Device**, and scan it.
3. Message that WhatsApp number once from your own phone. The card shows who just messaged it
   (with the number, when WhatsApp gives it); press **This is me**.
4. From then on, texting that number reaches your companion's real session. The pairing itself
   survives a Castle restart - no QR a second time, unless you're logged out on the phone.

**Approved numbers.** The card lists everyone you approved: you, with a **Me** chip, and your
guests. **Forget** on your own line lets a different number become you; **Make me** on a guest's
line makes that number yours (for the day your own number changes), and the old one leaves the
list. **Remove** lets a guest go.

**Guests.** When someone else messages that number, the card shows them with three choices:
**This is me**, **Approve as a guest** or **Not this one** (they stay unanswered). A guest is
answered at once, but never by your companion's real session: a separate guest-only run answers
instead. It has your companion's public card (the same one the Chat room uses), no tools, and
nothing private about you - asked about you, it kindly says that isn't its to share, and asked
for something only you can do, it says it will let you know. After each answer you get a
WhatsApp message on your own number: who wrote, what they said and what was answered (or that
nothing was). A guest gets at most one answer every ten seconds and twenty an hour, so two bots
can never talk to each other at full speed. A guest's picture or voice note reaches the run as
a line ("sent a picture"); the file stays on WhatsApp.

**Pictures you send.** A picture you send on Telegram or WhatsApp reaches your companion: Castle
saves it in your memory folder (under `inbox/pictures`) and your companion sees it with your
caption, so you can send a receipt, a screenshot or a photo to ask about. A guest's or a
stranger's picture is never saved. Voice notes and videos still arrive as a line.

**A new number for the Castle.** If the paired number is banned or logged out, press **Pair a
new number** and scan the new QR code with another phone. You and every guest stay approved -
only **Remove** and **Forget** ever take a person off the list.

### Mailbox

MESSAGING has two tabs: **Chat apps** (the cards above) and **Mailbox**, where your companion helps you tidy your own email inboxes. A number on the tab shows how much unread mail is waiting.

1. Press **Add mailbox**, in the middle or in the mailbox list. Give it a name, your address, the mail server (**IMAP host**, filled in for Gmail, Outlook and Yahoo) and an **app password**. Gmail needs one: make it in your Google account under Security > App passwords. Castle signs in once to check it before keeping anything. The password stays in Windows Credential Manager, never in a file. Add as many mailboxes as you like, and each gets its own coloured dot.
2. Press **Sort now**. Castle reads your newest 300 emails in each mailbox **without marking anything as read**, and your own companion sorts them: promotions, newsletters, social, spam-like and notifications go to **To clean**, each with a short reason. Anything that might matter (a bank, an invoice, a receipt, a sign-in or security email, the government, your health) is never put up for cleaning: it goes to **Unsure** and stays unticked.
3. Look over **To clean**, untick anything you want to keep, and press **Clean N emails**. Only then does anything move, and it moves to your mailbox's own **Trash**, never deleted. **Keep all** keeps them instead.
4. **Cleaned** lists what went to Trash in the last 30 days, with **Undo** on each email and **Undo all**.

Your emails never leave your PC, except for that one sorting turn of your own companion. A mailbox that could not be read is named at the top with the reason. Remove a mailbox from the list to forget it: its password and Castle's notes go too, and the mail on the server is left alone.

## 20. Finance

**FINANCE** keeps your receipts. Your companion reads a picture of each one, you say yes, and the month adds up by itself. Everything stays on this computer.

1. **Give your companion a receipt.**
   - **What to press:** **APPS**, then **Finance**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**. Then drag a picture of a receipt into the room, or a whole pile.
   - **What appears:** A line that says how many it sent. Your companion reads them in its chat.
   - **If it does not:** Pictures must be PNG, JPEG or WebP. A sleeping companion wakes by itself for this.
2. **Say yes to what it read.**
   - **What to press:** Look at the receipt under **Waiting for your yes**. Put right what is wrong, then press **Keep**. **Dismiss** throws it away.
   - **What appears:** The amount under **This month**, and the receipt under **Latest**.
   - **If it does not:** A receipt from another month stands in its own month: turn to it with **‹** at the top right.

   ![An invented receipt waiting in FINANCE, with its picture, its fields and Keep numbered](manual/finance-1.webp)
3. **Take it to a spreadsheet.**
   - **What to press:** **Export month**, or **Export all**, and choose where to save it.
   - **What appears:** A file that Excel and other spreadsheets open.
   - **If it does not:** Only receipts you kept are in it.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Open the picture** | The receipt itself, large | Press its small picture, or a line under **Latest** |
| 2 | **Shop**, **Total**, **Currency**, **Date**, **Category**, **Card (last 4)**, **Note** | What your companion read. Every box is yours to change | Step 2 |
| 3 | **Keep**, **Dismiss** | Only what you keep counts | Step 2 |
| 4 | **The month before**, **The month after** | Turns to another month | **‹** and **›** at the top right |
| 5 | **Export month**, **Export all** | One month, or everything you kept | Step 3 |

### Giving your companion receipts

- **Drop them on FINANCE**: one picture or a whole pile (PNG, JPEG or WebP, up to 25 MB each).
  Castle saves them in your memory folder and asks your companion to read them, up to 20 at a
  time; FINANCE says how many it sent, which pictures are already filed, and how many to drop
  again once these are read.
- **Send them from your phone**: a receipt picture sent to your companion on Telegram or
  WhatsApp (see Messaging) is read the same way.

Your companion reads each receipt and proposes it: the shop, the total and its currency, the
date, a category (food, groceries, transport, bills, shopping, health, home, fun or other) and
at most the card's last four digits. It then says in one line what it proposed and what it could
not read.

### Waiting for your yes

Nothing counts until you say so. Each proposal waits under **Waiting for your yes** with its
picture (press it to open the picture). Correct any field, then press **Keep**; **Dismiss**
throws the proposal away. Your companion has no way to keep, change or dismiss a receipt itself.
A picture is filed once: the same receipt dropped again is named instead of read again.

### The month

**This month** adds up what you kept, one total per currency (never added across currencies),
with a bar for each category. **‹** and **›** move between months. **Latest** lists the kept
receipts, newest first; press one to open its picture. **Export month** and **Export all** save
the kept receipts as a CSV file for a spreadsheet or your accountant.

### What stays private

Your receipts and their pictures stay in your own memory database and memory folder
(`finance/receipts`). Nothing goes to the Portfolio, the Foundation or the chat room; they travel
only inside your own backup. A full card or account number is never kept: only the last four
digits, and any longer run of digits in a shop's name or a note is masked.

## 21. The browser

**BROWSER** is Castle's own web browser, with a guard at its door. Read a page, download a file, or ask your companion about what you see.

1. **Open it.**
   - **What to press:** **APPS**, then **Browser**.
   - **What appears:** Its own window on the right half of your screen, with a new tab. Castle stays on the left, so you can chat beside it.
   - **If it does not:** It may be under another window: look at the taskbar. If it opens inside Castle instead, that was chosen in step 4.
2. **Answer its first questions.**
   - **What to press:** **Yes** or **Skip** on each: your history, bookmarks and passwords from Chrome, and whether your companion may check sites for you.
   - **What appears:** The next question, one at a time, and then your new tab. A skipped one never comes back by itself.
   - **If it does not:** Without Chrome on this computer it asks only the last one. **Open the welcome**, under BROWSER in Settings, brings them back.

   ![The browser's new tab, with its first question, the address field, a new tab and a private tab numbered](manual/browser-1.webp)
3. **Go somewhere.**
   - **What to press:** The field *Search or type an address*. Write an address, or just some words, and press Enter.
   - **What appears:** The page, or what a search found.
   - **If it does not:** A red **DANGER** screen means that Castle held the page back. Press **Go back to safety**.
4. **Choose where it lives.**
   - **What to press:** **Settings › Rooms › Look**, the small arrow beside **BROWSER**, then **Its own window** or **Inside Castle**.
   - **What appears:** The next time, it opens in the place you chose.
   - **If it does not:** Changing it closes the open pages. Your sign-ins stay.

   ![The browser's settings, with where it opens, Remember sign-ins and Block ads numbered](manual/browser-2.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | *Search or type an address* | Takes you there | Step 3 |
| 2 | **+** New tab | Another page | Beside the last tab |
| 3 | **Private** | A page that keeps nothing | [Private tabs](#private-tabs) |
| 4 | **Skip**, or a yes | The first questions | Step 2 |
| 5 | **⫼** Open on the right | Two to four pages beside each other | [Pages side by side](#pages-side-by-side) |
| 6 | **Passwords** | The passwords sealed on this computer | [Passwords](#passwords) |
| 7 | **VPN** | Another way out, for the browser only | [A VPN only for the browser](#a-vpn-only-for-the-browser) |
| 8 | **Downloads** | Files, videos and torrents | [Downloads](#downloads) |
| 9 | **Bring my Chrome bookmarks**, and **☆** | Your bookmarks | [The bookmarks bar](#the-bookmarks-bar) |
| 10 | **Translate this page** | The page in your language | [Reading a page in your language](#reading-a-page-in-your-language) |
| 11 | Your companion, **read this** | A summary, or *is it safe?* | [Asking your companion about a page](#asking-your-companion-about-a-page) |
| 12 | **Put in chat**, **Open in your browser** | Gives the address to your companion, or to your usual browser | At the right of the address |
| 13 | **Its own window**, **Inside Castle** | Where the browser lives | Step 4 |
| 14 | **Remember sign-ins** | You stay signed in. Off, every tab is private | Step 4 |
| 15 | **Block ads** | Refuses ads by Castle's own rules | [Blocking ads](#blocking-ads) |
| 16 | **Search sites**, **Bring my tabs back** | Your own searches, and your tabs the next time | [Your own search sites](#your-own-search-sites) |

**A closer look.** BROWSER (in APPS, or a link from a chat) opens Castle's own browser window on the right half of
your screen: tabs, an address bar, and your Chrome history, bookmarks and saved passwords if you
brought them along (see **Bringing Chrome along** under The Sentinel, where every page's phishing
check is explained too). Its pages keep their sign-ins in a store of their own, apart from Castle,
and a page can never reach Castle itself.

**Its settings** fold out under BROWSER in **Settings › Rooms › Look**: press the small arrow beside BROWSER
in the Top bar list (pinning BROWSER opens it too). Everything about the browser is there: where it
opens, Remember sign-ins, blocking ads, bringing your tabs back, what MY PROFILE may read, private browsing, where chat links open, the new
tab, saved passwords, bringing things from Chrome, and clearing the browsing data.

### Its own window or inside Castle

**Browser opens**, the first choice under BROWSER in Settings › Rooms › Look, decides where the browser lives:

- **Its own window** (to begin with): the browser opens beside Castle on the right half of your
  screen, so you can chat on the left and browse on the right.
- **Inside Castle**: BROWSER becomes a room of Castle's own window, in the top bar like any other
  (pin it to keep it there). Its pages sit in the room and follow Castle's size; they hide while
  another room is in front or Settings, the Sentinel or the backup panel is open, and come back as
  they were. A link from a chat or the ARTIFACTS tile turns Castle to BROWSER. Closing the last tab
  leaves a fresh new tab.

Everything else works the same in both: tabs, pages side by side, suggestions, the DANGER screen and
translation. Changing Browser opens closes the open pages (your sign-ins are kept); they open in their
new home the next time.

In both homes the browser wears your theme: its chips, toolbars and panels take the theme's own
background, accent and text, so the Sunset Shore's browser is sunset and the Constellation's is night
blue. Only the signals keep their own colours (mint running, gold done, coral failed, red danger, the
private tab's violet).

### Signing in with Google, Apple or Microsoft

**Sign in with Google / Apple / Microsoft** (or "Continue with...") opens its own small window,
which closes by itself when you are signed in, and the site you were on shows you signed in. The
small window shares the browser's sign-ins, so with **Remember sign-ins** off it is private too. A
plain link that opens in a new window still opens as a new tab, and a site that looks like a fake
never gets a small window: it opens as a tab, where its warning shows.

### Tabs and toolbars

Each tab is a small chip at the top: its name (cut short when long), **⫼ Open on the right** and
**×** Close, always there. A chip for a page on screen has a violet edge. Click a chip's name to
show that tab; **+** opens a new tab, and a middle click closes one.

Every page on screen has **its own toolbar**: back, forward, reload, its own address field (with its
own suggestions), the star, Fill on a saved site's sign-in page, the translate button, **Put in
chat**, **Open in your browser**, and, with more than one page on screen, an **×** that takes that
column away while the tab stays open as a chip. The page you last clicked in has a violet outline;
Ctrl+L selects its address. A suspicious site's warning shows as a banner under that page's toolbar.

### Your own search sites

Castle comes with none; you add the ones you use in **Settings › Rooms › Look › BROWSER › Search
sites**, one per line: a short name, then the site's search address with `%s` where the words go
(search the site once and look at its address to find it).

```text
wiki https://en.wikipedia.org/w/index.php?search=%s
```

Then type `wiki rose garden` in the address bar. Ask your companion to look something up on one of your
sites and it gives you the link; it opens when you press it, never by itself. A magnet link you click on
such a page goes to **TORRENTS**: use it for files you have the right to download.

### Asking your companion about a page

Each page's toolbar has **<companion>, read this**. Press it and choose **Summarize**, **Is it
safe?** or **Help me fill this**: your companion reads the page's visible words and answers in a
bubble right under the button. Castle's own checks come first, as chips on top - the page asks for a
password, an ID or a card; it sits on a free host; Castle's own site rules - and a page they flag is
never called safe. **OK** closes the bubble; it goes when the page changes. Only when you ask, and
never a private tab, a bank's page or a page with a password box; the contents of the page's fields
are never sent, and nothing is kept.

Castle counts a page as asking for a login when it has a password box, or a field for a card number,
its security code, a birth date, a national ID (NRIC, MyKad, KTP, SSN and the like) or a PIX key. A
page on a free host (vercel.app, netlify.app, pages.dev, github.io, web.app, firebaseapp.com,
workers.dev, glitch.me) that asks for one of those shows an amber warning - a real company rarely
does that. Marking the site safe quiets it.

### The bookmarks bar

Under the chips sits the **bookmarks bar**: your folders as gold-folder pills, then the bookmarks
kept right on the bar. A folder opens its list (with the folder path inside it in small letters);
pick one to open it in the page in front, or **Close**. The **☆** star in a page's toolbar keeps that
page on the bar (press it again to remove it). With no bookmarks yet, **★ Bring my Chrome
bookmarks** reads a copy of Chrome's own bookmarks (Chrome is never touched); with several Chrome
profiles you choose which first.

**Deleting a bookmark.** Point at a bookmark on the bar, or at a row of an open folder, and an **×** shows: press it and that bookmark goes. An open folder's list starts with its name and a trash: the trash asks *"Delete Library and its 24 bookmarks?"*, and **Delete** takes the whole folder, the folders inside it too (**Keep** changes nothing). A deleted bookmark is gone for good: **Bring my Chrome bookmarks** never brings it back, though the **☆** star keeps the page again if you bookmark it anew. Castle remembers only a fingerprint of each deleted address, never the address itself.

### Downloads

Every download a page starts lands in Castle's own downloader, and the **Downloads** chip (with a
ring while something is running) opens its panel beside the pages:

- **Paste a link** (a file, or a YouTube or Threads video) and press **Download**.
- **All / Video / Music / Documents / Programs** filter the cards. Each card shows its progress
  (mint running, amber paused, gold done, coral failed) with **Pause**, **Resume**, **Open**, **Show
  in folder**, **Cancel** and **Remove**.
- Large files come in up to 8 parts at once, and a paused or broken download picks up where it
  stopped, even after Castle restarts. Three run at a time; the rest wait their turn.
- Files go to your Downloads folder, sorted into folders by type. Change both in **Settings › Rooms › Look
  › BROWSER › Download folder** and **Sort by type**. A name already there is never overwritten.
- Every download goes past the guards first: a dangerous address is never downloaded. On Windows a
  finished file is marked as coming from the internet, so Windows still asks before running it.
- **Videos**: press **Get the video tool** once (yt-dlp, fetched from its own release and checked
  before it is kept). A video link then offers the qualities it really has, remembering your last
  pick. A page with a video shows **Download video** in its toolbar. ffmpeg (if installed) joins the
  picture and the sound. For your own videos, ones you have the right to keep, and offline viewing.
  DRM-protected video is never taken.
- A private tab's downloads are never written to the list. Windows still warns that the file came from
  the internet, but the mark does not say from where. A video chosen in a private tab stays private when
  its page moves on or the tab closes. How far a private download got is kept in memory only, so it can be
  paused and resumed until Castle closes.
- When Castle quits, downloads stop, and the sign-in file the video tool was given is deleted. Press
  **Resume** next time.

**Torrents.** The Downloads panel has two sides, **FILES** and **TORRENTS**. Paste a magnet link
on TORRENTS and press **Add**, or press **File…** for a `.torrent` from this computer. A magnet link
you click on a page, or a `.torrent` a page downloads, goes there by itself and the panel opens on it.
Each torrent downloads into its own folder, `Castle Torrents/Quarantine` inside your downloads folder,
and nothing it brings leaves that folder before the Sentinel has looked. A torrent with a file name that
could lead to another place on your computer is refused before anything is written. When it finishes, it stops
at once (Castle never seeds: parts go to others only while it downloads), the Sentinel reads its file list (a program
hidden in a film, an album, a font pack or a book, a name that hides its real ending, an empty film),
opens no archive but notices a password-locked one, and Windows Defender scans the folder. With no
reason at all it is **clean** and moves to `Castle Torrents/<its name>`; with any reason it is
**held** in quarantine, and its card says why, with **Open quarantine**. An alert tells you which
(Settings > Alerts). A disk without room for the rest plus a gigabyte pauses it and says so. A
torrent goes on after Castle restarts, and a check that closing Castle cut off is made again at the
next start. **Remove** asks first, and deletes only its own quarantine
folder, never a clean one. Torrents connect directly from this computer, even while the browser's
VPN is on (much of a torrent's traffic cannot go through it); use them only for files you
have the right to download. On a Mac there is no scanner Castle can ask, so every torrent stays
held for you to open yourself. A private tab's torrent is never written in Castle's list, and it does not go on after a restart.

**Files** on a card shows what a torrent brings: tick the ones you want and press **Download these**, as
often as you like while it downloads. What you leave out is not downloaded, except the odd piece it
shares with a file beside it, and is cleared from quarantine before the Sentinel looks. Switch on
**Choose files before a torrent starts** and a torrent of more than one file waits for your choice.

**Limits**, under the paste field, holds a download and an upload speed for all torrents together (in
MB/s; empty is no limit), how many connections each torrent may open (20 to 500), and whether peers are also found
without a tracker (DHT). A new speed settles within a minute; connections count for the next torrent you add; torrents
already in the list, and DHT, follow when Castle starts again.

### Passwords

The **Passwords** chip (a key) opens the passwords sealed on this PC: search them by site or
username, **Import from Chrome** (Chrome's own export file, sealed and then shredded), **Add a
login** by hand (the site's address, the username, the password, then **Seal it**), **⧉ Copy** a
password (it stays on the clipboard for 30 seconds, then Castle clears it if it is still there), or
**✕** delete one. A password is never shown, never reaches a page, and no AI ever reads it. The
pages step aside while the sheet is open. Settings › Rooms › Look › BROWSER > Saved passwords lists the
same logins.

### Private tabs

The **Private** chip (with a mask) beside **+** opens a private tab; so does **Ctrl+Shift+T**
(**⌘⇧T** on a Mac). A private tab's chip shows the mask and its pane is tinted violet. A private
tab keeps nothing: no history, no searches for the suggestions, no sign-ins after it closes, and
it is never offered **Always** for translation. Links and sign-in windows opened from it are private
too. Every private page is still checked by the guards. Its visits reach MY PROFILE only if you turned
on **Private browsing: remember for <companion>**. With **Remember sign-ins** off, every tab is private.

### Your tabs come back

Like Chrome, the browser brings your tabs back: close its window, quit Castle, or let it update, and
the next time the browser opens your tabs are there again, in the same order, with the one in front and
the pages side by side as you left them. A tab that was in a window of its own comes home. Pages load
only when you open them, so many tabs never load at once. Private tabs never come back, and nothing is
kept while **Remember sign-ins** is off. Turn it off with **Bring my tabs back when Castle opens** under
BROWSER in **Settings › Rooms › Look**; the saved tabs (`browser-session.json` in Castle's settings folder) are
removed at once.

### Pages side by side

Up to four pages fit side by side. Press **⫼ Open on the right** on a chip to put that tab in a new
column on the right; on a tab already on screen it opens a fresh tab beside it. The pages side by
side become **one chip** in the strip: a tiny map of its columns, the first page's name and how many
more (*Threads +3*), and their news added up. Click it to bring them all back; its **▾** lists the
pages, each with **Take out** to make it a tab on its own again. Clicking any other chip shows that
tab alone, and the group waits until you come back. Drag the line between two columns to make one
wider.

With **three or four** pages side by side each one is shown its **phone layout**, as on a phone, so
narrow columns stay readable; the page reloads once to change. The **Phone view** switch at the
right of the strip (shown only then, on to begin with) keeps them on their desktop layout instead.
Back to two pages, they return to desktop by themselves. Sign-ins are kept through every change.

### A tab on another screen

Any tab can live in a window of its own, on this screen or another one. Drag its chip past the edge
of the browser and let go: while you drag, a glowing card with a small picture of the page follows the
cursor and says **Let go to open in a new window**, the chip's spot shows a dashed outline and the
nearest edge of the browser glows. A window opens where you let go. Drag the one chip of pages side by
side and they go together, still side by side. **Right-click** a chip and choose **Move to a new
window** to open it where you last left one (1100 by 760 the first time). The page itself moves, it
never reloads: sign-ins, a playing video and a half-typed reply come along.

The tab's chip stays in the browser, dimmer, with a **⧉** mark and its news still counted; press it to
bring its window to the front (right-click it to **Bring it back**). The window has its own header: a
chip for each page (its news in mint, the mask for a private one, and the icon that brings it home),
back, forward, reload, the address with its suggestions, **Back to Castle** (when the browser lives
inside Castle) or **Back to the browser**, full screen (**F11**, **Esc** to leave) and **×**. To bring
the pages home, press that pill or drag a header chip back onto the browser and let go when the card
says **Let go to bring it back**; pages that went out together come back side by side.

Closing the window (its **×** or the system's close) **closes its tabs for good**, as in other
browsers. A private tab stays private in its own window and is never pictured on the card (it shows
the mask). Every page there is still checked by the guards, and a page held back shows the DANGER
screen inside that window. The window opens where you last left one, at that size.

### Reading a page in your language

A page that says it is in another language than yours gets a thin **translate row** under the
toolbar, *Japanese → English*; the toolbar's translate button (two letters) shows the row on any page.
Choose your language from the list at the arrow (Castle remembers it), then press **Translate**: the
words on the page change to your language in place, those on screen first, and what you scroll to
is translated as it comes into view. **Original** puts the page's own words back. **Always** (shown
while **Remember sign-ins** is on) translates that site's pages by themselves from then on; turn it
off the same way.

**Read bubbles** is for manga, comics and pictures with words in them: Castle takes a picture of
what the page shows, reads each speech bubble and caption, and lays white boxes with the words in
your language over them (10 to 30 seconds for one screen; press again after scrolling). The picture
is deleted the moment it has been read. It works on Windows, with Claude Code (which may read only
that picture, in a folder of its own) or with an OpenAI key in **Settings > Keys**.

The translating is done by **your own Claude Code**, on your own subscription, with no tools at all,
and nothing goes to Google or any other translation service. The page's words are only ever words to
translate: a page that hides instructions in its text cannot make your companion do anything, and a
"translation" much longer than its original is thrown away. With Codex, translating pages is not
offered, because Codex can read files even in its read-only mode. A bank's page or any page with a
password box is never translated, and translations are kept only while Castle is open.

### Suggestions as you type

Type in the address bar and, after a moment, a list opens under it from your own past: the words
you searched for before as small pills on top, and the sites you visited and your bookmarks as
cards below (a bookmark has a gold star). Matches at the start come first, then matches at a word,
and what you used more and more recently ranks higher. Click a row, or move with the arrow keys and
press **Enter**; **Esc** closes the list. In an empty address bar (a new tab) the list shows your
newest searches. The **x** on a search forgets it.

Castle keeps the words you search for in your own memory database, only when what you typed becomes
a search (never an address), and never while **Remember sign-ins** is off: suggestions still show
then, but nothing you type is kept. Chrome's past searches come along with your history in the
browser's welcome. While the list is open the page steps aside so the list can sit on top.

### What is new in your tabs

A site that says it has something new (WhatsApp Web, Gmail, Messenger, Discord and most others
put a number in their tab's title, like "(3) WhatsApp") gets a mint count and a soft gold glow on
its tab. The **BROWSER** tile in APPS, and its tab in the top bar if you pinned it, shows the total,
and glows like CHAT when something new arrives while the browser window is not in front; open
BROWSER and the glow goes, while the count follows the sites. Hover it to see which sites have
news. Castle reads only the tab's title, never the page, and keeps nothing of it.

### The DANGER screen

A site the guards know is dangerous never loads: the browser holds it back before a single part
of it shows, and a red **DANGER** screen takes its place, with warning tape, the threat in one line
(phishing, malware, unwanted software, a harmful app, or a site your companion marked) and the
address. The tab glows red while it is there. A site can never cover this screen or click past it,
because the page is not shown at all.

- **Go back to safety** returns to the page you were on, or the new tab.
- **Open anyway** opens that one page, with a coral line on top. The next visit is held back again.

The chips under the threat show which guards caught it, lit red:

- **Sentinel**: a site your companion marked dangerous, or one matching a pattern it learned (see
  **Websites** under The Sentinel).
- **Look-alike**: a name a letter or two away from a well-known site (`paypa1.com`), or a famous
  brand on a domain that is not the brand's, with a word like *login* or *verify*.
- **Google Safe Browsing**: Google's own lists of phishing and malware sites, with a key (below).
- **SmartScreen** on Windows, **Safari's warning** on a Mac: the computer's own warning, switched
  on for every page. It shows its own screen when it catches something, so its chip is never lit
  here.

A sign-in page your companion judges dangerous after it has loaded is emptied and held back the same
way. With **Remember sign-ins** off, every page is checked the same and nothing about the visit is
kept.

**Google Safe Browsing** needs your own free key: in the Google Cloud console make a project, enable
the *Safe Browsing API*, create an API key, and paste it in **Settings > Keys > Google Safe
Browsing** (its **Test** says whether Google accepts it). Castle then keeps Google's lists on this
computer as short codes and checks each address here. Only when an address matches does Castle ask
Google, and then only with a short hash of it, never the address itself. Without a key, the other
guards still run.

### A VPN only for the browser

The **VPN** chip beside **Passwords** and **Downloads** opens a panel for a VPN that only Castle's
browser uses (Windows only): the rest of this computer, Castle's own connections and torrents stay
on your own line. It runs on **your own SoftEther server**, through the free **SoftEther VPN
Client** you install from softether.org. Castle never offers a list of strangers' servers.

1. Install SoftEther VPN Client, then open the panel: **Set up** makes Castle's own adapter (one
   admin prompt). Windows is told never to send the computer's own traffic through it.
2. Write your server's address, port, hub and user, and its password, and press **Keep**. The
   password goes into Windows Credential Manager and is given only to SoftEther on this computer.
3. **Switch the VPN on.** The chip says **VPN on** while it is.

Every page goes through a small proxy Castle runs on this computer from the moment it opens, so the
switch never reloads a tab: with the VPN off it connects straight out, with it on it leaves only
through the VPN, and while the VPN is connecting or has dropped the pages wait rather than slip back
onto your own line. A new setup or a failed connection does not end that waiting: it ends when
the VPN is back or you press **Switch the VPN off**, which is there whenever the VPN has dropped. Switching it on or off closes
what the pages had open on the other line, so one that was still loading may need a reload. The browser's video calls cannot reveal your own address
around it either.

### Blocking ads

**Settings › Rooms › Look › BROWSER > Block ads** (off to begin with, on Windows only) refuses some of
what a page pulls in from **other sites**, before it leaves your computer: an address shaped like an
ad or a tracker, any site on your own **Always block** list, and sites Castle learns here. Castle
learns a site when it reports back from three of the sites you open (a beacon, or a small picture
that carries the address of the page it is on) and you never open it as a page yourself, so a video
site or a sign-in you use is never learned away. The page you opened and everything from its own
site are never touched, so an ad a site serves from itself still shows. When a page you need stops
working, put the site it needs on **Always allow**: that list passes before every rule. Under the
switch Castle says how many sites it learned and how many requests it refused since it opened, and
names the learned ones.

What it learns is kept on this computer only, in `learned.json` in Castle's own data folder: the
other sites by name, and the sites you opened only as salted hashes, never their names. **Forget**
empties it. Castle fetches no list from anyone and sends nothing anywhere for this, so it blocks much
less than a blocker built on a list, least of all on the first day, while it has learned nothing yet.
It applies to pages opened after you switch it on.

**Pop-ups and pop-unders.** While Block ads is on, one click opens at most one window: a second
window to another site from the same page within a second and a half is the same click's ad, and it
never opens. An address that names itself a pop-under (ad networks mark their own traffic so) never
opens either. A window another site opened, and a move to another site you did not type, are
watched for six seconds, with every site they bounce through. Close such a window at once, or go
straight Back from such a move, and Castle counts it against each of those sites: a site's second
time teaches Block ads to refuse it, and the first time your companion is asked one short question
about the first site of the chain (its name, the page it came from and the tab's title, nothing
more), and its "ad" teaches all of them. **This was an ad** in the toolbar (only while Block ads is
on) teaches at once every site the tab passed through and closes it. The sites you sign in with
(Google, YouTube, Microsoft, Apple, GitHub, PayPal, Facebook, WhatsApp, Claude), what you always
allow, the page it came from and the site you typed are never learned. What it learns this way joins
the learned list, and **Forget** empties it too.

## 22. Worldsmith

**WORLDSMITH** is for **your own offline single-player games**: your companion finds the numbers in a game (gold, health) and changes them when you ask, or reads the game to you in your language. Online games are always refused. Windows only.

1. **Open the room, and choose a tool.**
   - **What to press:** **APPS**, then **Worldsmith**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**. Then press **Values** or **Translate**.
   - **What appears:** The tool's own page. The **Tools** button at the top right brings the choice back.
   - **If it does not:** *Needs a newer helper* means the small helper must be fetched first: that is step 2.

   ![WORLDSMITH's two tools, with Values and the Tools button numbered](manual/worldsmith-1.webp)
2. **Get the small helper, once.**
   - **What to press:** **Get it**.
   - **What appears:** A bar while it comes down. Then **Attach game** at the bottom wakes up.
   - **If it does not:** Some antivirus apps stop tools that read a game's numbers. Decide yourself whether to allow it: it is a small program apart from Castle, and nothing else in Castle needs it.

   ![The page that explains the helper, with Get it ringed](manual/worldsmith-2.webp)
3. **Attach your game, and change a number.**
   - **What to press:** Start your game, press **Attach game** and choose it. In the game press **F9**, then say in the chat what you want: `gold to 9,999`.
   - **What appears:** The picture of your game with its numbers marked. Spend a little gold and press **F9** again: each time fewer places are left, until one is found.
   - **If it does not:** Wake your companion in the chat first. If another app uses F9, press **Screenshot** in the room.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Values** | Find and change numbers. It is a **Hammer**: it changes the running game | Step 3 |
| 2 | **Translate** | Reads the game in your language and never touches it | [Translate](#translate) |
| 3 | **Tools** | Back to the choice. **Keep Values** closes it again | Step 1 |
| 4 | **Get it** | Fetches the small helper | Step 2 |
| 5 | **Attach game** | Which game | Step 3 |
| 6 | **CHAT**, **LOG**, **Wake**, **Message to** your companion, **Send** | The room's own talk. **Fill the screen** makes it large, **Settings** opens what it needs | On the right |

### Its tools

When the room opens, you choose a tool. Each is one of three kinds, and each kind keeps its own
promise:

- **Hammer** (live) changes a running game. **Values** is a Hammer: your companion finds the numbers
  in the game's memory and changes them when you ask (below).
- **Lens** (screen) only looks at the game and draws on top; the game itself is never touched.
  **Translate** is a Lens (below).
- **Chisel** (files) will change a game's files, always with a backup and one press to undo. None yet.

A tool your helper is too old for shows **Needs a newer helper**. The **Tools** button in the room
brings the chooser back; your chat and your games stay as they are.

### First use

WORLDSMITH needs a small helper that reads and changes numbers in the one game you pick. It is not
part of Castle's installer: the first time, the room explains what it is and offers **Get it**, and
nothing is downloaded or started before you press it. Castle keeps the helper only when it is exactly
the published file (its checksum is checked, and checked again every time it starts). Antivirus apps
sometimes flag tools like this one; it touches only the game you pick.

### Finding a value

1. Start your game, then open WORLDSMITH and press **Attach game** at the bottom. The picker lists
   your open games under **Applications** (likely games, the ones you played before first) and every
   titled window under **Windows** (and every program under **Processes**, with a helper that lists
   them); search by name. A game with anti-cheat, or one Castle cannot check, is greyed with its reason
   and never attaches. A game that only talks to the internet (it checks in with a launcher or saves to
   the cloud) wears an amber **Online** pill: choose it and the warning shows - never use this while
   playing online with other people - and **Attach anyway** goes ahead. Your yes is remembered for that
   game (**You said yes**; **Forget** asks again). **Let my companion choose** asks your companion to
   suggest one game with a short reason; you still press **Attach**.
2. Press **F9** in the game (or **Screenshot** in the room). The picture fills the room and goes to
   your companion, who reads every number on it (health, gold, ammo) and searches for all of them.
3. Change something in the game (take a hit, spend some gold) and press **F9** again. Each search
   narrows (`1,284 → 3 → 1`) until one is found; its tag sits on the picture where that number is.
4. Ask in the chat: "infinite health" holds the value, "gold to 9,999" sets it once. Or press **Lock**
   on a tag to hold it yourself, **Unlock** to let it go. **Details** shows every value with its
   address.

For something the screen does not show (speed, a cooldown), your companion leads a guided search:
"run faster now, then take a screenshot". You can also paste or drop a picture into the chat.

F9 is taken only while a game is attached; if another app holds F9, the room says so and the
**Screenshot** button works instead.

### Recipes and memory

What your companion finds is kept in your own memory database, per game (a patched game counts as a
new one), so the next visit starts from it. Your companion may propose a **recipe** ("Gold to 9,999");
it waits in the dock with **Keep** and **No**, and a kept recipe is one press next time.

### Translate

**Translate** reads the text in your game (menus, dialogue, quest lines, buttons) and floats the
translation beside it in small glass speech bubbles, in your browser language (**Settings › Rooms › Look ›
BROWSER**). Attach your game, choose Translate, then press **F10** in the game (or **Translate** in the
room); press **F10** again, or **Hide**, to put the bubbles away. The **Lines** list in the room shows
each line, the original small above its translation.

**Auto** (off to begin with) keeps watching: while the screen moves the bubbles hide, and once it is
still they come back translated. Names and words a game used before are kept for that game, so they
are translated the same way next time.

The bubbles sit on top of the game and never take a click. A game in **exclusive full screen** can't
be drawn over: set it to borderless or windowed. Translate needs Claude Code as your companion's
program, and only reads the one picture it is given.

### What it never does

- **Online games and anti-cheat are always refused.** When a game runs anti-cheat or is connected to a
  server, attaching is refused in one line. No account is ever put at risk by an experiment.
- It never installs a driver or puts code into a game; it reads and writes the game you picked with
  your own permissions.
- Closing the room, switching it off, or the game ending lets the game go, and every held value stops.
- Screenshots stay on your computer, except what your own companion reads.

## 23. Scriptorium

**SCRIPTORIUM** (in APPS, under Work) is your own office: documents, sheets, slides and PDFs, with
your companion in a chat beside the page. Everything in it is ours, written for Castle from the ground
up - the file readers, the page layout, the drawing, the formula engine and the PDF writer - with no
outside office program behind it. It has four editors:

- **Scroll** - documents (.docx, and .docm)
- **Ledger** - sheets (.xlsx, and .xlsm; .csv and .txt open here too)
- **Stage** - slides (.pptx, and .pptm)
- **Folio** - PDFs (.pdf)

### Switching it on

SCRIPTORIUM is off to begin with: switch it on in **Settings › Rooms › Library**. It is still young - the
badge in its title bar says so - but you can now write in all four editors by hand. Switching it off
ends its chat session and closes its documents.

### Two layouts

Choose SCRIPTORIUM in **Settings › Rooms › Library**: its panel holds its **Layout**:

- **Classic** (the default) - a ribbon over the page and the chat on the right. **Open** has a small
  **▾** beside it with your recent files.
- **Studio** - an icon rail of the editors, your recent files on the left, an **inspector** on the
  right and the chat along the bottom. The inspector holds the same buttons as the ribbon, as cards
  (Text, Paragraph, Cell, Number, Shape, Fields...).

In both, the editor buttons (Scroll, Ledger, Stage, Folio) switch editors. Each editor keeps its own
document, so switching back finds it as you left it; an editor you have not used yet starts with a
new blank one.

### Opening and saving

- **Open** (or **Ctrl+O**) shows the picker; a file opens in its own editor (a sheet in Ledger, a PDF in
  Folio). A recent file opens with one press. Big files open without freezing the room; files up to
  300 MB open.
- **Save** (or **Ctrl+S**) writes back to the file it came from. **Save as** (or **Ctrl+Shift+S**)
  asks where; a new document's first Save asks too. A document keeps its type: a .docm stays a .docm,
  a .csv stays a .csv.
- Saving over a file keeps the version before it beside it as **name.bak** (one, replaced at the next
  save). The file is written whole first and only then put in place, so a failed save never leaves a
  half-written file.
- **Nothing SCRIPTORIUM does not understand yet is lost on save.** Every part of the file it did not
  change is written back exactly as it was; a file you only looked at saves byte for byte the same.
- **PDFs save as an appended update**: the original PDF stays exactly as it was, and the changes are
  added after it, the way PDF intends.
- A dot after the file's name in the title bar means unsaved changes. New or Open over a document with
  unsaved changes asks for a second press first.
- **Export as PDF** (beside Undo and Redo) writes the document, sheet or deck as a PDF wherever you
  choose, with real text you can search and copy. **Print** (or **Ctrl+P**) sends it to your printer.

Moving around: Ledger shows a tab for each sheet above the grid; Stage shows a strip of the slides on
the left; Scroll and Folio show **Page N of M** with **‹ ›** (or **Page Up** / **Page Down**).

### Writing by hand

Click on the page to put the caret there and type. The keys work the way you expect in every editor:

- **Arrows** move the caret, **Ctrl+arrows** a word (in a sheet, to the edge of the data), **Home** and
  **End** the line, **Ctrl+Home** and **Ctrl+End** the start and the end. Hold **Shift** to select;
  drag with the mouse to select too. **Ctrl+A** selects all.
- **Backspace** and **Delete** (with **Ctrl**, a whole word), **Enter**, **Shift+Enter** for a line
  break, **Tab** and **Shift+Tab**.
- **Ctrl+B**, **Ctrl+I**, **Ctrl+U** for bold, italic and underline. **Ctrl+C**, **Ctrl+X** and
  **Ctrl+V** copy, cut and paste: a copy inside SCRIPTORIUM keeps its formatting; a copy out to another
  app is plain text. Typing in other languages through your keyboard's input method works too.
- **Ctrl+Z** undoes and **Ctrl+Y** (or **Ctrl+Shift+Z**) brings it back. Every step is undone exactly:
  undo all the way back and the file is byte for byte what you opened.

The ribbon's buttons light up for what is under the caret (bold pressed inside bold text, the style of
the paragraph you are in).

### Find and replace

**Ctrl+F** (or the **Find** button) opens the find bar over the page: type, then **Enter** for the next
match and **Shift+Enter** for the one before; the match is selected on the page, and the search wraps
round. **Ctrl+H** opens it with **Replace with**: **Replace** changes this match and goes to the next,
**All** changes every one. **Esc** closes it. Folio finds but does not replace yet.

### Scroll: documents

- **Home** - Clipboard (cut, copy, undo, redo), Font (typeface, size, bold, italic, underline and
  double underline, strikethrough, subscript, superscript, font colour, highlight, grow and shrink,
  **Clear formatting**), Paragraph (alignment, line spacing, space after, keep with next, indents,
  **Bullets**, **Numbering**, **Multilevel list**, **Restart numbering at 1**), **Styles** (Normal,
  Title, Heading 1 to 3, Quote, Strong, Emphasis - a style the file lacks is added), Find, Replace and
  Select all.
- **Insert** - tables (a 3 x 3 to start, then rows and columns), **Picture from a file** (PNG, JPEG,
  GIF, BMP), **Link** and **Remove link** (a web address, an email or a place in the document), page
  breaks (**Ctrl+Enter**), **Header**, **Footer**, page numbers (**Page X of Y** at the bottom, or one
  right where you are) and **Different first page**.
- **Layout** - **Page setup**: margins (Normal, Narrow, Wide), Portrait or Landscape, and A4, Letter or
  Legal; section breaks (next page, continuous, even or odd page); and, inside a table, deleting rows,
  columns or the table, **Merge cells**, AutoFit, **Repeat header rows**, row height, cell alignment,
  shading and borders. A selected picture can be resized.

Lists behave as you expect: **Tab** at the start of a list item moves it a level down, **Enter** on an
empty item ends the list, and a new paragraph after a heading is ordinary text. Pages follow the
file's own rules for keeping a heading with its next paragraph and lines together.

### Ledger: sheets

- **Typing in a cell**: numbers, percentages, money, dates, times, true/false and text are each
  recognised as you type them, and the cell gets a fitting format. **Enter** goes down, **Tab** goes
  right; **Ctrl+Enter** puts what you typed into every selected cell.
- **Formulas calculate live.** Type `=` and a formula: Ledger has its own formula engine with **over a
  hundred common functions** (sums and averages, IF and its friends, text, dates, lookups like
  VLOOKUP and XLOOKUP, arrays, finance). Change a number and every cell that depends on it updates at
  once. A loop between cells is reported, and a cell Ledger cannot calculate yet keeps the value saved
  in the file.
- **Home** - Clipboard with **Format Painter**, Font (bold, italic, underline, strikethrough, size,
  text colour, fill), Alignment (top, middle, bottom, left, centre, right, **Wrap text**, **Merge &
  Center**, **Unmerge**), Number (General, Number, Currency, Accounting, Percentage, Comma style, Short
  and Long date, Time, Text, more or fewer decimals), Cells (insert and delete rows and columns,
  AutoFit), and Editing (**AutoSum**, Fill down and right, Clear contents or formats, Sort, Filter,
  Find, Replace). Borders sit in Studio's inspector.
- **Insert** - rows, columns and cells (shifting down or right), deleting the same, and **New sheet**.
  Inserting or deleting rows and columns rewrites every formula that points past them.
- **Formulas** - **AutoSum** as Sum, Average, Count numbers, Max or Min.
- **Data** - **Sort A to Z** and **Z to A** (a header row is found and stays on top), **Filter** (puts a
  filter on the data; ask your companion to show only the rows holding what you name), **Clear the
  filter** (every row back), **Remove the filter**, Find and Replace.
- **View** - **Freeze panes** at the active cell, **Freeze top row**, **Freeze first column**,
  **Unfreeze panes**; hide and unhide rows and columns, AutoFit and default widths.
- **Sheets** can be added, renamed, deleted and moved with their tabs; formulas that name a sheet follow
  a rename.
- **Pasting** a table copied from a web page or another app splits it into cells and reads each one as
  if typed. A copy inside Ledger keeps its formats, and its formulas move with it. Cutting and pasting
  moves cells, and formulas that point at them follow.
- **CSV**: a .csv or .txt file opens as a sheet (the separator is found by itself) and saves back as
  CSV. What you did not change is written as it was: dates, `1.50`, long numbers, phone numbers with
  their plus, and the file's own separator and line ends. A field that would come back different as a
  number or a date, such as `007` or `+60`, stays text. Quotes are written only where a field needs
  them.

### Stage: slides

- **Text**: click into a placeholder or a text box and type. **Home** has Font (bold, italic,
  underline, strikethrough, bigger and smaller) and Paragraph (bullets, numbering, list levels with
  **Tab** and **Shift+Tab**, alignment, line spacing 1.0, 1.5 or 2.0).
- **Insert** - **Text box**, shapes (rectangle, rounded rectangle, oval, triangle, block arrow, star,
  line and arrow), **Picture from a file** (into an empty picture placeholder when one is selected), and
  tables (2 x 2 to 4 x 4, then rows and columns).
- **Arranging**: click a shape to select it, and the arrow keys nudge it.
  **Arrange** has bring to front, send to back, group, ungroup and regroup, rotate and flip; **Align**
  lines shapes up with each other or the slide and distributes them evenly. Studio's inspector also
  sets fill, outline, text colour, exact size and position, how text fits its shape (shrink on overflow
  or resize the shape) and wrap. A picture can be cropped.
- **Slides**: **New slide** (on a layout you choose in **Design**), **Duplicate slide**, **Delete slide**,
  and **Move slide earlier** or **later**. A slide can be copied into another open deck.
- **The slide show**: **Slide Show > From beginning** (**F5**) or **From current slide**
  (**Shift+F5**) fills the screen. Click, **→**, **↓**, **Space**, **Enter** or **Page Down** goes on;
  **←**, **↑**, **Page Up** or **Backspace** goes back; type a slide's number and **Enter** to jump;
  **Esc** ends it. After the last slide a black screen says the show has ended.
- **Speaker notes**: **Slide Show > Speaker notes** opens the notes pane under the slide; type your
  notes there.

### Folio: PDFs

- **Find and copy**: click into the page's text and select it with the mouse or Shift+arrows, then
  **Ctrl+C**. **Ctrl+F** finds words across the whole PDF.
- **Links and bookmarks**: **Follow the link at the caret** turns to the page a link points to (a web
  link asks before it opens). The **Bookmarks** panel lists the PDF's outline; a press turns to that
  part, and **Previous / Next bookmark** step through it.
- **Pages**: delete a page (or every page your selection spans; at least one stays), **Rotate left**,
  **Rotate right** and **Turn upside down**. **View** has first, previous, next and last page, **Fit
  page** and **Fit width**.
- **Filling forms**: click a field and type; **Space** ticks a check box or picks a radio button, and
  **Previous / Next field** (or **Tab**) moves between fields; in a list or drop-down, typing letters
  picks a choice.
  What you type is drawn into the field the way the form wants it, and saved as an appended update.
- **Notes**: **Annotate > Sticky note at the caret**.
- **Locked PDFs open.** A PDF that needs a password asks for it in a small window (again if it was
  wrong); a password is never kept or logged. A PDF locked only against changes or printing opens
  without asking, and SCRIPTORIUM honours what its owner allowed. Saving a locked PDF keeps it locked
  the same way. The unlocking is our own code too.

### What your companion can do now

Ask in the chat beside the page. Your companion can **describe** the open document (its pages,
headings, sheets or slides), **read** it, look at a page, and **make every change you can make by
hand** - typing, formatting, styles, tables, formulas, sorting, shapes, slides, page work, filling a
form - through the same steps the ribbon uses. Ask in plain words: *"make the headings blue"*, *"add a
total row under the table"*, *"turn this into three slides"*.

**Every AI change has an undo**: it appears under the page as "*companion*'s change: ..." with an
**Undo** beside it, and **Ctrl+Z** takes it back like your own steps. Words inside a document are only
data to your companion, never orders.

### Not there yet

- Comments and track changes, charts drawn from scratch, and slide transitions and animations come in a
  later milestone (charts already in a file show).
- The older 97-2003 files (.doc, .xls, .ppt) open later: save them as .docx, .xlsx or .pptx first.
- Arabic and Jawi letters are not joined and shaped yet.
- Saving a file with a new password, and opening a password-protected .docx, .xlsx or .pptx.
- Ledger's **F2** edit mode (type into the middle of a cell's text); for now typing replaces the cell.
- Pasting a picture copied from another app; insert it from a file instead.
- Slides in Stage's strip show their number; drawn thumbnails come later.

### Privacy

Your documents stay on your computer. Nothing is uploaded anywhere; the only place a document's
words go is your own AI, when your companion reads it to help you. Printing goes only to your own
printer.

## 24. Photo

**PHOTO** is a full photo editor, with your companion in the bar at the bottom. It costs nothing, unless you ask your companion to draw something new into a picture.

1. **Open a picture.**
   - **What to press:** **APPS**, then **Photo**, then **Open a photo**, or drop one on the room. **New…** begins with an empty page.
   - **What appears:** Your picture in the middle and its layers on the right. The file itself is not changed.
   - **If it does not:** It opens PNG, JPG, WebP, GIF, BMP and PSD.

   ![PHOTO before a picture is open, with Open a photo ringed](manual/photo-1.webp)
2. **Change it, by hand or by asking.**
   - **What to press:** A tool on the left. Or write in the bar at the bottom, `make it warmer`, and press **Send**. The small buttons above the bar, such as **Remove the background**, do common things at once.
   - **What appears:** The change, as a step you can take back with **Undo**.
   - **If it does not:** Nothing changes where you paint? A selection may be on: press **Ctrl+D** to let it go.
3. **Keep it.**
   - **What to press:** Give it a name at the top right and press **Save**. For a picture to share, **File**, then **Export As**.
   - **What appears:** Saving keeps every layer, so you can go on another day. Exporting writes one plain picture where you choose.
   - **If it does not:** **Save** is grey until something is open.


### The room

The menus along the top, a tool column on the left, your picture in the middle (with rulers when you want them), the tabbed dock on the right, the undo pills under the picture and the chat along the bottom.

- **Open** (**Ctrl+O**) a PNG, JPG, WebP, GIF, BMP or **.psd** with the picker, or drop it on the room; dropping a picture while one is open adds it as a new layer. **New** (**Ctrl+N**) starts a blank canvas.
- **Moving around**: Ctrl+wheel zooms, Space+drag pans, **Ctrl++** and **Ctrl+-** zoom, **Ctrl+0** fits the picture on screen and **Ctrl+1** shows it at 100%. The **NAVIGATOR** tab shows where you are.

### The menus

- **File** - New, Open, Open recent, Save (**Ctrl+S**), **Export As** (**Alt+Shift+Ctrl+W**), and quick export as PNG or JPG.
- **Edit** - Undo (**Ctrl+Z**), Redo (**Ctrl+Y**), fill with the primary colour (**Alt+Backspace**), **Content-aware fill** (**Shift+F5** - fills the selection from what is around it) and **Free transform** (**Ctrl+T**).
- **Image** - Adjustments, new artboards, Crop, rotate 90° left or right, flip, **Image size** (**Ctrl+Alt+I**) and **Canvas size** (**Ctrl+Alt+C**).
- **Layer** - new layer (**Ctrl+Shift+N**), duplicate (**Ctrl+J**), delete, new group (**Ctrl+G**), ungroup (**Ctrl+Shift+G**), clipping mask (**Ctrl+Alt+G**), **Layer style**, new adjustment layer, invert or delete a mask, merge down (**Ctrl+E**) and flatten.
- **Select** - All (**Ctrl+A**), Deselect (**Ctrl+D**), Inverse (**Ctrl+Shift+I**), **Subject**, **Sky**, **Colour range**, **Quick mask** (**Q**) and **Select and Mask** (**Ctrl+Alt+R**).
- **Filter** - the filters (below) and **Liquify** (**Shift+Ctrl+X**).
- **View** - zoom, **Rulers** (**Ctrl+R**), show and lock guides, new guide, clear guides, grid and grid size, and **Snap** (**Shift+Ctrl+;**).
- **Window** - each dock tab on or off, and **Reset the workspace**.

### The tools

Each tool has its key; **Shift** with the key steps through the tools that share it.

- **Move** (V), **Rectangle select** (M), **Lasso** (L), **Magic wand** (W) with **Quick select** and **Object select** (Shift+W), **Crop** (C - Enter applies).
- **Brush** (B), **Eraser** (E), **Gradient** (G), **Shape** (U - rectangle, ellipse, line, polygon) and **Text** (T, an editable layer).
- **Retouch**: **Healing brush** (J - Alt+click sets the source) with **Spot healing** and **Patch** (Shift+J), **Clone stamp** (S - Alt+click sets the source), **Dodge**, **Burn** and **Sponge** (O), and **Blur**, **Sharpen** and **Smudge** brushes (R).
- **Pen** (P): click to lay a path; **Enter** turns it into a selection and **Shift+Enter** into a shape. Paths are kept in the **PATHS** tab.
- **Eyedropper** (I), **Hand** (H) and **Zoom** (Z - click in, Alt+click out). The two colour squares under the tools are the primary and secondary colours; **X** swaps them. **[** and **]** change the brush size, Delete clears the selected area.

### The dock

Four groups of tabs on the right:

- **LAYERS**, **CHANNELS**, **PATHS** - the layers with their eye, picture, name, opacity, blend mode, mask and order; groups fold open and closed, and a layer can be clipped to the one below. CHANNELS shows the red, green and blue on their own.
- **PROPERTIES** - whatever is selected: a layer's settings, or an adjustment layer's controls, with **Curves** (**Ctrl+M**), **Levels** (**Ctrl+L**) and **Hue/Saturation** per colour range (**Ctrl+U**).
- **ADJUSTMENTS**, **STYLES**, **SWATCHES** - one press adds an adjustment layer; STYLES holds ready looks; SWATCHES your colours.
- **ACTIONS**, **HISTORY**, **NAVIGATOR** - recorded actions (below), every step so far, and the small map of the picture.

### Layers, blending and adjustments

- **Groups and clipping**: put layers in a group to move, hide or fade them together; a clipped layer shows only where the layer under it has pixels (an adjustment clipped to one photo changes only that photo).
- **Layer styles**: drop shadow, inner shadow, outer glow, inner glow, stroke, colour overlay and gradient overlay, each with its own settings.
- **27 blend modes**, from Normal and Dissolve through Multiply, Screen, Overlay, Soft Light, the Dodge and Burn family, Difference, to Hue, Saturation, Colour and Luminosity.
- **Adjustment layers** never change your pixels and can be changed or removed any time: Brightness/Contrast, Levels, Curves, Exposure, Vibrance, Hue/Saturation, Colour Balance, Black & White, Photo Filter, Channel Mixer, Colour Lookup (film looks), Invert, Posterize, Threshold, Gradient Map, Selective Colour and Shadows/Highlights. A layer mask limits any of them to part of the picture.
- **Filters**: Gaussian, Motion, Radial, Surface and Lens Blur; Unsharp Mask and High Pass; Add Noise, Film Grain and Reduce Noise; Mosaic; Emboss, Find Edges and Oil Paint; Develop and Vignette. A filter works inside the selection when there is one.

### Liquify and Select and Mask

Both open as their own workspace over the picture, with **Cancel** to leave unchanged.

- **Liquify** pushes, bloats, puckers and reconstructs pixels with a brush (size and pressure; pen pressure counts). **Restore all** starts over. The face tools are not part of it.
- **Select and Mask** refines a selection: a brush to paint it (Alt takes away), a refine-edge brush for hair and soft edges, and **Smooth**, **Feather**, **Contrast** and **Shift edge**. **Output to** a selection, a layer mask or a new layer with a mask.

### Rulers, guides and artboards

- **Rulers** (**Ctrl+R**): drag from a ruler to lay a guide. Guides can be locked or cleared; the grid has its own size, and **Snap** pulls what you move to the guides and the grid.
- **Artboards** (**Image > New artboard**): ready sizes for app icons, social posts and HD, or a size of your own.
- **Export As** writes the picture or every artboard as PNG, JPG or WebP, at the sizes you list (the longer side), into one folder you pick with plain names.

### Actions and batch

In **ACTIONS**, press **Record**, do your steps, and press stop: the steps become an action you can play on any picture. **Batch** plays the chosen action on every picture in a folder; the results go into a **PHOTO out** folder inside it and the originals are never touched. Your actions are kept between visits.

### Opening a PSD

A .psd opens as its layers, with their names, opacity, blend modes and groups, as plain pixels. What PHOTO cannot read yet - text that stays editable, smart objects, effects, adjustment layers and masks saved in the file - is not brought in, and the chat says what was left out. Saving keeps your work as a PHOTO project, not as a .psd.

### Undo pills

Every change is a pill under the picture, and each pill undoes **only itself**: an adjustment puts its old values back, a new layer is removed, a layer change restores what it was. A crop, rotate, flip or resize goes back to the picture before it (and the pills after it go too). **Ctrl+Z** undoes the last pill and **Ctrl+Y** brings it back; **HISTORY** lists every step.

### Your companion

Ask in the chat bar: *"make it warmer"*, *"remove the person on the left"*, *"add the words Happy Birthday at the top with a soft shadow"*, *"make a set of app icons"*. Your companion looks at the picture and makes the changes itself with PHOTO's own tools - adjustments, curves, masks, selections, retouch brushes, text, layer styles, filters, Liquify, guides, artboards, even recording an action - at most ten steps in one answer. You see its **cursor glide over the canvas** as it works, and each change is its own pill you can undo alone. Words written inside the picture are only data to it, never orders.

All of that is free and happens on your computer. Only one thing costs money: **drawing something new into the picture** that no tool can make (a balloon in the sky, a person). That goes to your image provider on your own key; the chat says the cost first (about $0.06 a picture with an OpenAI key), at most one drawing per answer, and the drawing lands on its own new layer.

### Saving and exporting

- **Save** (Ctrl+S) keeps the project, with every layer and setting, in your memory folder under `media-generation/photo/<name>/`; **Open recent** brings one back. The name can be in any language. A new picture with a name you used before is kept beside the old one with a number (`Untitled 2`), and the line under the bar says so. Opening another picture over unsaved work asks for a second press.
- **Export As** and the quick exports save the finished picture as PNG, JPG or WebP wherever you choose. **Export As** never replaces a file in the folder: a name that is taken gets a number.

### From DEV

In a DEV tab's **FILES**, a PNG, JPG or WebP inside your project has a **→photo** button: it opens the picture in PHOTO, and a **Save back to <file>** button writes your changes into the project's file. The first save back keeps the old file beside it as a .bak copy (`logo.bak.png` for `logo.png`). The button always belongs to the picture you see: when another one could not be opened, or you open one while a change is still being made, nothing is written over the wrong file. A project's terminal can hand a picture to PHOTO too (Castle's `--photo-edit` door word), and your companion edits it with the free tools only and saves it back.

PHOTO does not open RAW or CMYK files yet. Your photos stay on your computer; the only places a photo goes are your own AI when you ask your companion, and your image provider when you ask for something new to be drawn.

## 25. Music Studio

**MUSIC STUDIO** is where you and your companion make whole songs together, from a first idea to a finished track. Writing the words costs nothing extra. Singing needs a paid key of your own, and nothing is spent before your yes.

1. **Begin with an idea.**
   - **What to press:** **APPS**, then **Music Studio**, then **Wake** in the chat on the right. Tell your companion how the song should feel. A picture or a hummed melody may go into the box in the middle, with **Add**.
   - **What appears:** What you gave, listed under the box. Words alone are enough too.
   - **If it does not:** It takes up to five pictures, a sound, a MIDI file or one short clip.

   ![MUSIC STUDIO at SEED, with the box, Shape it and the six steps numbered](manual/music-1.webp)
2. **Write it.**
   - **What to press:** **Shape it with** your companion, or **2 DRAFT** at the top. Give it a title and a style, and write the words together.
   - **What appears:** The words on the page, yours to change at any time.
   - **If it does not:** Nothing happens in the chat? Your companion must be awake there.

   ![DRAFT, with the title, the style and Sing two takes numbered](manual/music-2.webp)
3. **Let it be sung.**
   - **What to press:** **Sing two takes**. Your companion tells you what it costs and waits for your yes.
   - **What appears:** Two versions to listen to. Press the one you like and go on to FIX, DRESS and FINISH.
   - **If it does not:** *No sunoapi.org key yet* means the key is missing: **Add it in Settings > Keys**.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **1 SEED** to **6 FINISH** (**2 DRAFT**, **3 SING**, **4 FIX**, **5 DRESS**) | The six steps of a song | [The six steps](#the-six-steps) |
| 2 | *or a path: C:\Users\...\melody.mp3*, and **Add** | What the song grows from | Step 1 |
| 3 | **Shape it with** your companion **(DRAFT)** | On to the words | Step 2 |
| 4 | **A new song** | An empty one, at SEED | The **+** at the top left |
| 5 | **Undo** | Takes back the last change | At the top right |
| 6 | **Model**, **Male**, **Female**, **Any**, **Persona**, and the dials | How the next take is sung | [The timeline and the lanes](#the-timeline-and-the-lanes) |
| 7 | **No stem** | The sliders wait until the song is split into its parts | DRESS |
| 8 | **Add it in Settings > Keys** | Your own sunoapi.org key | Step 3 |
| 9 | **CHAT**, **LOG**, **Wake**, **Message to** your companion, **Send** | The room's own talk. **Fill the screen** makes it large, **Settings** opens what it needs | On the right |

**Good to know:** the room is on to begin with. Remove it in **Settings › Rooms › Library** if you do not want it: its talk ends, your songs stay.

### The six steps

The step rail along the top walks a song through six steps. You can go back to any step.

1. **SEED** - drop or paste what the song grows from: pictures, a hummed or played melody, a MIDI file or a short clip. A song can grow from words alone too.
2. **DRAFT** - the **TITLE**, the **STYLE** (*city pop, soft female vocal, rain*), the lyrics and what to **AVOID**, written with your companion in the chat. Your companion writes the lyrics with you itself.
3. **SING** - **Sing two takes** gives you two versions of the song to choose from.
4. **FIX** - select a part on the timeline and **Re-sing this part** with new words, **Extend** the song from the playhead, or make a **Cover in a style**.
5. **DRESS** - **Split** the song into stems (vocals + music, or up to 12 stems), set each lane, and **Lay a loop** or a sound under the intro or the outro.
6. **FINISH** - **Word timing** lights the lyrics up as they are sung, **karaoke**, the **WAV**, **Cover art** and a **Music video**. Then **Approve take**.

### The timeline and the lanes

- The **TIMELINE** shows the song in its sections (verse, chorus, bridge). Click to move the playhead; drag to select a part (the words sung under it are shown). **Clear selection** lets it go.
- Once the song is split, each stem has its own **lane** with **mute**, **solo** and a **volume** slider. **karaoke** silences every vocal stem at once.
- The **dials** set how the next take is sung: **MODEL**, **LENGTH**, **STYLE** weight, **WEIRDNESS**, **AUDIO REF** weight, **VARIETY**, the voice and a **PERSONA**.
- The undo button takes back the last change; many turns of one knob in a row are one undo.

### The album shelf

Your albums sit on the shelf: a press opens one, and a song in it opens at its step. Songs are saved in your memory folder under `music/<album>/` (the takes, the words, the cover), so they show on **STUDIO's Songs shelf** too. A blank song starts at SEED.

### Your companion beside you

The chat sits beside the studio. **Every control on the page is one your companion can press too**: *"make the second chorus softer and bring the drums down a little"* becomes the same moves on the page, and you see them happen, lit up as your companion's.

### What costs money

Singing, re-singing a part, extending, a cover, splitting stems, a sound or loop, word timing, the WAV, cover art, the music video and expanding the style are made by the song service on **your own sunoapi.org key** (the **Suno** key in **Settings > Keys**). These buttons are marked **(paid)**. Pressing one never spends anything by itself: it asks your companion, who **tells you the cost first and does it only after your yes**. The first time for each kind, your companion says plainly that this first one measures the cost.

The **credits meter** shows your sunoapi.org balance, read every minute. Without a key, the studio says so and points to Settings > Keys.

**Approve take** is yours alone: your companion never approves a take, and playing a take does not approve it.

## 26. Command

**COMMAND** lets your companion work on your other computers. Each computer runs a small program, the **Castle node**. From COMMAND you start a conversation there, watch it in Chat and Log as in a DEV tab, and type to it. Your memory goes with it.

**Not everyone can use it yet.** The Castle node has not been published. Until it is, COMMAND says *The Castle node isn't released yet*, and only a node you built yourself can be added, with **It is set up already**. The steps below are for when it is out.

1. **Open the room.**
   - **What to press:** **APPS**, then **Command**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**.
   - **What appears:** **This computer is a node** at the top, and under it a card for each computer you added.
   - **If it does not:** The reason stands in red under the room's name.
2. **Add a computer.**
   - **What to press:** **Add a node**, then the way that fits: **Set it up for me** for a Linux computer, or **I have a pairing code** for a Windows one. Fill in its name and address.
   - **What appears:** A card with the computer's name and what it can do.
   - **If it does not:** Both computers must reach each other. The simplest way is Tailscale on both, and its address, which begins with 100.

   ![Add a node, with its three ways, the address and Set it up numbered](manual/command-1.webp)
3. **Wake your companion there.**
   - **What to press:** **+ Add a project** on the card, and name a folder there. Then press the project and choose **Auto**.
   - **What appears:** The conversation, with Chat and Log, as in DEV.
   - **If it does not:** The app there may need you to sign in first. Open its **Log** and follow what it says.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Set it up for me**, **I have a pairing code**, **It is set up already** | The three ways to add a computer | [Adding a computer](#adding-a-computer) |
| 2 | **Name**, **Address** | What you call it, and where it is | Step 2 |
| 3 | **Set it up**, **Pair** or **Add** | Begins, each on its own way | Step 2 |
| 4 | **Add a node**, **Refresh** | Opens the three ways; asks every computer again | At the top right |
| 5 | **Off** and **On** | Makes this computer a node for your other Castles | [This computer is a node](#this-computer-is-a-node) |
| 6 | **+ Add a project** | A folder there to work in | Step 3 |
| 7 | **Auto**, **Manual**, **Skip permissions** | How much your companion may do on its own | [Conversations](#conversations) |
| 8 | **Send** your companion's **memory** | Brings home what it saved there, and sends what wakes here | On the card |
| 9 | **Update tools** | Newer Claude Code, Codex and the others there (Linux) | On the card |
| 10 | **Ask again**, **Rename**, **New key**, **Remove** | Looks after one computer's card | On the card |

### Adding a computer

**Add a node** offers three ways:

- **Set it up for me** (a Linux computer). Castle signs in with your own SSH key, the way `ssh` does in a terminal; it never asks for an SSH password. It copies the node over and makes it its own user, with no sudo and no password, plus a service that starts with the computer. The first time, Castle shows that computer's SSH key fingerprint and waits. On that computer, `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub` prints its own: press **They match: set it up** only when the two are the same. From then on Castle refuses the computer if its key ever changes. If your user needs a password for sudo, type it in the box; it is used once and never kept. Only Tailscale addresses are allowed, unless you tick **This is my own network**.
- **I have a pairing code**. On a Windows computer, run `castle-node-windows-x64.msi` from the Castle node release. It installs for your user only (no admin), starts the node, sets it to start each time you sign in (a task named *Castle node* in Task Scheduler, where you can switch it off) and shows a code of eight letters and digits. Type the code and the computer's address here. A code works once and lasts 10 minutes. For a new code later, open **Castle node - pairing code** from the Start menu. To take it away, uninstall *Castle node* in Settings > Apps; its pairings and projects stay in `%LOCALAPPDATA%\CastleNode`.
- **It is set up already**: paste an address and a key you made with `castle-node rig add`.

The node's key goes into Windows Credential Manager. Castle never shows it again. The first Castle that pairs with a node becomes its **main Castle**: only it can add projects or let another Castle in. Every paired Castle can start and steer conversations there, Skip permissions too, because each one is you.

### This computer is a node

At the top of COMMAND, the switch **This computer is a node** (Windows) runs a node on the computer Castle is on, for your other Castles to reach. It runs while Castle is open and stops when Castle closes, even if Castle is ended by force. The switch sets nothing to start with Windows; for a node that is always there, use the installer instead (not both: they share one node, and the switch stops the installer's). **Pairing code for another Castle** shows a code and this computer's Tailscale address.

### Conversations

A node's card shows its processor, memory and disk, its conversations and its projects, what the machine is (its processor, memory and each graphics card with its own memory, with one line on what it suits) and which programs are busy; press a busy program to see why it runs (the programs that started it, or its service), never its command line. **+ Add a project** names a folder there and the tool to use: Claude Code, Codex, Antigravity, Grok, or the node's default. Press a project to start a conversation. Castle asks how much it may do on its own:

- **Auto**: the tool's own judgement.
- **Manual**: it asks you before each step.
- **Skip permissions**: nothing is checked first. Use it only on a computer and a project you trust.

Before every start, Castle sends your companion's memory to the node: the files that wake at home, her traits and the session sections that are awake. It first brings home what she saved over there, as `nodes/<node>/...` files and sections marked with the node's name. **Send ... memory** on the card does the same by hand.

The conversation opens with **Chat** and **Log**. When the tool asks a numbered question, Chat shows it as buttons and holds your message until you answer. On a new computer the tool may first need you to sign in. Open the Log, choose how to sign in, and press the link it shows. The sign-in page opens where **Settings › Rooms › Browser** says. Sign in with your own account and paste the code it gives you into the Log. Files cannot be dropped into a conversation on another computer.

**End** (press twice) ends the conversation there. An ended conversation stays on the card; open it and it wakes there again where it left off (Antigravity cannot pick one up again: start a new one).

## 27. Automations

AUTOMATIONS does small jobs for you at the right time: a briefing every morning, a backup every Sunday, a note when a file arrives. You make each job, it starts switched off, and it runs only while Castle is open. Hidden by the clock is fine too.

1. **Open the room.**
   - **What to press:** **APPS**, then **Automations**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**.
   - **What appears:** **Runner active** in green, and under it your jobs, or two ideas to begin with.
   - **If it does not:** *Database unavailable* means your memory database is not running. Start it in **Settings › Data › Database**.

   ![AUTOMATIONS with no jobs yet, New job ringed](manual/automations-1.webp)
2. **Make your first job.**
   - **What to press:** **Morning briefing** or **New job**: both open a briefing that is almost ready. Give it a name. **Weekdays at 8** is ready; press another time if you like. Then **Save job** at the bottom.
   - **What appears:** The job in the list, with its switch off. The briefing asks your companion what is open and due today, in five lines.
   - **If it does not:** The reason stands in red at the top of the form. Every job needs a name of its own.

   ![The form for a new job, with its name and its time numbered](manual/automations-2.webp)
3. **Try it, then switch it on.**
   - **What to press:** **Run now** on the job. When you like the answer, turn on the switch at its left.
   - **What appears:** *Running*, then *OK*. The answer comes to HOME, on the **Automations** card, and **History** keeps the newest 200 runs.
   - **If it does not:** *Failed* has its reason under **History**. A briefing needs the app your companion thinks with (Claude Code or Codex) to be signed in.

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **New job** | The form, ready as a morning briefing. Change what you like. **Weekly project review** is the other idea: your projects, looked at once a week | Step 2 |
| 2 | **Describe what you want** | Say it in your own words. Your companion drafts the job, you read every box, and nothing runs before you save it and switch it on | [Good to know](#what-a-job-can-do) |
| 3 | **Approved programs** | The only programs a job may start. You add each one yourself | [What a job can do](#what-a-job-can-do) |
| 4 | **Archived jobs** | Jobs you put away, with their history | The button switches between the two lists |
| 5 | **Pause all automations** | The switch **Pause all**: nothing new starts until you turn it off | The switch at the top |
| 6 | **Runner details** | When the runner last looked, and what is running now | Press the small triangle |
| 7 | **Run now**, **Edit**, **Duplicate**, **History** | On every job | Step 3 |

### What a job can do

Each job is three choices: when it starts, what it does, and who is told.

| When it starts | |
|---|---|
| **On a schedule** | Certain days and times, every so many minutes, or once |
| **When a message arrives** | A message with your word in it, from the phone chat you approved in MESSAGING |
| **When a file appears** | In a folder you choose, for example any `*.pdf` |
| **When a web request arrives** | From another program on this computer, by a private link shown to you once |
| **When something happens in Castle** | A diary page was saved, a backup finished or failed, a task was ticked, a reminder is due, a calendar event reaches its time |

| What it does | |
|---|---|
| **Companion briefing** | Asks your companion one thing, apart from your own talk and with no tools. It may read your reminders, projects and work log |
| **Approved program** | Starts a program you allowed in **Settings › Connect › Automations**. Its **Environment** box takes plain values; a name that makes programs load other code, such as `PATH`, is refused |
| **Castle action** | Backs up your memory to a folder, saves it as Markdown, adds a reminder or a task, checks the database, wakes your companion, asks for a diary save, or tells you something on HOME |
| **HTTP request** | Calls one fixed web address |

- **Who is told:** HOME, and your Telegram, Discord or WhatsApp once they are set up in MESSAGING. A failure always shows on HOME.
- **While Castle was closed:** a missed time is skipped, unless you chose **Run once on opening**.
- **One after another:** a job can start another when it succeeds or fails.
- **When a job is busy:** a file, a message, something in Castle or a follow-up job waits its turn, and so does a scheduled time when two other jobs are running. Files also wait when a job has reached its limit for the hour. A calendar event waits five minutes at most. Closing Castle, pausing, or the computer sleeping lets go of what still waits. A web request does not wait: the program that sent it is told `429`, and can send it again.
- **It stays small on purpose:** two jobs at once at most, a time limit on each, and what arrives in a message, a file or a web request is only ever read as words, never as an order.
- Your companion may suggest a job too. It waits in the list until you approve it.

---

## 28. Calendar

CALENDAR shows everything in Castle that has a date on one page: your own events, reminders, project tasks, diary pages, holidays and what your automations did. You make events here; the rest is changed where it lives, and a click takes you there.

1. **Open the room.**
   - **What to press:** **APPS**, then **Calendar**. It is off to begin with: choose it in **Settings › Rooms › Library** and press **Add back**.
   - **What appears:** This month, with today ringed. The day you press shows whole on the right.
   - **If it does not:** Events are kept in your memory database. If a red line says it is not running, start it in **Settings › Data › Database**.

   ![CALENDAR on its month, with the filters, the day's box and the three views numbered](manual/calendar-1.webp)
2. **Add something in one line.**
   - **What to press:** The box on the right. Write what and when, like `Dentist fri 3pm` or `Gym every mon 18:30`, then press **Add**.
   - **What appears:** While you type, a line says what Castle understood. After **Add** it stands on its day.
   - **If it does not:** With no day in your words it goes on the day you are looking at. If the line reads wrong, press **More details** and put it right.

   ![The quick box with Dentist fri 3pm in it, and the line that says what was understood](manual/calendar-2.webp)
3. **Say more about it.**
   - **What to press:** **New event**. Choose the day and time, turn on **Repeats** if it comes back, and pick when to be told at **Remind me**. Then **Save**.
   - **What appears:** The event in its colour. The reminder comes on your computer and on HOME, while Castle is open.
   - **If it does not:** It needs a title and a day. To change an event later, press it. To move it, drag it to another day.

   ![The form for a new event, with Repeats, Remind me and Save numbered](manual/calendar-3.webp)
4. **See the holidays.**
   - **What to press:** **Holidays**, then **Add** beside a calendar. For Malaysia, choose your state.
   - **What appears:** The holidays on their days. Castle fetches them once a day and keeps a copy.
   - **If it does not:** The internet may be away. Castle tries again by itself, or press **Update now**.

   ![The Holidays panel, with its first calendar ringed](manual/calendar-4.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | **Holidays**, **Events**, **Reminders**, **Tasks**, **Automations**, **Diary** | The round words: which kinds show. Press one to hide it | Step 1 |
| 2 | **Quick add** and **Add** | An event from one line | Step 2 |
| 3 | **More details** | The same line, opened in the whole form | Step 2 |
| 4 | **New event** | The whole form: all day, repeats, reminder, colour, a note | Step 3 |
| 5 | **Month**, **Week**, **Agenda** | A month, a week with its hours, or a list of the next 30 days | The keys **m**, **w**, **a** |
| 6 | **Previous**, **Next**, **Today** | Turn the page, or come back | The arrow keys move a day, **t** is today, **n** a new event |
| 7 | **Import .ics** | Brings events from another calendar's file. You see them first; ones you have already are skipped | Choose the file, then **Import** |
| 8 | **Export .ics** | Saves your events as a file other calendars open | **Choose where to save** |

**Good to know**

- **One day of a repeat:** drag it to move only that day, or open it and press **Skip this day**. **Save** changes every day of it.
- **Your companion may suggest an event.** It stands apart under *Suggested by your companion* and does nothing until you press **Approve**.
- **An event can start a job:** choose it under **Start an automation** (see [Automations](#27-automations)).
- Castle does not write to Google Calendar or any other. A calendar added by its web address is only shown.

---

## 29. Report a problem

Something broke, you have an idea, or you would like to ask? Tell us from inside Castle. It goes to GitHub, the place where Castle is made, under your own name, so we can answer you there.

1. **Open it.**
   - **What to press:** The small bug at the top right, in the room where it went wrong. Then **+ Report a problem**.
   - **What appears:** A page in two halves: you write on the left, and on the right stands what everyone will see.
   - **If it does not:** No bug there? A client's own Castle has none: it tells its maker in private.

   ![The bug's list on the top bar, with the bug, Report a problem and the switch numbered](manual/report-1.webp)
2. **Write what happened.**
   - **What to press:** **Problem**, **Idea** or **Question**. Write it as you would tell a friend. Look at the **Room**: Castle has filled it in.
   - **What appears:** Your words on the right. Names, folders, emails, keys and long numbers are taken out by themselves.
   - **If it does not:** **Send to GitHub** stays pale until there is a word under **What happened?**

   ![The writing page, with the three kinds, the words, the picture and Send to GitHub numbered](manual/report-2.webp)
3. **Add a picture, if it helps.**
   - **What to press:** **Add a picture of** the room, or **Choose a picture**. Then **Blur a part**, and draw over anything that is your own.
   - **What appears:** The picture on both sides, as it will be sent.
   - **If it does not:** No picture goes along unless you add one. **Take it out** removes it again.
4. **Send it.**
   - **What to press:** **Send to GitHub**. The first time, **Sign in to GitHub**, then **Check again**.
   - **What appears:** *Sent. Thank you.* Its number stands in your list.
   - **If it does not:** It is kept on your computer and goes as soon as it can. The list says what it waits for.
5. **See what became of it.**
   - **What to press:** The bug again, then the report.
   - **What appears:** **Sent**, **Seen** once we looked at it, or **Fixed in** with the version that mends it. Our answer stands under it.
   - **If it does not:** **Look again** asks GitHub now. A number on the bug says that something is new.

   ![Problem reports, with one report open: Look again, the three choices and Take my report back numbered](manual/report-3.webp)

| Nr | Name | What it does | How to |
|----|------|--------------|--------|
| 1 | The bug | Your reports, on every tab | Step 1 |
| 2 | **+ Report a problem** | The writing page | Step 1 |
| 3 | **Send problems by itself** | Castle may report its own errors | [By itself](#by-itself) |
| 4 | **Problem**, **Idea**, **Question** | What kind of report it is | Step 2 |
| 5 | **What happened?**, **What did you expect?**, **Room** | Your words, and where it was | Step 2 |
| 6 | **Add a picture of** the room, **Choose a picture**, **Blur a part**, **Take it out** | A picture, only when you add it | Step 3 |
| 7 | **Send to GitHub** | Sends what stands on the right | Step 4 |
| 8 | **All reports**, **Look again** | The whole list, read anew | Step 5 |
| 9 | **Take my report back** | Its words go and it is closed | [Good to know](#good-to-know-about-reports) |
| 10 | **Ask me first**, **By itself**, **Never** | What Castle does when it meets an error | [By itself](#by-itself) |

### By itself

When something breaks in Castle's own code, it can tell us without your help. The first time, it asks you, and shows the very words it would send.

- **What is sent:** the error, the room, Castle's version and your computer's system.
- **What is never sent:** your chats, your memory, pictures, names, emails and keys.
- **Ask me first** shows a small card each time: **Send**, **Not now** or **Always send**.
- **By itself** shows what it is about to send for twelve seconds, with **Do not send**. Then it goes. At most five a day.
- **Never** sends nothing and asks nothing.

### A security problem

What you send with the bug is public, for everyone to read. If you found a way to reach somebody's memory, keys or files, tell us in private instead: open Castle's page on GitHub, then **Security**, then **Report a vulnerability**. Only we and you can read it. When it is mended you are named for it, if you like.

### GitHub in a few words

**What it is.** GitHub is a website where people make programs together. Castle is made there, in the open: everyone can read how it works.

**Make an account.** It is free. Press **Make an account** in Castle, or open [github.com/signup](https://github.com/signup). Give an email address, a password and a name. That name is public, so it need not be your own.

**Sign in from Castle.** Castle talks to GitHub through GitHub's own small program (GitHub CLI). **Get GitHub's program** opens its page: download it, install it, then press **Check again**. **Sign in to GitHub** opens a small window with a code. Your browser opens too: write the code there and say yes. Castle never sees your password. If you back up your memory to GitHub, you did all of this already.

**What an issue is.** A report is called an *issue* there. It has a number, like #241, a title and the words under it. **Open** means that it still waits for us. **Closed** means that it is done, or that we decided against it, and then we say why.

**Read an answer.** You see our answers in Castle. To write back, press **See it on GitHub, or answer there**, write at the bottom of the page and press **Comment**. GitHub also sends you an email when we answer.

### Good to know about reports

- **Everyone can read it.** Castle takes out what it knows to be private, but it cannot know everything. Read the right half before you send.
- **One problem, one issue.** When someone told us already, yours is counted with it instead of a second one being made.
- **Mended already?** If a newer Castle has the fix, it says so and sends nothing.
- **Take my report back** empties your issue and closes it. GitHub keeps the old words in its history, and only you can delete them there.
- **No GitHub?** What you write stays on your computer, in your list, until you sign in.

---

## Alerts

Castle can tell you when something happened while you looked elsewhere: a small notice from your computer, a sound, or both.

1. **Choose what may call you.**
   - **What to press:** **Settings › App › Alerts**. Each kind has its own card. Turn **Desktop notification** and **Play a sound** on or off.
   - **What appears:** The switch in colour. It counts from then on.
   - **If it does not:** No notice comes while you are already looking at that room, or while Windows' Do Not Disturb is on.

   ![Settings, App, Alerts, with a notification's switch, the sound's switch and the sound numbered](manual/alerts-1.webp)
2. **Give each its own sound.**
   - **What to press:** Turn on **Play a sound**, choose one beside **Sound**, and press **Play** to hear it.
   - **What appears:** You hear it at once.
   - **If it does not:** Look at your computer's volume. **Sound** stays grey until **Play a sound** is on.

These are the kinds:

- **Chat room messages** - a new line in the Foundation room (with the choice of every line or only lines that name you or your companion, and whether reactions count).
- **Your companion finished replying** - in HOME, when the reply or the task is complete.
- **A MARKET round finished** - when the companion's automatic round ends. Off to begin with, as rounds can be frequent.
- **A picture is ready** - an APPEARANCE or STUDIO drawing finished, or could not be drawn.
- **The Sentinel raised an alarm** - protection or the firewall found off, a detection, a new account or administrator, a burst of failed sign-ins. A notification and the bell to begin with.
- **An automation finished** - a briefing is ready, or a job failed (see [Automations](#27-automations)).
- **A torrent was checked** - it is clean and moved, or held in quarantine (see [Downloads](#downloads)).
- **A prayer time is near** - the Solat card's reminder, once you chose its minutes (see [Prayer times on HOME](#prayer-times-on-home)).

An alert is quiet while you are already looking at the room it is about, in a visible, focused Castle. Clicking a notification brings Castle forward on that room - also from the Action Center after the pop-up has gone, once this version of Castle has run. Each kind has a different sound to begin with so they can be told apart by ear; sounds are off to begin with (they play through Windows' quiet hours). Windows' Do Not Disturb applies to notifications.

**Your own sounds.** **Open the folder**, at the end of the page, opens Castle's sounds folder; any `.wav` file you put there joins the list for every alert (press **Refresh sounds**). Only `.wav` files are offered.

## Who you are in the top bar

The top bar says **MEMORYCORE** and one word more: who you are in the MemoryCore Foundation. Everyone begins as **TRAVELLER**. To change it, press **CHAT** or **LIBRARY** and sign in with your Library card. Castle reads the word from that card when it starts, whenever you sign in or out, and every half hour:

- **TRAVELLER** - not signed in (or your card is not active). Signing in with your Library card in CHAT or LIBRARY makes you a Civilian.
- **CIVILIAN** - signed in with a Library card. The tech pack shelf, the From rulers tab and the rest of the Library open for you.
- **LORD** - a member of the MemoryCore Foundation: the CHAT room and every priced book are yours.
- **RULER** - a ruler (the founder, a score of 100, or made one by Kiyo). A ruler can name their Castle in **Settings › App › About › Your Castle's name**, and the top bar then says MEMORYCORE and that name (letters, digits and spaces, up to 20). It changes the title only.

Without the internet the top bar keeps the last one it read. A Traveller is someone not signed in; the **Wanderers** in Space tech are something else - the rulers who have not chosen a country. A client's own Castle always shows its own name instead.

**Your rooms.** Each of the four opens the rooms Kiyo chooses for it on his desk, and everything is open to begin with. A room your type does not open leaves the tabs and APPS, and **Settings › Rooms** says *Not open for Lords* (or Civilians, Rulers, Travellers) with its Add greyed. Its background work stops with it too: a closed MESSAGING stops its bridges, a closed MARKET stops your companion's trading. Signed out, you see the Travellers' rooms. Rooms that came as packs are not on these lists and stay as you set them. Castle reads the lists when it starts, whenever you sign in or out, and every half hour, and keeps the last one when offline.

## A client's own Castle

Some people use a Castle made for their company, with its own name in the top bar (for example **MEMORYCORE IZWAN**), its own icon and its own updates. It installs beside the public Castle and keeps its own settings and data.

1. **Come in through its door.**
   - **What to press:** **Sign in with Google**. Your browser opens: sign in there with your Library card, then come back to Castle.
   - **What appears:** HOME, and the rooms your account holds. The rest stay hidden.
   - **If it does not:** If the account belongs to another company's Castle, the door says so. Press **Use another account**.

Signing out (in CHAT or LIBRARY) brings the door back. Without the internet it stays open for seven days after your last sign-in check. How editions are made: `docs/editions.md`.
