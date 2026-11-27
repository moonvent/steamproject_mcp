#!/usr/bin/env python3
"""Offline CLI integration checks. Run cargo build first; no model calls or Steam."""
import csv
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
if 'event_title' in fields:
    fields['event_title'] = 'Event ' + code
else:
    fields['app[content][short_description]'] = 'Example ' + code
with open('invocations.txt', 'a') as log:
    log.write(code + '\n')
response = {'fields': fields}
args = sys.argv
with open('invocation-args.jsonl', 'a') as log:
    log.write(json.dumps(args[1:]) + '\n')
if '--output-last-message' in args:
    pathlib.Path(args[args.index('--output-last-message') + 1]).write_text(json.dumps(response))
elif '--effort' in args:
    # the verbose form: every message in a list, the result last
    print(json.dumps([{'type': 'system', 'subtype': 'init'},
                      {'type': 'result', 'is_error': False, 'structured_output': response}]))
else:
    print(json.dumps({'is_error': False, 'structured_output': response}))
'''


def main():
    binary = Path(__file__).resolve().parents[1] / 'target/debug/steamproject_mcp'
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
        event_csv = base / 'event.csv'
        with event_csv.open('w', newline='') as f:
            writer = csv.writer(f)
            writer.writerows([['language', 'body', 'subtitle', 'summary', 'title'],
                              ['english', '[p]Example, "quoted"\nbody[/p]', '', 'Summary', 'Event'],
                              ['french', '', '', '', ''], ['german', '', '', '', ''], ['', '', '', '', '']])
        original_csv = event_csv.read_bytes()
        event_args = ['translate-event-localization', '--event-id', '789', '--file', str(event_csv)]
        languages = run(event_args + ['--list'])['languages']
        assert {v['code'] for v in languages} == {'english', 'french', 'german'}
        result = run(event_args)
        event_job = Path(result['job'])
        defaults = json.loads((event_job / 'job.json').read_text())
        assert defaults['model'] == 'gpt-6.1-terra'
        assert defaults['reasoning_effort'] == 'medium'
        cli_args = json.loads((event_job / 'invocation-args.jsonl').read_text().splitlines()[0])
        assert cli_args[cli_args.index('--model') + 1] == 'gpt-6.1-terra'
        assert cli_args[cli_args.index('--config') + 1] == 'model_reasoning_effort="medium"'
        translated_event = json.loads((event_job / 'translated.json').read_text())
        assert translated_event['event_id'] == '789'
        assert translated_event['languages']['french']['event_title'] == 'Event french'
        with (event_job / 'translated.csv').open(newline='') as f:
            rows = list(csv.reader(f))
        assert rows[1][1] == '[p]Example, "quoted"\nbody[/p]'
        assert rows[2][4] == 'Event french' and rows[-1] == ['', '', '', '', '']
        assert (event_job / 'invocations.txt').read_text().splitlines() == ['french', 'german']
        run(event_args + ['--resume', str(event_job)])
        assert len((event_job / 'invocations.txt').read_text().splitlines()) == 2
        assert event_csv.read_bytes() == original_csv
        run(event_args + ['--resume', str(event_job), '--reasoning-effort', 'low'], success=False)
        low_result = run(event_args + ['--reasoning-effort', 'low'])
        low_job = Path(low_result['job'])
        low_args = json.loads((low_job / 'invocation-args.jsonl').read_text().splitlines()[0])
        assert low_args[low_args.index('--config') + 1] == 'model_reasoning_effort="low"'
        run(event_args + ['--reasoning-effort', 'high'], success=False)
        claude_result = run(event_args + ['--provider', 'claude', '--model', 'MODEL_ID', '--reasoning-effort', 'low'])
        claude_args = json.loads((Path(claude_result['job']) / 'invocation-args.jsonl').read_text().splitlines()[0])
        assert claude_args[claude_args.index('--effort') + 1] == 'low' and '--config' not in claude_args
        print('Passed: both providers, sequential languages, resume, unchanged source, '
              'stale-source and unrelated-edit rejection, import verification.')


if __name__ == '__main__':
    main()
