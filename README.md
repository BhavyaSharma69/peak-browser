# Peak

![Peak's new tab page with a mountain landscape](docs/img/share.png)

A light web browser for old Macs, and now for Windows, written in Rust. [Website and download](https://bhavyasharma69.github.io/peak-browser/)

It uses the web engine your computer already has, WebKit on a Mac and WebView2 on Windows, so the app itself is under 1.5 MB.

## Run it

**Mac:** download Peak from [the website](https://bhavyasharma69.github.io/peak-browser/), open the zip, right-click `Peak.app`, choose **Open**, then **Open** again. macOS asks because the app isn't from the App Store.

**Windows 10 or 11 (beta):** download `Peak-Windows.zip`, extract it and open `Peak.exe`. Windows warns you because the app isn't signed: choose **More info**, then **Run anyway**.

**Build it yourself on Windows:** install Rust, then run `cargo build --release` in this folder. The app is `target\release\peak.exe`.

**Build it yourself on a Mac:** open Terminal, type `cd ` with a space after it, drag this folder in, press Return, then run:

    bash build.sh

The script tells you if Apple's command line tools or Rust are missing.

## What keeps it light

- Ads and trackers are blocked before they download.
- Tabs you haven't used for 5 minutes go to sleep and give their memory back. A ☾ marks them. Click to wake.
- At most 4 tabs stay awake. Change both numbers in the **Tabs** menu. When memory gets short, it's sooner and fewer.
- After a restart, only the tab you were on loads.

A tab stays awake while it plays sound, holds text you typed, or you choose **Tabs > Keep This Tab Awake**.

## Windows (beta)

The Windows version has the same tabs, stacks, themes, loading screens, YouTube player, queue, ad blocking, dark websites, notes, citations, reading list and history search. Use Ctrl where this page says ⌘.

Not there yet: video previews while swiping, the command bar, split view, peek, the mini player, the Google account ladder, focus mode, and Peak's own encrypted passwords and backup. WebView2 saves passwords instead, and you can turn that off in Settings.

It is tested by a script on a Windows machine at GitHub (`wintest/`), which also takes screenshots. No one has used it daily yet.

## New in 6.0

**Your day beside a new tab:** the time, day and date, the weather, and the next five things in your calendar.

- **Any number of calendars.** Each account gets its own colour, and something that is in two accounts is shown once with both colours. Click a colour in Settings to change it. Video calls get a **Join call** link.
- **To add one:** Settings > Calendars, and paste the calendar's *secret address in iCal format*. Google Calendar's own settings have it, under the name of your calendar. Peak can only read with it. There is no Google sign-in in Peak itself, and no server in between.
- The address is as good as a password for reading that calendar. It stays in `calendars.json` in Peak's folder, which only your user account can read, and it isn't in the backup file. Some colleges and companies turn it off.
- **Weather** comes from [Open-Meteo](https://open-meteo.com/), which needs no account. Type your town in Settings. It gets the name of your town, and your IP address like any website.
- Both are fetched only while a new tab is in front, at most every 10 minutes.

**Downloads** (⌥⌘L). How far each file is, how fast, and how long it still takes. Pause, go on, cancel, open, or show in the folder. An arrow in the toolbar shows that something is on its way. On a Mac, a download that was running when you quit goes on when you start Peak again, if the website allows that. On Windows, Peak asks before it closes.

**Time travel** (⌥⌘T). Drag to a time and see the tabs you had open then. Open one, or all of them. Peak writes down which tabs are open when that changes, keeps it for a month on your computer, and leaves out private tabs.

**Your mountain.** The mountain on a new tab is small now, and it grows on days when you study more than you scroll: 2 m for each minute that studying is ahead, up to 300 m a day. Bad days cost nothing. Everest is 8,849 m. YouTube counts as studying when it looks like a lecture. **Study > Your Mountain** shows two weeks and lets you choose what counts as what. Time is only counted while a page is in front and you're there, and never leaves your computer.

All four have a switch in **Settings > New tab**, except downloads.

## New in 5.9

**Peak guesses what you open next.** It counts what you open at what time of day, what you open after what, which link you always click on a page, and what you type.

- A new tab shows **Next up**: three guesses that change through the day. Point at one and click × to never see it again.
- One letter in the address bar can be enough: `y` may be YouTube at night and something else in the morning.
- **Settings > Guessing** tells how often it was right, and has the switch to turn it off and a button to forget everything. Clearing your browsing data forgets it too.
- It is simple counting, kept in `habits.json` on your computer. Nothing is sent anywhere. Banks, payment and sign-in pages and private tabs are never counted. It starts out knowing only your old history and needs about a week.

**Meant to feel faster:**

- **Ready before you click.** When the mouse rests on a link to a site you open often, a Mac connects to that site early, and Windows looks up its address. Nothing loads until you click. Settings can widen this to any link or turn it off. On Windows a full early connection was measured and saved nothing, because WebView2 keeps the connections of websites apart.
- **Starting on a Mac** no longer builds the ad block list again each time. It is kept from the last start.
- **Heavy extras are blocked too:** chat bubbles, newsletter pop-ups, scripts that record what you do, and notification nags. If you need a site's chat, turn blocking off for that site, or turn off **Settings > Block heavy extras**.
- **Tabs sleep sooner when memory gets short**, in steps, instead of waiting until it has run out.

## New in 5.8

**Swipes that know what you're looking at**, with two fingers on the trackpad. A label shows what will happen while you swipe, so you can stop.

- **Next one.** Open something from a list, then swipe forward for the next item. Works with results from Google, Bing, DuckDuckGo, Brave and Google Scholar, posts on Reddit and Hacker News, products on Amazon and Flipkart, papers on arXiv, questions on Stack Overflow, and issues on GitHub.
- **Back to the list.** Swipe back. With ⌘ held down (Ctrl on Windows), the tab closes too.
- **Next page.** On the list itself, or on any article, comic or manual split into pages, swipe forward for the next page.
- Maps, wide tables and rows of pictures keep their own sideways scrolling.
- **On Windows**, swipes now also go back and forward, and move through YouTube videos: back for the home page, forward for the next video, **Space** to play it instead of the other one, and **Ctrl** with a swipe back to close it.
- Turn it off in **Settings > Websites > Smart swipes**. These sites change now and then, and a list stops being recognised until Peak is updated.

## New in 5.7

- **A short tour** opens once: how sleeping tabs and stacks work, and every YouTube gesture, each with a small moving drawing. Skip it any time. To see it again, choose **Tools > Take the Tour** on a Mac, the menu button on Windows, or **Settings**. Windows has no swipes, so its tour shows clicks and keys instead.

## New in 5.6

- **Peak asks what to call you** the first time it starts, and greets you with that name on a new tab. You can skip it, or change it later in Settings. Before, it used the name of the Mac's account without asking.

## New in 5.5

- **A quarter smaller**, 1.4 MB instead of 1.8.
- **Help when memory runs low.** When macOS says it's short of memory, Peak puts idle tabs to sleep right away and WebKit drops what it kept in memory.
- **Less work.** Parts of the window that didn't change aren't drawn again, the page scripts are shorter and only handed out when they change, and your open tabs are written to disk only when they change.

## New in 5.4

- **Player button** in the toolbar, next to the memory number, on YouTube pages. On a video it switches between the player alone and full YouTube, and goes on at the same moment. On other YouTube pages it chooses how videos open. Also ⇧⌘Y.
- The YouTube icon inside the player now switches the same tab, and no longer opens the video a second time.

## New in 5.3

- **Loading screens.** When you go to a new website, a small moving drawing in your theme's colours covers the page until it's ready, so nothing flashes white. There are 17 drawings for about 60 well-known sites, and a mountain for every other site.
- Click it or press Esc to see the page sooner. It goes away by itself if a page takes too long.
- Links within the same website, going back, and reloading don't use it, because the old page stays until the new one is there.
- Turn it off in **Settings > Websites**. In the Basic theme the drawings stand still.

## New in 5.2

Moving around a YouTube stack, with two fingers on the trackpad:

- **Click the YouTube tab** to go to the video that is playing. Click again while you're on it to go to the home page.
- **Swipe back** (fingers to the right) on a video to go to the home page. The video keeps playing.
- **Swipe forward** (fingers to the left) to see the next video in the stack as a picture. It isn't loaded, and the one that is playing goes on. After the last one it starts again with the first. From the home page this returns to the playing video.
- **Space** plays the video in the picture and pauses the other.
- **⌘ and swipe back** closes the tab you're on and goes to the home page.

The same works for your **Google accounts** in Gmail, Drive, Calendar and others: keep swiping forward to go round all of them, and swipe back for the first. In an open mail, swiping back goes to the list first.

The home page and other normal pages still use swipes for their own back and forward first. Swipes are not changed in split view.

## New in 5.1

- **Clicking the YouTube timeline** was rewritten. If YouTube still ignores a click, Peak saves a note called `video-click.txt` in its data folder. It says what happened, not which video it was.
- **The × on your main YouTube tab** closes one stacked video at a time: watched ones first, then the one opened first. The main tab closes last.
- **⌘-click the ×** on any tab with a stack to close the whole stack.

## New in 5.0

- **Nine themes:** Basic, Standard, Antique, Brainfuck, Chill, Cool, Blueprint, Cockpit and Blackboard. Each has its own colours, font, corners, loading bar, new tab page and error page. Choose one in Settings, in **View > Theme**, or type "theme" in the command bar.
- **Animations** in every theme except Basic. They stop by themselves, and are off while the battery saver is on or if macOS is set to reduce motion. There is a switch in Settings. Nothing makes a sound.
- **A night theme** that takes over from 7 pm to 6 am, if you want one.
- **Your own jokes** in the Cool theme: **Settings > Theme > Edit…**
- **Brainfuck in the address bar.** Type a program and see what it prints, in any theme.
- **Climb**, a small jumping game that works offline. It's in the **Tools** menu and on pages that didn't open.

## New in 4.0

- **Command bar** (⌘K). Jump to a tab, bookmark, old page or any command by typing a bit of its name.
- **Peek.** ⇧-click a link to see it on a card over the page. Esc closes it.
- **Split view** (⌥⌘\). Two tabs side by side. Drag the line between them.
- **Mini player** (⇧⌘P). The light YouTube player floats over your other apps.
- **Focus mode** (⇧⌘F) hides the toolbar. Point at the top edge to get it back.
- **Sponsor skipping** in YouTube videos.
- **Battery saver.** At 20% charge, tabs sleep after 1 minute and only 2 stay awake.
- **Highlights and notes** (⇧⌘H). They come back when you open the page again. Export them from **Study > Show Notes**.
- **Offline reading list** (⇧⌘S) keeps the text of an article.
- **Citations** in BibTeX (⇧⌘B) or APA (⇧⌘A), copied for the page you're on. Check them before you hand anything in.
- **Search inside pages you've read**, on the History page or in the command bar. Private tabs, mail and banks are left out.
- **Sums in the address bar.** Type `2*pi*sqrt(0.5/9.8)` and see the answer. Knows constants such as `hbar`, `c` and `me`.
- **Saved passwords.** Encrypted on this Mac, with the key in your Keychain. Nothing is synced. Peak asks before saving and only fills one in when you click the key in the address bar.
- **Backup file.** Pick a place and a password once, and Peak updates the file daily. It keeps the last 7 days and about 8 weeks. **Tools > Restore From Backup…** goes back to any of them. Website sign-ins and the text of read pages aren't in it. If you forget the password, nobody can open it.

The first time Peak uses your Keychain after an update, macOS may ask for your Mac password. Choose **Always Allow**.

## New in 3.1

- **Open Link in New Tab** in the right-click menu, and ⌘-click, open behind. You stay where you are.
- **Play queue.** A YouTube video opened in a new tab isn't loaded at all. It waits in the stack, marked "Up next", and starts when the one before ends. The finished video goes to sleep. **Video > Play Next in Queue** (⌥⌘N) skips ahead. Click a waiting video to open it right away.
- **One sound at a time.** While a tab is playing, others can't start by themselves. Press play on another one yourself and both play. Turn it off in Settings or the **Video** menu.
- **Google accounts as a ladder.** Open Gmail and your other signed-in accounts wait under its tab, asleep. Also works for Drive, Calendar, Docs, Keep, Photos and Contacts once Gmail has been open. The list of addresses stays on this Mac.
- **Click the YouTube timeline** to jump, not only drag.

## New in 3.0

- **A new look**, drawn by Peak itself: slim tabs beside the window buttons, site icons, one toolbar, and light and dark colours. Private tabs turn the toolbar purple.
- **A new tab page** with a mountain landscape that changes with the time of day, and the sites you use most.
- **Stacked tabs.** YouTube videos and links to other websites open under the tab you were on. Point at a tab with a number on it and its stack comes down like stairs. Turn this off in Settings.
- **Settings page** (⌘,) for everything that used to be only in menus.
- Drag tabs to reorder them, right-click one for options, middle-click to close.
- Click the shield for site options, and the memory number to put other tabs to sleep.

## New in 2.0

- **Dark websites.** On from the start. Click the moon to switch it off or on everywhere. Peak uses a site's own dark theme when it can, and recolours the page when it can't. **Site > Keep This Site Light** makes an exception.
- **YouTube ads removed** from videos. Turn off with **Site > Allow Ads on This Site** while on YouTube.
- **Bigger block list**, a list of ad and tracker sites that Peak refuses to load. It updates itself weekly. Choose the size in **Tools > Ad Block List**.
- **Cookie pop-ups** from the common providers get a "no" by themselves.
- **Search shortcuts** in the address bar: `yt`, `wiki`, `gh`, `arxiv`, `scholar`, `maps`, `reddit`, `amz`, `ddg`. Example: `yt griffiths lecture`.
- **Workspaces** save your open tabs under a name. They open asleep, so a big one costs almost nothing.
- **Zap** hides any part of a page for good (⇧⌘X, then click it).
- **Clean links**: tracking tags are removed from links you open.
- Pinned tabs, moving tabs, muting a tab, and importing bookmarks from Chrome, Brave, Edge, Vivaldi or Arc.

## Light YouTube (new in 2.1)

Opening a YouTube video loads only YouTube's small player, without comments, recommendations or the rest of the site. The video opens in the stack of your YouTube tab, and the heavy YouTube page sleeps. Close the video with ⌘W, or click the tab, to go back to it.

- **Video > Switch Between Player and Full YouTube** (⇧⌘Y) gives you the normal page with comments.
- **Video > Light YouTube Player** turns this off.
- A few videos only play on YouTube itself. Use ⇧⌘Y for those.

## Shortcuts

| Keys | Does |
|---|---|
| ⌘T, ⌘W, ⇧⌘T | New tab, close tab, reopen closed tab |
| ⇧⌘N | New private tab |
| ⌘L | Address bar |
| ⌘1 to ⌘9, ⌃Tab | Switch tabs |
| ⌘K | Command bar |
| ⌥⌘\, ⇧⌘F, ⇧⌘P | Split view, focus mode, mini player |
| ⇧⌘H, ⇧⌘S | Highlight, save article |
| ⇧⌘B, ⇧⌘A | Copy citation as BibTeX or APA |
| ⌘F, ⌘G | Find, find next |
| ⌘D, ⌘Y | Bookmark, history |
| ⇧⌘R | Reader mode |
| ⇧⌘D | Dark websites on or off |
| ⇧⌘X | Zap part of a page |
| ⇧⌘C | Copy a clean link to this page |
| ⇧⌘M, ⌥⌘P | Mute tab, pin tab |
| ⌥⌘← and ⌥⌘→ | Move tab |
| ⌥⌘W | Close other tabs |
| ⌥⌘N | Play the next video in the queue |
| ⇧⌘L | Lite mode: no images, fonts or autoplay |
| ⇧⌘J | JavaScript on or off for this site |
| ⌥⌘. and ⌥⌘, | Video faster, slower |
| ⌥⌘S | Put all other tabs to sleep |

If a site looks broken, click the shield to allow ads there, then check that the JS button says "JS".

## Know the limits

- **Security:** apps get the WebKit built into macOS. On macOS 12.7.6 that is the Safari 15.6 engine from 2022, and it no longer gets fixes, even if your Safari app is newer. Don't use Peak for banking, email or important accounts. Some new websites may not work.
- YouTube changes often, so its ads may come back until the script is updated. Blocking them is against YouTube's terms.
- Peak downloads each site's icon from the address that site gives. Once a week it also downloads its block list from pgl.yoyo.org, and from easylist.to with the Big list. Nothing about you is sent, but those sites see your IP address, as any site does.
- No Chrome extensions.
- To skip sponsors, Peak asks sponsor.ajay.app for a group of videos that includes yours, not for yours by name. Turn it off in Settings.
- Google may refuse sign-in inside a homemade browser.
- The memory number counts Peak and its awake pages. That number, and allowing ads on one site, use WebKit features that Apple doesn't document.
- On Windows, closing Peak stops downloads that are still running.

## Code

- `docs`: the website as it is served. Its parts are in `website/`, and `python3 website/build.py` puts them together. `PEAK_SITE=docs cargo test site` draws the new tab pages in it again from the app's own code.
- `src/core.rs`: addresses, storage, block rules, sleep rules, built-in pages. Test with `cargo test`.
- `src/look.rs`: the design of the tab bar, toolbar and stacks. Run `PEAK_PREVIEW=/tmp cargo test` to save pictures of it.
- `src/theme.rs`: the themes and how things move. `src/start.rs`: the new tab pages.
- `src/splash.rs`: the loading screens.
- `src/desk.rs`: the day beside a new tab, the mountain, earlier tabs, downloads. `src/ics.rs`: reads calendars.
- `src/habits.rs`: guesses what you open next.
- `src/study.rs`: sums, citations, notes, page search.
- `src/vault.rs`: encryption of passwords and backups.
- `src/mac.rs` and `src/mac/extras.rs`: window, tabs, menus and WebKit.
- `src/win.rs` and `src/win/`: the same for Windows, with WebView2.
- `assets/`: block list, page scripts, icon.

Your data is in `~/Library/Application Support/Peak`, or `%LOCALAPPDATA%\Peak` on Windows. Delete that folder to start fresh.

## Licence

Peak is under the [MIT licence](LICENSE). Parts by others keep their own, listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The website's Archivo font is under the [Open Font License](docs/img/archivo-OFL.txt).
