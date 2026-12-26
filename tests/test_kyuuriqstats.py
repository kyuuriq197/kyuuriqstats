import os
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
import kyuuriqstats as kq  # noqa: E402


def run(*args, **env):
    return subprocess.run(
        [sys.executable, str(ROOT / "kyuuriqstats.py"), *args],
        capture_output=True,
        env={**os.environ, **env},
    )


class Tests(unittest.TestCase):
    def test_location_roundtrip(self):
        loc = {"name": "Springfield", "country": "United States", "latitude": 39.8, "longitude": -89.64}
        self.assertEqual(kq.parse_location(kq.format_location(loc)), loc)

    def test_old_location_file(self):
        self.assertEqual(kq.parse_location("Люберцы"), {"name": "Люберцы"})
        self.assertIsNone(kq.parse_location(" \n"))

    def test_ip_coordinates(self):
        self.assertEqual(kq.ip_place({"city": "X", "loc": "10.5,20.25"})["longitude"], 20.25)
        self.assertEqual(kq.ip_place({"city": "X"}), {"name": "X"})

    def test_exit_codes(self):
        self.assertEqual(run("--help").returncode, 0)
        self.assertEqual(run("--bogus").returncode, 2)
        self.assertEqual(run("--set-location").returncode, 2)

    def test_non_utf8_output(self):
        self.assertEqual(run("--stats", PYTHONIOENCODING="cp1252").returncode, 0)


if __name__ == "__main__":
    unittest.main()
