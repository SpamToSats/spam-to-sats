"""Run the actual Java/D8 stage with stub compilers; no Android SDK required."""
from pathlib import Path
import os
import subprocess
import tempfile
import unittest


class JavaBuildTest(unittest.TestCase):
    def test_dex_runs_only_after_successful_java_compilation(self):
        root = Path(__file__).resolve().parents[1]
        script = (root / "build.sh").read_text()
        stage = script.split('echo "== 4/6 java + dex"\n', 1)[1].split('echo "== 5/6 package"', 1)[0]
        for status in (0, 1):
            with self.subTest(javac_status=status), tempfile.TemporaryDirectory(prefix="atlas-java-test-") as tmp:
                work = Path(tmp)
                (work / "android/java").mkdir(parents=True)
                (work / "android/java/Test.java").write_text("class Test {}")
                (work / "javac").write_text(f"#!/bin/sh\necho javac-status-{status} >&2\nexit {status}\n")
                (work / "java").write_text('#!/bin/sh\ntouch "$DEX_MARKER"\n')
                (work / "javac").chmod(0o755)
                (work / "java").chmod(0o755)
                marker = work / "dex-called"
                env = dict(os.environ, PATH=f"{work}:{os.environ['PATH']}", STAGE=str(work / "stage"),
                           JAR_JAVAC="unused-android.jar", D8="unused-d8.jar", DEX_MARKER=str(marker))
                result = subprocess.run(["bash", "-c", "set -euo pipefail\n" + stage], cwd=work,
                                        env=env, capture_output=True, text=True)
                self.assertEqual(result.returncode, status, result.stderr)
                self.assertEqual(marker.exists(), status == 0)
                self.assertIn(f"javac-status-{status}", result.stderr)


if __name__ == "__main__":
    unittest.main()
