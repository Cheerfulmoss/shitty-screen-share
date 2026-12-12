# Rulings log

Append-only. Each entry: when, the owner's words quoted exactly, then the lead's reading,
marked as a reading. Corrections and audit outcomes go here too. Order is always: log
first, then change the documents.

Owner: Alex (GitHub `Cheerfulmoss`). Lead: Claude. Times are Brisbane time (UTC+10).

---

## R1. A remote-control tool, language
When: earlier in the same conversation; date not recorded.

> That's all for now, remote control would still be cool. I wouldn't mind if you made it
> in rust or kotlin or something

Reading (lead): build a tool to see and control the computer from the phone. Rust chosen
by the lead from the two offered. It is a separate program from lan-share.

## R2. Desktop, client, reach
When: earlier in the same conversation; date not recorded.

> KDE immutable, one decide technically on bazzite. Browser is easiest for comparability,
> progress web apps and all. Inside the same network only, with all the security issues
> cropping up I don't need to make my oen

Reading (lead): the computer runs KDE Plasma on Bazzite (immutable). The phone side is a
web page in the browser, installable as a web app; no native phone app. Reachable only
from the home network. The owner does not want a hand-made security scheme where an
existing one will do.

## R3. The base rules apply and may be changed for this project
When: before 2026-12-12 11:29; exact time not recorded.

> Speak up on anything if you have suggestions, issues, questions, etc. Feel free to
> modify this base rule set for this project

Reading (lead): "Coding and testing practices: a base for any project" is this project's
rules. The lead may adapt it for this project. Four additions were laid in the base
document as suggestions; they are not ruled until the owner accepts them there
(see RULES.md, Open questions).

## R4. Libraries, repository, limits, laws
When: 2026-12-12 11:29.

> 1) Yes, but check them before use, also if they're used thinly then they may not be
> required. 2) https://github.com/Cheerfulmoss/shitty-screen-share/settings/installations,
> 3) You can modify the limits as you see fit, but be reasonable. 4) Sounds good

The four questions these answer, as the lead asked them:

1. "Are Rust libraries acceptable here?"
2. "Do you have a repository for this, or should I deliver source bundles?"
3. "Do you want the size limits kept as written (200 characters, 300 lines, about 30
   lines per function)?"
4. "Are these the laws?" followed by:
   - It never answers anything outside the home network.
   - No screen is shown and no input accepted until approved on the computer.
   - A session is always visible on the computer and can be stopped there at once.
   - It never reads, writes or sends files.
   - Nothing of the screen is stored.

Reading (lead):

1. Outside libraries are allowed. Each is checked before it is used. One that would be
   used only thinly is written here instead.
2. The work lives in `github.com/Cheerfulmoss/shitty-screen-share`.
3. The lead sets the size limits, within reason.
4. The five laws stand as written.

Not ruled by R4 (the owner did not answer these; nothing is built on them yet): whether
the lead may start an auditor agent for each step; whether the record of connections is
always on; where sealed copies live; which base rules are "not used yet".

## C1. State of the repository link
When: 2026-12-12, after R4.

The lead could read the repository (public, empty) but could not attach it with push
rights: the tool answered "link your GitHub account to let Claude access repositories".
Nothing has been pushed. The documents exist as local commits only.

## C2. Repository attached
When: 2026-12-12 11:33.

> Go ahead, added I think

Reading (lead): the owner linked GitHub and said to push. The repository attached with
push rights. It was empty, with no `main`. The documents are pushed to the branch
`docs/rules-and-first-design` and nothing is put on `main` until the owner says.
This entry corrects C1's "Nothing has been pushed".

## R5. Automatic builds and build instructions
When: 2026-12-12 11:34.

> Add in auto compile build instructions and such to the repo :)

Reading (lead): the repository builds itself on GitHub on every push, and carries written
instructions for building it by hand. This rules the first half of Q4 (built by GitHub's
build service: yes). The second half (the owner runs a scripted check on the desktop and
pastes the output back) is still open.

## R6. Pushing
When: 2026-12-12 11:35.

> Also! Don't spam github too much, limit pushes, don't forget to commit locally. Don't
> procrastinate pushing for too long though

Reading (lead): commit locally as the work goes; push in batches, once per finished piece
of work (a step ready for the owner to look at, or the end of a working session), never
once per commit. Work is not left unpushed across the end of a reply. Each push starts
an automatic build, which is one more reason to keep them few.

