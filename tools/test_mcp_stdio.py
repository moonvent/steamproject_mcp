#!/usr/bin/env python3
"""Offline MCP stdio integration checks. Run cargo build first; no Chrome or Steam."""
import json
import os
from pathlib import Path
import selectors
import socket
import subprocess
import tempfile


def main():
    binary = Path(__file__).resolve().parents[1] / 'target/debug/steamproject_mcp'
    with tempfile.TemporaryDirectory(prefix='steamproject-mcp-check-') as temporary:
        root = Path(temporary)
        config = root / 'store.toml'
        config.write_text('app_id = 123\nlanguage = "english"\nname = "Example"\n'
                          'short_description = "Example"\ndescription_file = "about.bbcode"\n')
        # A bound but non-listening endpoint reliably refuses WebDriver connections.
        with socket.socket() as unavailable, (root / 'stderr.log').open('w+') as log:
            unavailable.bind(('127.0.0.1', 0))
            port = unavailable.getsockname()[1]
            process = subprocess.Popen(
                [str(binary), '--config', str(config), 'mcp', '--webdriver',
                 f'http://127.0.0.1:{port}'],
                env={**os.environ, 'STEAMPROJECT_HOME': str(root / 'private'),
                     'RUST_LOG': 'info'},
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log,
                text=True, bufsize=1,
            )
            selector = selectors.DefaultSelector()
            selector.register(process.stdout, selectors.EVENT_READ)
            sequence = 0

            def send(message):
                process.stdin.write(json.dumps(message) + '\n')
                process.stdin.flush()

            def request(method, params):
                nonlocal sequence
                sequence += 1
                send({'jsonrpc': '2.0', 'id': sequence, 'method': method, 'params': params})
                assert selector.select(timeout=15), f'Timed out waiting for {method}'
                line = process.stdout.readline()
                assert line, f'Server stopped during {method}'
                response = json.loads(line)
                assert response['jsonrpc'] == '2.0', response
                assert response['id'] == sequence, response
                return response

            def call(name, arguments):
                return request('tools/call', {'name': name, 'arguments': arguments})

            try:
                initialized = request('initialize', {
                    'protocolVersion': '2025-11-25', 'capabilities': {},
                    'clientInfo': {'name': 'offline-integration', 'version': '1'},
                })['result']
                assert initialized['serverInfo']['name'] == 'steamproject_mcp'
                assert 'tools' in initialized['capabilities']
                send({'jsonrpc': '2.0', 'method': 'notifications/initialized'})
                listed = request('tools/list', {})['result']
                tools = {tool['name']: tool for tool in listed['tools']}
                assert len(tools) == 18
                assert {'audit', 'fields', 'get', 'stats', 'achievements', 'set',
                        'save', 'stat-plan', 'achievement-plan', 'schema-save'} <= tools.keys()
                assert not any('publish' in name or 'delete' in name for name in tools)
                for tool in tools.values():
                    assert tool['description']
                    assert tool['inputSchema']['type'] == 'object'
                    assert tool['inputSchema']['additionalProperties'] is False
                    assert tool['outputSchema']['type'] == 'object'
                assert not (root / 'private/browser-profile').exists()
                blocked = call('stats', {})['result']
                assert blocked['isError'] is True
                assert 'audit' in blocked['structuredContent']['error']
                invalid = call('audit', {'command': 'save'})['result']
                assert invalid['isError'] is True
                assert not (root / 'private/browser-profile').exists()
                assert call('publish', {}).get('error')
                failure = call('audit', {})['result']
                assert failure['isError'] is True
                assert failure['structuredContent']['ok'] is False
                assert 'ChromeDriver' in failure['structuredContent']['error']
                assert call('stats', {})['result']['isError'] is True
                # Tool failures leave the protocol and discovery usable.
                assert len(request('tools/list', {})['result']['tools']) == 18
                process.stdin.close()
                assert process.wait(timeout=15) == 0
                assert process.stdout.read() == '', 'Unexpected non-protocol stdout'
                log.seek(0)
                assert 'MCP stdio ready' in log.read()
            finally:
                selector.close()
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=15)
    print('MCP stdio integration checks passed (no Chrome or Steam).')


if __name__ == '__main__':
    main()
