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
