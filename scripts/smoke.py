"""Exercise a built binary in isolation, without touching the user's windows."""
import json
import os
import shutil
from pathlib import Path
import subprocess
import tempfile
import time


def exercise(binary, home, version):
    env = dict(os.environ, HOME=str(home))

    def cli(*args, success=True):
        cmd = subprocess.run([binary, *args], env=env, capture_output=True, text=True, timeout=8)
        if (cmd.returncode == 0) != success:
            raise RuntimeError((args, cmd.stdout, cmd.stderr))
        return cmd.stdout.strip()

    assert cli("--version") == f"retto {version}"
    path = Path(cli("init"))
    assert path == home / ".config/retto/config.toml"
    cli("check")
    assert len(cli("list-bindings").splitlines()) == 10
    assert json.loads(cli("preview", "left-half")) == dict(x=8, y=8, w=708, h=884)
    # Simulate an installed app without writing to a real bin directory.
    bin_dir = home / "bin"
    bin_dir.mkdir()
    cli("install-cli", str(bin_dir), success=False)
    installed = home / "Applications/Retto.app"
    shutil.copytree(binary.parents[2], installed)
    binary = installed / "Contents/MacOS/retto"
    cli("install-cli", "relative", success=False)
    cli("install-cli", str(bin_dir))
    cli("install-cli", str(bin_dir))
    assert (bin_dir / "retto").resolve() == binary.resolve()
    base = "[keybindings]\n[general]\nlaunch_at_login=false\n"
    path.write_text(base)
    app = subprocess.Popen([binary, "--no-prompt"], env=env)
    try:
        def wait_for(message):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and app.poll() is None:
                if (path.parent / "run/retto.sock").exists() and message in cli("status"):
                    return
            raise RuntimeError(f"host never reported {message} (exit {app.poll()})")

        wait_for("ready")
        assert not (path.parent / "cli-prompted").exists()
        shell = subprocess.check_output(
            ["/bin/zsh", "-fc", "retto status"],
            env=dict(env, PATH=f"{bin_dir}:/usr/bin:/bin"), text=True, timeout=8,
        )
        assert "running;" in shell
        cli("--no-prompt", success=False)
        cli("pause")
        assert "paused=true" in cli("status")
        cli("resume")
        assert "paused=false" in cli("status")
        cli("run", "not-an-action", success=False)
        path.write_text(base + "[gaps]\ninner=-1")
        wait_for("invalid")
        cli("reload", success=False)
        replacement = path.with_suffix(".tmp")
        replacement.write_text(base + "[gaps]\ninner=12")
        replacement.replace(path)
        wait_for("ready")
        cli("reload")
        cli("stop")
        assert app.wait(timeout=5) == 0
    finally:
        if app.poll() is None:
            app.terminate()
            app.wait(timeout=5)


def smoke(binary, version):
    with tempfile.TemporaryDirectory(dir="/tmp") as tmp:
        exercise(binary, Path(tmp), version)
