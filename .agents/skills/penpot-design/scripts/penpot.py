#!/usr/bin/env python3
"""Start the local Penpot and call its MCP tools from the shell.

The skill uses this script for the steps that must work the same way each time:

    penpot.py up                      start Docker and Penpot, wait, print the status
    penpot.py status                  is Penpot up, and is a browser tab connected?
    penpot.py boards                  list each page, its boards, and their sections
    penpot.py exec [CODE]             run JavaScript in the design file (execute_code)
    penpot.py export SHAPE OUT        save a board or shape as a PNG (export_shape)
    penpot.py call TOOL [JSON_ARGS]   call any MCP tool
    penpot.py login-js                print JavaScript that logs a browser tab in

SHAPE is a shape id, or a path of names with " > " between them, such as
"Desktop 1440 > Home > Hero". The first name is the page.

It needs Python 3 and Docker only. It reads the keys from `.env` of the private
Penpot repository and never prints them.

Exit codes: 0 done, 1 error, 2 wrong usage, 3 Penpot is up but no tab is connected.
"""

import argparse
import base64
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

PENPOT_URL = "http://localhost:9001"
FILE_NAME = os.environ.get("PENPOT_FILE_NAME", "Portfolio V4")
COMPOSE_PROJECT = os.environ.get("PENPOT_PROJECT", "penpot")

EXIT_ERROR = 1
EXIT_NOT_CONNECTED = 3

# The MCP server answers with this text when no browser tab has the file open.
NOT_CONNECTED_TEXT = "No Penpot instance connected"

NOT_CONNECTED_HELP = (
    "No browser tab is connected to Penpot's MCP server.\n"
    "Open the workspace URL below in your own browser tab and keep the tab open.\n"
    "See references/connect-tab.md in the penpot-design skill."
)


class PenpotError(Exception):
    """An error with a message that is ready to show."""

    def __init__(self, message, code=EXIT_ERROR):
        super().__init__(message)
        self.code = code


def run(cmd, **kwargs):
    """Run a command and capture its output as text."""
    return subprocess.run(cmd, capture_output=True, text=True, **kwargs)


# ---------------------------------------------------------------------------
# Where things are


def repo_root():
    """The checkout that holds the Makefile with the `penpot-*` targets."""
    here = run(["git", "rev-parse", "--show-toplevel"])
    if here.returncode == 0 and (Path(here.stdout.strip()) / "Makefile").exists():
        return Path(here.stdout.strip())
    # The script is at <repo>/.agents/skills/penpot-design/scripts/penpot.py.
    return Path(__file__).resolve().parents[4]


def penpot_dir():
    """The private Penpot repository. All git worktrees share one clone.

    This is the same rule as PENPOT_DIR in the root Makefile: the clone is next to
    the `.git` folder that every worktree shares.
    """
    if os.environ.get("PENPOT_DIR"):
        return Path(os.environ["PENPOT_DIR"])
    common = run(
        ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
        cwd=repo_root(),
    )
    if common.returncode != 0:
        raise PenpotError("error: cannot find the git repository. Run this inside portfolio-v4.")
    return (Path(common.stdout.strip()) / ".." / "penpot").resolve()


def read_env():
    """The keys of penpot/.env. Single quotes around a value are removed."""
    path = penpot_dir() / ".env"
    if not path.exists():
        raise PenpotError(
            f"error: {path} is missing. Run 'make penpot-clone' in portfolio-v4 first."
        )
    env = {}
    for line in path.read_text().splitlines():
        match = re.match(r"([A-Z0-9_]+)=(.*)", line)
        if not match:
            continue
        value = match.group(2)
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "'\"":
            value = value[1:-1]
        env[match.group(1)] = value
    return env


# ---------------------------------------------------------------------------
# Docker and Penpot


def docker_ready():
    return run(["docker", "info"]).returncode == 0


def start_docker(wait_seconds=120):
    """Start the Docker daemon if it is down. Docker Desktop is a user service."""
    if docker_ready():
        return
    print("Docker is not running. Starting Docker Desktop...", flush=True)
    started = run(["systemctl", "--user", "start", "docker-desktop"])
    if started.returncode != 0:
        # A plain Docker Engine is a system service. `-n` never asks for a password.
        started = run(["sudo", "-n", "systemctl", "start", "docker"])
    deadline = time.time() + wait_seconds
    while time.time() < deadline:
        if docker_ready():
            return
        time.sleep(2)
    raise PenpotError(
        "error: Docker did not start. Tried 'systemctl --user start docker-desktop'.\n"
        + (started.stderr.strip() or "No error text. Check 'docker info'.")
    )


