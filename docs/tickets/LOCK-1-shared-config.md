# LOCK-1: Move settings to a shared, admin-writable location

Today the config is `%APPDATA%\edgeblend\blend.toml`, inside the user's own profile. Making that file
read-only is not enough: the user can replace the file or its folder.

- Use `C:\ProgramData\edgeblend\blend.toml`: admins can write, other users can only read.
- Admin and operator accounts use the same calibration.
- Give history and logs their own handling, so logging keeps working while locked.

## Done when
- A non-admin can read the shared config but cannot edit, replace or delete it.
- An admin can save, and other accounts load that calibration.
- Logging works while locked.