Note (lead): three pushes had already gone out in the minutes before this ruling.

## R7. First slice, auditor, own files, the record, desktop checks, lighter proof
When: 2026-12-12 11:38.

> 1) Sounds good, 2) Yes, 3) Yes, 4) Yes, 5) I can run them periodically.
>
> Also the rules doc has very tedious testing that can take hours per cycle, no need to
> be THAT rigorous, with the breaks and stuff, but you still need to prove that a test is
> meaningful and helpful

The five questions these answer, as the lead asked them:

1. "Is the first slice right? The phone asks, you type `allow` in the terminal, KDE shows
   its own share dialog, and the phone then sees the screen and can move and click the
   pointer. Keyboard, scrolling, remembered devices and everything else are left out."
2. "May I start one auditor agent per step without asking each time?"
3. "The law says 'never reads, writes or sends files', but the program has to keep its
   own HTTPS certificate, key and log. Is 'no files but those three' the right reading?"
4. "Should the record of who connected and what was approved be always on?"
5. "Will you run a short scripted check on your desktop for each step that touches KDE
   and paste the output back?"

Reading (lead):

1. Design 01 is ruled, with its leans. Design 00 is the groundwork it stands on and is
   built with it.
2. Q1 ruled: one auditor agent per step, without asking each time.
3. Q3 ruled: L4 means no files but the program's own certificate, key and log.
4. Q2 ruled: the record of connections is always on. Debug logging stays off by default.
5. Q4 ruled: the owner runs desktop checks from time to time, not after every step. So
   desktop steps may wait unconfirmed, and are reported as "not run on a desktop" until
   the owner's output is in.
6. Proof is lighter than Part 2 of the rules says. What stays: every test must be shown
   to go red when the thing it guards is broken. What goes: anything that makes a cycle
   take hours. The lead's wording of the lighter procedure is in RULES.md Part 1,
   "Proving tests, the lighter way", and is the lead's, not the owner's.

## R8. Theming
When: 2026-12-12 11:56.

> Any theming should be "holographic" and unique, don't be boring or cookie cutter.

Reading (lead): anything the tool shows that has a look (first of all the phone's page)
is themed as a hologram: iridescent foil, shifting colour, and details of its own rather
than a stock dark page. It still has to stay readable, and still loads nothing from
outside.

## A1. Audit of the first slice: no merge yet
When: 2026-12-12, after the first push of the code.

The auditor (an agent that did not write the code) attacked the running program from
outside, read the tests against the design, and added 12 breaks. Outcome:

- Nothing got a frame, or had an input applied, without `allow`. Nothing crashed the
  program. 57 request-smuggling cases, 23 handshake cases and every malformed frame
  were refused.
- All 12 of the auditor's breaks survived: 12 places where a test did not mean what it
  claimed, five of them in the wall tests.
- Row C4 was broken in the running program: a picture could follow the ending status
  when the phone was slow.
- One device on the network could keep every phone out by holding all eight
  connections, and could grow the record by about 1.4 MB a second.
- A live session outlived the console (end of typed input), against law L3.
- Ctrl+C ends the session only by killing the program: no ENDED line is written.

The lead's fixes follow in the code and in design 01, "Changes after the audit". The
Ctrl+C finding needs the owner's ruling and is open question D1.8.

## R9. A reviewer reads the code
When: 2026-12-12 12:40.

> One of the reviewers should definitely be reading the code, for correctness, structure,
> and cleanliness

Reading (lead): every step is reviewed by at least one agent whose whole job is reading
the code itself and judging whether it is correct, well structured and clean. This is
beside the auditor who attacks from outside and checks the tests, not instead of it.

## A2. Code review of the first slice
When: 2026-12-12, after the audit fixes.

A second agent, which wrote none of the code, read every shipped source file for
correctness, structure and cleanliness (R9). It changed nothing. Outcome: twelve bugs,
thirteen structure points, a list of numbers kept outside the tuning place, and four
ways ordinary Rust could fool the wall tests' reading of the source. The worst for a
real phone: a release could be dropped by the input limit, leaving the button held; the
page leaked a picture whenever one overtook another; touches were mapped against the
picture's border; the page gave up after one try at the channel.

Fixed in this step: see design 01, "Changes after the code review". Carried forward to
the next step, with reasons: the same section.

## O1. First run on the owner's phone
When: 2026-12-12 14:02.

> I can connect on my laptop though, I think this is the really specific header stuff
> again for https, unsure

With a screenshot of Safari on the iPhone at 192.168.100.136: "Safari can't open the
page. The error was: 'cannot parse response'."

Reading (lead): the program runs on the owner's computer and serves the laptop. On the
iPhone the most likely cause is that the address was opened without `https://`: Safari
then speaks plain HTTP to a port that only speaks HTTPS, gets an HTTPS error back, and
cannot read it, while laptop browsers switch to HTTPS by themselves. Not confirmed: the
lead has no iPhone. Change made: a plain-HTTP request is now answered with a redirect
to the same address over HTTPS (design 01, row E9).

## O2. The phone works
When: 2026-12-12 14:11 and 14:12.

> Yup! Seems to work, safari is a but temperamental

> Temperamental cause I needed to reload it a couple times to presumably not load an
> incorrectly cached website. After connecting everything seems to work

Reading (lead): the cause in O1 is confirmed: with `https://` the iPhone connects. The
whole practice path works on the owner's iPhone: certificate warning, page, approval,
test card, touch. This answers open question D1.6: Safari on the iPhone does open the
channel to a self-made certificate. Safari held on to the earlier failed load for a
couple of reloads. Change made: the redirect from plain HTTP is now a temporary one that
says not to be stored, so the phone cannot hold on to it either.

## R10. Ctrl+C, main, the KDE part
When: 2026-12-12 14:12.

> 1) It should try, but if it takes too long for a client or something to respond it
> just cuts it off, 2) Sure, 3) Yup.

