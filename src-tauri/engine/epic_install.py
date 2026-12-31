import os
import runpy
import sys


def use_every_server():
    from epic_worker import Manager
    from legendary import core

    ask = core.LegendaryCore.get_cdn_manifest

    def get_cdn_manifest(self, *args, **options):
        answer = ask(self, *args, **options)
        _, servers, signed, *_ = answer
        Manager.found = [] if signed else servers
        return answer

    core.LegendaryCore.get_cdn_manifest = get_cdn_manifest
    core.DLManager = Manager


def tell_how_much_is_checked():
    from found_files import Meter
    from legendary import cli
    from legendary.lfs import utils

    check = utils.validate_files

    def validate_files(base, files, *args, **options):
        paths = [os.path.join(base, name) for name, _ in files]
        meter = Meter(sum(os.path.getsize(path) for path in paths if os.path.isfile(path)))
        for result in check(base, files, *args, **options):
            meter.add(result[3])
            yield result

    cli.validate_files = validate_files
    cli.stdout = utils.stdout = open(os.devnull, 'w', encoding='utf-8')


if __name__ == '__main__':
    program = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'legendary')
    cache = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    sys.path[1:1] = [os.path.join(cache, 'legendary', 'vendored'), program]
    use_every_server()
    sys.argv[0] = program
    sys.stdout = sys.stderr
    if '--repair' in sys.argv:
        tell_how_much_is_checked()
    runpy.run_path(program, run_name='__main__')
