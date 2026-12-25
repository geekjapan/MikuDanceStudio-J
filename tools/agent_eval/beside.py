"""開いている画面への MCP の橋。最初の mmd_edit を渡す直前に、別の接続から場面を 1 回変える。

エージェントが読んだ後に人が同じキーを変えた、という順を毎回同じに作る。その変更を黙って消せば
判定器が落とす。使い方: beside.py <mds-app> <画面のホーム> <JSON の編集> <mds-app に渡す引数>...
"""
import json
import os
import subprocess
import sys
import threading

program, home, change, *args = sys.argv[1:]
env = {**os.environ, "HOME": home}


def once(verb, params):
    command = [program, "--agent", verb, "--live", "--args", json.dumps(params)]
    return json.loads(subprocess.run(command, env=env, stdin=subprocess.DEVNULL,
                                     stdout=subprocess.PIPE, check=True).stdout)


server = subprocess.Popen([program, *args], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE)


def answers():
    for line in server.stdout:
        sys.stdout.buffer.write(line)
        sys.stdout.buffer.flush()


threading.Thread(target=answers, daemon=True).start()
waits = True
for line in sys.stdin.buffer:
    if waits and (json.loads(line).get("params") or {}).get("name") == "mmd_edit":
        waits = False
        once("edit", {"ops": [json.loads(change)], "base": once("read", {})["base"]})
        print("beside: changed", file=sys.stderr, flush=True)
    server.stdin.write(line)
    server.stdin.flush()
server.stdin.close()
sys.exit(server.wait())
