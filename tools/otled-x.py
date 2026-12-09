#!/usr/bin/env python3
"""The X clipboard and the input focus on the X display in $DISPLAY, for
tools/otled-run.sh; needs python-xlib (tools/skplus-setup.sh).

  otled-x.py read            print the text of the X clipboard (exit 1 if it has none)
  otled-x.py own FILE SECS   hold the X clipboard with FILE's bytes for SECS seconds
  otled-x.py focus CLASS     give the input focus to the first window of that class

A private X server has no clipboard manager and no window manager, so something
must hold the clipboard for a paste to find, and nothing gives a new window the
focus (WezTerm draws its cursor hollow without it; keys arrive either way).
"""
import sys
import time

from Xlib import X, Xatom, display
from Xlib.protocol import event

USAGE = __doc__.split("\n\n")[1]

d = display.Display()
w = d.screen().root.create_window(0, 0, 1, 1, 0, X.CopyFromParent)
CLIP, UTF8, TARGETS, PROP = (d.intern_atom(n) for n in ("CLIPBOARD", "UTF8_STRING", "TARGETS", "OTLED_X"))


def read():
    w.convert_selection(CLIP, UTF8, PROP, X.CurrentTime)
    d.flush()
    until = time.time() + 3
    while time.time() < until:
        if d.pending_events():
            e = d.next_event()
            if e.type == X.SelectionNotify:
                if e.property == X.NONE:
                    sys.exit("otled-x: no text in the clipboard")
                sys.stdout.buffer.write(w.get_full_property(PROP, X.AnyPropertyType).value)
                return
        time.sleep(0.02)
    sys.exit("otled-x: the clipboard did not answer")


def own(path, seconds):
    text = open(path, "rb").read()
    w.set_selection_owner(CLIP, X.CurrentTime)
    d.sync()
    until = time.time() + seconds
    while time.time() < until:
        while d.pending_events():
            e = d.next_event()
            if e.type != X.SelectionRequest:
                continue
            prop = e.property if e.property != X.NONE else e.target
            if e.target == TARGETS:
                e.requestor.change_property(prop, Xatom.ATOM, 32, [TARGETS, UTF8, Xatom.STRING])
            elif e.target in (UTF8, Xatom.STRING):
                e.requestor.change_property(prop, e.target, 8, text)
            else:
                prop = X.NONE
            e.requestor.send_event(event.SelectionNotify(
                time=e.time, requestor=e.requestor, selection=e.selection, target=e.target, property=prop))
            d.flush()
        time.sleep(0.02)


def focus(cls):
    def walk(win):
        try:
            names = win.get_wm_class()
        except Exception:
            names = None
        if names and cls in names:
            return win
        for child in win.query_tree().children:
            found = walk(child)
            if found:
                return found
        return None

    found = walk(d.screen().root)
    if not found:
        sys.exit("otled-x: no window of class " + cls)
    found.set_input_focus(X.RevertToParent, X.CurrentTime)
    d.sync()


args = sys.argv[1:]
if args == ["read"]:
    read()
elif len(args) == 3 and args[0] == "own":
    own(args[1], float(args[2]))
elif len(args) == 2 and args[0] == "focus":
    focus(args[1])
else:
    sys.exit(USAGE)
