#!/usr/bin/env python3
"""Offline CLI integration checks. Run cargo build first; no model calls or Steam."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

MOCK = r'''#!/usr/bin/env python3
import json
import pathlib
import sys
prompt = sys.stdin.read()
code = prompt.split('(Steam code: ')[1].split(')')[0]
fields = json.loads(prompt.split('Source fields:\n', 1)[1])
fields['app[content][short_description]'] = 'Example ' + code
with open('invocations.txt', 'a') as log:
    log.write(code + '\n')
response = {'fields': fields}
args = sys.argv
if '--output-last-message' in args:
    pathlib.Path(args[args.index('--output-last-message') + 1]).write_text(json.dumps(response))
else:
    print(json.dumps({'is_error': False, 'structured_output': response}))
'''


def main():
    binary = Path(__file__).resolve().parents[1] / 'target/debug/steamproject_update'
    with tempfile.TemporaryDirectory(prefix='steamproject-localization-check-') as temporary:
        base = Path(temporary)
        root = base / 'private'
        app = root / 'apps/123'
        app.mkdir(parents=True)
        (app / 'store.toml').write_text(
            'app_id = 123\nlanguage = "english"\nname = "Example"\n'
            'short_description = "Example"\ndescription_file = "about.bbcode"\n'
        )
        source = {'itemid': '456', 'languages': {
            'english': {'app[content][about]': '[h2]Example[/h2]',
                        'app[content][short_description]': 'Example'},
            'french': {}, 'german': {}}}
        exported = base / 'export.json'
        exported.write_text(json.dumps(source))
        bins = base / 'bin'
        bins.mkdir()
        for provider in ('codex', 'claude'):
            script = bins / provider
            script.write_text(MOCK)
            script.chmod(0o700)
        env = {**os.environ, 'STEAMPROJECT_HOME': str(root),
               'PATH': str(bins) + os.pathsep + os.environ['PATH']}

        def run(args, success=True):
            response = subprocess.run([str(binary), '--app', '123'] + args,
                                      env=env, text=True, capture_output=True, check=False)
            assert (response.returncode == 0) == success, response.stderr
            return json.loads(response.stdout) if success else None

        for provider in ('codex', 'claude'):
            args = ['translate-localization', '--file', str(exported),
                    '--provider', provider, '--model', 'fixture-model']
            result = run(args)
            job = Path(result['job'])
            assert (job / 'invocations.txt').read_text().splitlines() == ['french', 'german']
            translated = json.loads((job / 'translated.json').read_text())
            assert translated['languages']['english'] == source['languages']['english']
            assert translated['itemid'] == source['itemid']
            run(args + ['--resume', str(job)])
            assert len((job / 'invocations.txt').read_text().splitlines()) == 2
            assert json.loads(exported.read_text()) == source
            check = ['localization-import-check', '--job', str(job), '--file', str(exported)]
            assert run(check)['manual_action']['owner'] == 'human'
            run(check + ['--verify'], success=False)
            after = base / 'after.json'
            after.write_text(json.dumps(translated))
            assert run(['localization-import-check', '--job', str(job),
                        '--file', str(after), '--verify'])['verified']
            changed = json.loads(exported.read_text())
            changed['languages']['english']['app[content][short_description]'] = 'Changed'
            exported.write_text(json.dumps(changed))
            run(args + ['--resume', str(job)], success=False)
            run(check, success=False)
            exported.write_text(json.dumps(source))
            translated['languages']['english']['app[content][about]'] = 'Unrelated edit'
            (job / 'translated.json').write_text(json.dumps(translated))
            run(check, success=False)
        print('Passed: both providers, sequential languages, resume, unchanged source, '
              'stale-source and unrelated-edit rejection, import verification.')


if __name__ == '__main__':
    main()
