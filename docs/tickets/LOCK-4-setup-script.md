# LOCK-4: One-time setup script

- Run with an admin password.
- Copy the current calibration to the shared location and set the permissions.
- Keep the original config as a backup; never lose existing configs or history.

## Optional hardening (not decided)
Install in `Program Files` and fix which config file the app uses. Updates would then need an admin.
This still does not stop someone running their own copy.

## Done when
- After setup, the calibration is unchanged, permissions match LOCK-1 and the backup exists.
- Running the script again does not overwrite a newer shared calibration.
