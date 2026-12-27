import os
import sys
import time
from threading import Lock, Thread

SECONDS = 1.2
THREADS = 16
WORTH_TESTING = 200 * 1024 * 1024


def speed(server, paths):
    import requests

    received = 0
    lock = Lock()
    end = time.monotonic() + SECONDS

    def fetch(own):
        nonlocal received
        session = requests.Session()
        for path in own:
            try:
                with session.get(f'{server}/{path}', timeout=SECONDS, stream=True) as answer:
                    answer.raise_for_status()
                    for part in answer.iter_content(65536):
                        if time.monotonic() > end:
                            return
                        with lock:
                            received += len(part)
            except requests.RequestException:
                return

    for index in range(THREADS):
        Thread(target=fetch, args=(paths[index::THREADS],), daemon=True).start()
    time.sleep(SECONDS)
    return received


def fastest(servers, paths):
    results = {server: speed(server, paths[index::len(servers)]) for index, server in enumerate(servers)}
    return max(results, key=results.get) if any(results.values()) else None


def main(program, game_id):
    cache = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    sys.path[:0] = [os.path.join(cache, 'legendary', 'vendored'), program]
    from legendary.core import LegendaryCore

    core = LegendaryCore()
    if not core.login():
        return
    game = core.get_game(game_id, platform='Windows')
    data, servers, signed, _, secrets = core.get_cdn_manifest(game, 'Windows')
    manifest = core.load_manifest(data)
    if signed or len(servers) < 2 or not manifest.decrypt(secrets):
        return
    chunks = sorted(manifest.chunk_data_list.elements, key=lambda chunk: -chunk.file_size)
    if sum(chunk.file_size for chunk in chunks) < WORTH_TESTING:
        return
    server = fastest(servers, [chunk.path for chunk in chunks])
    if server:
        print(server.split('/')[2], flush=True)


if __name__ == '__main__':
    main(*sys.argv[1:])
