"""Contracts for independent CI gates and fallible compiler discovery."""
import os
from pathlib import Path
import re
import subprocess
import tempfile
import textwrap
import unittest

ROOT = Path(__file__).resolve().parents[1]


class WorkflowGuardTests(unittest.TestCase):
    def test_hosted_justrust_step_conditions_use_a_boolean_env_flag(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        self.assertNotRegex(workflow, r'(?m)^\s+if: .*secrets\.')
        self.assertIn("JCODE_CI_HAS_JUSTRUST: ${{ secrets.JUSTRUST_API_KEY != '' }}", workflow)
        self.assertEqual(workflow.count("if: ${{ env.JCODE_CI_HAS_JUSTRUST == 'true' }}"), 1)
        self.assertIn("if: ${{ runner.os == 'Linux' && env.JCODE_CI_HAS_JUSTRUST == 'true' }}", workflow)
        self.assertIn("if: ${{ runner.os == 'macOS' || env.JCODE_CI_HAS_JUSTRUST != 'true' }}", workflow)
        self.assertIn("if: runner.os == 'Linux' && env.JCODE_CI_HAS_JUSTRUST != 'true'", workflow)

    def test_macos_tests_run_on_native_runner_even_without_hosted_credentials(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        build = workflow.split('\n  build:\n', 1)[1].split('\n  windows-build-test:', 1)[0]
        self.assertIn('runs-on: ${{ matrix.os }}', build)
        self.assertIn("JUSTRUST_CI_DISABLE: ${{ matrix.os == 'macos-latest' && '1' || '0' }}", build)
        for cohort in ('Compile library and binary tests', 'Run stdin-forwarding cohort',
                       'Run provider matrix tests', 'Run e2e tests'):
            self.assertIn(f'- name: {cohort}', build)

    def test_exact_source_ci_can_be_manually_retried_after_bot_push(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        triggers = workflow.split('\non:\n', 1)[1].split('\nconcurrency:', 1)[0]
        self.assertIn('\n  workflow_dispatch:\n', triggers)
        self.assertIn('\n  push:\n    branches: [main, master]', triggers)
        self.assertNotIn('inputs:', triggers)

    def test_ci_builds_and_tests_cannot_silently_refresh_the_lockfile(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        command = re.compile(r'(?:cargo|"\$CARGO_BIN"|"\$\(rustup which cargo\)"|scripts/justrust_ci_run\.sh) '
                             r'(?:build|check|test|clippy)\b')
        checked = 0
        for line in workflow.splitlines():
            if line.lstrip().startswith('#') or not command.search(line):
                continue
            with self.subTest(command=line.strip()):
                self.assertIn('--locked', line)
                checked += 1
        self.assertGreaterEqual(checked, 15)
        self.assertIn('git diff --exit-code -- Cargo.lock', workflow)

    def test_arm64_release_graph_is_a_mandatory_native_windows_check(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        arm64 = workflow.split('  windows-arm64-check:\n', 1)[1].split(
            '\n  windows-cross-check:', 1)[0]
        self.assertIn('runs-on: windows-latest', arm64)
        self.assertIn('arch: amd64_arm64', arm64)
        self.assertIn('targets: aarch64-pc-windows-msvc', arm64)
        self.assertIn('JUSTRUST_TOOLCHAIN: system', arm64)
        self.assertIn('JUSTRUST_DISABLE: "1"', arm64)
        self.assertIn('& justrust check --local --locked -p jcode --bins '
                      '--target aarch64-pc-windows-msvc '
                      '--no-default-features --features pdf', arm64)
        self.assertIn('if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }', arm64)
        self.assertNotIn('continue-on-error:', arm64)
        self.assertNotIn('if:', arm64)

    def test_quality_gates_report_failures_without_weakening_them(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        quality = workflow.split('  quality:\n', 1)[1].split('\n  build-tooling:', 1)[0]
        steps = re.split(r'^      - name: ', quality, flags=re.MULTILINE)[1:]
        self.assertGreaterEqual(len(steps), 15)
        for step in steps:
            name = step.splitlines()[0]
            with self.subTest(step=name):
                # The initial module-resolution check runs normally. Every
                # independent check after it must run after earlier failures,
                # stop on cancellation, and retain its failing exit status.
                if name not in ('Install hosted justrust client', 'Check module declarations resolve'):
                    self.assertIn('if: ${{ !cancelled() }}', step)
                self.assertNotRegex(step, r'\bcontinue-on-error:\s*true\b')
        self.assertNotIn('continue-on-error: true', quality)
        self.assertIn('justrust_ci_run.sh clippy --locked --all-targets --all-features -- -D warnings', quality)
        for script in ('check_code_size_budget.py', 'check_test_size_budget.py',
                       'check_panic_budget.py', 'check_swallowed_error_budget.py'):
            self.assertIn(f'run: python3 scripts/{script}\n', quality)

    def test_compiler_lookup_failure_is_not_masked_by_export(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        match = re.search(r'^          (RUSTC=.*)\n          (export RUSTC)\n'
                          r'          (CARGO_BIN=.*)\n', workflow, re.MULTILINE)
        self.assertIsNotNone(match, 'compiler discovery must be separate from export')
        fragment = '\n'.join(match.groups()) + '\nprintf should-not-run\n'
        with tempfile.TemporaryDirectory() as temp:
            rustup = Path(temp) / 'rustup'
            rustup.write_text('#!/bin/sh\nexit 17\n')
            rustup.chmod(0o755)
            env = {key: value for key, value in os.environ.items()
                   if not key.startswith('BASH_FUNC_') and key != 'BASH_ENV'}
            env['PATH'] = f'{temp}:{os.environ["PATH"]}'
            result = subprocess.run(['/bin/bash', '-eu', '-c', fragment],
                                    env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 17, result.stderr)
            self.assertNotIn('should-not-run', result.stdout)


if __name__ == '__main__':
    unittest.main()
