# Design 03: zoom on the phone, scroll on the computer

State: **Ruled** (R12, 2026-12-12). Built. The page was driven once in a desktop
browser with made-up fingers against the practice desktop: tap, scroll, pinch, a tap
while zoomed and the way back all did what the rows say. The owner has since used all
of it on the iPhone and on KDE (O5, O7).

**Since then** (what differs from the rows below):
- Z5: the room past the picture's edges is half the view at any zoom (design 06, row
  M4), not 40 percent growing with the zoom.
- The way back is called "Whole screen" on the page, not "Fit".
- The scroll strength is 100, not 30 (O5).
- A pinch counts for a little more than the fingers move (design 06, row M5); a tap
  whose finger only rolls is let up where it went down; a quick flick is a scroll.
- The page's script is tested (`crates/core/tests`), with a run of random fingers.

## What the owner will see

- Pinching the picture zooms it, up to 8 times. Moving the two fingers while pinching
  slides the zoomed view. A small "Fit" mark appears while zoomed; touching it shows
  the whole screen again.
- While zoomed, a finger held near an edge of the phone's screen slides the view
  that way, so a drag can go further than what is in view.
- Dragging two fingers, without pinching, scrolls whatever is under the pointer on
  the computer. The content follows the fingers, as on a phone.
- A press now happens a twentieth of a second after the finger lands, or as soon as
  it moves or lifts, whichever is first. That wait is what lets a second finger
  arrive without the first one clicking.

## What it is not

- Zoom does not make the picture sharper. The computer still sends the whole screen
  at 1,600 pixels on its longest side, and the phone enlarges that. Sending only the
  part in view, at full sharpness, is a step of its own.
- No right click, no keyboard. Those are later steps.

## Rows

| Row | Promise |
| --- | --- |
| Z1 | Zoom is the phone's own business. The computer is told nothing of it, and a touch on the zoomed picture lands on the same place of the screen as it shows. |
| Z2 | One finger: the pointer goes to it at once; the button goes down 50 ms later, or when the finger has moved 8 points, or when it lifts (then down and up together). |
| Z3 | A second finger before the button is down means no press at all. A second finger after it is down lets the button up first. Two fingers never click. Either way the pointer is first put under the first finger: that is where a scroll lands. |
| Z4 | Two fingers that change their distance by 10 points before their middle has moved 10 are zooming; otherwise they are scrolling. They are measured once a drawn frame, when both have moved, and what they moved before the choice is not made up for. The choice holds until every finger has lifted, and whatever fingers remain do nothing until then. |
| Z5 | The zoom stays between 1 and 8. Not zoomed, the picture sits where it sat. Zoomed, it can be pulled past its own edges, leaving up to 40 percent of the view empty at a side, so that its corners can be brought further into view; that room grows with the zoom and is whole at twice the size. The view sliding by itself (Z6) stops at the picture's edge. (The room was asked for by the owner, O5; before, the zoomed picture always covered the view.) |
| Z6 | Zoomed, with a drag held within 12 percent of an edge of the view, the view slides towards that edge at 90 percent of the view a second, and the pointer follows the finger over the moving picture. Only a drag: a tap or a still finger near an edge slides nothing. (Changed after review: R12's choice said "a finger or drag"; a still finger sliding the view turned every tap near an edge into a small drag.) |
| Z7 | A finger the phone takes away, or whose lifting is never told, neither clicks nor leaves the button down: it is let go where it was last seen, at the latest when the next finger lands alone or the page is put away. |
| S1 | A scroll is a fourth kind of input: the fingers' movement as signed ten-thousandths of the picture's width and height, each between -10,000 and 10,000. Anything else of that kind ends the session like any bad message. (E6, K9: one of four kinds now.) |
| S2 | The computer scrolls against the fingers, so the content follows them, by the same share of the screen's own points as the fingers moved of the picture. It scrolls by whole points; what one message leaves under a point is kept for the next, so slow fingers still scroll. |
| S3 | Scrolls are rationed together with moves (E5); a scroll is never passed before a session is live (L2); a scroll neither presses nor lets up the button, nor moves the place a held button is let up at (K4). |

Z rows are kept by the phone's script, whose decisions are in one file with no page
and no clock in it, tested by running it under Node. Node is a tool for testing
only: the test is passed over, with a notice, on a computer without Node, and must
run on GitHub. S rows are kept by the core.

## Numbers

| Tunable | Start | Where |
| --- | --- | --- |
| Wait before a press | 50 ms | the phone's script |
| Movement that counts as a drag | 8 points | the phone's script |
| Movement that decides zoom or scroll | 10 points | the phone's script |
| Greatest zoom | 8 | the phone's script |
| Edge that slides the view; its speed | 12 percent; 0.9 views a second | the phone's script |
| Scroll strength | 100 percent (30 was slow: O5) | the core's tuning place |
| Room past a zoomed picture's edge | 40 percent of the view | the phone's script |
| KDE turns up-and-down scroll round | yes | the core's tuning place |

`[ASSUMED]` Two things about KDE, both read from source and neither tried:

- KDE's portal, versions 6.5 to 6.8, turns the up-and-down scroll it is given the
  other way round before passing it on, so the program turns it first. The portal's
  newest source no longer does. If scrolling up and down runs backwards on the
  owner's desktop, or starts to after an upgrade, that one switch is what to change.
- KDE's programs take 15 units as one notch of a wheel, about three lines, which is
  several times 15 points of content. The strength of 30 percent is a first guess at
  making the content keep pace with the fingers.

KDE is given no "the scroll has ended" word: its portal throws that away.

## After the reviews (2026-12-12, rulings log A6)

Changed: Z3, Z4 and Z6 as marked; Z7 and S2's kept remainder added; the box of the
picture is asked of the browser in fractions of a point.

Known and left:

- Two fingers that land more than 50 ms apart click first, then scroll: the first
  finger's press has gone by then (Z2, Z3 as ruled). If that happens in real use, the
  50 ms is what to lengthen.
- The page's own glue (what is sent only when live, the five bytes of a message, the
  transform, the Safari guard) has no test but a headless desktop browser driven by
  hand. The fingers' meaning, which is where the decisions are, is tested.
- A tap is now a press and a release in the same instant. A program on the computer
  that wants the button held a moment may not take it.
