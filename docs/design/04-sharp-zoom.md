# Design 04: a sharp picture when zoomed

State: asked for by the owner (O5: "Increase the resolution on zoom would be good").
Built on the lead's design without a further ruling; the owner may change any of it.

**Since then**: at most 30 pictures a second, not 15 (design 06). Smoother shrinking,
listed below as not built, is built: shrunk to half or less, each pixel is the mean of
four.

## What the owner will see

Zoomed in, the picture sharpens a moment after the fingers stop: the computer sends
only the part of the screen the phone is looking at, with as many pixels as that part
really has, up to the same 1,600 on its longest side. Beyond about two and a half
times zoom on the owner's screen that is every pixel the screen has. The rest of the
picture, off to the sides, is what was last sent whole and may be out of date until
it is looked at.

## How

1. The phone tells the computer which part of the screen is in view: a fifth kind of
   message, with the part's four edges. It says so again when the view has moved, at
   most eight times a second, and it asks for a little more than is in view so that
   sliding does not at once run off the sharp part.
2. The computer cuts that part out of the screen's newest frame and sends it, with
   its four edges in front of the picture so that the phone knows where it belongs.
   Every picture now says which part it is; the whole screen is the part from edge
   to edge.
3. The phone keeps the last whole picture as it is and lays the sharp part over it,
   in its place.

To cut a part out when the phone asks, on a screen that is not changing and so sends
no new frames, the newest frame has to be at hand whole. So the part that receives
frames from KDE now keeps a copy of the newest one, in memory, replaced by each new
frame and gone with the session; cutting and shrinking are done from that copy, at
most 15 times a second, when a new frame has come or the phone looks elsewhere.
(Before, each frame was shrunk as it arrived and the rest thrown away.)

## Rows

| Row | Promise |
| --- | --- |
| V1 | "Show this part" is a fifth kind of input: 9 bytes: kind 5, then left, top, right, bottom in ten-thousandths of the screen. Each edge is inside the screen, right is past left and bottom past top by at least 1 percent of the screen. Anything else of that kind ends the session like any bad message. (E6, K9: one of five kinds now.) |
| V2 | It is never passed before a session is live (L2), and neither presses nor lets up the button (K4). It is not rationed as moves are (E5): the phone says it once, and one dropped would leave the wrong picture up. The phone sends at most eight a second; a phone that floods them is made to wait like any other (K11), and cutting is done 15 times a second at most whatever is asked. |
| V3 | Every picture sent says which part of the screen it is: kind 1, the four edges, then the JPEG. The picture is that part and nothing else of the screen. |
| V4 | A part is cut from the frame at the screen's own pixels and shrunk only if its longest side is over 1,600; it is never enlarged. The part's edges land on whole pixels, the far ones rounded outwards, and a part is at least one pixel each way. |
| V5 | When the phone asks for another part and the screen sends no new frame, the part is still sent, cut from the newest frame at hand. |
| V6 | The phone asks for what is in view and a tenth more on each side, kept inside the screen; not zoomed, for the whole screen. It asks only when that has changed, and at most once in 120 ms. |
| V7 | The phone shows each picture where its edges say: a whole picture as the picture, a part laid over it in its place. Whichever of the newest whole and the newest part was sent later decides whether a part is on show, in whatever order they finish loading. |

## Law L5

L5 says nothing of the screen is stored. One whole frame is now kept in memory
between frames, where before a shrunk one was. It is never written anywhere, is
replaced by the next frame, and is dropped when the session's frames stop. The file
module still takes none of these types (wall W3 and the types see to that).

## Cost

A whole frame of the owner's screen is 37 MB. Copying it once for each frame KDE
sends costs about what shrinking each one cost before, and the shrinking now happens
15 times a second at most instead of 60. `[ASSUMED]` Not measured on the owner's
computer; the owner called the earlier cost "a tiny bit laggy".

## Not in this step

A smoother way of shrinking than taking the nearest pixel. The keyboard. Right click.