The three questions these answer, as the lead asked them: "Ctrl+C: should it end a
session cleanly? That needs one more small library, which I'd check first." "`main`:
should this branch go onto it?" "KDE part: shall I start it next?"

Reading (lead):

1. D1.8 ruled. Ctrl+C ends the session the clean way (the phone is told, the record
   gets its line), but never waits long: whatever has not finished in a short, fixed
   time is cut off, and a second Ctrl+C ends the program at once. The library for it is
   allowed once checked.
2. The work goes onto `main`.
3. The KDE part is next. Its design comes first.

## A3. Audit and code review of the clean-exit step
When: 2026-12-12, afternoon.

Two agents that wrote none of the code looked at the step that added the redirect from
plain HTTP, Ctrl+C, and the command line read in the core: one read the code (R9), one
attacked the running program and added 8 breaks (R7). Both said: no merge yet.

- Both found the same two broken promises. The 5 seconds for a request's start had
  become 10, because two waits ran one after the other (row E8). And any second signal
  cut the program off, so a closing terminal, which often signals twice, ended a
  session without the phone being told (row C7).
- The reviewer also found that a console that had gone away stopped the program half
  way through quitting, and that `--port` could be given twice.
- All 8 of the auditor's breaks survived: the step's tests covered one signal out of
  three and neither of the time rules.
- Nothing was served or applied without approval; 65,000 plain requests in 8 seconds
  left the record at 61 lines; nothing outlived the 3 seconds.

All of it is fixed, with tests that run the real program for each signal, a doubled
signal, the cut-off, a second Ctrl+C and a vanished console. The fixes themselves have
been through the tests and the proof, but not a third reviewer.

One thing is noted and not explained: in one proof run, made while another build was
using the machine, the break for the vanished-console test survived once. In four
runs since it was red every time.

## R11. The KDE design
When: 2026-12-12 15:19.

> 1) Sure, 2) Yes, 3) Yes, 4) Yes

The four questions these answer, as the lead asked them: "Is the probe-first order all
right?" "Should KDE's own 'share your screen?' dialog appear for every session, on top
of typing `allow`?" "Should the pointer be drawn into the picture, so the phone sees
where it is?" "Can the keyboard wait for its own step after this one?"

Reading (lead): design 02 is ruled with its leans. D2.1: the probe is built and run
first. D2.4 and D2.5: KDE's dialog every session, and `allow` in the terminal as well.
D2.2: the pointer is drawn into the picture. D2.3: the keyboard is a later step.

## A4. Audit and code review of the KDE probe step
When: 2026-12-12, late afternoon.

This step cannot be run here at all, so its two reviewers mattered more than usual.

