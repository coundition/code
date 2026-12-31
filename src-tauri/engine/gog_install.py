import hashlib
import os
import runpy
import sys


def check_files_first():
    from found_files import Found, write_list
    from gogdl.dl import dl_utils
    from gogdl.dl.managers.task_executor import ExecutingManager
    from gogdl.dl.objects import v1

    setup = ExecutingManager.setup

    def found(manager, file):
        support = 'support' in file.flags
        path = dl_utils.get_case_insensitive_name(os.path.join(manager.support if support else manager.path, file.path))
        if isinstance(file, v1.File):
            pieces, checksum = [(file.size, file.hash)] if file.size else [], file.hash
        else:
            pieces = [(chunk['size'], chunk['md5']) for chunk in file.chunks]
            checksum = file.md5 or file.sha256 or (pieces[0][1] if pieces else None)
        return Found(f"{checksum}:{'support' if support else ''}:{file.path}", path, pieces)

    def checked_setup(self):
        if not os.path.exists(self.resume_file):
            write_list(self.resume_file, [found(self, file) for file in self.diff.new + self.diff.redist], 'md5')
        return setup(self)

    ExecutingManager.setup = checked_setup


class Counting:
    def __init__(self):
        self.meter = None

    def expect(self, files):
        from found_files import Meter

        sizes = [sum(chunk['size'] for chunk in file.chunks) if hasattr(file, 'chunks') else getattr(file, 'size', 0) for file in files]
        self.meter = Meter(sum(size or 0 for size in sizes))

    def md5(self):
        meter, digest = self.meter, hashlib.md5()

        class Digest:
            hexdigest = digest.hexdigest

            def update(self, data):
                digest.update(data)
                meter.add(len(data))

        return Digest()


def tell_how_much_is_checked():
    from gogdl.dl.managers import v1, v2

    for module in (v1, v2):
        counting = Counting()
        module.hashlib = counting
        difference = getattr(module, module.__name__.rpartition('.')[2]).ManifestDiff
        difference.compare = classmethod(counted(difference.compare, counting))


def counted(compare, counting):
    def compared(_, *args):
        result = compare(*args)
        counting.expect(result.new)
        return result

    return compared


if __name__ == '__main__':
    program = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'gogdl')
    cache = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    sys.path[1:1] = [os.path.join(cache, 'heroic_gogdl', 'vendored'), program]
    if 'repair' in sys.argv:
        tell_how_much_is_checked()
    else:
        check_files_first()
    sys.argv[0] = program
    runpy.run_path(program, run_name='__main__')
