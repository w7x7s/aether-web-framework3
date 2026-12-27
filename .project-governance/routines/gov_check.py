import subprocess, sys, os
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
py = sys.executable
tool = os.path.join(root, ".project-governance", "tools", "project_governance_bootstrap.py")
cmds = [[py, "-B", tool, "validate"], [py, "-B", tool, "status"]]
ok = True
for cmd in cmds:
    print("$", " ".join(cmd))
    r = subprocess.run(cmd, cwd=root)
    if r.returncode != 0: ok = False
sys.exit(0 if ok else 1)