def http_ok(url=PENPOT_URL, timeout=4):
    try:
        with urllib.request.urlopen(url, timeout=timeout) as response:
            return response.status == 200
    except (urllib.error.URLError, OSError):
        return False


def start_penpot(wait_seconds=240):
    """Run `make penpot-up` and wait until the web page answers."""
    if http_ok():
        return
    print("Penpot is not running. Starting it (about a minute)...", flush=True)
    made = run(["make", "-C", str(repo_root()), "penpot-up"])
    if made.returncode != 0:
        raise PenpotError("error: 'make penpot-up' failed:\n" + (made.stderr or made.stdout).strip())
    deadline = time.time() + wait_seconds
    while time.time() < deadline:
        if http_ok():
            return
        time.sleep(3)
    raise PenpotError(
        f"error: Penpot did not answer at {PENPOT_URL} after {wait_seconds} s. "
        "Run 'make penpot-logs' to see why."
    )


def workspace_url():
    """The URL that opens the design file. The ids come from the Penpot database."""
    container = run(
        [
            "docker", "ps", "-q",
            "--filter", f"label=com.docker.compose.project={COMPOSE_PROJECT}",
            "--filter", "label=com.docker.compose.service=penpot-postgres",
        ]
    ).stdout.split()
    if not container:
        return None
    # psql fills `:'name'` only for a query that it reads from a file or stdin.
    query = (
        "select p.team_id || ' ' || f.id from file f join project p on p.id = f.project_id "
        "where f.deleted_at is null and f.name = :'name' order by f.modified_at desc limit 1;"
    )
    found = run(
        ["docker", "exec", "-i", container[0], "psql", "-U", "penpot", "-d", "penpot",
         "-At", "-v", f"name={FILE_NAME}", "-f", "-"],
        input=query,
    )
    ids = found.stdout.split()
    if found.returncode != 0 or len(ids) != 2:
        return None
    return f"{PENPOT_URL}/#/workspace?team-id={ids[0]}&file-id={ids[1]}"


# ---------------------------------------------------------------------------
# MCP calls
#
# Penpot's MCP server keeps no session: each request is one HTTP POST with a
# JSON-RPC body. The answer is one JSON object, sometimes inside an event
# stream ("data: {...}" lines).


