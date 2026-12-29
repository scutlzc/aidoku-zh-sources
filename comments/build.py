"""Rebuild the optional comment feed from pinned, unmodified source checkouts."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parent
PINS = {
    'community': '702aa4dd032e2a4a5b61a6c4b0f79afc98b19090',
    'blue': 'db2ddc6537d1126cad23224871eb2c37e757ae42',
    'repo': 'b4641d157cc26785f016aade4f569c1c2d91fc0c',
}
# upstream, release, adapter
SOURCES = {
    'bilicomic': ('repo', 7, 'reviews'),
    'bilimanga': ('community', 7, 'reviews'),
    'bilinovel': ('community', 4, 'reviews'),
    'boylove': ('community', 14, 'boylove'),
    'copymanga': ('community', 25, None),
    'freexcomic': ('community', 2, 'posts'),
    'ho5ho': ('blue', 6, 'wordpress'),
    'jmcomic': ('community', 5, 'jm'),
    'komiic': ('community', 6, 'komiic'),
    'komiic2': ('blue', 4, 'komiic'),
    'linovelib': ('blue', 5, 'reviews'),
    'manhuabika': ('repo', 3, 'pica'),
    'manhuagui': ('community', 13, 'mhg'),
    'manwa': ('blue', 3, 'manwa'),
    'mkzhan': ('repo', 3, 'mk'),
    'msxhm': ('blue', 12, 'posts'),
    'noy1': ('repo', 5, 'noy'),
    'noyacg': ('community', 5, 'noy'),
    'noyacg2': ('blue', 2, 'noy'),
    'picacomic': ('community', 5, 'pica'),
    'rumanhua': ('community', 4, 'yumanhua'),
    'wmanhua': ('blue', 3, 'wmanhua'),
    'wmh1234': ('blue', 6, 'mint'),
    'wnacg': ('community', 8, 'wnacg'),
    'yandanshe': ('repo', 4, 'yan'),
    'yumanhua': ('blue', 5, 'yumanhua'),
    'zaimanhua': ('community', 8, 'zai'),
    'zaimanhuanovel': ('community', 2, 'zai'),
    'zerobyw': ('community', 2, 'zero'),
    'zerobywns': ('repo', 11, 'zero'),
}


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def prepare(name, temp):
    upstream, version, adapter = SOURCES[name]
    key = 'zh.' + name
    checkout = ROOT.parent if upstream == 'repo' else Path(os.environ.get('UPSTREAMS', ROOT.parents[1])) / upstream
    folder = ('src/rust/' if upstream == 'repo' else 'sources/') + key
    # Read exactly the pinned tree, including its Cargo.lock.
    archive = temp / 'source.zip'
    run('git', '-C', checkout, 'archive', '--format=zip', '-o', archive, PINS[upstream] + ':' + folder)
    with zipfile.ZipFile(archive) as z:
        z.extractall(temp / folder)
    for patch in sorted((ROOT / 'patches').glob(key + '-*.patch')):
        run('git', 'apply', '--whitespace=nowarn', patch, cwd=temp)
    package = temp / folder
    manifest = package / 'res/source.json'
    doc = json.loads(manifest.read_bytes())
    info = doc['info']
    assert info['id'] == key and info['version'] <= version
    info['version'] = version
    doc.setdefault('config', {})['mangaComments'] = 'pageDescription.v1'
    manifest.write_text(json.dumps(doc, ensure_ascii=False, indent=2) + '\n')
    if adapter:
        provider = package
        if adapter == 'zai':
            # The generic Source type belongs to the template crate.
            template = 'templates/zaimanhua'
            run('git', '-C', checkout, 'archive', '--format=zip', '-o', archive, PINS[upstream] + ':' + template)
            provider = temp / template
            with zipfile.ZipFile(archive) as z:
                z.extractall(provider)
        cargo = provider / 'Cargo.toml'
        config = cargo.read_text()
        for dep in ['serde', 'serde_json']:
            if not re.search('^' + dep + r'\s*=', config, re.M):
                config = config.replace('[dependencies]', '[dependencies]\n' + dep +
                    ' = { version = "1", default-features = false, features = ["alloc"] }')
        # Declare per-source switches for adapters shared between implementations.
        flags = ''.join(f'comments_{k} = []\n' for k, (_, _, other) in SOURCES.items() if other == adapter)
        if '[features]' in config:
            config = config.replace('[features]', '[features]\n' + flags)
        else:
            config += '\n[features]\n' + flags
        cargo.write_text(config)
        lib = package / 'src/lib.rs'
        code = lib.read_text()
        source = 'ZaimanhuaTemplate<T>' if adapter == 'zai' else re.search(r'impl Source for (\w+)', code)[1]
        assert 'PageDescriptionProvider' not in code
        code, n = re.subn(r'(register_source!\(\s*\w+(?:<\w+>)?)', r'\1, PageDescriptionProvider', code)
        assert n == 1
        lib.write_text(code)
        module = provider / 'src/lib.rs'
        module.write_text(module.read_text() + '\nmod aidoku_comments;\nmod discussions;\n')
        shutil.copy(ROOT / 'src/aidoku_comments.rs', provider / 'src')
        contents = (ROOT / 'src/provider.rs').read_text().replace('SourceType', source)
        if adapter == 'zai':
            contents = contents.replace('impl PageDescriptionProvider', 'impl<T: crate::Impl> PageDescriptionProvider')
        if name in ('noy1', 'yandanshe'):
            settings_path = package / 'res/settings.json'
            settings = json.loads(settings_path.read_bytes()) if settings_path.exists() else []
            url = 'https://noymanga.com/' if name == 'noy1' else 'https://yandanshe.org/login/'
            settings.append(dict(type='group', title='评论区', items=[
                dict(type='login', method='web', key='discussionLogin', title='登录评论区', url=url)
            ]))
            settings_path.write_text(json.dumps(settings, ensure_ascii=False, indent=2))
            contents += (ROOT / 'src/web_login.rs').read_text()
        contents += (ROOT / 'src' / (adapter + '.rs')).read_text()
        (provider / 'src/discussions.rs').write_text(contents)
    return package, info


def build(name, target):
    with tempfile.TemporaryDirectory() as folder:
        temp = Path(folder).resolve()
        package, info = prepare(name, temp)
        print('Building', name, flush=True)
        args = ['cargo', 'build', '--release', '--target', 'wasm32-unknown-unknown',
                '--target-dir', target]
        adapter = SOURCES[name][2]
        if adapter:
            prefix = 'zaimanhua_template/' if adapter == 'zai' else ''
            args.extend(['--features', prefix + 'comments_' + name])
        shutil.copy(ROOT / 'locks' / (name + '.lock'), package / 'Cargo.lock')
        # Keep local build paths out of panic locations embedded in WASM.
        env = os.environ.copy()
        cargo_home = Path(env.get('CARGO_HOME', Path.home() / '.cargo')).resolve()
        env['CARGO_ENCODED_RUSTFLAGS'] = '\x1f'.join([
            f'--remap-path-prefix={cargo_home}=/cargo',
            f'--remap-path-prefix={ROOT}=/comments',
            f'--remap-path-prefix={Path(tempfile.gettempdir()).resolve()}=/tmp',
        ])
        run(*args, '--locked', cwd=package, env=env)
        crate = re.search(r'^name\s*=\s*"([^"]+)"', (package / 'Cargo.toml').read_text(), re.M)[1]
        wasm = target / 'wasm32-unknown-unknown/release' / (crate.replace('-', '_') + '.wasm')
        stem = f"{info['id']}-v{info['version']}"
        output = ROOT / 'sources' / (stem + '.aix')
        with zipfile.ZipFile(temp / 'package.aix', 'w', zipfile.ZIP_DEFLATED) as z:
            for f in sorted((package / 'res').iterdir()):
                if f.is_file() and f.suffix in ['.json', '.png', '.jpg', '.webp']:
                    z.writestr(zipfile.ZipInfo('Payload/' + f.name), f.read_bytes(), zipfile.ZIP_DEFLATED)
            z.writestr(zipfile.ZipInfo('Payload/main.wasm'), wasm.read_bytes(), zipfile.ZIP_DEFLATED)
        run('aidoku', 'verify', temp / 'package.aix')
        shutil.copy(temp / 'package.aix', output)
        shutil.copy(package / 'res/icon.png', ROOT / 'icons' / (stem + '.png'))


def index():
    entries = []
    for name, (_, version, _) in sorted(SOURCES.items()):
        stem = f'zh.{name}-v{version}'
        with zipfile.ZipFile(ROOT / 'sources' / (stem + '.aix')) as z:
            doc = json.loads(z.read('Payload/source.json'))
            info = doc['info']
            assert doc['config']['mangaComments'] == 'pageDescription.v1'
            assert info['id'] == 'zh.' + name and info['version'] == version
            assert z.read('Payload/icon.png') == (ROOT / 'icons' / (stem + '.png')).read_bytes()
            entry = {k: info[k] for k in ['id', 'name', 'version', 'languages', 'contentRating', 'minAppVersion', 'altNames', 'maxAppVersion'] if k in info}
            entry.update(iconURL=f'icons/{stem}.png', downloadURL=f'sources/{stem}.aix', baseURL=info.get('url') or info['urls'][0])
            entries.append(entry)
    feed = dict(name='Aidoku 中文评论源', sources=entries)
    (ROOT / 'index.json').write_text(json.dumps(feed, indent=2, ensure_ascii=False) + '\n')
    (ROOT / 'index.min.json').write_text(json.dumps(feed, ensure_ascii=False, separators=(',', ':')))


if __name__ == '__main__':
    target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / '.build')).resolve()
    for name in sys.argv[1:] or SOURCES:
        if name != 'index':
            build(name, target)
    if not sys.argv[1:] or 'index' in sys.argv:
        index()
