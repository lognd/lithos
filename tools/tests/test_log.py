"""Tests of the tools/ logging layer."""
import io
import os
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _log  # noqa: E402


class Broken(io.StringIO):
    """A stream whose writes fail."""

    def write(self, s):
        raise OSError('closed')


class Log(unittest.TestCase):
    """Stream selection and write failures."""

    # frob:tests tools/_log.py::get
    # frob:tests tools/_log.py::get_err
    # frob:tests tools/_log.py::StdHandler.__init__
    # frob:tests tools/_log.py::StdHandler.stream
    def test_current_streams(self):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            _log.get('t.out').info('a %s')
            _log.get_err('t.err').info('b')
        self.assertEqual((out.getvalue(), err.getvalue()), ('a %s\n', 'b\n'))

    # frob:tests tools/_log.py::StdHandler.handleError
    def test_failed_write_raises(self):
        with redirect_stdout(Broken()), self.assertRaises(OSError):
            _log.get('t.broken').info('x')


if __name__ == '__main__':
    unittest.main()
