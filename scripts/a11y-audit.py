#!/usr/bin/env python3
"""Check the accessibility tree Rune builds for headless scenes.

    cargo build -p gallery -p site
    scripts/a11y-audit.py target/debug/gallery $(target/debug/gallery --list-scenes)
    scripts/a11y-audit.py target/debug/site home button dialog

Fails (exit 1) when a scene has an interactive control or a dialog with no accessible name, or a
checked/selected state on a node whose role does not take one. This is the tree a desktop screen
reader gets (UI Automation, NSAccessibility, AT-SPI); the browser keeps a thinner copy of it.
"""
import json, subprocess, sys, tempfile, os

# AccessKit's role names, as `--tree` prints them.
CONTROLS = {'button', 'check-box', 'switch', 'radio-button', 'tab', 'menu-item', 'slider', 'text-input',
            'multiline-text-input', 'combo-box', 'link', 'list-box-option', 'menu-item-check-box', 'menu-item-radio'}
NEEDS_NAME = CONTROLS | {'dialog', 'alert-dialog'}
TAKES_STATE = CONTROLS | {'grid-cell'}
STATES = {'checked', 'unchecked', 'mixed', 'selected', 'pressed'}


def walk(node):
    yield node
    for child in node.get('children', []):
        yield from walk(child)


def main(binary, scenes):
    problems = []
    for scene in scenes:
        out = os.path.join(tempfile.gettempdir(), f'a11y-{scene}.json')
        if os.path.exists(out):
            os.remove(out)  # never read an older run's tree
        run = subprocess.run([binary, '--tree', out, '--scene', scene, '--size', '980x1400'], capture_output=True, text=True)
        if run.returncode != 0:
            problems.append(f'{scene}: {binary} failed: {run.stderr.strip().splitlines()[-1:] or run.returncode}')
            continue
        try:
            tree = json.load(open(out))['accessibility']
        except (OSError, ValueError, KeyError):
            problems.append(f'{scene}: no accessibility tree')
            continue
        for node in walk(tree):
            role, states = node.get('role'), node.get('states') or []
            if role in NEEDS_NAME and not node.get('name'):
                problems.append(f'{scene}: {role} at {[round(v) for v in node.get("bounds", [])]} has no name')
            if STATES & set(states) and role not in TAKES_STATE:
                problems.append(f'{scene}: {role} has state {states} but is not a control')
    for p in problems:
        print(p)
    print(f'{len(scenes)} scenes, {len(problems)} problems')
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1], sys.argv[2:]))
