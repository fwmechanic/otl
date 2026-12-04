#!/usr/bin/env python3
"""Send keys to the program on the X display in $DISPLAY and take pictures of it.
Used by tools/skplus-run.sh; needs python-xlib (tools/skplus-setup.sh).

  skplus-keys.py TOKEN...

  F2 Return Escape Down KP_Add ...   a key, by its X keysym name (KP_Add and
                                     KP_Subtract are SKPlus's kp+ and kp-)
  ctrl+k  alt+Return  shift+Tab      a key with modifiers held
  text:Hello there                   type the characters
  sleep:0.5                          wait that many seconds
  shot:NAME                          save the window, twice its size, as $SKPLUS_OUT/NAME.png
"""
import os
import subprocess
import sys
import time

from Xlib import X, XK, display
from Xlib.ext import xtest

MODS = {"ctrl": "Control_L", "alt": "Alt_L", "shift": "Shift_L"}
PUNCT = {" ": "space", ".": "period", ",": "comma", "-": "minus", "/": "slash",
         ";": "semicolon", "'": "apostrophe", "=": "equal"}

d = display.Display()


def keycode(name):
    code = d.keysym_to_keycode(XK.string_to_keysym(name))
    if code == 0:
        sys.exit("skplus-keys: no such key: " + name)
    return code


def press(name, down):
    xtest.fake_input(d, X.KeyPress if down else X.KeyRelease, keycode(name))
    d.sync()
    time.sleep(0.05)


def tap(name, mods=()):
    for m in mods:
        press(MODS[m], True)
    press(name, True)
    press(name, False)
    for m in reversed(mods):
        press(MODS[m], False)
    time.sleep(0.12)  # SKPlus drops keys that come faster


def shot(name):
    # The program's window is the largest one showing; with none, take the whole screen.
    root = d.screen().root
    showing = [w for w in root.query_tree().children if w.get_attributes().map_state == X.IsViewable]
    target = max(showing, key=lambda w: w.get_geometry().width * w.get_geometry().height, default=None)
    out = os.path.join(os.environ.get("SKPLUS_OUT", "."), name + ".png")
    subprocess.run(["import", "-display", os.environ["DISPLAY"], "-window",
                    hex(target.id) if target else "root", out], check=True)
    subprocess.run(["convert", out, "-scale", "200%", out], check=True)


for tok in sys.argv[1:]:
    if tok.startswith("sleep:"):
        time.sleep(float(tok[6:]))
    elif tok.startswith("shot:"):
        shot(tok[5:])
    elif tok.startswith("text:"):
        for ch in tok[5:]:
            if ch.isupper():
                tap(ch.lower(), ("shift",))
            else:
                tap(PUNCT.get(ch, ch))
    elif "+" in tok and tok.split("+")[0] in MODS:
        *mods, key = tok.split("+")
        tap(key, tuple(mods))
    else:
        tap(tok)
