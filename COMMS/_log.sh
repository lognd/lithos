# The logging layer of the COMMS scripts (grimble.toml [log] modules): source it, do not run it.
log_info() { printf '%s\n' "$*"; }
log_error() { printf '%s\n' "$*" >&2; }