- The code reviewer read the probe against the source of the libraries it calls, and
  against the source of KDE's portal and window manager, which it fetched. The calls
  were right. Three of the probe's eight lines could have misled: P1 would have said
  PASS with no portal there at all (the reviewer ran that); P7 could have said FAIL
  when closing worked; P8 could have waited for ever. A failed P3 would have said
  nothing about why. It also found that KDE offers no choice of screen in such a
  session and shares several monitors as one picture (design 02, D2.6).
- The auditor swept `Frame::from_rows` with 3.4 million inputs and found no fault in
  it, but 14 of its 26 breaks survived: five promises of that function no test held,
  and nine ways past the wall tests from the new parts, among them dialling out
  through the message bus library, running another program, and pulling code in from
  outside a part's own source.

All of it is fixed: the probe's lines, the frames kept newest-first, sessions closed
on every failure path, a withdrawn question that stops waiting by itself, and the
walls (rows W4, W8, W11, W12). The auditor's breaks are in `breaks.txt`, aimed at the
tests written to catch them. The fixes have not been read by a third reviewer, and
nothing of the KDE part has run on a desktop.

## O3. The probe on the owner's computer: 8 of 8
When: 2026-12-12 16:19.

The owner ran `sss-probe` on the computer (Wayland, KDE, one monitor) and pasted its
output. All eight lines passed:

- P1: remote control v2, screen sharing v6; pointer, pointer drawn in, whole screens.
- P3: the screen is 2259 x 1412 points; its frames are 3840 x 2400 pixels, BGRx.
- P4: 60 frames in 1.0 s, none refused, none of another size.
- P5: one whole frame as a JPEG is 641,056 bytes.
- P6: the pointer went where it was sent.
- P7: after closing, the stream went to "Paused" and no frame came.
- P8: withdrawing took the dialog away; KDE answered "Portal request was cancelled".

> If by "trace" it means teleport to the corners of the square, yes it did

Reading (lead): KDE does what design 02 assumed. Settled by the probe: the pointer's
positions are counted in points (2259 x 1412), not in the frames' pixels (3840 x 2400),
as the code already does. A closed session shows as the stream pausing, as assumed.
KDE answers a withdrawn question, so the program's own way out of waiting is a second
safeguard, not the only one. D2.6 (several monitors) does not arise: one monitor.

New from the numbers: KDE sends 60 frames a second of 36 MB each. Copying each whole
would be over 2 GB a second, to send 15 a second at a quarter of the size. So in step
2b a frame is shrunk as it is taken, straight from KDE's buffer.

"Trace" was the lead's wrong word: the moves are jumps to each corner, which is what
was sent.

## A5. Audit and code review of the real desktop in the program (step 2b)
When: 2026-12-12, evening.

The part that talks to KDE still cannot be run here. Both reviewers worked on the
commit before these fixes.

- The code reviewer read `kde.rs`, the portal and frames code and the app's loop
  against the sources of the libraries and of KDE's portal. It found no deadlock and
  no fault in the order of things, and five faults that mattered: a phone gone
  without a word was never noticed on a still screen, so a held button stayed down;
  no call to KDE had a time limit; ending the share from KDE's tray wrongly told the
  owner to quit; frame failures never reached the owner; and nothing local stopped
  the frames when the session was closed.
- The auditor drove the desk and the app through every ending and found the held
  button and the withdrawn question right in all of them, and swept the frame
  shrinking with 200,000 inputs without a fault. But 10 of its 22 breaks survived,
  and it showed that a phone flooding input delayed `stop` by 11 seconds and grew
  the program to 566 MB. The survivors: the held-button test covered one ending of
  eight; the no-KDE refusal was tested for one command line; two ways to switch
  `test-peers` on from the build script; and a dependency with a name like our own
  that pointed outside the project.

Fixed: design 02 rows K10, K11, K12 and the changes listed there; walls W5, W8 and
W12. The auditor's flood was not rerun as it ran it; a test with a slow desktop and
2,000 presses stands in for it. Left as known limits: design 02, "Known and left".
The fixes have not been read by a third reviewer, and nothing of the KDE part has
run on a desktop.

## O4. The owner tried the real screen share (step 2b)
When: 2026-12-12, 20:16.