def mcp_request(method, params=None, timeout=180):
    key = read_env().get("PENPOT_MCP_KEY")
    if not key:
        raise PenpotError("error: PENPOT_MCP_KEY is empty in penpot/.env. See penpot/README.md.")
    body = {"jsonrpc": "2.0", "id": 1, "method": method}
    if params is not None:
        body["params"] = params
    request = urllib.request.Request(
        f"{PENPOT_URL}/mcp/stream?userToken={key}",
        data=json.dumps(body).encode(),
        headers={
            "Content-Type": "application/json",
            "Accept": "application/json, text/event-stream",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            raw = response.read().decode()
    except urllib.error.HTTPError as error:
        hint = " The MCP key may be old: see 'Common problems' in penpot/README.md." if error.code in (401, 403) else ""
        raise PenpotError(f"error: the MCP server answered HTTP {error.code}.{hint}")
    except (urllib.error.URLError, OSError) as error:
        raise PenpotError(f"error: cannot reach Penpot at {PENPOT_URL} ({error}). Run 'penpot.py up'.")

    answer = None
    for line in raw.splitlines():
        if line.startswith("data:"):
            answer = json.loads(line[5:].strip())
    if answer is None:
        answer = json.loads(raw)
    if "error" in answer:
        raise PenpotError("error: MCP: " + json.dumps(answer["error"]))
    return answer.get("result", {})


def call_tool(name, arguments=None, timeout=180):
    """Call one MCP tool. Returns (texts, images); an image is (mime type, bytes)."""
    result = mcp_request("tools/call", {"name": name, "arguments": arguments or {}}, timeout)
    texts, images = [], []
    for part in result.get("content", []):
        if part.get("type") == "text":
            texts.append(part.get("text", ""))
        elif part.get("type") == "image":
            images.append((part.get("mimeType", "image/png"), base64.b64decode(part["data"])))
    joined = "\n".join(texts)
    if NOT_CONNECTED_TEXT in joined:
        raise PenpotError(NOT_CONNECTED_HELP, EXIT_NOT_CONNECTED)
    if result.get("isError") or joined.startswith("Tool execution failed"):
        raise PenpotError(joined or f"error: the tool {name} failed with no text.")
    return texts, images


def tab_connected():
    """True when a browser tab has the file open and answers MCP calls."""
    try:
        call_tool("execute_code", {"code": "return penpot.currentPage.name"}, timeout=30)
        return True
    except PenpotError as error:
        if error.code == EXIT_NOT_CONNECTED:
            return False
        raise


# JavaScript that lists the pages, their boards, and the children of each board.
BOARDS_JS = """
const out = [];
for (const p of penpotUtils.getPages()) {
  const page = penpotUtils.getPageById(p.id);
  const item = (s) => ({ name: s.name, id: s.id, w: Math.round(s.width), h: Math.round(s.height) });
  out.push({ page: p.name, boards: page.root.children.map((b) => ({
    ...item(b), children: (b.children || []).map(item),
  })) });
}
return out;
"""

# JavaScript that follows a path of names from a page to one shape.
RESOLVE_JS = """
const path = %s;
const page = penpotUtils.getPageByName(path[0]);
if (!page) return { error: 'no page "' + path[0] + '"', have: penpotUtils.getPages().map((p) => p.name) };
let node = page.root;
for (const name of path.slice(1)) {
  const kids = node.children || [];
  const next = kids.find((c) => c.name === name);
  if (!next) return { error: 'no "' + name + '" in "' + (node.name || path[0]) + '"', have: kids.map((c) => c.name) };
  node = next;
}
return { id: node.id };
"""

UUID = re.compile(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}")


def run_js(code, timeout=180):
    """Run code in the design file and return its `result` value."""
    texts, _ = call_tool("execute_code", {"code": code}, timeout)
    return json.loads("\n".join(texts)).get("result")


def resolve_shape(shape, timeout=180):
    """Turn a path of names into a shape id. An id passes through unchanged."""
    if shape in ("page", "selection") or UUID.fullmatch(shape):
        return shape
    path = [part.strip() for part in shape.split(">")]
    found = run_js(RESOLVE_JS % json.dumps(path), timeout)
    if "error" in found:
        raise PenpotError(f"error: {found['error']}. It has: {', '.join(found['have'])}")
    return found["id"]


# ---------------------------------------------------------------------------
# Commands


def print_status():
    """Print the state. Returns the exit code."""
    if not docker_ready():
        print("Docker: not running. Run 'penpot.py up'.")
        return EXIT_ERROR
    if not http_ok():
        print("Penpot: not running. Run 'penpot.py up'.")
        return EXIT_ERROR
    url = workspace_url()
    print(f"Penpot: running at {PENPOT_URL}")
    print(f"Workspace URL of '{FILE_NAME}': {url or 'not found (is the file name right?)'}")
    if tab_connected():
        print("MCP tab: connected. The Penpot tools are ready.")
        return 0
    print("MCP tab: NOT connected.")
    print(NOT_CONNECTED_HELP)
    return EXIT_NOT_CONNECTED


def cmd_up(_args):
    start_docker()
    start_penpot()
    return print_status()


def cmd_status(_args):
    return print_status()


def cmd_call(args):
    arguments = json.loads(args.json_args) if args.json_args else {}
    texts, images = call_tool(args.tool, arguments, args.timeout)
    print("\n".join(texts))
    for index, (mime, data) in enumerate(images):
        if not args.out:
            print(f"[image {index}: {mime}, {len(data)} bytes. Pass --out FILE to save it.]")
            continue
        path = Path(args.out) if index == 0 else Path(f"{args.out}.{index}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        print(f"saved {path} ({mime}, {len(data)} bytes)")
    return 0


def cmd_exec(args):
    if args.file:
        code = Path(args.file).read_text()
    elif args.code:
        code = args.code
    else:
        code = sys.stdin.read()
    if not code.strip():
        raise PenpotError("error: no code. Pass it as an argument, with --file, or on stdin.", 2)
    texts, _ = call_tool("execute_code", {"code": code}, args.timeout)
    print("\n".join(texts))
    return 0


def cmd_boards(args):
    for page in run_js(BOARDS_JS, args.timeout):
        print(f"{page['page']}")
        for board in page["boards"]:
            print(f"  {board['name']}  ({board['w']}x{board['h']})  {board['id']}")
            if args.sections:
                for child in board["children"]:
                    print(f"    {child['name']}  ({child['w']}x{child['h']})  {child['id']}")
    return 0


def cmd_export(args):
    shape_id = resolve_shape(args.shape, args.timeout)
    arguments = {"shapeId": shape_id, "format": args.format, "mode": args.mode}
    texts, images = call_tool("export_shape", arguments, args.timeout)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    if images:
        out.write_bytes(images[0][1])
    elif args.format == "svg" and texts:
        out.write_text("\n".join(texts))
    else:
        raise PenpotError("error: export_shape returned no image:\n" + "\n".join(texts))
    print(f"saved {out.resolve()} ({out.stat().st_size} bytes)")
    return 0


def cmd_login_js(_args):
    """Print JavaScript that logs a browser tab in.

    The script logs in over HTTP and gets a session cookie. The JavaScript only
    sets that cookie, so the password never appears in the agent's session log.
    """
    env = read_env()
    email, password = env.get("PENPOT_LOGIN_EMAIL"), env.get("PENPOT_LOGIN_PASSWORD")
    if not email or not password:
        raise PenpotError(
            "error: PENPOT_LOGIN_EMAIL or PENPOT_LOGIN_PASSWORD is missing in penpot/.env.\n"
            "Ask the user for the Penpot password with a secret prompt, not in plain chat."
        )
    request = urllib.request.Request(
        f"{PENPOT_URL}/api/rpc/command/login-with-password",
        data=json.dumps({"email": email, "password": password}).encode(),
        headers={"Content-Type": "application/json", "Accept": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            cookies = response.headers.get_all("Set-Cookie") or []
    except urllib.error.HTTPError as error:
        raise PenpotError(
            f"error: Penpot refused the login in penpot/.env (HTTP {error.code}). "
            "The password may have changed."
        )
    except (urllib.error.URLError, OSError) as error:
        raise PenpotError(f"error: cannot reach Penpot at {PENPOT_URL} ({error}). Run 'penpot.py up'.")
    token = next(
        (m.group(1) for c in cookies if (m := re.match(r"auth-token=([^;]+)", c))), None
    )
    if not token:
        raise PenpotError("error: the login worked, but Penpot sent no auth-token cookie.")
    week = 7 * 24 * 3600
    print(f"document.cookie = 'auth-token={token}; path=/; max-age={week}; samesite=lax'; location.reload();")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--timeout", type=int, default=180, help="seconds to wait for one MCP call (default 180)")
    commands = parser.add_subparsers(dest="command", required=True)

    commands.add_parser("up", help="start Docker and Penpot, wait, print the status").set_defaults(run=cmd_up)
    commands.add_parser("status", help="print whether Penpot is up and a tab is connected").set_defaults(run=cmd_status)

    call = commands.add_parser("call", help="call any MCP tool")
    call.add_argument("tool", help="execute_code, export_shape, high_level_overview, or penpot_api_info")
    call.add_argument("json_args", nargs="?", help='the arguments as JSON, such as \'{"type": "Board"}\'')
    call.add_argument("--out", help="file to save a returned image to")
    call.set_defaults(run=cmd_call)

    boards = commands.add_parser("boards", help="list each page and its boards")
    boards.add_argument("--sections", action="store_true", help="also list the children of each board")
    boards.set_defaults(run=cmd_boards)

    execute = commands.add_parser("exec", help="run JavaScript in the design file")
    execute.add_argument("code", nargs="?", help="the code; without it and without --file, read stdin")
    execute.add_argument("--file", help="read the code from this file")
    execute.set_defaults(run=cmd_exec)

    export = commands.add_parser("export", help="save a board or shape as an image")
    export.add_argument("shape", help='a shape id, or a path of names such as "Desktop 1440 > Home > Hero"')
    export.add_argument("out", help="the file to write, such as before/hero-desktop.png")
    export.add_argument("--format", choices=["png", "svg"], default="png")
    export.add_argument("--mode", choices=["shape", "fill"], default="shape",
                        help="'fill' saves the image that fills the shape, at its full size")
    export.set_defaults(run=cmd_export)

    commands.add_parser("login-js", help="print JavaScript that logs a browser tab in").set_defaults(run=cmd_login_js)

    args = parser.parse_args()
    try:
        return args.run(args)
    except PenpotError as error:
        print(error, file=sys.stderr)
        if error.code == EXIT_NOT_CONNECTED:
            print(f"Workspace URL: {workspace_url()}", file=sys.stderr)
        return error.code


if __name__ == "__main__":
    sys.exit(main())
