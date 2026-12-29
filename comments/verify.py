"""Check the published index, package identities, icons and comment declarations."""
import json
from pathlib import Path
import subprocess
import zipfile

from build import ROOT, SOURCES


def verify():
    feed = json.loads((ROOT / 'index.json').read_bytes())
    assert feed == json.loads((ROOT / 'index.min.json').read_bytes())
    items = feed['sources']
    assert len(items) == len(SOURCES)
    assert {s['id'] for s in items} == {'zh.' + name for name in SOURCES}
    for item in items:
        source = item['id']
        stem = f"{source}-v{item['version']}"
        assert item['version'] == SOURCES[source[3:]][1]
        assert item['downloadURL'] == f'sources/{stem}.aix'
        assert item['iconURL'] == f'icons/{stem}.png'
        package = ROOT / item['downloadURL']
        subprocess.run(['aidoku', 'verify', package], check=True)
        with zipfile.ZipFile(package) as archive:
            assert archive.testzip() is None
            for member in archive.namelist():
                assert Path(member).parent == Path('Payload')
                assert Path(member).suffix in ('.png', '.wasm', '.json', '.webp', '.jpg')
            doc = json.loads(archive.read('Payload/source.json'))
            assert doc['config']['mangaComments'] == 'pageDescription.v1'
            for key in ['id', 'name', 'version', 'languages', 'contentRating', 'minAppVersion']:
                assert doc['info'].get(key) == item.get(key)
            assert archive.read('Payload/icon.png') == (ROOT / item['iconURL']).read_bytes()
            wasm = archive.read('Payload/main.wasm')
            assert wasm.startswith(b'\0asm') and b'get_page_description' in wasm
            assert b'aidoku.mangaComments.v1' in wasm
    print(f"Verified {len(items)} sources")


if __name__ == '__main__':
    verify()
