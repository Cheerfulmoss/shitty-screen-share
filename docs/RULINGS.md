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

## R9. A reviewer reads the code
When: 2026-12-12 12:40.

> One of the reviewers should definitely be reading the code, for correctness, structure,
> and cleanliness

Reading (lead): every step is reviewed by at least one agent whose whole job is reading
the code itself and judging whether it is correct, well structured and clean. This is
beside the auditor who attacks from outside and checks the tests, not instead of it.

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

## R17. After the big review: figures for `allow`, `stop` in open mode
When: 2026-12-13, 02:25.

Asked four things the review raised, the owner, in their words: "1) sounds good, 2) eh
we have the option to select network and port so I think it's fine as is, 3) yup, 4)
nah it's fine".

Reading (lead): (1) `allow` counts only with four figures shown on the phone that is
asking, so that what is allowed is the phone in the owner's hand and not whoever has
its address. (2) The network is still the first private one found unless `--network`
names one; nothing changes. (3) In open mode `stop` also keeps every phone out until
`open` is typed at the computer. (4) The passphrase is still printed when the output
is not a terminal; nothing changes.

Earlier the same night, on waiting for builds: "You should check actual times for the
full chain with failures at each point, so you're not idle for 10 minutes when it's
failed within 1". The lead now asks GitHub every 20 seconds and stops at the first
answer.

## R18. A second big review
When: 2026-12-13, 08:31.

The owner, in their words: "Another big review please, let's get a solid foundation".

Reading (lead): seven readers with overlapping briefs, one of them on whether the tests
and the documents are true, one on the KDE half against its documentation. What they
found is fixed where it can be here; what needs the owner's desktop or phone, or a
ruling, is told to the owner. Chief among the fixes: a device that had taken a phone's
address could ask until it was dealt that phone's figures (found by attack, in 85
seconds), so askings are now taken twelve a minute and the figures shown one minute.

## A note on the audit reports
The reports A1 to A9, of what each review and audit found and what was done about it,
stood between the entries above. They were taken out under R16 to keep this log to the
owner's words and the lead's readings of them; they are in this file's history (commit
`86e9735` and before) and in the commit messages of the fixes.
