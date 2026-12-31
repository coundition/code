import logging
import os
import sys
from types import SimpleNamespace

from save_files import answer, fingerprint, folders, locate, not_supported, scan

EMPTY = 'aadd86936a80ee8a369579c3926f1b3c'
CONFIG = 'https://remote-config.gog.com/components/galaxy_client/clients/{}?component_version=2.0.45'
OWN_FOLDER = '<?APPLICATION_DATA_LOCAL?>/GOG.com/Galaxy/Applications/{}/Storage/Shared/Files'


def raise_for_status(response, *_, **__):
    if response.status_code != 404 or response.request.method != 'GET':
        response.raise_for_status()


def locations(session, client_id, profile, install):
    reply = session.get(CONFIG.format(client_id))
    if reply.status_code == 404:
        return {}
    reply.raise_for_status()
    storage = reply.json()['content'].get('Windows', {}).get('cloudStorage', {})
    if not storage.get('enabled'):
        return {}
    places = folders(profile)
    words = {
        '<?install?>': install,
        '<?documents?>': places['documents'],
        '<?saved_games?>': places['saved'],
        '<?application_data_local?>': places['local'],
        '<?application_data_local_low?>': places['locallow'],
        '<?application_data_roaming?>': places['roaming'],
        '<?application_support?>': places['roaming'],
    }
    listed = storage.get('locations') or [{'name': '__default', 'location': OWN_FOLDER.format(client_id)}]
    found = {place['name']: locate(place['location'], words, profile, install) for place in listed}
    unclear = any(folder in (None, profile, install) or '/' in name or name.startswith('..') for name, folder in found.items())
    return {} if unclear else found


class Saves:
    def __init__(self, storage, roots):
        self.storage = storage
        self.roots = roots

    def open(self, name, folder):
        self.storage.cloud_save_dir_name = name
        self.storage.sync_path = folder
        self.storage.is_in_our_dir = lambda file: file['name'].startswith(f'{name}/') and file['hash'] != EMPTY

    def cloud(self, name, folder):
        self.open(name, folder)
        return {file.relative_path: file for file in self.storage.get_cloud_files_list()}

    def local(self, folder):
        from gogdl.saves import SyncFile

        found = {name: SyncFile(name, path) for name, path in scan(folder).items()}
        for file in found.values():
            file.get_file_metadata()
        return {name: file for name, file in found.items() if file.md5 != EMPTY}

    def look(self):
        files, here, there, times = {}, [], [], [0]
        for name, folder in self.roots.items():
            files[name] = scan(folder)
            here += [[f'{name}/{inner}', file.md5] for inner, file in self.local(folder).items()]
            for inner, file in self.cloud(name, folder).items():
                there.append([f'{name}/{inner}', file.md5])
                times.append(file.update_ts or 0)
        answer(self.roots, files, fingerprint(there), max(times), bool(here) and sorted(here) == sorted(there))

    def fetch(self, target):
        for name in self.roots:
            folder = os.path.join(target, name)
            for file in self.cloud(name, folder).values():
                inside = os.path.normpath(file.absolute_path).startswith(folder + '/')
                if not inside:
                    raise SystemExit('[Saves] ERROR: The cloud lists a file outside the save folder.')
                self.storage.download_file(file)

    def upload(self):
        for name, folder in self.roots.items():
            here, there = self.local(folder), self.cloud(name, folder)
            for inner, file in here.items():
                if inner not in there or there[inner].md5 != file.md5:
                    self.storage.upload_file(file)
            for inner in there.keys() - here.keys():
                self.storage.delete_file(there[inner])


def main(_, account, action, game_id, profile, install, target=None):
    program = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'gogdl')
    cache = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    sys.path[1:1] = [os.path.join(cache, 'heroic_gogdl', 'vendored'), program]
    from gogdl import api, auth, saves

    logging.basicConfig(format='[%(name)s] %(levelname)s: %(message)s', level=logging.INFO)
    sign_in = auth.AuthorizationManager(account)
    storage = saves.CloudStorageManager(api.ApiHandler(sign_in), sign_in)
    storage.arguments = SimpleNamespace(id=game_id, platform='windows')
    try:
        storage.client_id, storage.client_secret = storage.get_auth_ids()
    except (KeyError, IndexError):
        return not_supported()
    roots = locations(storage.session, storage.client_id, profile, install)
    if not roots:
        return not_supported()
    storage.session.hooks['response'].append(raise_for_status)
    storage.get_auth_token()
    found = Saves(storage, roots)
    if action == 'fetch':
        found.fetch(target)
    if action == 'upload':
        found.upload()
    found.look()


if __name__ == '__main__':
    main(*sys.argv[1:])
