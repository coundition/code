import logging
import os
import subprocess
import sys
from datetime import timezone

from save_files import answer, checksum, folders, locate, not_supported, scan


class Strict(logging.Handler):
    def __init__(self):
        super().__init__(logging.WARNING)
        self.problem = None

    def emit(self, record):
        self.problem = self.problem or record.getMessage()


def raise_for_status(response, *_, **__):
    response.raise_for_status()


class Saves:
    def __init__(self, core, game_id, profile, install):
        self.core = core
        self.game_id = game_id
        self.custom = core.lgd.get_game_meta(game_id).metadata.get('customAttributes', {})
        self.include = self.patterns('CloudIncludeList')
        self.exclude = self.patterns('CloudExcludeList')
        self.folder = self.find_folder(profile, install)

    def value(self, name):
        return self.custom.get(name, {}).get('value') or ''

    def patterns(self, name):
        return [part.strip() for part in self.value(name).split(',') if part.strip()]

    def find_folder(self, profile, install):
        places = folders(profile)
        words = {
            '{appdata}': places['local'],
            '{userdir}': places['documents'],
            '{userprofile}': profile,
            '{usersavedgames}': places['saved'],
            '{installdir}': install,
            '{epicid}': self.core.lgd.userdata['account_id'],
        }
        folder = locate(self.value('CloudSaveFolder'), words, profile, install)
        whole_place = folder in (profile, install) and not self.include
        return None if whole_place else folder

    def wanted(self, name):
        from legendary.utils.savegame_helper import _filename_matches

        if self.include:
            return _filename_matches(name, self.include)
        return not (self.exclude and _filename_matches(name, self.exclude))

    def latest(self):
        return max(self.core.get_save_games(self.game_id), key=lambda save: save.datetime, default=None)

    def cloud_files(self, save):
        links = self.core.egs.get_user_cloud_saves(self.game_id, manifests=True)['files']
        reply = self.core.egs.unauth_session.get(links[save.filename]['readLink'])
        reply.raise_for_status()
        files = self.core.load_manifest(reply.content).file_manifest_list.elements
        return {file.filename: file.sha_hash.hex() for file in files if self.wanted(file.filename)}

    def look(self):
        files = scan(self.folder, self.wanted)
        save = self.latest()
        same = bool(save and files) and self.cloud_files(save) == {name: checksum(path) for name, path in files.items()}
        time = save.datetime.replace(tzinfo=timezone.utc).timestamp() if save else 0
        answer({'': self.folder}, {'': files}, save.manifest_name if save else '', time, same)

    def fetch(self, target):
        save = self.latest()
        if not save:
            raise SystemExit('[Saves] ERROR: There are no saves in the cloud.')
        strict = Strict()
        logging.getLogger('Core').addHandler(strict)
        self.core.download_saves(self.game_id, manifest_name=save.manifest_name, save_dir=target)
        if strict.problem:
            raise SystemExit(f'[Saves] ERROR: {strict.problem}')

    def upload(self):
        self.core.egs.unauth_session.hooks['response'].append(raise_for_status)
        self.core.upload_save(self.game_id, self.folder)


def main(action, game_id, profile, install, target=None):
    program = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'legendary')
    cache = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    vendored = os.path.join(cache, 'legendary', 'vendored')
    if not os.path.isdir(vendored):
        subprocess.run([sys.executable, program, '--version'], stdout=subprocess.DEVNULL)
    sys.path[1:1] = [vendored, program]
    from legendary.core import LegendaryCore

    logging.basicConfig(format='[%(name)s] %(levelname)s: %(message)s', level=logging.INFO)
    core = LegendaryCore()
    saves = Saves(core, game_id, profile, install)
    if not saves.folder:
        return not_supported()
    if not core.login():
        raise SystemExit('Login failed')
    if action == 'fetch':
        saves.fetch(target)
    if action == 'upload':
        saves.upload()
    saves.look()


if __name__ == '__main__':
    main(*sys.argv[1:])