The owner, in their words: "Everyhing works! It's a tiny bit laggy but it's not
problematically slow. The issue that I notice immedaitely is the tiny phone screen vs
the big laptop screen, I really need to be able to zoom in on the phone. Additionally
there is no way to scroll, I find myself instinctually 2 finger dragging to scroll the
screen"

So: the KDE part has now run on the owner's desktop and works. Asked for next: zooming
the picture on the phone, and scrolling the computer with a two-finger drag. The
owner did not say which of the things listed to watch for (tray stop, phone locked,
sluggish computer) were tried.

## R12. Zoom and scroll
When: 2026-12-12, after 20:16.

Asked for in O4. The lead then asked three questions, each with choices; the owner
picked, in the choices' own words:

- "Once zoomed in, how should you move the zoomed view around?": "Pinch-drag plus
  edges": moving two fingers while pinching slides the view, and the view also slides
  by itself when a finger or drag nears the edge.
- "Which way should a two-finger drag scroll the computer?": "Like a phone": the page
  follows your fingers.
- "A second finger can only be told from a tap if the click waits a moment (about a
  twentieth of a second, or until the finger moves or lifts). Is that small delay on
  every press acceptable?": "Yes, delay it".

Reading (lead): design 03 is to be written on these and built without a further
ruling, as the owner asked for both features outright. Zoom happens on the phone only
and changes nothing the computer does. Scroll is a new, fourth kind of input, and
rows E6 and K9 ("one of three kinds") change to say so.

## A6. Audit and code review of zoom and scroll (design 03)
When: 2026-12-12, night.

Neither reviewer could try an iPhone or KDE's scrolling. Both worked on the first
commit of the step.

- The code reviewer read the fingers' script against 800,000 random events (no
  button left held, nothing thrown) and read KDE's portal source. It found: up-and-
  down scroll would run backwards on KDE 6.5 to 6.8, whose portal turns it round; a
  tap near an edge while zoomed became a drag; two fingers landing in one frame left
  the pointer where it was, so the scroll landed elsewhere; a scroll along the line of
  the fingers was taken for a pinch; each scroll message was rounded by itself, so
  slow scrolls were lost; a finger whose lifting went untold left the page deaf.
- The auditor drove the raw channel, the fingers' script (7.7 million events) and the
  real page in a headless browser. No law was broken. It measured the lost slow
  scrolls (500 messages that should move the card 243 pixels moved it 0), found a
  second finger on the way-back mark let the first one click, and that nothing
  checked the served script held the fingers' file at all. 2 of the step's own
  breaks and 11 of its 20 survived.

Fixed: all of the above; design 03 "After the reviews". The lead had found and fixed
the lost slow scrolls before either report came. Left, and said in the design: two
fingers landing more than 50 ms apart click first; the page's glue has no test of its
own. The fixes have not been read by a third reviewer.

## O5. The owner tried zoom and scroll (design 03)
When: 2026-12-12, 21:36.

The owner, in their words: "30% is slow, moving the screen (when zoomed) vs horizontal
scrolling is annoying, but probably unavoidable. The web page should maybe be padded in
the edges so when you zoom the corners of the screen can be moved "more into view".
Increase the resolution on zoom would be good :)."

Reading (lead): zoom and scroll work on the iPhone and on KDE, and nothing was said
against the direction of the scroll, so the guess that KDE turns it round stands for
the owner's version. Asked for: a stronger scroll; room past the picture's edges when
zoomed, so its corners can be brought further into view; a sharper picture when
zoomed. The owner calls the clash between sliding the zoomed view and scrolling
sideways annoying but probably unavoidable; nothing is changed for it now.

## O6. The owner asks for an "open" mode
When: 2026-12-12, 21:42. Not yet ruled into a design; nothing is built on it.

The owner, in their words: "Also also! I'd like to maybe have an "open" mode (which is
obviously less secure, so you can only turn it on at startup not halfway through or
anything) which has a passphrase (a sequence of english words) to connect. It only
talks over https and if any client sends the wrong phrase (or no phrase) they are
refused immediately, no matter what stage they made it into the program (in an effort
to prevent "lower down" vulnerabilities affected us higher up, if that makes sense)"

Reading (lead): this changes law L1, which today has the program answer nothing from
outside the home network. A law changes only by the owner's ruling on a written
design, so this gets a design of its own (05) with questions for the owner before
anything is built. It waits behind design 04.

## R13. Open mode: what it is
When: 2026-12-12, 21:58 and after.

