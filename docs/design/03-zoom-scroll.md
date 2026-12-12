# Design 03: zoom on the phone, scroll on the computer

State: **Ruled** (R12, 2026-12-12). Built. The page was driven once in a desktop
browser with made-up fingers against the practice desktop: tap, scroll, pinch, a tap
while zoomed and the way back all did what the rows say. **Not tried on an iPhone, and
scrolling not tried on KDE.**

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
| Z3 | A second finger before the button is down means no press at all. A second finger after it is down lets the button up first. Two fingers never click. |
| Z4 | Two fingers that change their distance by 10 points before their middle has moved 10 are zooming; otherwise they are scrolling. The choice holds until every finger has lifted, and whatever fingers remain do nothing until then. |
| Z5 | The zoom stays between 1 and 8, and the picture never leaves the view: zoomed in, it covers the view; not zoomed, it sits where it sat. |
| Z6 | Zoomed, with one finger within 12 percent of an edge of the view, the view slides towards that edge at 90 percent of the view a second, and the pointer follows the finger over the moving picture. |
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
| Scroll strength | 100 percent | the core's tuning place |

`[ASSUMED]` That KDE scrolls about one point of content for each unit it is given.
If it does not, the scroll strength is what to change; the owner's try will show.
KDE is given no "the scroll has ended" word: its portal throws that away.
