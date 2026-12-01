#!/usr/bin/env python3
"""Private profile/questionnaire CLI checks. Run cargo build first; no browser/network."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


def main():
    binary = Path(__file__).resolve().parents[1] / 'target/debug/steamproject_mcp'
    with tempfile.TemporaryDirectory(prefix='steamproject-profile-check-') as temporary:
        root = Path(temporary)
        config = root / 'store.toml'
        config.write_text('app_id = 123\nlanguage = "english"\nname = "Example"\n'
                          'short_description = "Example"\ndescription_file = "about.bbcode"\n')
        environment = {**os.environ, 'STEAMPROJECT_HOME': str(root / 'private')}

        def command(*args, input_text=None, ok=True):
            response = subprocess.run([str(binary), '--config', str(config), 'curator-profile', *args],
                                      input=input_text, capture_output=True, text=True,
                                      timeout=15, env=environment)
            assert (response.returncode == 0) == ok, response.stderr
            return response.stdout

        initial = json.loads(command('show'))
        assert initial['exists'] is False
        profile = initial['template']
        profile['audience'] = {'enabled': True, 'minimum_followers': 100, 'preferred_followers': 200}
        source = root / 'profile.json'
        source.write_text(json.dumps(profile))
        saved = json.loads(command('save', '--profile', 'example', str(source)))
        path = Path(saved['path'])
        assert path.is_file() and saved['remote_changes'] is False
        assert path.stat().st_mode & 0o777 == 0o600
        command('wizard', '--section', 'audience', input_text='yes\n150\n250\n')
        edited = json.loads(path.read_text())
        assert edited['audience']['minimum_followers'] == 150
        assert edited['audience']['preferred_followers'] == 250
        assert edited['recency'] == profile['recency']
        patched = json.loads(command('edit', 'audience', '--changes', '{"preferred_followers":300}'))
        assert patched['definition']['audience']['minimum_followers'] == 150
        assert json.loads((Path(patched['backup']) / 'profile.json').read_text()) == edited
        before = path.read_bytes()
        command('edit', 'audience', '--changes', '{"minimum_followers":999}', ok=False)
        command('wizard', '--profile', 'example', '--section', 'audience', input_text='yes\n', ok=False)
        command('save', '--profile', '../escape', str(source), ok=False)
        assert path.read_bytes() == before
        now = int(time.time())
        snapshots = root / 'snapshots.json'
        snapshots.write_text(json.dumps([{'observed_at': now, 'query': None, 'candidates': [{
            'curator_id': '101', 'name': 'Example Reviewer',
            'url': 'https://store.steampowered.com/curator/101-Example/', 'description': '',
            'followers_text': '500 followers', 'reviews_and_updated_text': 'last updated: 1 day ago',
            'review_language_text': '0', 'tags': [],
        }]}]))
        evaluated = json.loads(command('evaluate', str(snapshots)))
        assert evaluated['results'][0]['decision'] == 'recommended'
        assert evaluated['sent'] is False and Path(evaluated['report']).exists()
        assert 'all_assessments' not in evaluated
        assert len(json.loads(Path(evaluated['report']).read_text())['all_assessments']) == 1
        config.write_text(config.read_text().replace('app_id = 123', 'app_id = 456'))
        assert json.loads(command('show'))['exists'] is False
        assert not (root / 'private/browser-profile').exists()
    print('Curator profile CLI, questionnaire, backups and app isolation passed (no browser/network).')


if __name__ == '__main__':
    main()
