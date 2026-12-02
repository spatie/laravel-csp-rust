#!/usr/bin/env python3
"""Configure the generated repository without publishing or changing existing protections."""

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "spatie/laravel-csp-rust"
CRATE = "spatie-laravel-csp"
POLICY = {"protected_branches": False, "custom_branch_policies": True}


def api(path, method="GET", body=None, missing_ok=False):
    command = ["gh", "api", "--method", method, path]
    if body is not None:
        command += ["--input", "-"]
    result = subprocess.run(
        command,
        input=json.dumps(body) if body is not None else None,
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode:
        status = re.search(r"HTTP (\d+)", result.stderr)
        if missing_ok and status and status[1] == "404":
            return None
        detail = f" (HTTP {status[1]})" if status else ""
        raise ValueError(f"GitHub API refused {method} {path}{detail}.")
    return json.loads(result.stdout)


def setup():
    if "{" in REPOSITORY or REPOSITORY.lower() in {
        "spatie/package-skeleton-rust",
        "spatie/package-template-laravel-rust",
    }:
        raise ValueError(
            "Configure a generated package first; do not change the skeleton repository."
        )
    if not shutil.which("gh"):
        raise ValueError(
            "Install GitHub CLI from https://cli.github.com/ and run gh auth login."
        )
    remote = subprocess.run(
        ["git", "remote", "get-url", "origin"], cwd=ROOT, capture_output=True, text=True
    )
    match = re.fullmatch(
        r"(?:https://github\.com/|git@github\.com:|ssh://git@github\.com/)([^/]+/[^/]+?)(?:\.git)?/?",
        remote.stdout.strip(),
    )
    if remote.returncode or not match or match[1].lower() != REPOSITORY.lower():
        raise ValueError(
            f"Origin must point to https://github.com/{REPOSITORY}. No GitHub settings changed."
        )
    repository = api(f"repos/{REPOSITORY}")
    if repository["full_name"].lower() != REPOSITORY.lower():
        raise ValueError(
            "GitHub resolved a different repository. No GitHub settings changed."
        )
    desired = {"has_discussions": True, "has_projects": False, "has_wiki": False}
    if any(repository[key] != value for key, value in desired.items()):
        api(f"repos/{REPOSITORY}", "PATCH", desired)
    repository = api(f"repos/{REPOSITORY}")
    if any(repository[key] != value for key, value in desired.items()):
        raise ValueError("Repository feature settings could not be verified.")
    print("Verified Discussions enabled; Projects and Wiki disabled.")

    path = f"repos/{REPOSITORY}/environments/release"
    environment = api(path, missing_ok=True)
    if environment is None:
        api(
            path,
            "PUT",
            {
                "wait_timer": 0,
                "prevent_self_review": False,
                "reviewers": [{"type": "User", "id": 483853}],
                "can_admins_bypass": False,
                "deployment_branch_policy": POLICY,
            },
        )
        api(path + "/deployment-branch-policies", "POST", {"name": "v*", "type": "tag"})
    environment = api(path)
    policies = api(path + "/deployment-branch-policies")
    reviewers = [
        rule
        for rule in environment.get("protection_rules", [])
        if rule["type"] == "required_reviewers"
    ]
    if not (
        environment.get("can_admins_bypass") is False
        and environment.get("deployment_branch_policy") == POLICY
        and any(
            any(
                reviewer["type"] == "User" and reviewer["reviewer"]["id"] == 483853
                for reviewer in rule["reviewers"]
            )
            for rule in reviewers
        )
        and policies.get("total_count") == 1
        and len(policies.get("branch_policies", [])) == 1
        and policies["branch_policies"][0]["name"] == "v*"
        and policies["branch_policies"][0]["type"] == "tag"
    ):
        raise ValueError(
            "Existing release protections do not match. They were not overwritten; ask an administrator to review them."
        )
    print(
        "Verified release environment: reviewer freekmurze, no admin bypass, only v* tags."
    )


def main():
    status = 0
    try:
        setup()
    except (OSError, ValueError) as error:
        print(f"GitHub setup incomplete: {error}", file=sys.stderr)
        status = 1
    print(f"\nGitHub settings: https://github.com/{REPOSITORY}/settings")
    print(f"Release environment: https://github.com/{REPOSITORY}/settings/environments")
    if status:
        print(
            "Authenticate gh with repository Administration write access (and organization approval if required), then run python3 scripts/setup-github.py again."
        )
        print(
            "If release already exists, review it manually: reviewer freekmurze (483853), no admin bypass, custom deployment policy with exactly one tag rule v* and no branch rules."
        )
    print("\nRemaining release steps (this script never publishes):")
    print(
        f"1. Review Cargo.toml and cargo package --list; require green CI at https://github.com/{REPOSITORY}/actions/workflows/ci.yml."
    )
    print(
        "2. Obtain explicit authorization for the first stable manual crates.io publication. If Cargo.toml has publish = false, remove it only when authorized. Use your local crates.io token for that initial publication, never a GitHub Actions secret."
    )
    print(
        f"3. After the crate exists, open https://crates.io/crates/{CRATE}/settings and add a GitHub trusted publisher:"
    )
    owner, repository = REPOSITORY.split("/", 1)
    print(
        f"   Owner: {owner}; repository: {repository}; workflow: release.yml; environment: release."
    )
    print(
        "4. Future authorized releases must be the next stable patch on main. The generated workflow rejects major/minor bumps. See docs/releasing.md."
    )
    return status


if __name__ == "__main__":
    sys.exit(main())
