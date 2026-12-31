import hashlib
import logging
import os
from collections import namedtuple

BLOCK = 1 << 20

Found = namedtuple('Found', 'line path pieces')


class Meter:
    def __init__(self, total):
        self.total = total
        self.done = 0
        self.told = -1

    def add(self, size):
        self.done += size
        percent = min(self.done * 100 // max(self.total, 1), 100)
        if percent != self.told:
            self.told = percent
            logging.getLogger('Check').info(f'Checked: {percent}%')


def size_of(file):
    return sum(size for size, _ in file.pieces)


def is_whole(file, algorithm, meter):
    with open(file.path, 'rb') as data:
        for size, expected in file.pieces:
            digest = hashlib.new(algorithm)
            while size and (block := data.read(min(size, BLOCK))):
                digest.update(block)
                meter.add(len(block))
                size -= len(block)
            if size or digest.hexdigest() != expected:
                return False
    return True


def readable(file, algorithm, meter):
    try:
        return is_whole(file, algorithm, meter)
    except OSError:
        return False


def write_list(target, files, algorithm):
    files = [file for file in files if file.pieces]
    there = [file for file in files if os.path.isfile(file.path) and os.path.getsize(file.path) == size_of(file)]
    if not there:
        return
    meter = Meter(sum(map(size_of, there)))
    whole = [file for file in there if readable(file, algorithm, meter)]
    if len(whole) == len(files):
        whole.remove(min(whole, key=size_of))
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target + '.part', 'w', encoding='utf-8') as lines:
        lines.writelines(file.line + '\n' for file in whole)
    os.replace(target + '.part', target)
