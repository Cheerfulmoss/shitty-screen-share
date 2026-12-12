# Design 05: open mode, with a passphrase in place of "allow"

State: **Ruled** (R13, 2026-12-12). The first version of this page asked four
questions; the owner's answers are in the rulings log, and this page is rewritten on
them.

**Since then** (R17): `stop` ends the session and also keeps every phone out, the
passphrase or not, until `open` is typed at the computer; the words in open mode are
`stop`, `open` and `quit`. That a second session in one run works on KDE, tagged
[ASSUMED] below, was confirmed by the owner (O7).

## What it is

For when the owner is at home but not at the computer. Started with `--open`, the
program lets in a phone that gives a passphrase, with nobody typing `allow`. It still
answers the home network only: law L1 does not change. What changes, in open mode
only, is law L2: the passphrase approves a session, not a person at the computer.

## What the owner does

1. At the computer, start `shitty-screen-share --open`. KDE asks once, then, whether
   to share the screen; the owner says yes. That yes lasts until the program is quit.
2. The terminal shows an address ending in six words. The owner opens that address
   on the phone, now or later, from anywhere in the house.
3. Sessions come and go without anyone at the computer. The terminal still shows
   each one, and `stop` and `quit` still work.

## Rows

| Row | Promise |
| --- | --- |
| O1 | Open mode is chosen by `--open` on the command line and by nothing else. It cannot be turned on or off while the program runs. Without it, nothing in this design applies and the program behaves as before. |
| O2 | The passphrase is six words drawn, each with an even chance, from a list of 2,048, by the system's own randomness: one chance in 73 million million million for a guess. It is made when the program starts, shown once on the console, and held in memory only: never recorded, never stored, never printed anywhere else. |
| O3 | In open mode every request must carry the passphrase as the first part of its path: the page is `/<phrase>` and the channel `/<phrase>/channel`. It is looked for before anything else in the request is read, and compared in a way that takes the same time however much of it is right. |
| O4 | A request without the right passphrase gets no answer at all: the connection is closed. So does anything sent in plain HTTP. (Without open mode, these are answered as before.) |
| O5 | A request with the right passphrase is read as strictly as ever (rows E1, E2; the channel's Host and Origin). |
| O6 | A phone that asks with the right passphrase is approved at once, without `allow`. The record says so. One phone at a time, as ever; `stop` ends its session; `deny` has nothing to deny. |
| O7 | KDE's own dialog is asked once, when the program starts, of the owner who starts it. The share it grants is kept for as long as the program runs: each phone's session takes the frames anew and gives them up when it ends, and the pointer's button is let up (K4), but KDE is not asked again. No token is asked for, kept or used (K2 otherwise unchanged). If KDE ends the share, later phones are told the computer did not share its screen, and the console says to start the program again. |
| O8 | The page takes the passphrase from its own address, uses it for the channel, and takes it out of the address bar. |
| O9 | A request refused for its passphrase is recorded like any refused request, within the same ration, without what it sent. |

## What the passphrase cannot do

- **It cannot guard what comes before it.** The secure connection has to be set up
  and the first line of the request read before the phrase can be looked at. That part
  (the TLS library and a few lines of our own) is reachable by any device on the home
  network. It always was.
- **It cannot tell the phone that this is the right computer.** The certificate is
  self-made. The first time, the owner taps through Safari's warning; someone already
  on the Wi-Fi and intercepting at that moment could read the phrase. After that,
  Safari warns again if another certificate turns up: a second warning must not be
  tapped through.
- **Nobody is watching.** In open mode the terminal still shows every session (L3),
  but the owner is not there to see it. Whoever has the six words and the Wi-Fi has
  the pointer.

## What the owner should know

- The screen must not lock. A locked screen is what the phone will see, and there is
  no keyboard yet to unlock it.
- The six words stay on the terminal for anyone at the computer to read.
- The words are in the address the phone opens. The page takes them out of the
  address bar at once, but Safari may already have noted the address in its history.
  They are worth nothing after the program is quit.

## Unknown until tried

`[ASSUMED]` That KDE hands over the frames a second and a third time within one
share (row O7). The portal's own source does so for every asking; KDE's side has not
been tried. If it does not, the second phone session of a run is told the computer
did not share its screen.
