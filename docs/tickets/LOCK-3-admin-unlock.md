# LOCK-3: Admin unlock

- An "Unlock" button asks for an admin password through the usual Windows prompt, then reopens the
  app with editing enabled. No separate app password.
- Closing it and reopening normally locks it again.
- Handle the single-instance check and the watchdog during the relaunch.
- The elevated app may run as a different account, so it must use the shared config (LOCK-1).

## Done when
- With admin credentials, editing works and saves.
- Cancelling the prompt leaves the running app locked and blending.
- A normal reopen is locked.
