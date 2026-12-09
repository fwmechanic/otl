-- The WezTerm that tools/otled-run.sh starts off screen: the kitty keyboard
-- protocol, which otled needs, the X server and not Wayland, a window of 80 by
-- 24, and no keys of WezTerm's own but one: Ctrl+Shift+V (the token cs-v)
-- pastes the X clipboard, as a paste in a terminal reaches otled.
local wezterm = require 'wezterm'
return {
  enable_kitty_keyboard = true,
  enable_wayland = false,
  font_size = 11.0,
  initial_cols = 80,
  initial_rows = 24,
  disable_default_key_bindings = true,
  keys = {
    { key = "V", mods = "CTRL|SHIFT", action = wezterm.action.PasteFrom("Clipboard") },
  },
}
