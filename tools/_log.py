"""The logging layer of the tools/ scripts: the one place that binds a logger to a std stream.

A tool calls `get(name)` (or `get_err(name)`) and logs; findings and reports go to stdout as bare lines (the tools/ report
format: one finding per line, a final SUMMARY line). This module is the `[log] modules` entry that
grimble LOG001 exempts once configured; every other tools/ file only logs.
"""
import logging
import sys


class StdHandler(logging.StreamHandler):
    """Writes to the current sys.stdout or sys.stderr (looked up per record, as print does) and
    raises on a failed write instead of swallowing it."""

    def __init__(self, stream_name):
        self.stream_name = stream_name
        logging.Handler.__init__(self)

    @property
    def stream(self):
        """The current std stream of this handler."""
        return getattr(sys, self.stream_name)

    def handleError(self, record):
        """Re-raise: a lost finding line must fail the gate."""
        raise


def get(name):
    """A logger that writes bare INFO lines to stdout, configured once per name."""
    return _configure(name, 'stdout')


def get_err(name):
    """As `get`, on stderr; use a name distinct from the stdout loggers."""
    return _configure(name, 'stderr')


def _configure(name, stream_name):
    log = logging.getLogger(name)
    if not log.handlers:
        h = StdHandler(stream_name)
        h.setFormatter(logging.Formatter('%(message)s'))
        log.addHandler(h)
        log.setLevel(logging.INFO)
        log.propagate = False
    return log
