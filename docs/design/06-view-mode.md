# Design 06: a mode for zooming and moving, a smoother picture, a QR code

State: **Ruled** (R14, 2026-12-13) for the mode and the room; the rest was asked for
in O7 and is built on the lead's design.

## What the owner will see

- **A second tab on the page**, bottom left, with two pictures: the pointer's arrow
  and the four arrows of moving, the one in use lit (the owner asked for pictures
  in place of words, 2026-12-13 00:33). Touching it switches
  the fingers from the computer's pointer to the picture itself: one finger moves
  the picture, two zoom it and move it. Nothing is clicked, dragged or scrolled on
  the computer while it is on. Touching it again
  switches back; the picture stays where it was put.
- **The picture can be moved half the view past its edges**, at any zoom, so that
  whatever is at its edge can be brought to the middle of the phone.
- **A pinch counts for a little more**: fingers moved to half their distance zoom
  out nearly three times, not two. The lead's guess at why zooming out "did not want
  to" is that it had to start with the fingers at the phone's edges. The owner has
  since said it may have been their own hands (O8), so the help is mild. Pinched all
  the way out, the picture goes back to its place.
- **A smoother picture**: up to 30 pictures a second, where it was 15.
- **A QR code of the address in the terminal**, when the program starts in a
  terminal. In open mode it holds the six words, as the address beside it does.

## Rows

| Row | Promise |
| --- | --- |
| M1 | In the mode for zooming and moving, no finger sends the computer a move, a press, a release or a scroll. Only the asking for the part in view (design 04) is sent. |
| M2 | In that mode one finger moves the picture by as much as it moves; two fingers zoom about their middle and move with it, from the moment the second lands, with nothing to decide; when one of two lifts, the other goes on moving the picture. |
| M3 | Switching the mode lets every finger go first (Z7): a button held by the pointer is let up, and no finger carries over from one meaning to the other. |
| M4 | The picture may be moved until half the view is empty past any of its edges, at any zoom (Z5 changed: the room was 40 percent and grew with the zoom). "Whole screen" is offered whenever the picture is zoomed or moved. |
| M5 | The zoom changes by the change in the fingers' distance to the power of one and a half (first drafted as its square; milder after O8). Z1 is otherwise unchanged: what was under their middle stays there. A pinch that brings a zoomed picture back to its whole size puts it back in its place. |
| M6 | At most 30 pictures a second are sent (F-rows: was 15). |
| Q1 | When the console is a terminal, the address is also shown as a QR code that holds exactly the address shown in words, drawn dark on light with a quiet border so that it reads on any terminal. When the console is not a terminal, no code is drawn. |

## The QR code

Drawing a QR code needs its error-correcting sums and its masks, some hundreds of
lines that are easy to get subtly wrong and that a phone's camera will not forgive.
A small library with nothing under it does this (see DEPENDENCIES); this program
only turns the squares it gives into lines of text.

## Not known

`[ASSUMED]` That 30 pictures a second is within what the owner's computer and Wi-Fi
carry without lag; each picture is cut, shrunk and made into a JPEG on one thread.
If it lags, the number is one line to change.
