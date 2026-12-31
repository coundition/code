import hashlib
import json
import os

PROFILE = {
    'local': 'AppData/Local',
    'locallow': 'AppData/LocalLow',
    'roaming': 'AppData/Roaming',
    'documents': 'Documents',
    'saved': 'Saved Games',
    'profile': '',
}


def existing_case(base, parts):
    path = base
    for part in parts:
        exact = os.path.join(path, part)
        if not os.path.lexists(exact) and os.path.isdir(path):
            part = next((name for name in os.listdir(path) if name.lower() == part.lower()), part)
        path = os.path.join(path, part)
    return path


def locate(template, words, profile, install):
    parts = [words.get(part.lower(), part) for part in template.replace('\\', '/').split('/') if part]
    if not parts or any(mark in part for part in parts for mark in '{}%<>?'):
        return None
    path = os.path.normpath('/'.join(parts))
    for base in (profile, install):
        if base and (path == base or path.startswith(base + '/')):
            inner = os.path.relpath(path, base)
            return base if inner == '.' else existing_case(base, inner.split('/'))
    return None


def folders(profile):
    return {name: os.path.normpath(os.path.join(profile, folder)) for name, folder in PROFILE.items()}


def scan(root, wanted=lambda name: True):
    found = {}
    for folder, _, names in os.walk(root):
        for name in names:
            path = os.path.join(folder, name)
            inner = os.path.relpath(path, root)
            if os.path.isfile(path) and not os.path.islink(path) and wanted(inner):
                found[inner] = path
    return found


def checksum(path):
    digest = hashlib.sha1()
    with open(path, 'rb') as data:
        while block := data.read(1 << 20):
            digest.update(block)
    return digest.hexdigest()


def fingerprint(pairs):
    pairs = sorted(pairs)
    return hashlib.sha1(json.dumps(pairs).encode()).hexdigest() if pairs else ''


def answer(roots, files, cloud, cloud_time, same):
    everything = [(name, inner, path) for name, found in files.items() for inner, path in found.items()]
    print(json.dumps({
        'supported': True,
        'roots': roots,
        'files': [{'root': name, 'path': inner} for name, inner, _ in everything],
        'local': fingerprint([f'{name}/{inner}', checksum(path)] for name, inner, path in everything),
        'local_time': int(max((os.path.getmtime(path) for *_, path in everything), default=0)),
        'cloud': cloud,
        'cloud_time': int(cloud_time),
        'same': same,
    }), flush=True)


def not_supported():
    print(json.dumps({'supported': False}), flush=True)
