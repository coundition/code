import logging
import os
import time

import requests
from found_files import Found, write_list
from legendary.downloader.mp import manager
from legendary.downloader.mp.workers import DLWorker
from urllib3.exceptions import HTTPError

NO_ANSWER = 5
SLOWEST = 4
EVERYONE_FAILED_WAIT = 2


class Session(requests.Session):
    __attrs__ = [*requests.Session.__attrs__, 'servers']

    def __init__(self):
        super().__init__()
        self.servers = []
        self.usual = NO_ANSWER

    def __setstate__(self, state):
        super().__setstate__(state)
        self.usual = NO_ANSWER

    def get(self, url, **options):
        first = next((server for server in self.servers if url.startswith(server + '/')), None)
        if not first:
            return super().get(url, **options)
        path = url[len(first):]
        for _ in range(len(self.servers)):
            try:
                return self.fetch(self.servers[0] + path)
            except (requests.RequestException, HTTPError) as error:
                problem = error
                self.switch(type(error).__name__)
        time.sleep(EVERYONE_FAILED_WAIT)
        raise problem

    def fetch(self, url):
        begun = time.monotonic()
        limit = max(NO_ANSWER, self.usual * SLOWEST)
        with super().get(url, timeout=NO_ANSWER, stream=True) as answer:
            answer.raise_for_status()
            body = bytearray()
            while piece := answer.raw.read1(65536, decode_content=True):
                body += piece
                if time.monotonic() - begun > limit:
                    self.usual *= 2
                    raise requests.Timeout('This part is far slower than the ones before it')
            answer._content = bytes(body)
        spent = time.monotonic() - begun
        self.usual = self.usual * 0.8 + spent * 0.2
        return answer

    def switch(self, reason):
        if len(self.servers) < 2:
            return
        self.servers.append(self.servers.pop(0))
        host = self.servers[0].split('/')[2]
        logging.getLogger('Servers').warning(f'Selected CDN: {host} (switched after {reason})')


class Worker(DLWorker):
    servers = []

    def __init__(self, *args, **options):
        super().__init__(*args, **options)
        session = Session()
        session.headers.update(self.session.headers)
        session.servers = list(self.servers)
        self.session = session


class Manager(manager.DLManager):
    found = []

    def __init__(self, download_dir, base_url, *args, **options):
        super().__init__(download_dir, base_url, *args, **options)
        others = [server for server in self.found if server != base_url]
        self.servers = [base_url, *others] if base_url in self.found else []

    def run_analysis(self, manifest, old_manifest=None, **options):
        if self.resume_file and not old_manifest and not os.path.exists(self.resume_file):
            files = []
            for file in manifest.file_manifest_list.elements:
                checksum = file.sha_hash.hex()
                pieces = [(file.file_size, checksum)] if file.file_size else []
                files.append(Found(f'{checksum}:{file.filename}', os.path.join(self.dl_dir, file.filename), pieces))
            write_list(self.resume_file, files, 'sha1')
        return super().run_analysis(manifest, old_manifest, **options)

    def run_real(self):
        Worker.servers = self.servers
        manager.DLWorker = Worker
        try:
            super().run_real()
        except KeyboardInterrupt:
            for queue in (self.dl_worker_queue, self.writer_queue, self.dl_result_q, self.writer_result_q, self.signed_chunks_q):
                if queue:
                    queue.cancel_join_thread()
            raise
