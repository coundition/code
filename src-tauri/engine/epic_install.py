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


if __name__ == '__main__':
    program = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'legendary')
    cache = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    sys.path[1:1] = [os.path.join(cache, 'legendary', 'vendored'), program]
    use_every_server()
    sys.argv[0] = program
    sys.stdout = sys.stderr
    runpy.run_path(program, run_name='__main__')
