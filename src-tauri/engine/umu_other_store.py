import os
import runpy
import sys
from importlib import import_module


def hide_steam(app_id):
    launcher = import_module('umu.umu_run')
    run = launcher.run_command

    def run_command(command):
        os.environ['SteamAppId'] = app_id
        return run(command)

    launcher.run_command = run_command


if __name__ == '__main__':
    app_id, program = sys.argv[1:3]
    sys.path.insert(0, program)
    hide_steam(app_id)
    sys.argv[:] = sys.argv[2:]
    runpy.run_path(program, run_name='__main__')
