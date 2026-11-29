# LOCK-2: Locked mode in the app

If the app cannot write the settings, it shows "Locked" and blocks changes **before** they reach the
live picture. A failed save is not enough: history restore updates the live config before saving.

Cover the panel, calibration editor, history restore, import, hotkeys that change settings and the
phone remote.

## Open decision: what can operators still do while locked?
- **Recommended (not yet confirmed):** Start/Stop, and black out or restore individual projectors.
  Blackout (`mute_mask`) is stored in the config, so it must work without saving to the locked file.
- Stricter: only Start/Stop.
- Looser: also switch test patterns (risk: a pattern ends up on the wall during a service).

## Done when
- While locked, none of the paths above changes the live picture or the saved settings, except the
  allowed operator actions.