To the four questions of the proposed design 05, the owner, in their words:

> 1) same network still, just when I’m not at it
> 2) not for open mode, that’s the job of the passphrase. Set on startup.
> 3) re above
> 4) probably not cause it’s the same network

Then, to two questions with choices: where the passphrase comes from: "Program makes
it": six random English words, new at every start, shown once in the terminal; how
the phone gives it: "In the address": without the right words the computer says
nothing at all.

Reading (lead): law L1 does not change: open mode answers the home network only.
What changes, in open mode only, is law L2: nobody approves a session at the
computer; the passphrase does. Open mode is chosen when the program starts and at no
other time. Law L3 stands: a session shows on the computer and can be stopped there.
Design 05 is to be rewritten on this; it waits behind design 04.

## A7. Audit and code review of the sharp picture when zoomed (design 04)
When: 2026-12-12, late.

The receiving of frames from KDE still cannot be run here; it was read and
type-checked. Both reviewers worked on the first commit of the step.

- The code reviewer found the maths, the shape of the messages and the locking sound
  (400,000 random parts cut without a fault; 3 million views that the computer would
  all accept), and measured the cost of keeping a whole frame at 22 to 43 percent of
  one core at 60 frames a second, against about 21 before. It found one fault in the
  page: a part that finished loading after a newer whole picture stayed laid over it.
  It also found that nothing tried or tested had ever shown a part sharper than the
  whole, the practice card being smaller than what is sent whole; that an asking for
  a part could be dropped by the limit on moves; and that the keeping of the newest
  frame was logic in a shell that cannot run here.
- The auditor could not break the running program from outside: every wrong message
  ended the session, every picture carried the edges asked for and the right pixels,
  a flood left `stop` answered in a fiftieth of a second, and nothing reached a file.
  But 3 of the step's own breaks survived, 1 did not compile, and 8 of its 26
  survived: the page had no test at all, the served script was never compared with
  its files, and several numbers of the asking were not pinned.

Fixed: the page fault; asking for a part is not rationed (row V2 changed); the
keeping of frames is in the core with a test; the practice card is drawn with more
pixels than are sent whole, and the whole-session test now sees a part come out
sharper; the page has tests of its own against a stand-in browser; the survivors are
each caught by a test. Not done: the reviewer's advice to carry "show this part" as
its own action and not through the hands. The fixes have not been read by a third
reviewer, and nothing of this step has run on KDE or an iPhone.

## A8. Audit and code review of open mode (design 05)
When: 2026-12-12, around midnight.

KDE's part of open mode (one share kept for the whole run) cannot be run here.

- The auditor tried to get in without the six words and could not. Some forty ways
  of asking without the exact passphrase each got no HTTP at all; with the passphrase
  the program was as strict as ever. Timing over 36,000 askings told a wrong
  passphrase that shares 0, 1, 10, 20 or all but one of its first letters apart from
  nothing. 200 starts gave 200 different passphrases, spread over the whole list. The
  passphrase was in no file, not in the record, not in the program's arguments. A
  peer outside the home network is turned away before any of this (law L1). What it
  found: the function that draws the random numbers had no test (two breaks
  survived: a constant passphrase, and one drawn from 256 words); no wall said where
  the passphrase may be given out; and a request too long, too slow or broken off
  was still answered "400" without the passphrase.
- The code reviewer found the same "400", and besides: on a kept share a held
  button could stay down if the frames stopped mid-press; after a session ended
  there was no way back in from the phone without the six words, which are on the
  computer's console; an address with a stroke at its end loaded the page but could
  not connect; the console's words spoke of a question to answer and of allow and
  deny.

Fixed: all of these. The "400" was found and fixed by the lead while the reviewers
were at work. New: wall W13; a "Connect again" on the page; a test of the random
numbers. Left as it is: no lock-out after wrong passphrases (it would only let
someone lock the owner out; guessing is hopeless at one in 2 to the 66th); sessions
by a passphrase-holder are not rationed in the record. Unknown until the owner tries
it: whether KDE hands over the frames a second time within one share (row O7). The
fixes have not been read by a third reviewer.

## O7. The owner tried open mode, sharp zoom and the rest
When: 2026-12-13, 00:19.

