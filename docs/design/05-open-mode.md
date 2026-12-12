# Design 05: an "open" mode with a passphrase

State: **Proposed. Not ruled, nothing built.** Asked for by the owner (rulings log
O6). This changes law L1, so it waits for the owner's ruling on the questions below.

## What was asked

A mode, chosen only when the program starts, in which the program answers phones
that are not on the home network, if they give a passphrase of English words. HTTPS
only. A phone that gives the wrong phrase, or none, is refused at once, at whatever
point it is, so that a fault deeper in the program cannot be reached without it.

## What the lead can promise, and what it cannot

Can:

- Open mode is a word on the command line and cannot be switched on or off while the
  program runs. Without it, law L1 stands exactly as now.
- The phrase is the first thing looked at in every request, the page's and the
  channel's alike, before anything else in the request is acted on. Without the right
  phrase the connection is closed with no answer at all: no page, no error, no
  redirect.
- The phrase is compared in a way that does not tell a guesser how much of it was
  right, and wrong guesses are slowed and recorded.
- Five words drawn from a list of 7,776 give one chance in 28 million million million
  for each guess.

Cannot:

- **The phrase cannot guard everything.** Before a phone can say anything, the
  secure connection itself has to be set up, and the request has to be read far
  enough to find the phrase. That part of the program (the TLS library and the first
  lines of our own request reader) is reachable by anyone who can reach the port. It
  is small and it is the most tested part, but it is not behind the phrase.
- **The phone cannot tell it is really talking to this computer.** The certificate is
  self-made, so Safari warns and the owner taps through, as now. At home that takes
  someone already on the Wi-Fi to abuse. Away from home it takes only someone on the
  path, a café's Wi-Fi for one, who can then stand in the middle and read the phrase
  as it is sent. A real certificate needs a domain name; the other cure is a private
  network (below).

## Questions for the owner

1. **What is open mode for?** Using the computer from somewhere else while someone
   is at it; or with nobody at it; or only from another network at home.
2. **Do `allow` at the computer and KDE's own dialog stay** (laws L2 and L3, row
   K2)? Both need a person at the computer for every session. If open mode is for
   when nobody is there, they would have to go too, and the phrase would be the only
   thing between the internet and the pointer. That is a much larger change than L1.
3. **Where does the phrase come from?** Made anew each time the program starts and
   shown on the console (nothing stored, but it must be read off the computer each
   time); or chosen once and kept (a new file, which law L4 would have to allow).
4. **Would a private network do instead?** With a VPN such as Tailscale or WireGuard
   on the phone and the computer, the phone is on a network of the owner's own
   wherever it is, nothing is opened to the internet, and both ends are sure of each
   other. The program would only need to be told that network counts as home, which
   `--network` nearly does already. The lead's advice is this, unless the owner
   wants open mode for its own sake.
