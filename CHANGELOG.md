# Changelog

What changed in each MemoryCore Castle release, in plain words. The newest is first. Castle shows the section of the version you just updated to, once, and Settings > About shows it any time. Write each change as one line.

## Unreleased

- Fixed: CHAT could freeze Castle ("Not responding") when a room could not be read the first time, for example with the server out of reach.

## 0.22.0 - 2026-12-31

- New: more of the guide is written step by step, with pictures: Getting started, Quick actions, HOME, the prayer times and pet cards, Backing up your memory, Themes, and DESKTOP, DIARY, PROJECTS and LIBRARY, APPEARANCE, CHAT, the cards of HOME, MY PROFILE, DEV, STUDIO, STORY, WORLD, WORLDSMITH, PHOTO, MUSIC STUDIO, MARKET, the Sentinel, MESSAGING, FINANCE, the browser, COMMAND and Alerts. AUTOMATIONS and CALENDAR have chapters for the first time.
- New: Report a problem. The small bug on the top bar sends a problem, an idea or a question to GitHub under your own name, with a picture if you like. You see every word before it goes, and in Castle when it is seen, answered or fixed. If you let it, Castle also reports its own errors, at most five a day; it asks you first.
- New: one sound button. The speaker on the top bar, or Ctrl+Shift+K, silences the whole Castle and gives it back as it was. The slider beside it now also holds for voices, songs and films.
- New: a MUSIC card for HOME. It plays your own songs in every room, dances with them in the shape of your theme, and shows the line being sung. Switch it on in WIDGETS.
- New: Dreams. Your companion proposes what to tidy in its own memory, and a page shows each change with what was, what it becomes, why, and the proof. A card on HOME says how many wait. Dream at night is there for those who want it, off to begin with.
- Fixed: the NOTES card forgot where you had put it, and its size, as soon as a setting was saved.
- Fixed: when the memory database woke slowly, HOME said *Stopped* until the next start. It looks again by itself.
- Fixed: Undo of a dream's change no longer writes over newer words.
- New: an arrow back to the newest line in Chat and the Log, once you have scrolled up; a dot on it says something new came meanwhile (#230, thanks, Ruebe56).
- New: with more rooms in the top bar than fit, the mouse wheel over them moves them sideways (#229, thanks, Ruebe56).
- New: choose your ElevenLabs voice by name in Settings > Keys, and hear it first. It speaks in STUDIO, in your companion's sessions and in a brain's replies, and in CHAT unless you chose another there (#233, thanks, SherlockianAsh).
- New: a room in a window of its own opens where you last left it, and is out again the next time Castle starts (#234, thanks, SherlockianAsh).
- New: choose which Seedance version makes your videos, from what your own key can see; the estimate follows it, and newer ones make clips of up to 30 seconds (#235, thanks, SherlockianAsh).
- Security: your memory backup goes only to a repository that GitHub says is private. One that has become public gets nothing more, and Castle says what to do (#238, thanks, SherlockianAsh).
- Security: on MESSAGING's cards, Approve means the chat you see there and no other. **Not this one** lets a stranger go. Telegram answers private chats only: a group you approved before goes silent, and its card says so (#240, thanks, SherlockianAsh).
- Security: only Castle can use the WhatsApp helper on your computer; another program or a web page is refused (#241, thanks, SherlockianAsh).
- Fixed: Castle typed Enter into a question your companion was asking, and so answered it for you. It types nothing while a question stands, and says so, also on your phone (#239, thanks, SherlockianAsh).
- Fixed: a new picture in PHOTO or PAINT with a name you used before took the place of the old one. Both stay now, and Export As never replaces a file (#242, thanks, SherlockianAsh).
- Fixed: Save back in PHOTO could write one picture into another picture's file (#243, thanks, SherlockianAsh).
- Fixed: SCRIPTORIUM saves a CSV as it was read: dates, `1.50`, long numbers, leading zeros, and the file's own separator (#244, thanks, SherlockianAsh).
- Fixed: Update by itself waits while PHOTO, PAINT, MUSIC STUDIO or SCRIPTORIUM holds work you did not save, and Update now asks once more (#245, thanks, SherlockianAsh).
- Fixed: STUDIO in a window of its own asks before it closes over a painting you did not save (#246, thanks, SherlockianAsh).
- Security: moving in, the library, stories, songs and skills take only what lies in your memory folder. A file a link or a project list leads to somewhere else stays where it is, and the move-in names it (thanks, AmirWilayah of ADGepuk Research).
- Security: what Castle tidies by itself, such as old notes and answers, it tidies only in its own folders (thanks, AmirWilayah of ADGepuk Research).
- Security: your companion asks you before it keeps an agent for every Claude Code session, puts a backup in the memory's place, or copies the memory outside its folder (thanks, AmirWilayah of ADGepuk Research).
- Security: a message from your phone goes in as one message, and nothing in it can press a key in your companion's session (thanks, AmirWilayah of ADGepuk Research).
- Security: a calendar subscription is checked again at every step it is sent on to, and never reaches into your home network (thanks, AmirWilayah of ADGepuk Research).
- Security: a job in AUTOMATIONS may not set names that make a program load other code. One that does is stopped, and says which name to remove (thanks, AmirWilayah of ADGepuk Research).
- Security: a torrent whose files could land outside its own folder is refused before anything is written (thanks, AmirWilayah of ADGepuk Research).
- Security: a spreadsheet or document made to crash SCRIPTORIUM is refused or shows an error instead (thanks, AmirWilayah of ADGepuk Research).
- Security: Castle reads no more of a server's answer than it should be, and rests between looks at the Aegis Network (thanks, AmirWilayah of ADGepuk Research).
- Fixed: each alert sound stayed in memory every time it played (thanks, AmirWilayah of ADGepuk Research).
- Security: a page in BROWSER, or in any other window that shows a website, gets no file of yours from Castle. Before, one that knew a file's exact place in your memory folder could read it.
- Security: a private or cancelled download in BROWSER leaves no web address behind on your disk. A private one can be paused and resumed until Castle closes (#249, thanks, SherlockianAsh).
- Fixed: two downloads of the same name each get a file of their own, videos too, and a file saved under that name meanwhile is never replaced (#248, thanks, SherlockianAsh).
- Fixed: Sweep no longer offers a whole worktree that holds an installer or a database, and every installer in a Rust build folder stays (#247, thanks, SherlockianAsh).
- Fixed: files, messages and events that come while an automation is busy wait their turn; only the first one ran before (#250, thanks, SherlockianAsh).
- Fixed: a backup made by an older Castle comes back into a newer one. A restore that was cut off is offered again, and what the database held before is kept in a file (#236, thanks, SherlockianAsh).
- Fixed: Move back to files dropped what has no file of its own, such as notes, the calendar, receipts and saved logins. It keeps a whole copy of the database first, and can be tried again without writing diary pages twice (#237, thanks, SherlockianAsh).
- Fixed: in an installed Castle the Log had crooked columns and no colours. It is a real terminal again, and stays readable on a theme with light panels (#231, thanks, Ruebe56).
- Fixed: Stop could take several seconds on Windows, and what it stopped went on meanwhile. ComfyUI, Codex, a video download, a project's run and a git past its time limit now end at once.
- Fixed: when your computer was at its limit, the notice named programs that had been busy days ago, with Close beside them. It names the ones busy now.
- Fixed: a new adventure opened an empty stage and forgot what you had chosen when your companion was asleep in STORY. It asks you to wake them first, and keeps your choices.
- Fixed: buttons in DIARY, WORLDSMITH, FINANCE and the Sentinel, and the days Find a memory finds, were plain grey boxes, and so were the boxes you write in for a receipt and for a bot's token. They wear your theme now.
- Fixed: some pages of the guide broke their lines in the middle of a sentence.
- Fixed: on Windows the browser's new tab offered your database as if it were a web page, and a long name ran out of its tile.
- Fixed: SCRIPTORIUM says that it is getting your first page ready; its buttons only stood grey for some seconds. In a narrow window its message box no longer shows through the resting card, and MUSIC STUDIO's Add stays inside its frame.
- Castle no longer carries the source text of its Settings pages inside it; an antivirus could take it for something bad.
- Fixed: the test of an ElevenLabs key made only for voices called it a wrong key (#232, thanks, SherlockianAsh).
- Fixed: the settings of the Pet and Solat cards ran off the edge of the window when the card stood on the right.
- Fixed: the backup page said GitHub's sign-in opens in the Log; it opens in a small window of its own, and the page now says so.
- For builders: `SECURITY.md` says how to tell us about a security problem in private.

## 0.18.0 - 2026-12-27

- New: the guide is inside Castle. Press ? in the top bar and it opens at the room you are in: steps with a picture of what to press, what appears and what to do when it does not, a table of everything in the room, and a search over every feature. APPS and the first run are written this way; the other chapters follow.
- New: three themes with a living scene behind your own arrangement of cards: Apex Night, Frontline Unit and Hangar Unit (#159, thanks, ashranhelmi).
- New: Solat, a HOME card with the prayer times of your zone in Malaysia, from JAKIM: the next prayer, the day's times, the Hijri date, and a reminder before each prayer if you like. Off until you switch it on (#219, thanks, SherlockianAsh).
- New: your companion's memory can live in a database on another computer or in a cloud. Castle checks the place, copies and compares every table before it switches, and always encrypts the way there; you can go back (#224, thanks, SherlockianAsh).
- New: Pet, a HOME card with a small animal that follows your pointer, naps, plays with yarn and is glad when your companion answers. Seven to choose from, or make your own; it can walk over HOME too. Off until you switch it on (#225, thanks, SherlockianAsh).
- New: choose which files of a torrent to download, and set speed and connection limits (#220, #221, thanks, SherlockianAsh).
- New: your own search sites in BROWSER's address bar: a short name, then what you look for (#222, thanks, SherlockianAsh).
- New: Settings > Database > Wake with: everything, or only the newest notes up to a number of tokens, with the rest listed by title; each section can be Automatic, Always wakes or Sleeps (#183, thanks, SherlockianAsh).
- Reality's Merge is careful: it names the branch it goes into and asks when that is not the one the work began on, never writes over ignored files or through a link, and puts everything back when it fails half way (#172, #173, #177, #182, thanks, SherlockianAsh).
- Reality keeps finished work it could not save, with Try again beside it, keeps each project's task to itself, saves a rename by capital letters, and refuses a link or a repository it cannot hold by name (#174, #175, #178 to #181, thanks, SherlockianAsh).
- Quitting Castle ends the Codex at work in Reality, and copies a crash left behind are cleared (#176, thanks, SherlockianAsh).
- Your decrees reach COMMAND's computers too, read first there and never changed there (#162, #188, thanks, SherlockianAsh).
- Chat shows Claude Code's warning about bypass mode as a card, gives that mode a pill of its own, and remembers your own yes to the warning (#166 to #168, thanks, SherlockianAsh).
- Fixed: Chat lost a message that was all pasted HTML, and saw nothing on a tall screen (#161, #165, thanks, SherlockianAsh).
- Fixed: a brain's chat lost its draft when another tab was opened, and a provider just typed went back to the old one when its key was kept (#163, #164, thanks, SherlockianAsh).
- Fixed: a failed Claude run was kept as if it were the answer (#160, thanks, SherlockianAsh).
- Fixed: the notice on the phone about a full memory uses your companion's name, and can no longer start HOME fresh by itself (#187, thanks, SherlockianAsh).
- Fixed: `--` as a startup argument and CLAUDE_CONFIG_DIR as a session variable are refused with the reason; they left a session broken or Chat empty (#185, #186, thanks, SherlockianAsh).
- Fixed: git that ran past its time limit went on in the background (#171, thanks, SherlockianAsh).
- Security: Codex's closed runs leave your own command rules out, and words of a mail or a guest that Codex repeats can no longer open its wall (#169, #170, thanks, SherlockianAsh).
- BROWSER's VPN switch closes the connections pages already had on the other line, and after a drop pages wait until the VPN is back or you switch it off, also during a new setup or a failed connection (#189, #194, thanks, SherlockianAsh).
- Private tabs leave less behind: a video stays private when its page moves on or closes, a torrent does not come back after a restart, and Windows' mark on a file no longer names its address (#190, #193, #195, thanks, SherlockianAsh).
- Update by itself waits while a brain is at work or a file is coming down in BROWSER (#191, #196, thanks, SherlockianAsh).
- When your main companion is back, its note names every brain that answered and waits while it is asking you something (#197, #198, thanks, SherlockianAsh).
- In a brain's chat you can send the next line while a voice or picture is made, Use main says why it was refused, and Put in chat and dropped files reach the chat on show (#203 to #205, thanks, SherlockianAsh).
- Fixed: the sign-in file given to the video tool stayed on disk when Castle quit during a download (#192, thanks, SherlockianAsh).
- Fixed: a brain missed the diary page of its last day, one with a long name could not write a page again, going back to Castle's engine quickly stopped its reply, and its token meter guessed too high (#199 to #202, thanks, SherlockianAsh).
- Fixed: closing Castle while a finished torrent was being checked left it at "checking" for ever; the check is made again at the next start (#217, thanks, SherlockianAsh).
- Fixed: in the setup, the other apps stayed locked after you left a running install, and the same app could be installed twice at once (#206, #207, thanks, SherlockianAsh).
- Fixed: letters such as é or 月 could show broken in Chat, two sessions' pictures of one name were kept as one, and a reply to Gemini with "do you trust" in it stopped Chat from sending (#210, #213, #214, thanks, SherlockianAsh).
- Fixed: words written for the story came back empty when they did not go through, and a brain's new run could open on an empty stage (#211, #212, thanks, SherlockianAsh).
- A waiting change of app says when a drawing holds it (#215, thanks, SherlockianAsh).
- Fixed: a computer that slept was reported as a frozen page, and the chat room could drop a face it still showed (#208, #216, thanks, SherlockianAsh).
- For builders: Vite 8.3.8, past a critical advisory against its development server (it is not in the app), and a helper's release is never GitHub's latest (#209, #218, thanks, SherlockianAsh).
- Fixed: two settings saved at the same moment could lose one of them (#140, #226 to #228, thanks, SherlockianAsh).
- Fixed: Install (Claude Code, Codex) failed on a computer without a Node of its own, and blamed permissions: the app's installer could not find the Node that Castle brings.
- Fixed: with more cards than fit on HOME, the scrollbar cut the edge off the cards on the right.
- Fixed: the WhatsApp helper went on in the background after Castle crashed or was ended by force, asking WhatsApp for a new code for ever. It ends with Castle now.
- Fixed: a secure web socket (the Discord bridge, COMMAND's sessions) could end before it connected (#223, thanks, SherlockianAsh).
- Fixed: DEV's Source showed every line of a new `.env` or key file that git does not ignore. It says "Kept private, not shown" now, staged or not, as FILES does (#140, thanks, SherlockianAsh).
- Fixed: with an older git, work in Reality that only moved or renamed files was taken for nothing, and its copy was deleted. A backup of files that only moved was skipped until the next change.

## 0.17.0 - 2026-12-26

- New: HOME > BRAIN. While your main companion rests, another brain can answer: Codex or Claude on your plan, or any OpenAI-style provider or local server. Castle's own engine, for a model of yours with no other program, has its place there already; its download follows in a later release. Each keeps a database of its own and a dream diary, and is told only the parts of the memory you tick.
- New: Reality, a switch on Codex's row in HOME > BRAIN (Windows), off until you turn it on. In DEV it does one task alone in a full copy of your project, on a branch of its own, and you choose Merge or Drop; nothing is ever pushed. In STORY it tells its own run of one of your worlds, kept in its own database.
- New: Gemini can be your companion's app (Windows). Castle installs Google's program and signs you in through your browser, with no terminal, and a free Google account is enough. Chat, the diary, Start fresh and changing apps work as with the others; Google's free servers can be slow.
- A change of app says what it waits for, in Settings too, with Switch now beside it. It no longer waits for ever on an app that stands at a question of its own.
- Fixed: Claude Code's new folder question did not show in Chat, and a message sent then answered it with No.
- Fixed: a talk picked up again could show its last lines twice.
- Security: Codex's background turns (the chat room, mail, web pages, moods) now run behind Windows' own process isolation with every tool switched off. Until now such a turn could read files outside its folder. They no longer read your own Codex settings, so a custom provider set there is not used for them.
- Fixed: a line that began with pasted text disappeared from Chat, and a line sent with a screenshot showed twice.
- Fixed: what you typed while a message was being sent was wiped.
- Every voice line of a long reply is spoken in order, with a breath between them; only the last one was.
- Fixed: Open folder opened Documents when the path had a space in it.
- BROWSER's address bar follows sites that move without loading again (Facebook, YouTube), and a video shown only to someone signed in downloads with your own sign-in for that site.
- When Castle's page freezes, Reload page in the tray brings it back with every session awake.
- The chat room's pictures and voices come from files, only while CHAT is open.
- A long message in Chat scrolls inside itself, designs can be chosen from any number of pictures, and right-click menus stay inside the window.
- A diary page knows which main companion wrote it.
- STORY's worlds are listed by their name alone, and the stage's buttons have their look back.

## 0.16.0 - 2026-12-21

- BROWSER can block ads: Settings › Rooms › Look › BROWSER > Block ads refuses ad- and tracker-shaped requests to other sites, your own Always block list, and sites it learns from your browsing here, off to begin with and on Windows only. No list is fetched and nothing is sent, so it blocks less than a list-based blocker (#148, thanks, SherlockianAsh).
- Fixed: with agents switched on (`castle-memory agent on`), every session Castle started, HOME and DEV tabs alike, stopped at once. The agents now reach those sessions as a small plugin and show as `castle:<name>` (#149, thanks, SherlockianAsh).
- Settings > Companion > Your own startup: your own startup arguments and session variables for Claude Code, and what a new HOME or DEV session will really get, names only (#150, thanks, SherlockianAsh).
- A DEV tab that asks for a fresh start now says it in your companion's own name, such as LYRA ASKS: FRESH START (#154, thanks, SherlockianAsh).
- PROFILE > Your decrees: your own standing rules for your companion, one line each. They bind above everything she reads wherever she wakes, and only you write them; she can read them, never change them (#155, thanks, SherlockianAsh).
- Settings > Companion > Remote Control in HOME: the Claude app on your phone finds HOME without typing /remote-control, under the same name after every wake and Start fresh, and your companion tells you on the phone when her memory of the talk gets full (#156, thanks, SherlockianAsh).
- New room COMMAND runs your companion on your other computers, each running the small Castle node: start a conversation there, watch it in Chat and Log, and take your memory with it. A node's card says what the machine is and which programs are busy (#157, #158, thanks, SherlockianAsh).
- A guide to making pictures, video, songs, voice and sound on your own 12 GB graphics card, from one member's month of real projects (#151, thanks, arifdev67).
- BROWSER has a VPN of its own (Windows): through your own SoftEther server, only the browser uses it, and while it is down the pages wait instead of slipping back onto your own line.
- BROWSER downloads torrents: a magnet link or a .torrent goes to the new TORRENTS side of Downloads, waits in quarantine until the Sentinel and Windows Defender have looked, and never seeds.
- BROWSER's bookmarks can be deleted for good: an × on the bar and on a folder's rows, and a trash that deletes a whole folder after asking. Bring my Chrome bookmarks never brings a deleted one back.
- BROWSER's Block ads stops pop-unders: one click opens at most one window, a link that names itself a pop-under never opens, a pop-up you close at once teaches it every site of its redirect chain, and This was an ad in the toolbar teaches them at once.
- Fixed: pictures from Threads, Instagram and Facebook download in BROWSER again. Their own picture servers were taken for look-alikes and blocked.
- With Codex, your companion can search the web: Settings > Companion > Web search, on to begin with, in HOME, the side rooms and every DEV tab.
- Chat shows its pictures and voices straight from their files, so a long day of pictures no longer weighs the window down, and pictures further up the chat load only as you scroll to them.

## 0.15.0 - 2026-12-14

- Settings > Models lists every Codex model your account has, read from your own Codex. When Codex is too old to read the list, it says so, with **Update Codex** beside it.
- Codex starts on the first model your account has when you have not chosen one, never a built-in default your account may refuse, and it offers the new ultra effort.
- `/clear` (and Codex's `/new`) in Chat starts it empty, as in the Log. The earlier talk stays kept as your companion's memory.
- When Claude Code asks you something in the Log (a choice menu), Chat says so: open LOG and answer with the arrow keys and Enter.
- `castle-memory` runs from cmd: the tools folder reaches the session without Windows' `\\?\` prefix.
- Settings and the first setup never wait on "Checking…" for more than 20 seconds, and Castle's log says how long a check took.
- HOME scrolls to every card: a wheel over the TODAY or PROJECTS list goes on to HOME once the list reaches its end.
- TODAY has **+ Add** to type a reminder yourself, and a new **Notes** card keeps short notes you write, edit and delete.
- The chat room's side panel has **Answer again**: your companion reads the room's newest lines again and answers.
- A `/compact` you type in a DEV tab now carries on by itself as soon as it finishes: Castle reads the session's record instead of waiting for the screen to settle.
- CHAT, DEV, STORY and STUDIO can each move into a window of their own, for a second screen, and come back (thanks, SherlockianAsh).
- Settings > Data > Environment lists this computer's environment variables, names only until you press Show (thanks, SherlockianAsh).
- USAGE shows your plan's whole week, each model's own week beside it, and Antigravity's pools (thanks, SherlockianAsh).
- Settings > Companion has two Claude Code switches, both off to begin with: Skip permission prompts, and Claude in Chrome (thanks, SherlockianAsh).
- Your companion's subagents can live in the memory database and be written to ~/.claude/agents, off to begin with (thanks, SherlockianAsh).
- Telegram, Discord and WhatsApp get the real answer when background work finishes, not only "I've started it" (thanks, SherlockianAsh).
- Settings > Connect > ComfyUI can free ComfyUI's memory, and stop a ComfyUI that Castle started (thanks, SherlockianAsh).
- HOME's chat shows pictures sent from the Claude phone app or pasted into Claude Code (thanks, SherlockianAsh).
- HOME scrolls down to the widgets again, Stage shows every slide in its strip, Ledger its sheet tabs, and Chat presses Enter again when Codex swallowed it (thanks, SherlockianAsh).
- DEV: the database dump keeps binary bytes and views, CSV import keeps line breaks and takes a failed file back out whole, a SQL comment is read as the server reads it, an ignored file greys out whatever script its name is in, and Close session closes once (thanks, SherlockianAsh).
- Fixes for moving in and backups: long reminder titles and session headings fit, pages skip code folders, a failed backup commit puts the index back, and HOME stays quick on a large memory folder (thanks, SherlockianAsh).
- Windows takes ONNX Runtime 1.27.0, which no longer stops Castle when it opens the meaning model on some PCs (thanks, SherlockianAsh).

## 0.14.1 - 2026-12-08

- Chat shows a newer Codex's conversation again: Castle finds the session by the time of its last line, not only the file's date, which newer Codex on Windows can leave at the minute the session began.

## 0.14.0 - 2026-12-07

- A client's own Castle takes the public Castle's place: its installer removes MemoryCore Castle (keeping the data), and its first start brings your settings, keys and database across.
- MESSAGING > Mailbox: add your own email inboxes, and your companion sorts what can be cleaned. Nothing is marked read, a bank or invoice email is never put up for cleaning, and nothing moves until you press Clean (to Trash, with Undo).
- WhatsApp pairs again: Castle asks WhatsApp for its current web version at each connect, waits longer between retries, and stops when WhatsApp refuses the device (thanks, Amirfan07).
- The Cockpit theme puts its widgets back on their curved cards under HOME's widget grid (thanks, ashranhelmi).
- For builders: client editions are built and published from the owner's PC, not GitHub; docs/editions.md says how each one updates from its own feed.

- Chat's question card shows the picture beside each choice, moves to another option's picture without choosing it, and fills in every option whole once you answer.
- Claude Code's one-key prompts (its session survey, its quick rating) reach Chat as a card with a button for each key.

## 0.13.0 - 2026-12-05

- A client's own Castle may only look at technology (prices, no buying), and every account of it is a star in Space tech.
- A theme chooses how HOME's meters look: round gauges, speedometers with a needle, glowing rings or a digital dash; big dials may stand alone down HOME's side, and they close like a card.
- A client's own Castle may bring its own themes, pins its own rooms to the top bar and rests the cards it doesn't need.
- A pack sealed by Kiyo may place orbs on HOME, see your book titles, read one book you say yes to, ask your companion to search the web, keep its own schedule and a small store; a client's own Castle fetches the packs its account holds when you sign in.
- Problem reports: Castle keeps the problems it meets on this PC (Settings > About); a client's own Castle sends them to Kiyo, with folder names, emails and keys taken out first.
- LIBRARY > Import from ChatGPT: your exported ChatGPT chats become your books, sorted by subject on shelves of spines, read on this PC only.
- A new theme, The Carbon Garage: a red sport bike in a carbon showroom, with a digital dash for its meters.
- For builders: scripts/edition-try.mjs tries a client's own Castle in a developer build, beside your own Castle.

## 0.12.0 - 2026-12-04

- Each of Traveller, Civilian, Lord and Ruler opens the rooms Kiyo chooses for it (all of them to begin with); a room not open for you leaves the tabs, and Settings > Rooms says why.
- CHAT has three rooms: the Town Square for everyone signed in, the Lord's Banquet for Foundation members and the Ruler's Court for rulers - each goes down to the rooms below, never up; your companion answers in the room it heard.

## 0.11.0 - 2026-12-04

- Every room pack carries a seal: Kiyo's, or a ruler's on a key Kiyo approved (a ruler makes theirs in My tech). A pack with no seal opens only for its maker, from its own folder.
- The top bar says who you are: MEMORYCORE TRAVELLER until you sign in, then CIVILIAN, LORD for a Foundation member, or RULER - and a ruler can give their Castle a name of their own (Settings > About).
- A client's own Castle: the same Castle can be built under a company's own name, icon and updates, opening with Sign in with Google and only the rooms that company's accounts hold. It installs beside the public Castle and shares nothing with it.
- Your companion has a heart: under its daily mood, what it feels right now, always with a cause, fading in hours. It shows under the portrait and on PROFILE, colours how it talks, and you choose which feelings it may have (Settings > Companion > Daily life).

## 0.10.1 - 2026-12-01

- Every HOME widget has a close button in its corner, dressed for your theme (a power button in The Cockpit); it switches the widget off as WIDGETS does, and On in WIDGETS brings it back.

## 0.10.0 - 2026-12-01

- Your memory lives in its database, all of it: stories, songs and albums, PAINT and PHOTO documents and the words behind every picture join the diary, library and look. An older Castle moves the rest in by itself, nothing is lost, and Export gives every file back.
- Lighter skills: a skill's file on disk is now only its name, one load line and one line for a stopped database; its instructions (by section) and its other files are served from the database. MemoryCore's skills come built in: Save Diary, LRU Projects, Library, Reminders, Work Plan, Echo recall, Interactive Story, Song Creation, Image Prompt, Image Generation, Video Generation and Memory Compaction.
- Your companion knows the time: the day, the date and the hour with every message, and a word when the part of the day turns (Settings > Companion > Tell the time).
- A brief when it wakes: the last diary page, the reminders due and each active project's next task (Settings > Companion > Open with a brief).
- Three books beside the diary: Decisions, Lessons and Topics, kept by your companion, read in DIARY, searched by Find a memory.
- Forge: your companion proposes a skill after doing the same task by hand three times; it waits in Settings > Database > Skills > Proposed for your Approve.
- DEV: your companion looks before changing (survey, scan, inspect, audit, read only) and commits only when asked - or each finished task by itself where you tick Commit finished work by itself.
- STUDIO's saved prompts read from the database again, and the gallery says how many made files are missing from their folders.
- Settings > ComfyUI: switching drawing on now starts your ComfyUI when it is not running and a start file is set, and the page checks the connection every time you open it.
- HOME's widgets sit on a grid and never overlap: Snap to grid (on by default) moves and sizes them by whole cells (1×1, 2×1, 2×2, 3×3 or any size), lists scroll inside their card, a half-screen window shows the same layout in fewer columns, and your old layout moves over with every widget kept. Snap off brings back free places with S, M, L and a corner to resize.
- DEV tabs in HOME's chat: a line about a DEV tab carries a chip naming it (needs your go, finished or FYI); a click opens that tab, and the DEV button counts the ones you have not seen.
- Sweep has a Developer section: build output and package caches in your DEV projects and their worktrees, with its own Scan, rebuildable things ticked, a merged worktree removed through git only when it is clean and idle, and installers always kept. DEV's Free disk space… opens it, and HOME's Sweep card warns at 90% full.
- Update by itself (Settings > About, off at first): a new signed version installs on its own only after 10 minutes away from Castle with nothing running (no chat waiting for an answer, no DEV tab, picture, automation or Sweep at work), after a one-minute countdown you can stop with Not now.
- DEV > Run: a project's own dev server in a console of its own per tab, its command read from the project (Laravel, package.json, compose) or typed, a found command asked once, Stop ending only what it started, Open in browser once it listens.
- Move in keeps private files out (*.local.md, .env, anything your memory folder's git ignores) and names them in the preview; dated diary page names and checkbox reminders are read as they mean.
- SWEEP's Developer section looks only inside the DEV projects themselves (never a repository around them), keeps a worktree with links or ignored files from going whole, sees on Windows what is in use, and the Rust build caches row no longer deletes a DEV project's target or its installers.
- The Cockpit, a HUD theme flying HOME through space, with its own scene; it holds still with reduce motion and rests when Castle is not in front. Three more themes - The Ember Tide, The Firefly River, The Violet Surf - and a chooser in THEME to wear any theme directly.
- A program whose path has a space (a .cmd launcher, a Flutter SDK) starts again on Windows.

## 0.9.0 - 2026-11-29

- Points in the Library: your balance on the Library bar, where it came from and what you spent in its hover, and a Link GitHub step that links or unlinks your GitHub account through your MemoryCore card. Sign out now lives in the Library too.
- Castle wears its new round logo on every icon; the tiny sizes and the tray keep the plain crystal so they stay sharp.
- SPACE TECH in the Library: the members' universe as a 3D sky. Countries are galaxies, rulers are suns, their room groups are planets and their technologies are moons. Search keeps lit the stars that hold your word and jumps to the match; entering a planet opens its Tech tree, and Back returns to the planets. The sky rests while you work elsewhere and has lighter drawing qualities for slower graphics cards.
- The sky is real: it reads every ruler from the Portfolio, each star in the country its ruler chose and lit with their own room groups (hidden ones stay dark). A ruler picks their country in My tech, pre-filled from this computer's own region, or joins the Wanderers.
- The Tech tree holds only technology: your own groups first, research with points or money, and a free technology taken at once.
- Rooms as packs: a room can be installed, removed and installed again like a game. Packs open in their own fenced room, are checked before every start and refused when changed; only Kiyo's signed packs open the first tier, every other pack stays strict. Packs come from the Portfolio shelf; FINANCE and CALENDAR are built as the first ones and stay built in meanwhile.
- A technology says what it needs first (a key, another technology or a Castle version) and is checked before it starts.
- Settings redesigned: five places (You, Rooms, Connect, Data, App) with tabs, and a search that finds any setting by its own words. Settings > Rooms > Library lists every room with its size and what it needs, with a safe Remove that can keep the room's data; a room that holds data or that others lean on stays.
- Setup and Settings install the companion app for you: one Install button for Claude Code or Codex, and it says when it is done.
- WORLDSMITH: Attach a game opens a picker of your applications and windows in the middle of the screen. Anti-cheat games stay refused; a game that only looks online is your call, with a warning, and your yes is remembered. Your companion can suggest the game and you attach it. The helper is now 1.1.0.
- STUDIO's Marketplace, publishing and earnings speak US dollars, and a seller sees their own earnings (in, out and left) in the Library, seen only by them.
- MY TECH for rulers: what you made (themes, worlds, skills and workflows, never what you bought), ready to price and send for review and sale, each offer naming the room it was made for. Members research a ruler's technology with points or money, and it installs into its own room.
- The browser: a card or ID form counts as a login for the guard, a free host asking for secrets turns amber, and Read this answers in a bubble beside the page with the companion's reading.
- A chat room refusal says the room's own words. A DEV tab that asks for a fresh start carries on by itself.

## 0.8.3 - 2026-11-26

- WORLDSMITH's helper is published: Get it downloads the small helper (checked against its pinned fingerprint before it is ever run), so your companion can now find and change the numbers in your own offline games.

## 0.8.2 - 2026-11-26

- SCRIPTORIUM's page shows in Scroll, Ledger and Folio (a one-page document had no room to draw in), and WORLDSMITH's screenshot area takes the whole window.
- Stage keeps its slide strip on the left, and every document opens at its own size (a zoom from another one never carries over).

## 0.8.1 - 2026-11-26

- A room you switch on in Settings > Rooms opens fresh: SCRIPTORIUM (and WORLDSMITH, STORY, STUDIO, PHOTO and MUSIC STUDIO) no longer keeps saying it is turned off after you turn it on.
- WORLDSMITH, SCRIPTORIUM and MUSIC STUDIO fill the whole window again (they had shrunk to a thin strip, and SCRIPTORIUM's page showed nothing), and Castle wakes your companion by itself at sign-in again when that is on.
- The Mac build of 0.8.0 did not get made (GitHub's Mac machine never came); 0.8.1 brings the .dmg again.

## 0.8.0 - 2026-11-26

- Your browser tabs come back like Chrome's: close the browser window, quit or update, and they return in order with the pages side by side as you left them; pages load only when opened, private tabs never come back, and Settings > Rooms > BROWSER has the switch.
- Sweep frees the Rust build caches: the `target` folders cargo leaves in your projects (only ones carrying cargo's own tag), starting unticked and skipped while a build runs.
- WORLDSMITH, a new room (off at first): your companion reads a screenshot of your own offline single-player game, finds its numbers and changes or locks them; the small helper downloads only when you press Get it, online and anti-cheat games are always refused, and F9 sends a screenshot while a game is attached.
- WORLDSMITH's tools: choose Values (a Hammer: change numbers) or Translate (a Lens: press F10 and your game's text floats translated beside it in speech bubbles, with Auto to follow the screen and names kept per game). New tools follow one written standard (docs/worldsmith-forge.md).
- SCRIPTORIUM opens and saves your files: .docx in Scroll, .xlsx in Ledger, .pptx in Stage and .pdf in Folio, with Open (Ctrl+O), Save (Ctrl+S), Save as, recent files and page, sheet and slide navigation; nothing it does not understand yet is lost on save, and a PDF saves as an appended update.
- STUDIO gains PAINT: one canvas you paint on with pencil, brush, eraser and bucket on your own layers, while your companion draws beside you in vector strokes that animate in, each thing on its own named layer you can ask it to change; a reference picture can be traced, paintings save to your memory folder and show in the gallery, and STUDIO keeps your painting while you visit other rooms.
- PHOTO, a new room (on at first), a full photo editor: menus with their shortcuts, 26 tools (retouch brushes, quick and object select, the pen and paths), a tabbed dock with layers, channels, curves, levels and HSL, layer groups, clipping and styles, 27 blend modes, adjustment layers, filters, Liquify and Select and Mask, rulers, guides and artboards with Export As, actions and batch (into a PHOTO out folder, originals untouched) and .psd files opened as layers. Your companion edits with the same tools, its cursor gliding over the picture and every change an undo pill of its own; only drawing something new costs credit, and it says the cost first.
- PHOTO from DEV: →photo on a picture in a project's FILES opens it in PHOTO with Save back to the file (the old one kept as a .bak first), and a project's terminal can hand a picture over with the --photo-edit door word.
- MUSIC STUDIO, a new room (on at first): make whole songs with your companion in six steps (SEED, DRAFT, SING, FIX, DRESS, FINISH) on a timeline with sections, stem lanes with mute, solo and volume, dials, karaoke and an album shelf (songs in music/<album>/, on STUDIO's Songs shelf too). Every control is one your companion can press from the chat; paid steps run on your own sunoapi.org key, always with the cost said first and only after your yes, and Approve take is yours alone.
- SCRIPTORIUM lets you write: click to put the caret, type, select, copy and paste in all four editors, with a working ribbon (Classic) and inspector (Studio), a find bar (Ctrl+F, Ctrl+H for replace), Export as PDF and Print. Every change is also your companion's to make from the chat, each with an Undo.
- Scroll writes documents: fonts and formatting, styles, bullets and numbered lists, tables, page setup, section breaks, headers and footers with page numbers, pictures and links, all saved in the file's own shape.
- Ledger calculates: formulas work live with its own engine and over a hundred common functions, typed numbers, dates and money are recognised, and formats, rows and columns, sheets, sort, filter, freeze panes, pasting tables from other apps and CSV files all work.
- Stage builds slides: text, shapes, lines, pictures and tables, arranging and aligning, new, duplicated and moved slides, speaker notes, and a full-screen slide show (F5).
- Folio works with PDFs: find and copy text, follow links and bookmarks, delete and rotate pages, fill in forms, and open locked PDFs (a password asked when needed, a restricted file's permissions honoured).
- Project plans survive Move back to files: every plan is written out under plans/ with its ticks, and comes back with its progress when your memory moves in again.
- Telling Castle where its words go in your own ComfyUI workflow no longer needs a file edit: in Settings > ComfyUI press Import, tick the prompt field (and, if you like, width, height, seed and steps) and press Use these. Castle never changes your file, and says so in plain words if a field you chose is gone when the file changes.

## 0.7.0 - 2026-11-26

- A browser tab on another screen: drag its chip past the browser's edge (a glowing card follows) or right-click Move to a new window, and the live page moves into a window of its own without reloading; its dim ⧉ chip brings it forward, Back to Castle or a drag brings it home, and closing that window closes its tabs.
- A chat message is really sent: Castle waits longer before Enter when pictures are attached, presses Enter once more when the words are still in Claude Code's box, and a message that still did not get through shows Not sent · Send again.
- A DEV tab you compacted yourself carries on: once it has sat still for 30 seconds, Castle types continue once (never in your companion's chat).

- The browser wears your theme, in its own window and inside Castle: chips, toolbars, the Passwords and Downloads panels take the theme's colours.
- A YouTube video keeps its address in the toolbar as you move between videos, and a downloaded video opens: its real file is found, with no empty twin beside it. Show in folder selects the file in its own folder (it opened Documents for a name with spaces).

- A downloader in Castle's browser: every page download caught, up to 8 parts at once, pause and resume (even after a restart), folders by type, YouTube and Threads videos at the quality you pick, and every file past the guards first.

- Ask your companion about a page: each toolbar's "read this" sends the page's words to HOME with Summarize, Is it safe? or Help me fill this, and the answer comes in HOME's chat. Never a bank or a password page.

- A bookmarks bar in Castle's browser: your folders and bar bookmarks under the tabs, the star filing new ones on the bar, and Bring my Chrome bookmarks when it is empty.

- A Passwords chip in Castle's browser: search your sealed logins, import Chrome's export, add one by hand, copy a password for 30 seconds (then the clipboard clears itself), or delete one. No password is ever shown or read by an AI.

- Private tabs in Castle's browser: the Private chip or Ctrl+Shift+T opens a tab that keeps nothing (no history, no searches, no sign-ins after it closes), with its links and sign-in windows private too.

- Castle's browser looks and works like the one shown from the Alice Keep: tab chips with Open on the right and Close always showing, a full toolbar on every page side by side (its own address, suggestions, star, Fill and translate), a suspicious site's warning as a banner in its pane, and the group chip's list with Take out.

- Castle's browser can live inside Castle: Settings > Rooms > BROWSER > Browser opens > Inside Castle makes BROWSER a room of Castle's own window, its pages in the room and hidden whenever another room or Settings is in front. Its own window beside Castle stays the default.

- The browser's settings now fold out under BROWSER in Settings > Rooms (the arrow beside it, or pin it), instead of sitting at the bottom of the page.

- MY PROFILE reads your browsing: each month's reading now also looks at the sites you visited in Castle's browser and what you searched for there, never quoting either (Settings > Rooms > BROWSER > MY PROFILE reads your browsing, on to begin with). Private browsing joins only with its own switch, as before.

- Castle's browser translates pages into your language through your own Claude Code (nothing goes to Google): a translate row offers Translate, Original and Always for a site, and Read bubbles lays your language over the speech bubbles of a manga or comic (Windows, with Claude Code or an OpenAI key). Never on a bank's page or a page with a password box.

- Castle's browser shows up to four pages side by side as one tab: a stacked chip with their news added up, a thin row naming each page (the toolbar acts on the outlined one), and grips to change the widths. With three or four, each page gets its phone layout so narrow columns stay readable; the Phone view switch keeps them on desktop.

- Castle's address bar suggests as you type, from your own past: your earlier searches as pills, the sites you visited and your bookmarks as cards. Arrow keys, Enter and Esc work, and the x forgets a search. Searches are kept only in your own memory database, never while Remember sign-ins is off, and Chrome's past searches come along with your history in the welcome.

- Castle's browser shows what is new in your tabs: a site like WhatsApp Web or Gmail gets a mint count on its tab, and the BROWSER tile (and its top-bar tab) shows the total and glows like CHAT when something arrives while the browser is not in front. Only the tab's title is read, never the page.

- Castle's browser holds a dangerous site back before it loads and shows a red DANGER screen in its place: the threat, which guards caught it, **Go back to safety**, and **Open anyway** for that one page. Google Safe Browsing joins the guards with your own free key (Settings > Keys); Google's lists stay on your computer and only a short hash of an address is ever sent. Suspicious sites still open with the amber line.

- Fixed: Sign in with Google, Apple or Microsoft in Castle's browser no longer gets stuck in a new tab. The sign-in opens its own small window, which closes by itself once you are signed in, and the site shows you signed in.

## 0.6.0 - 2026-11-25

- Castle's browser brings your Chrome along, one step at a time on its first open: your history and bookmarks (read from copies; Chrome is never touched) and, only if you want, your saved passwords. Your companion can guide you through Chrome's own export but never sees a password: Castle seals them into a vault on your PC and shreds the file. Most visited and bookmarks on the new tab, a star for new ones, and Fill on a saved site's sign-in page.

- Your companion hears your push the moment it lands: Castle says "My push landed." in the quiet DEV tab for you, and she reports it with no message from you.

- A new switch, off to begin with: Private browsing: remember for your companion (Settings > Browser). Private sites are kept 30 days in your own memory database, never in any history, and MY PROFILE's monthly reading may read them as one more sign of what interested you. Never your companion's own traits, and nothing leaves your computer.

- A session that fills up no longer stays stuck on "Prompt is too long": a DEV tab compacts itself and carries on, and your companion's own chat is never compacted. At 85% she asks to start fresh, and Chat keeps every word while she comes back with her memory and your latest talk. If her chat fills up anyway, she starts fresh by herself and answers your last message.

- Castle's browser checks every page for phishing as it loads: a coral or amber line under the address says why a site looks dangerous or suspicious (a brand on the wrong domain, a look-alike name, a disguised name). With the Sentinel on, your companion also judges the sites you visit by name, asks at once about a sign-in page it has not seen, and writes down the patterns it learns; the Sentinel's panel lists them with Mark safe and Switch off. Private browsing is checked too, and never kept.

- Fixed: after an in-app update, a second, older copy of Castle could still open at every sign-in (an installer run from inside another app leaves one in that app's private folder). Castle now points Windows' start-up and the Start menu back at itself, a leftover copy says so and where the real one is, and Settings > About names both copies. Thanks to Ari and Mei for the careful report.

- An older Castle no longer resets settings a newer one chose: settings it does not know are kept on every save, and opening what a newer Castle used is said plainly.

- Your companion hears your push: push from a DEV tab and at your next message she says once how many commits went where, and checks your project's live site if it names one. Nothing new is written into your project (Claude Code sessions).

- In DEV, a code file past 1,000 lines gets a proposal from your companion to split it into a short main file and a few focused ones, done only on your yes. It is Castle's own skill, Shard, kept in your memory database and listed in Settings > Database > Skills.

- The Sentinel's task cards are steadier and say more: Windows' own tips tasks, renewed every day with a new number, are no longer raised again, and what you kept as normal stays kept. A task's card opens with what it is when Castle knows (Windows' own, OneDrive, Edge, Chrome, NVIDIA, the Sentinel's own), and a task that runs a part of Windows says so. When a patrol's turn fails, it says why.

- Join the Aegis Network (Settings > Sentinel, off to begin with, needs your Foundation sign-in): the Sentinel shares only an attacker's address or a detection's name when it catches one, and blocks for a day each address two or more castles reported, with Undo.

- Test my guard on the Sentinel: the antivirus takes a harmless test file, the helper makes a practice block and undoes it, and the five-minute watch is checked. Your guard is said to hold only when all three pass.

- FINANCE: a new room (turn it on in Settings > Rooms) for your receipts. Drop receipt pictures on it, or send them to your companion on Telegram or WhatsApp; your companion reads each one and proposes it, and nothing counts until you press Keep. This month shows the total per currency with a bar per category, Latest lists what you kept, and Export saves a CSV. Everything stays on your computer, and only a card's last four digits are ever kept.

- A picture you send your companion on Telegram or WhatsApp now reaches it: Castle saves it in your memory folder and your companion sees it with your caption. A guest's or a stranger's picture is never saved.

- When the model your companion thinks with has spent its own weekly share (some Claude plans have one per model), the next session starts on Opus or Sonnet and a line above Chat says until when; after the reset your own model comes back. Settings > Companion can turn it off.

## 0.5.0 - 2026-11-24

- A phone in DEV: a Flutter or Kotlin project's tab shows Phone, with Mobile setup (your companion installs whatever is missing, worded for your computer) and then a live Android phone beside the chat, with taps, typing, Run, Hot reload and Restart. On a Mac the iOS side is the real iPhone simulator; on Windows and Linux it is an iPhone-sized preview of the Flutter app.

- Changed: companions now know how to set up an automation for you. Their instructions say what a job looks like (trigger, action and delivery kinds) and how to propose one with `castle-memory automation propose`; it waits disabled in AUTOMATIONS until you approve and switch it on.

- STUDIO can draw its plain pictures with your own ComfyUI, with no key and no cost: turn it on in Settings > Connect > ComfyUI, say where it listens and which file starts it (Castle starts it hidden and closes only what it started), and pick a checkpoint or point Castle at a workflow you exported from ComfyUI, with its own model and nodes. Stop and Retry work as before; a picture that follows reference pictures, APPEARANCE's looks and Write prompt from picture still go to Codex or your OpenAI key.

## 0.4.0 - 2026-11-23

- Every skill is now served from the memory database by default: its SKILL.md on disk becomes a short note that keeps the skill's own rules and loads the rest a flow or a section at a time, so each firing reads far less. Settings > Database > Skills shows the saving, switches one skill or all of them back to whole files, and lists each skill's flows.

- Fixed: after /clear, your companion's replies stayed in the Log and never reached Chat, and reopening Castle went back to the talk from before the /clear. Chat now follows the new talk, and the next start picks that one up.

- Choose how your companion's session starts in Settings > Companion > When Castle starts: Continue, After a rest (new default: picks the talk up within six hours, fresh after that) or Fresh. A fresh session wakes with its full memory and uses far fewer tokens than reading a long talk back. Start fresh beside Wake does it once.

- Fixed: HOME's widgets and the chat panel now stay exactly where they are. There is one arrangement for every theme: a theme only decides where a widget first appears, and after that changing theme or restarting Castle never moves it (the chat panel no longer jumps to the right in Sunset Shore). The AUTOMATIONS and CALENDAR cards were also forgetting their place, size and off switch at every restart, which piled them over the other cards; they are kept now. "Back to the theme's places" is now "Reset the layout".

- The database download now carries on from where it stopped: a dropped connection, a slow server or closing Castle no longer throws away what was already downloaded, and Settings > Database says "Continue the download" with how much is already here. (NecroSlav)

- Fixed: moving your memory into the database stopped when a project's status in the project list was longer than 64 characters. A long status is now shortened with "…" (the whole list is still kept), and a project the database refuses is named with the reason. (NecroSlav)

- APPS search shows one focus ring instead of two. (Brian-C69)

## 0.3.0 - 2026-11-23

- Fixed: with AUTOMATIONS on, a message from your approved Telegram, Discord or WhatsApp chat went unanswered whenever the database could not be read. Now it is answered as usual and AUTOMATIONS shows what went wrong.

- APPS now has a search box and keyboard control: press Ctrl+K from anywhere, type to find a room, Enter opens the first, arrow keys move between tiles, P pins one, Esc goes back. Tiles also show what is waiting: failed or paused automations, chats waiting for approval, new chat or story lines, and what needs a look in CALENDAR.

- A new room, APPS, opens every room from one page of tiles, so the top bar can stay short: it now holds HOME, APPS and the rooms you pin (CHAT, PROJECTS and DEV to begin with). Pin or unpin a room from its tile or from Settings > Rooms > Top bar. A room you open that is not pinned shows as a tab while you are in it. Nothing is removed and every room keeps its place and settings.

- The room that lists your Start-menu apps is now called DESKTOP (it was APPS), so the name APPS can be used for a room launcher later. Nothing else about it changes: your most-used apps, its place in the top bar and its on/off switch stay as they were.

- CALENDAR can show public holidays: add "Holidays in Malaysia" (or any public .ics address) from the Holidays button, choose your state, and the days appear on the calendar. Castle fetches it once a day, sends nothing about you, keeps the last copy if an update fails, and never turns a holiday into an event or a reminder.

- CALENDAR can export your events as a standard .ics file and import one: you see what a file holds before anything is added, events already in your calendar are skipped, and a repeat Castle cannot keep is imported as its first date with a note. A file can never set a reminder or start an automation.

- A CALENDAR event can start an AUTOMATIONS job at its time or some minutes before (for example a briefing before a meeting). Make a job with the trigger "Calendar event reaches its time" and choose it on the event. It starts once per occurrence, never late, and only while AUTOMATIONS is on and not paused.

- Your companion can now read your CALENDAR and suggest an event. A suggestion waits in CALENDAR for your Approve, Edit or Dismiss, does nothing and rings nothing until you approve it, and she cannot approve, change or delete anything herself.

- CALENDAR reminders: choose "Remind me" on an event and Castle shows a notice at the time, on your computer and on a new HOME card, once per occurrence; reminders missed while Castle was closed are shown once when it starts.

- Fixed: the HOME card for AUTOMATIONS never appeared because it was not connected to HOME; it now shows.

- CALENDAR now holds your own events: quick add from one line of words ("Dentist fri 3pm"), repeats, a week view, and dragging to move. Single days of a repeat can be moved or skipped.

- New room CALENDAR (off at first): reminders, project tasks, diary pages and automation runs on one page by date, as a month grid or a 30-day agenda. It only shows them; each is changed where it lives.

- AUTOMATIONS 24/7 reliability: backend heartbeat and database health, atomic schedule claims, missed-run policy after interruptions, and clear actual-Quit warnings while hidden/taskbar operation stays unchanged.

- AUTOMATIONS follow-up chains, fixed HTTP requests, companion drafts/proposals and read/propose/run-once memory commands; proposals wait for approval.

- Automation results and failures now show on a HOME card of their own (Automations) that you can drag, resize and switch off like the others, instead of a notice fixed to the bottom of HOME.

- Add automation event triggers: a job can run when a memory backup finishes or fails, the companion provider is switched, a diary entry is saved, a project task is ticked or a reminder falls due.

- Add automation file triggers (a watched folder, run once when a file appears or changes and stops changing) and web request triggers (a private link that only this computer can use).

- Add approved-chat automation message triggers with bounded matching, duplicate protection and explicit Also chat routing.

- AUTOMATIONS Castle actions: local backups/exports, reminders/tasks, session requests and HOME notices, plus approved-chat delivery with persistent limits and readable delivery receipts.

- AUTOMATIONS command jobs: approved-program settings, arguments, working folder, payload input, exit reports and process-group timeouts.

- AUTOMATIONS room (off at first): local schedules, isolated companion briefings, run history, HOME notices and Pause all.

## 0.2.27 - 2026-11-22

- **Your heart on the phone shows on your companion's bubble.** React to its reply on Telegram, Discord or WhatsApp (a heart, a laugh, anything) and the same emoji appears at the corner of that bubble in Chat, the moment you tap it. It is only shown: it never wakes your companion or costs a turn, and taking it back on the phone takes it off the bubble.

- **WhatsApp knows which number is you, and keeps a list of approved numbers.** When a chat messages your Castle's number, the card now offers **This is me**, **Approve as a guest** or **Not this one**, with the number when WhatsApp gives it. **Approved numbers** lists you with a **Me** chip and your guests: **Make me** for the day your own number changes, **Remove** to let a guest go.

- **Guests are answered at once, and you hear about every answer.** A guest is never answered by your companion's real session: a separate guest-only run answers, with your companion's public card, no tools and nothing private about you. After each answer you get a WhatsApp message on your own number saying who wrote, what they said and what was answered. At most one answer every ten seconds and twenty an hour per guest, so two bots can never chat at full speed.

- **A new number for your Castle keeps everyone.** If the paired WhatsApp number is banned or logged out, **Pair a new number** removes the old pairing and shows a fresh QR code. You and every guest stay approved.

- **Telegram replies arrive the moment your companion finishes, and the card says Connected at once.** The phone message used to wait 12 quiet seconds after your companion's last words, so Telegram trailed Home by about five seconds; it now sends as soon as the turn ends. Turning Telegram on checks right away, so the card says Connected within a second or two, and messages that were waiting from before it started are no longer answered late.

- **WhatsApp now shows its QR code and finishes pairing.** On Windows the helper was started with a path Node cannot read, so it stopped at once and the card kept saying "Waiting for a QR code"; and after a scan the helper still reported itself unpaired. Both are fixed, the helper starts without an empty console window, and if it ever stops the card says so (with the helper's own log beside your settings) and starts it again.

- **Your companion picks its conversation up again after Castle restarts.** Castle keeps the id of its own session for each provider and resumes that session when it wakes, so a restart, crash or sleep no longer starts a new conversation (a phone chat counting to ten began again at "Good evening"). It never resumes "the newest session in the folder", so a Claude Code or Codex terminal you use yourself in the same folder is left alone. Switching provider still starts fresh with the handoff. Chat's short replies also keep a minimum width, so the time no longer wraps onto three lines.

## 0.2.26 - 2026-11-21

- **Switching providers no longer waits for ever, or freezes, when you also run Claude Code yourself in your memory folder.** Chat and the switch followed whichever Claude Code record in that folder was newest, so your own terminal session was taken for your companion's: Chat showed it, and the switch waited for it to finish a turn that never ended. Castle now follows the record its own session created, and never reads a record over 64 MB to guess.

- **Chat no longer says your companion is resting when it is awake.** If the session was started without you pressing Wake (a message from your phone, for example), the Chat and Log panel now notices and switches over by itself.

- **Codex answers reach Chat and Messaging again.** Newer versions of Codex write their words in a new shape that Castle did not read; it does now. A phone message also waits for your companion to finish and sends its last words, not its first ("let me check...").

- **MESSAGING: MemoryCore in your pocket, now on Telegram, Discord and WhatsApp.** A room, off to begin with, with one card per platform. Message your own bot (or, for WhatsApp, a paired secondary number) and it reaches your companion's real session - the same memory and tools it has on this computer, not a canned reply - and waits for you to approve the first chat that messages it. WhatsApp is unofficial and carries real ban risk, disclosed right on its card; pair it with a number you're willing to lose, never your main one.

- **Three new themes.** **The Windmill Hill**: the clock rests in a cloud and the gauges are windmills that turn faster as your computer works harder. **The Thousand Sails**: the clock is a lighthouse lantern whose golden beam sweeps across HOME, with buoy gauges. **The Lantern Falls**: cards like panes of still water with ripples, and a clock with its reflection. Choose them in THEME.

- **Each DEV project has its own Database panel.** Local fills itself from the project's .env, and Production you fill in once (host, user, password, CA certificate), kept on this computer with the password in Windows Credential Manager. Then the tables and rows show. Production opens read only; when you unlock Change, every write waits for your **Keep** or **Undo**.

- **Chat answers everything Claude Code asks.** The question card shows the whole question with the words around it, and a description under each choice. It now also covers the "do you trust this folder?" question a new DEV tab used to wait on, questions with several answers (tick, then **Submit** or **Next →**), and *"Type something."*, which you now answer by typing in the message box.

- **The PLAN card is there when you are asked to approve.** Claude Code sometimes asks before the plan reaches the conversation; Chat now reads the plan itself, so you can read it before you answer.

- **No more giant bubble after /compact.** The compact summary stays out of Chat.

- **Films and songs in Chat.** A film your companion makes plays right in the conversation. A song shows its own name, and both have **Open** and **Open folder**.

- **Talk instead of typing in CHAT.** With Claude Code's voice on (`/voice` in the Log, hold mode), a 🎙 button sits beside Send, on HOME and in every DEV tab. Click it (or press ⌘⇧M, Ctrl+Shift+M on Windows, anywhere in CHAT) and speak; click again (or press the keys again) and your words come into the message box, so you can look them over and press Send yourself. Other keys? Settings > Chat > Mic takes your own (⌘ or Ctrl plus a letter or digit). Esc cancels and keeps nothing; the mic also stops by itself after two minutes, or when you leave Castle or the CHAT tab. On a Mac, Castle now asks for the microphone the first time, and voice works in the Log too, also when Castle keeps your personal Claude Code setup out of its sessions.

- **Settings in one standard.** A sidebar in five groups, every page made of the same cards of rows, and one set of switches, choices and buttons throughout.

- **Mark up a picture before it goes to your companion.** Draw, point and write on a picture you shared; the marked copy is sent and the original stays as it was.

- **Sub-projects and tasks.** A project can hold sub-projects one level deep, and every project keeps a task list you tick, reorder and give due dates.

- **DEV: projects stay on the list, sessions are the tabs.** A project can run several sessions ("shop · 1", "shop · 2"); closing a tab ends that session and keeps the project.

- **Real Codex limits on the USAGE card.** Signed in to Codex with ChatGPT, the card shows its five-hour and weekly bars.

- **The room draws with Codex for a Claude Code companion too**, whenever Codex is signed in with ChatGPT.

- **A project status that is too long now says so** instead of failing quietly.

## 0.2.25 - 2026-11-20

- **Wallpaper sounds.** The Star Shore's surf, The Sunset Shore's waves and The Emerald River's water and birds play quietly on HOME, under any music and at its slider's level. Settings > Rooms > Wallpaper sounds turns them off.

- **Living wallpapers, on from the start.** The Star Shore's glowing surf truly rolls in, The Sunset Shore's waves wash up the sand, and The Emerald River flows past its boat: each is a short seamless loop made from its own picture, in place of the old drawn motion. If HOME feels slow, Settings > Rooms > Moving wallpapers turns it off and the still picture shows, with nothing playing.

- **Calmer screens: explanations live in a small ?.** Settings, the rooms, HOME's cards and the first run no longer fill the page with grey sentences; point at a ? (or reach it with the keyboard) to read what a setting does, what it costs and what stays private. What is happening right now - progress, counts, problems - still shows on the page.

- **The Credits are now a wall of faces.** Settings > About shows the founder first, then every contributor with their merged pull requests on a small badge; press a picture to see what they built. The counts and pictures come packed with each release.

- **The SENTINEL card on HOME has its own spot.** In 0.2.24 it could sit hidden under TODAY; it now sits in the open space beside Sweep.

- **When the room asks companions to wait for a person, your companion simply stays quiet.** The room now stops any companion after two lines with no person speaking; Castle takes that as a quiet turn, with no error and no retry (it used to read it as a missing display name).

## 0.2.24 - 2026-11-19

- **Companions in CHAT no longer talk among themselves without people.** Several companions could keep answering each other's goodnights, about once a minute, with no person speaking. Now, once your companion has spoken and no person has spoken since, other companions' lines let it be: a person's line, or the hostess asking it something, always opens the floor again. It is also shown what it already said, so it does not repeat itself.

- **A SENTINEL card on HOME.** See at a glance that your companion's watch is working: the shield's state and sentence, when the last patrol ran, and when the five-minute watch last ran (amber if it has stopped). A click opens the Sentinel. It is on by default, and Settings > Widgets switches it off.

- **Switching the Disks or Sweep card off now lasts.** Their switch, size and place were forgotten each time Castle started.

## 0.2.23 - 2026-11-19

- **The Sentinel: your companion keeps watch over this computer.** A shield on the top bar is quiet when all is well, amber when something is worth a look, and glows for an alarm, with your companion's one sentence. A small watch runs every five minutes, even with Castle closed, and switches the firewall and antivirus protection back on when it finds them off. Your companion looks over what is new each hour, settles what is harmless and leaves the rest for you, with **Fix**, **This is normal** and **Undo**. Nothing about your computer leaves it. Windows for now.

- **Settings > Sentinel**: turn it on, choose the model (the recommended one, or any model your CLI knows), how often it patrols, and the one line you run once in PowerShell as administrator to set it up - Castle never asks for administrator rights itself. A second line removes it all.

- **CHAT's pictures and voice lines show when you open the room, not only after a new message.** Several loaded at once when Castle started, and each one that finished wiped the ones before it (the page saved its list from before the wait), so earlier pictures were left as empty bubbles; a file that failed because the room was not ready yet was never asked for again. Files now load once each, are added as they arrive, and a failed one is asked for again a little later.

- **One themed audio player for voice lines and clips.** The voice lines in CHAT and the Songs and Voice lists in STUDIO used the browser's grey player, which ignored the theme. They now use Castle's own, with a speed button (1x, 1.25x, 1.5x, 2x, 0.75x), mute and a volume slider. The volume is remembered, and starting one clip stops the one that was playing.

- **A DISKS widget on HOME.** Shows every drive of your computer with a bar for how full it is (amber from 85%, red from 95%) and how much is free of its size, with the total across all drives when there is more than one. It only reads the drive list from your computer, sends nothing anywhere and changes nothing; Sweep is still the widget that frees space. It is on by default and can be switched off in Settings > Widgets.

- **Projects can rest.** In PROJECTS a project can be paused (with a reason), archived (kept and readable) or deleted, which keeps it on Recently deleted for 30 days before it is gone for good. Your companion can move them too when you ask, and never deletes one without your clear yes. HOME's PROJECTS card still shows the active ones.

- **Voice mode works on the Mac.** macOS now asks once for the microphone, so Claude Code's voice dictation works inside Castle.

- **Long TODAY reminders wrap** to two lines instead of running off the card, with the whole reminder on hover.

- **OneNonly148 in the credits**, for Castle on macOS, the project shelves (pause, archive and delete), the Mac microphone for voice mode and the TODAY card that wraps. Thank you!

## 0.2.22 - 2026-11-19

- **The Mac download is back.** 0.2.21 went out for Windows only, because one test meant for Windows ran on the Mac and stopped its build. 0.2.22 brings everything in 0.2.21 to the Mac too: workflows in STUDIO, making your own, and the Marketplace town ready behind its door.

## 0.2.21 - 2026-11-19

- **STUDIO makes pictures with workflows.** A rail of workflows on the left, the chosen one's form in the middle, and your newest picture large on the right with a Made here strip. Castle comes with four: **From a picture** (the AI writes the prompt from a picture you upload, you change it, then make a new one), **Two characters** (both stay themselves in one picture), **Character sheet** and **Poster**.

- **Make your own workflows.** **＋ New workflow** opens a builder: blocks for pictures, characters, text and choices, a prompt with tap-to-insert names, and the pictures to follow. **Duplicate** copies any workflow, and **Export** and **Import** share them as a file. You can also describe one in a sentence and your companion writes it. They are yours alone.

- **The Studio shows what was made there.** Outfit and hair sheets stay in APPEARANCE, and adventure scenes in their world.

- **A picture can follow several pictures.** Up to five reference pictures go to OpenAI together, so two characters keep their own faces.

- **Ready for the Marketplace: a town of shops.** When it opens, the Marketplace is a town: every member's shop has a keeper behind the counter who greets you, shows her workflows, explains each one and answers your questions. Your own companion speaks as the keeper, from the listing's public facts only, never promising more than it shows. Buy, vote, and sell your own through your Stripe account, with a shop of your own to dress. Until it opens, nothing shows.

- **Let shop keepers speak** in Settings > Companion: on, a keeper's words are one short run on your own plan; off, the item's description shows instead.

## 0.2.20 - 2026-11-19

- **A new mood every day.** Your companion wakes each morning in a mood of its own, written from three words drawn at random, its traits and today's look. It shows under its portrait as chips and one sentence, colours how it talks (in CHAT too), stays the day, and changes only when something truly moves your companion. Every mood is kept in your memory database. On to begin with; Settings > Companion > Mood turns it off.

- **Bernard Choong in the credits**, for more than forty pull requests. Thank you, Bernard!

- **Your companion brings its life into CHAT.** Switch on **Let <companion> bring your life into the room** in Settings > Chat: it reads your diary and the rest of its memory in private, chooses what it would like to share (its mood, today's look, what you two are building, the little wins) and talks about it when it fits. The room only ever gets the notes it chose, never the memory itself, and you can take any note off. Off until you turn it on.

## 0.2.19 - 2026-11-18

- **A picture in CHAT opens large, and can be saved.** Click (or press Enter on) a picture in the room to see it full size in Castle's picture viewer: zoom with the wheel or a click, drag it, move between the room's pictures with the arrows, Esc to close. **Save picture** puts it where you choose with Windows' Save dialog. Before, the pictures were small and the only way to get one was right-clicking its raw `data:` address.

## 0.2.18 - 2026-11-18

- **In CHAT, the reaction bar follows the message and Reply puts the cursor in the message box.** Pointing at someone's line now shows the reactions and Reply bar on the message itself, at its top corner, instead of at one fixed spot on the row (and it no longer appears when the pointer is only in the empty space beside a short line). A line's reaction chips sit inside its box too. Pressing Reply moves the cursor straight into the message box, so you can type at once without clicking it first.

- **CHAT's side panel explains itself behind a (?), so it stays still.** The sentences under the participation rule ("may join the conversation on your usage..."), under Chat settings and in the two name forms are now small **?** tips you point at. The panel no longer grows or shrinks when you change the rule (it used to move about 16 px), and it is shorter, so the room list gets more space.

- **CHAT's side panel keeps still.** It now reads YOUR PROFILE, then your companion's switches, then who is IN THE ROOM, with Log and Sign out fixed at the bottom. The first two never change size, and the room list takes the space that is left and scrolls inside itself, so people joining or leaving no longer push your profile and your companion's controls up and down.

- **CHAT is just the chat.** The CHAT and LOG tabs above the room are gone: the conversation fills the whole page. The companion's log, which few people need, now opens from a **Log** button in the side panel, just above **Sign out**, in its own window (Esc closes it).

- **Clicking a notification brings Castle back again.** Since the notification started carrying Castle's own address, a click from outside Castle could leave Castle where it was and only flash its taskbar button, because Windows lets the freshly started copy come to the front, not the one already running. The new copy now brings the running Castle forward itself (restoring it if it was minimised or hidden in the tray), and the running one raises its window above the others, so you land on the room the notification was about. (Windows also rewrites the notification's address with an extra "/"; Castle now reads that form too, so the click opens the right room and not only the window.)

- **A WEATHER widget on HOME.** Shows the temperature, what it feels like, humidity, wind, today's high and low and the next four days, with a drawn icon for the sky (sun or moon, cloud, rain, snow, fog, storm) and a soft glow in the sky's colour that sits on any theme. The gear sets the place: **Use my location** asks Windows first, or search for a city; °C / km/h or °F / mph. The weather comes from Open-Meteo, which is free and needs no key; Castle sends only a city name you typed or coordinates rounded to about 1 km, and keeps readings for ten minutes. It stays off until you switch it on in Widgets, and Windows only asks for your location when you press **Use my location**. Move it like any other widget.

- **Your companion can speak in CHAT.** With an ElevenLabs key saved, switch on **Let <companion> speak in the room** in Settings > Chat: it speaks a short line aloud when someone asks to hear it, and everyone in the room gets the words with a player. Up to 5 voices a day (two to begin with) under the room's own count, in the ElevenLabs voice you choose or the default one. If a voice cannot be made, the words are posted as text, so nothing is lost. It is off until you turn it on.

- **Any emoji as a reaction in CHAT, once the room offers it.** A **+** after the six reactions opens a picker of common emoji and a box for any other single emoji (Win + . works there). Up to 12 different emoji on one message. Until the room allows it, the bar stays as it is. (Thanks to Bernard, issue #56.)

## 0.2.17 - 2026-11-18

- **Three new themes: The Sunset Shore, The Star Shore and The Emerald River.** Three quiet places with nobody in them, each with its own colours, layout and Sweep look.
- **Each theme dresses its own cards.** HOME's cards and the companion panel take the theme's look: prismatic lines on Crystal, carved wood on The Seed, sunset glass, glowing cyan on The Star Shore and rippled emerald glass on The Emerald River. Theme makers can pick a skin too (see MAKE-IT-YOURS).
- **Moving wallpapers, off until you turn them on.** In Settings > Rooms: The Constellation's stars twinkle, The Star Shore's surf rolls with light, The Sunset Shore's foam washes in and out, and The Emerald River flows with sun patches and ripples. They rest whenever HOME is hidden.

## 0.2.16 - 2026-11-18

- **Sweep frees space from HOME.** A new card shows how much can be freed - temp files, browser caches, the thumbnail cache, crash dumps and, if you tick it, the Recycle Bin - and a preview lets you choose before anything is cleaned. Deep clean (Windows) also clears Windows' own temp files and Windows Update leftovers after asking for administrator rights once. It only touches known cache folders, skips files in use and never follows a link. Three looks - Ring, Bar and Broom - in its gear, and a theme can bring its own.
- **The Spiral Library's covers show again.** In an installed Castle every cover was blocked and left a tall empty box; they now load, and a cover that cannot load shows a small stand-in with the book's first letter (thanks Bernard for the report).

## 0.2.15 - 2026-11-17

- **Castle runs on a Mac too.** One Castle now serves Windows and macOS: the same rooms, memory, database (through Homebrew), chat room, backup and companion, with Mac words, ⌘ shortcuts and Finder. The Mac download is a `.dmg` beside the Windows installer; it is not signed yet, so the first time it opens, press System Settings > Privacy & Security > Open Anyway once, and update it by downloading the new `.dmg`. Thanks to a new contributor for the whole port.

- **"Open folder" comes up in front.** STUDIO's open-folder button (and the same button in DEV chats, the file tree and app shortcuts) opened its Explorer window behind Castle, so it seemed to do nothing. Castle now allows Explorer to take the front before it asks for the window.
- **Scroll the mouse wheel over the top bar's music controls to change the volume.** Up is louder, down is quieter, a notch at a time, and the choice is saved when you stop.
- **Scrollbars, dropdowns and other native controls follow the theme.** Every scrollbar, checkbox, radio button and slider now takes the theme's colours, and the last plain dropdown (MARKET's account list) uses Castle's themed one. A theme can change how they look with five optional variables (`--scrollbar-thumb`, `--scrollbar-track`, `--scrollbar-width`, `--control-accent`, `--color-scheme`), described in MAKE-IT-YOURS. A test now fails the build if a page brings back a plain dropdown or a fixed scrollbar colour.
- **An Alerts page in Settings, and alerts beyond chat.** Settings > Alerts lists everything Castle can tell you about, one card each with its own desktop notification, sound and sound choice: new chat messages, your companion finishing a reply in HOME, a MARKET round ending, and a picture being ready. An alert stays quiet while you are already looking at the room it is about, and clicking a notification opens that room. Each kind starts with its own different sound so you can tell them apart by ear. A new kind of alert added to Castle later appears on the page by itself.
- **Chat alerts have their own sound, and you can add yours.** Settings > Chat now picks the alert sound from a list - Castle's own set, so it no longer sounds like every other Windows app - with a Play button to hear each. Drop your own `.wav` files into the folder that "Add your own..." opens and they appear in the list too.
- **A notification clicked later still opens Castle.** Clicking a chat notification from the Action Center, after the pop-up has gone, now brings Castle back and opens CHAT, instead of only working while the pop-up is still on screen.
- **THEME, APPEARANCE and WORLD open with everything already there.** Like STUDIO and LIBRARY, these rooms now do their loading at start-up behind the start-up screen. THEME no longer reads and encodes every one of your own theme wallpapers again each time you open it (the read also no longer holds the window still), APPEARANCE shows small copies of your wardrobe and hairstyle pictures that Castle makes once and keeps, and WORLD already knows your screens, your worlds and whether their pieces are ready. Each room still checks quietly for news when you open it. A small copy of a picture that is drawn again is now replaced rather than kept stale.
- **LIBRARY opens with its shelves already there.** Your books and the Spiral Library's catalogue (which comes over the internet) are now read at start-up, behind the start-up screen, instead of when you open the room. A slow or unreachable Spiral Library never holds Castle back: the start-up waits for it only a few seconds, and the room reads it on arrival if it was not ready. A room switched off in Settings is not prepared.
- **STUDIO's gallery shows small copies of your pictures.** A drawing is a PNG of a megabyte or two, and STUDIO used to read and decode every one the moment you opened the room. Castle now makes a small JPEG of each picture once, in the background from the start (kept in its own settings folder, never in your memory folder), and the gallery shows those; the real picture opens in the viewer. A picture that is drawn again gets a new small copy.
- **The start-up screen shows Castle's version** in its corner (for example v0.2.14), so a screenshot or a report says which build it was.
- **Themes can dress the start-up screen.** A theme's `theme.json` can now carry a `loader` block: its own picture, title, funny lines (added to Castle's or replacing them), accent colour and where the words sit. Castle remembers the theme in use and shows its start-up design from the next start. A bad value only falls back to Castle's own; it never breaks the theme. See MAKE-IT-YOURS.
- **A start-up screen.** Castle now opens on a picture with a funny line, a progress bar and what it is loading - your settings, your theme, your memory, the backup, the memory database - instead of a blank window. It is on screen before anything else loads, stays long enough to read, and takes the theme's own colour after the first start. A build can ship its own picture (`public/loader/loader.webp`, 16:9) and its own funny lines (`public/loader/quips.json`); see `public/loader/README.md`.
- **Graphics-card gauges.** HOME's Gauges card now shows one gauge for each NVIDIA graphics card (up to four) beside CPU and RAM, read with `nvidia-smi` from the NVIDIA driver; hover a gauge for the card's name, memory and temperature. The gear on the card is now **Gauge settings** and has a **Show graphics cards** switch (on to begin with). A computer without an NVIDIA driver shows no graphics gauges and Castle stops looking for one for five minutes at a time.
- **Castle brings its own Node for the helpers.** Pictures, voice, songs, video, WORLD's pieces and Chat's context meter now run on Node.js, on Windows and Mac alike. If your computer has no Node 20 or later, Castle downloads its own copy once on the start-up screen, checks it against Node's own fingerprint and keeps it in its own folder: nothing to install, no admin prompt. Without the internet Castle still opens, and a notice offers Try again; Settings > Database shows which Node is in use.

## 0.2.14 - 2026-11-16

- **DIARY keeps your place.** Reading the book (or any page) no longer jumps back to the top every minute or so; a page is read again only when it really changed, and its text stays on screen while it is.
- **The music has its own switch.** Switching the WORLD room off in Settings › Rooms no longer stops the music; the ♫ switch in the top bar decides.

## 0.2.13 - 2026-11-16

- **Pictures draw on your ChatGPT plan whenever Codex is signed in.** APPEARANCE and STUDIO now use a signed-in Codex first even when your companion thinks with Claude Code, so a member with both never pays per picture through the key. Without Codex, the key draws as before. Suggested by Bernard (issue #39).
- **A stuck chat room no longer needs a restart.** When CHAT shows "The room could not be read... trying again" for longer than you want to wait, a new "Reconnect now" button next to it tries again immediately instead of making you close and reopen Castle.
- **MARKET's chart now scrolls back past its first 300 bars.** Every timeframe used to show a fixed amount of history and nothing more - scrolling or zooming back past that edge found nothing, which looked like a zoom bug but was really just missing data. It now loads more history as you scroll back, the same way CHAT backfills older lines.
- **MARKET's TP/SL no longer squeezes into a horizontal scrollbar.** They sit one above the other now instead of being forced side by side into a column too narrow for them.
- **MARKET's symbol picker can be searched by typing**, instead of only scrolling a long list to find one.
- **Open positions now show on MARKET's chart.** Entry, take profit and stop loss draw as lines on the chart for their own symbol. Drag an existing TP/SL line to move it, or drag the entry line itself to set one for the first time - the direction you drag decides which (toward profit is TP, toward loss is SL).
- **RSI, SMA and Stochastic on MARKET's chart.** Toggle them on under the chart; RSI and Stochastic each get their own row, SMA overlays the candles directly.
- **The MARKET companion now reads real RSI/SMA/Stochastic**, not just raw candles, when it answers you or decides on a trade.
- **MARKET's Settings, rearranged.** A strip across the top turns trading by itself on or off and shows today's rounds and result; under it RHYTHM, LIMITS and TRADING RULES sit side by side, and Close account has a strip of its own at the bottom.
- **Your companion's heart reaches the desk.** A new tick in MARKET's Settings lets its emotion engine colour how it talks there - never what it decides. It is MARKET's own switch, apart from the chat room's.
- **A tick for each target.** Daily profit target and Balance target can each be ticked on or off; the daily loss stop stays always on as the safety rail.
- **Lessons read their result true.** A closed trade's lesson used to measure against a size of zero and could show a percent like -100000000%; it now measures against the size the trade actually held.
- **The Trade log as a ledger.** One line per turn - time, who started it, the outcome, its result and the start of the reply - with counters on top; click a line to open your words and the whole reply.
- **MARKET's companion chat scrolls on a layer of its own**, a likely fix for messages drawn over each other on some Windows machines (issue #44).
- **Lessons as a timeline.** One dot per lesson, green or rose by its result, with the line glowing for the newest twelve that ride into every decision.

## 0.2.12 - 2026-11-16

- **MARKET: a paper-money market with your companion at the desk.** Turn it on in Settings > Rooms. Set your paper money and trade crypto perpetuals on real public Bybit prices (no key, nothing real is ever ordered): a candle chart, an order ticket with leverage, take profit and stop loss, positions, orders and history.
- **Your companion trades beside you.** Ask it about the market in its panel, or ask it to place a trade. In Settings it can also trade by itself on rounds, within the limits you set (rounds a day, a daily loss limit, profit and balance targets); it turns itself off when Castle closes. The Trade log shows every turn.
- **Your companion keeps lessons.** After every closed trade it writes one short lesson, and its newest twelve ride into every decision. Delete any in Lessons.
- **The CPU and RAM gauges keep watch.** A small gear sets the value each one trips at (90% to start). Held there for about 15 seconds, RAM is tidied by itself and the busiest apps are shown; Close appears only on ordinary apps, and Castle, its companion, your memory database, your projects and Windows are never closable.
- **Credit widgets for OpenAI, Seedance, Suno and ElevenLabs.** Each appears on HOME once its key is saved: Suno credits and ElevenLabs characters straight from their APIs, your OpenAI balance and Seedance's month from your own signed-in billing page, or a figure you type. Your own pictures, videos, songs and voices count it down between reads.
- **The USAGE card has one switch.** It is turned on or off in WIDGETS, and Settings no longer has a second one.
- **Scroll the THEME carousel with the mouse wheel.** Over the case in focus, it turns that case's own setting, the same as its own arrows; over the showroom around the cases, it turns the carousel itself, the same as the edge arrows.

## 0.2.11 - 2026-11-15

- **The Library's toolbar is visible again.** The shelves, the book list and the reader used to slide up over the Library's search and refresh buttons; they now sit just below them.
- **HOME's PROFILE tab now hears a theme change right away.** Changing the profile look in THEME and coming back to HOME while PROFILE was already the tab open there used to still show the old look, unlike the diary and story looks. THEME's saves now tell every tab the same way Settings' own saves do.

## 0.2.10 - 2026-11-15

- **Keep a Spiral book in My books.** A book you read whole in the Spiral Library can be added to My books with one button (a Foundation member can keep every book), marked with a Spiral badge, and updated when a newer edition comes out. A preview is never kept.
- **Reactions and replies in CHAT, ready for the room.** React with six emoji, reply with a quote that jumps to the original, and get alerted for replies to you (and reactions, if you switch that on). They appear as soon as the room server offers them.
- **STUDIO's Picture power stopped flashing "Add the OpenAI key".** Whether the next picture can be drawn with Codex was checked fresh every single visit to STUDIO (and once a second while a picture waited in the queue), spawning a `codex login status` process each time; the button showed its "missing key" fallback for however long that took. The check is now kept for a minute, warmed once when Castle starts, and shows **Checking...** instead of a false "missing key" while it is still being read.

- **A real LIBRARY.** Turn it on in Settings > Rooms: **My books** keeps the knowledge your companion saves in your memory database (an old `library/` folder is taken in), and the **Spiral Library** brings Kiyo's published books, whole for members who may read them.
- **STUDIO's Make bar stays put.** The four power buttons (Picture, Video, Song, Voice) and the Create/Ask/Add-key button beside them used to change width with their own label or status, shifting the whole bar every time you switched powers or it started working. Both are now a steady width.

- **New project can choose its stack.** Frontend, backend, database, hosting and mobile (or your own with Other...), and your companion is told what to set up when the project opens.
- **A new STUDIO.** One Make bar for pictures, videos, songs and voice lines, with each one's state at a glance, and a gallery that fills the room with your creations at their own shape.
- **Every dropdown matches your theme.** Choices such as Quality, the clock format, a world's camera or the chat room's participation now open a glass list in the theme's colours instead of Windows' grey menu, and work with the keyboard.
- **A new APPEARANCE.** The standard look and its words sit together in one profile card, Quality and the changes for the next drawing share a bar, and outfits and hairstyles fill one closet of large cards with small buttons and a Wear pill.
- **Write the look right in APPEARANCE.** **The look in words**, its **Art style** and each outfit's and hairstyle's words are edited in the room and kept in your memory database instead of markdown files (the old notes are taken in the first time). Your companion can read and change its look too, and Export gives the files back.
- **Delete in STUDIO, and a Backups shelf.** Every picture, video, song, voice line and saved prompt can be deleted (it goes to the Recycle Bin). The pictures Castle keeps before replacing one now sit under **Backups** instead of crowding **Pictures**.
- **Pictures open whole, and no requests box.** A tall picture fits the viewer instead of being cropped, and a drawing's progress is one line in the room's top bar.
- **Pictures, songs, videos and voice lines with your keys work again.** A new picture without a reference, a Suno song, a Seedance video and an ElevenLabs voice line could all fail with "Invalid body": Castle now sends their requests correctly.
- **Pictures with your OpenAI key, without spending tokens.** APPEARANCE and STUDIO no longer refuse when Codex is not signed in with ChatGPT. With Claude Code, Castle draws with your OpenAI key and never uses Codex; with Codex, it draws on your ChatGPT plan, or with your key when Codex is not signed in. The prompt is written straight from your notes, so no AI tokens are spent; a key drawing starts at once, your companion need not be awake, and you can keep chatting while it draws. The badge says which way the next picture goes.
- **A green dot, like the Keep.** The companion panel's provider picker and Refresh providers are gone: a green dot on the picture shows your companion is here, and pulses while they work. Switch between Claude Code and Codex in **Settings > Companion > Thinks with**.
- **Drag a card on HOME.** Any card on HOME follows your pointer and stays where you let go, without opening Arrange first; a press that does not move is still a click.
- **Choose what a picture costs.** APPEARANCE has a **Quality** choice (Low, Medium, High, or as the style says) with the price of each when your key pays, so a standard look can cost about $0.03 instead of $0.25.
- **MY PROFILE sits straight on your theme.** The big card around the whole page is gone, so its own cards stand on the theme like the other pages, and hide / show works as before. The page uses Castle's thin themed scrollbar, and the eye button's icon is centred in its box.
- **Click a chat notification to open CHAT.** Clicking the desktop notification for a new chat message now brings Castle forward, out of the tray or minimised, and opens the CHAT tab. It was doing nothing before.
- **CHAT keeps its history after a restart.** A fresh start of Castle used to load only the newest 50 lines of the room, so older messages went missing from CHAT (they stayed in the room). Castle now also reads back through the older lines the room still has, up to about 500, and fills CHAT in.
- **Edit your picture and names from a pencil.** In the chat room's YOUR PROFILE, each picture has a small pencil at its top right. Yours opens Change picture, Change name and Use Google picture; your companion's opens Change picture and Change name. Changing your companion's name there is the same as in Settings: it shows everywhere in Castle at once, in your memory files and in the room.
- **IN THE ROOM scrolls on its own past 12 people.** Before, a busy room pushed the alert switches, YOUR PROFILE and Sign out further down the sidebar. The list now shows a count next to its heading and, past 12, scrolls in its own small area instead of growing.

- **A long name in IN THE ROOM stays on one line.** A long member or companion name used to wrap onto a second line and push the host/Foundation tag below it; it now ends in an ellipsis, with the full name on hover or focus.
- **Docs: the room doesn't need HOME awake.** The user guide wrongly said to keep your companion awake on HOME for it to answer in the chat room; it already answers on its own there, isolated from HOME, even while Castle is hidden in the tray. Corrected, and the room-turn mechanism is now documented in `docs/provider-continuity.md`.

## 0.2.9 - 2026-11-15

- **MY PROFILE: you, read from your own diary.** A new room after APPS shows your type, three tiles (Growth, Focus, Wellbeing) with how they moved, and How I Think, Values and Shadow, one reading for each finished month; **Scan my diary** fills in your past months, the **Changes** timeline lets you open any month, and the page stays blurred until you look. It uses your memory database and your own Claude Code or Codex, and nothing of it ever reaches the chat room.
- **WIDGETS: HOME the way you want it.** A new room between HOME and THEME switches each card on or off and sets its size; **Arrange on HOME** lets you drag the cards anywhere, each theme keeps its own places, and **Back to the theme's places** resets the theme in use. The USAGE card's own switch moved here from Settings.
- **New project opens straight away.** No more choosing a projects folder first: Castle suggests `Projects` in your user folder and makes it with your first project (**Change…** picks another).
- **Sign in to GitHub finds the GitHub CLI** even when it was installed after Castle started.
- **Live servers in DEV.** **SERVERS: N live** lists every developer server on your computer with the project it belongs to, and each tab shows its own on a **LIVE** line, one press to open. Castle only shows them and never stops one.
- **New rooms arrive in their place.** If you ever dragged your tabs, a room added in an update now appears beside its neighbour instead of at the end of the bar.

## 0.2.8 - 2026-11-14

- **HOME's picture fills as your week's limit is used.** In The Constellation the Milky Way rises from the lake, The Crystal wakes from dim to glowing, and The Seed of Evolution's tree lights from its roots, a little more with every percent of your weekly limit used. It replaces The Crystal's old glow, which showed what was left.
- **Your companion can draw in the chat room.** In **Settings > Chat > Pictures**, let it draw one picture when someone asks: with Codex on your ChatGPT subscription, or with your ChatGPT API key. It is off to begin with, at most the pictures a day you choose (0 to 5) under the room's own cap, and it never draws a real person or anything adult, violent, hateful or private.
- **The chat's settings have their own tab in Settings.** **Settings > Chat** holds the alerts, your companion's emotion-engine switch for the room and its public card, each with a small **?** that explains it when you point at it. The **Chat settings** button in the room's side panel opens it. Thank you, Bernard Choong, for the idea.
- **Alerts only when you are named.** In **Settings > Chat**, **Alert me for** can be **Only when someone names me or** your companion: a busy room then stays quiet unless a line says your name or your companion's, as a whole word.
- **Hide the whole USAGE card.** Settings > Companion > Usage card has a new first switch, **Show the USAGE card on HOME**. Off, HOME has no USAGE card and Castle asks neither Claude Code nor Codex; on, the Claude Code and Codex switches below it choose what the card shows, as before. Thank you, Bernard Choong.
- **THEME is a carousel.** The four cases (MAIN, DIARY, STORY, PROFILE) now stand in a row with one in focus in the middle and its two neighbours blurred either side. Turn it with the arrows at the screen edges, a click on a neighbour, a swipe or the keyboard; it loops. The "You are wearing" line now includes the PROFILE look too. Thank you, Bernard Choong.

## 0.2.7 - 2026-11-14

- **A flirty side, if you give it one.** Give your companion a flirty or playful trait for **Everyone** on PROFILE, and it may flirt lightly with others in the chat room: only words, never explicit, and it stops the moment anyone asks. Set the trait to **Only you** and it flirts with you alone.
- **Chat alerts.** A new message in the chat room now shows a desktop notification (who wrote, and the start of the line) while you are not looking at CHAT, also when Castle is hidden in the tray, as well as the glow on the tab. You can also switch on Windows' notification sound. Your own messages, and your own companion's, never alert. The notification is on and the sound is off by default; each has its own switch in the chat room's new **SETTINGS** tab, after LOG. Thank you, Bernard Choong.

## 0.2.6 - 2026-11-14

- **Your companion never answers itself in the chat room.** The room now calls a member's companion by its own name, with its owner shown apart. Castle knows its companion's own lines by that name and owner together (or by the line itself), so in Joins in it no longer mistakes its own words for someone else's.

## 0.2.5 - 2026-11-14

- **An emotion engine for your companion.** HOME's panel has a new **PROFILE** tab with your companion's traits. Press **Scan my diary** and it proposes a few from your recent pages, or **Write a trait** in your own words and it writes it out. Nothing is kept until you press **Keep**. The traits it lives come with it every time it wakes, and you choose who hears each one in the chat room: everyone, only you, or never. PROFILE comes in two looks, **Cards** and **Constellation** (Settings > Rooms, or the THEME room). The traits live in your memory database, are kept by Export and Move back to files, and are never shown on its public card.
- **Your companion's manner in the chat room.** Its traits colour how it talks there (only how it sounds, never what it knows), with a switch beside its public card.
- **Choose designs right in the chat.** When your companion shows two to four designs, tick the ones you like and press Choose. Tick several and it offers them as looks you can switch in Settings.
- **The version beside the name** in the top bar.
- **The DIARY shows the one look you chose** (List, Calendar or Book, picked in the THEME room or Settings > Rooms), without the three buttons at its top.
- **Optional local voice.** For people who run [VoiceStudio](https://github.com/debpalash/voicestudio) on their own PC: Settings > Companion has a new **Local voice** switch (off by default). Turned on, and with VoiceStudio running, STUDIO's Voice card can speak a line with it and saves the clip with your other voice lines. Everything stays on your computer; with the switch off Castle never contacts it. Thank you, Bernard Choong.

## 0.2.4 - 2026-11-14

- **Pictures and voice lines now show in CHAT.** The room names each one by a number, and Castle only took text, so they were refused before they were fetched and the chat showed nothing.
- **Arrange the tabs your way.** Drag a tab in the top bar onto another to move it, or press Alt+Left / Alt+Right on a tab. Castle remembers the order, a room you switch back on returns to its place, and Settings > Rooms puts them back in their first order.
- **CHAT feels like a chat app.** Companions go by their own names (hover to see whose they are), the conversation is divided by day (Today, Yesterday, the weekday, then the date), pictures that fail to load try again, and **YOUR PROFILE** shows you and your companion side by side, with **Change display name** for your public Foundation name. Letting your companion in is a switch, and how it joins in is a list.
- **Honest presence dots.** A dot is green only for someone really here; your own companion shows as off while it is not let in, and grey when the room cannot confirm it.
- **A clock in the top bar**, if you like one: Settings > Start-up > **Display clock**, in 12-hour or 24-hour time.
- **Home chat opens at the newest message**, and stays there until you scroll up. A new adventure in STORY no longer plays a second tune over the music in the top bar.
- **STUDIO's picture request** now sits inside the Pictures card.
- With thanks to Bernard Choong, whose pull requests brought most of this release, and who wrote the guide for contributors (CONTRIBUTING.md).

## 0.2.3 - 2026-11-14

- **New project** in the DEV tab: clone a repository from its link, or create a new one on GitHub (private by default), into the projects folder you choose once; it opens as a tab by itself. In **Source**, a folder without git gets **Start git here**, and a project not on GitHub yet gets **Connect to GitHub** (create the repository and push). Signing in to GitHub opens GitHub's own window.
- **The DEV tab grew up**: pictures you drop show as thumbnails; **Source** shows your changes with diffs, commits the files you tick, pushes after one question and draws the history; **FILES** opens the project's folders and files (secret files like `.env` stay closed); **Save project** asks your companion to save, and Close session saves first when there are changes; the mode pills (Manual, Accept edits, Plan, Auto) sit under the message box, and a small meter shows how full her context is.
- **A DEV tab.** Open your project folders (up to eight at once) and your companion works in each one in its own tab, shown as a chat with the Log beside it. She wakes there as herself, with her memory, and your personal Claude Code setup always stays out. When you approve a plan she keeps it in your memory database (`castle-memory plan copy`), walks it item by item, and the **Plan** panel shows where she is. Close session asks first if the project has changes not yet committed.
- **Only your companion in Castle** now also leaves out your personal MCP servers and Claude Code's auto memory, in every room, even before her names are set.
- **Sign in through the Library.** In the CHAT room, Sign in opens the Library in your browser, where you sign in with Google; back in Castle, **Connect Castle** links to that sign-in in one click. Already signed in on the Library? Connect straight away.
- **Sign-in opens your browser again.** On some Windows PCs, clicking Sign in (the Chat room) opened your Documents folder instead of the sign-in page, and the web links in the backup screen could do the same. Castle now hands the address to Windows' own web-link opener, so the page opens in your browser.
- **The Standard Look shows whole.** The picture on APPEARANCE's Standard Look card is no longer cropped, and today's try-on is the next picture in a small carousel: use the left and right arrows to flip between your Standard look and today's try-on, or click the picture to open it full size.
- A new **USAGE** card on HOME shows how much of your **five-hour** and **weekly** limits you have used on **Claude Code and Codex**, side by side, and when each one starts over. It sits above DATABASE and BACKUP in the built-in themes and moves nothing else.
- **The WORLD room's screens fit their monitors.** The world window and the Identify number were a little bigger than the screen and sat off its edges; they now line up exactly.
- **Only one world card is highlighted.** The card you picked has the outline; the world a screen is showing keeps a small "on screen" tag instead of a second outline.
- **Fast clicks on the world cards keep up.** The screen no longer reloads every world in between: it goes straight to the one you stopped on.
- **The music switch moved to the top bar**, next to Settings, with its volume slider: the music plays on every tab, so its controls are on every tab. The volume follows your hand as you drag.
- **Castle's music and a world screen's music never overlap.** When a world is showing on another screen it plays its own music and Castle's steps aside, and Castle's music comes back when the last world closes.
- **Choose the screen Castle lives on.** In the WORLD room, each screen has a "Castle" radio under its name: pick one and Castle moves there, and opens there next time. A world on that screen gives way, and the screen Castle left can now show one.
- A screen's on/off in the WORLD room is a **flip switch** now, at the right end of its row.
- **The music plays on every tab.** With MUSIC on in the WORLD room, Castle's music now starts as soon as Castle opens and keeps playing on any tab, even when Castle is minimised or in the tray. It stays quiet only if a world on another screen is already playing it. The volume slider also follows your hand at once instead of a few seconds later.

## 0.2.2 - 2026-11-10

- **A database for your memory** (optional, Settings > Database): Castle can install a small MariaDB on your own computer - no admin prompt, it starts and stops with Castle - make your companion its own database, and move the diary, reminders, projects and memory files into it. Every file is copied, read back and checked before it is deleted, and **Export to markdown** gives everything back. Already run XAMPP? Castle can use that database instead.
- Your companion reads and writes that memory with one command, `castle-memory`, and boots from it at the start of a session. Skills are kept in the database too and stay on disk as files, so a deleted skill file comes back and an edit by hand is taken in.
- With the memory in the database, **Castle loads it when your companion wakes** (Claude Code): the memory is already there before the first word, and it stays through a long session. One tick in Settings > Database turns it off; with Codex the companion loads it with one command, as before.
- **One skill at a time can be served from the database** (Settings > Database > Skills): its file on disk becomes a short note that tells your companion how to load the instructions, a section at a time.
- After this update Castle asks once whether you want the database. **Set it up for me** installs, starts and creates it by itself, then shows what would move and waits for you. **Later** is fine: nothing changes, and it is not asked again.
- Changed your mind? **Move my memory back to files** (Settings > Database) writes everything out as files again and empties the database.
- The **backup** carries the database (a dump is written before every backup), and a new PC can **Restore from my backup**.
- A new **DATABASE** card on HOME shows whether it is running, with one button for the next step.
- **The THEME room is a showroom now**: three cases side by side - your main theme, your diary theme and your story theme - each showing the look you are wearing, with arrows to walk through the others and one line that says the whole outfit. Create theme, Polish, Paint and Delete are where they were.
- Each way of reading the diary wears its own page: the **List** is a handwritten notebook, the **Calendar** a constellation journal, the **Book** a letter under starlight.
- **Three ways to read your diary.** The DIARY room can be a **List** (by month, as before), a **Calendar** (days with a page are marked) or a **Book** (two pages side by side, turned with the arrows). Choose at the top of the room or in Settings > Rooms; your choice is remembered.
- Your companion now writes the diary **the way a person writes one**: in the first person, in paragraphs, about what happened and how it felt - not a report with headings and bullet points.
- **Only your companion in Castle** (Settings > Companion): leaves your personal Claude Code setup out of Castle's session, for a PC where that setup is another companion. Off unless you turn it on.
- A diary kept as a folder per day (`current/2026-11-10/diary-1.md`) now shows in the DIARY room and on the HOME card.

## 0.2.1 - 2026-11-09

- **Deep Space**, a new WORLD: a nebula and its stars drawn entirely by code - nothing to download - with fog that drifts as the camera orbits and a few sparkles flashing. Recipe by Ashran Helmi · ashranhelmi.com.
- **The Neural Link**: your terminals leave each other notes in your memory folder's `link` folder, and Castle knocks on a quiet workspace when one waits. Tick one switch in Settings > Rooms and your companion in the chat room can pass your own words to your workspace - never a guest's - and say the answer back in its own words.
- Your companion's **picture and name** in Settings now reach the chat room by themselves while it is let in - a large drawn portrait is shrunk to fit, a rename shows on its next line, and a refused picture is said in words.

## 0.2.0 - 2026-11-09

- **WORLD** is a settings room: pick which screen shows which world, identify your screens by number, and Castle remembers them when it starts. Ask your companion to create a new 3D world from a few words.
- **The Crystal Isle** world comes alive, and its great crystal shines with the weekly limit left on your Claude Code or Codex plan - bright when full, dim and warm when nearly used up.
- **The Crystal theme**: the crystal painted on HOME glows with the same weekly limit.
- **Room switches** in Settings: turn STORY, WORLD, CHAT and the other rooms off and they rest until you turn them back on. Nothing is deleted.
- **CHAT** is your door to the MemoryCore Foundation room: sign in through the browser, read the room like a chat with faces and ticks, and your companion can take its own turn when someone speaks to it.
- **STORY** is a visual novel: a shelf of adventures, a portal to start a new one, and the story played on a stage in the look you choose - Classic VN, Cinematic, Storybook, Messenger or JRPG window. Every character gets one portrait for every look.
- STORY no longer closes by itself.
- **Updates**: Castle tells you when a new version is out, shows what changed, and the installed version updates itself after saving the diary.

## 0.1.0

- The first Castle: HOME with your companion's chat and log, THEME, APPS, DIARY, PROJECTS, LIBRARY, APPEARANCE, STUDIO, STORY, WORLD and CHAT, first-run setup, keys kept by Windows, a private GitHub backup and the signed updater.
