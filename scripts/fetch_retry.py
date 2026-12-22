"""Bound CI retries to three invocations of the fetch command."""
import re
import subprocess
import sys
import time

NETWORK = re.compile(rb"cause: network(?: \([^()\r\n]+\))?")


def fetch(command, sleep=time.sleep):
    for delay in (30, 60, None):
        result = subprocess.run(command, stderr=subprocess.PIPE)
        sys.stderr.buffer.write(result.stderr)
        sys.stderr.buffer.flush()
        causes = [line for line in result.stderr.splitlines() if line.startswith(b"cause:")]
        if (delay is None or result.returncode not in (1, 5) or len(causes) != 1
                or not NETWORK.fullmatch(causes[0])):
            return result.returncode
        sleep(delay)


if __name__ == "__main__":
    sys.exit(fetch(sys.argv[1:]))
