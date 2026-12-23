"""Bound CI retries to three invocations of a rules command, and only when nothing but the network failed."""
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
        # `rules update` names one cause for each profile that failed.
        if (delay is None or result.returncode not in (1, 5) or not causes
                or not all(NETWORK.fullmatch(cause) for cause in causes)):
            return result.returncode
        sleep(delay)


if __name__ == "__main__":
    sys.exit(fetch(sys.argv[1:]))