The owner, in their words: "Connect again works! Address bar does lose the words. They
movement is all good, zooming out doesn't seem to work very well, once zoomed in, it's
good to be able to move the screen around, so maybe make that more freely. Reaching
stuff on the edges is hard due to my screen protecting and just generally being at the
edge of my screen. Making it more smooth would be a good next step, I do not believe
it's 60 fps, or even 30 tbh. Oh a QR code would be good too :)"

Reading (lead): open mode works on the owner's desktop and phone, and a second
session within one run works, so KDE does hand the frames over again (design 05's
one unknown). Nothing was said about sharpness. Asked for: zooming out that works;
moving the picture more freely; the picture's edges brought away from the phone's;
a smoother picture (it is 15 a second by design, so the owner's eye is right); a QR
code of the address.

## R14. A mode for zooming and moving
When: 2026-12-13, after 00:19.

Asked which gesture should move the picture, the owner, in their words: "mmm maybe
adding a button to the UI to go into a zoom and move mode?" Asked what goes wrong
when zooming out: "It doesn't seem to want to zoom out". Asked how far the picture
may move past the phone's edges, the owner chose "Half the view": any edge of the
picture can be brought to the middle of the phone's screen.

Reading (lead): design 06. A button on the page switches between using the pointer
and a mode in which fingers only zoom and move the picture and nothing is sent to
the computer's pointer. Why zooming out "does not want to" is not known; the lead's
guess is that a pinch inwards has to start with the fingers far apart, at the
phone's edges, which the owner says are hard to use. So a pinch is made to count for
more, and the new mode takes away every other meaning two fingers could have.

## O8. Zooming out may not have been the program
When: 2026-12-13, 00:23.

The owner, in their words: "The zooming could have been a skill issue on my part"

Reading (lead): the trouble zooming out (O7, R14) may not need a strong cure. Row
M5 of design 06 is made milder before it is first tried: the zoom changes by the
fingers' distance to the power of one and a half, not its square. It is one number
(`zoomGain` in view.js); 1 is a plain pinch again.

## R15. Pictures on the mode's tab
When: 2026-12-13, 00:33.

The owner, in their words: "Surely using the icons for pan (4 way arrow or hand) vs
pointer would make it clear what mode it is?"

Reading (lead): the tab for the mode shows two pictures, a pointer and four arrows,
with the one in use lit, in place of words that said what pressing it would do.

## A9. Review and audit of design 06, and two wider readings
When: 2026-12-13.

Code reader: a break on the mode's mark survived (test tightened); an edge-drag could
move a picture not zoomed (fixed); of three fingers in the moving mode the two left
went dead (fixed); the mark's state set by a property some browsers lack (now an
attribute); a code that cannot be drawn was skipped silently (now says so).
Auditor: no law and no row M1 to M4 or Q1 broke under fuzzing; a pinch all the way
out left the picture off its place when the fingers drifted (fixed). Not known: whether
Safari gives a tap on the mode's mark while another finger is down; the code is
drawn whatever the terminal's width.

At the owner's asking ("Third agent, checking if the code base is over designed or
over engineered." and "You can add flourish and extra, but it can still be implanted
shittly") a third reader judged the whole: the product is lean and the process around
it heavy; and the parts where time and bytes flow are naive (whole frames copied under
a lock, the shrink pixel by pixel, one polling thread per phone for reading and
writing, the phone's painter dropping pictures still loading). Nothing is changed on
this reading yet: what to cut is the owner's to rule.

## R16. Less process, then a big review
When: 2026-12-13, 01:41.

Shown the third reader's four cuts (A9), the owner, in their words: "1-4) sounds good".
And: "I want a big review session, multiple redundant agents, we fix everything we can
then we can move onto more things". On scrolling: "Surely the zoom amount could be
based on how far you're dragging your fingers on the screen? Zooming in would give
super precise scrolling, zooming out is course and fast."

Reading (lead): (1) the breaks file is cut to what guards the laws: the door, the
request, the passphrase, the desk, the connection; (2) the walls are cut to the cheap
three, the dependencies' rows, the size limits and leftovers, the compiler holding
the rest; (3) from the next feature on, one reviewer a feature, this big review
aside (R7 and R9 changed); (4) the docs are trimmed. Then one review of the whole by
several readers with overlapping briefs, and everything found that can be fixed is
fixed. The scroll is already measured against the picture as zoomed, so zoomed in it
is fine and zoomed out coarse; the owner is told so.
