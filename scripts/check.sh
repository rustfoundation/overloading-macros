#! /usr/bin/env bash

# Check Rust and Markdown files in the repository. Mainly used for CI.
# Takes a list of checks on the command line, and runs each check.
# If no checks are provided, runs all the checks.

ALL_CHECKS="build-rust test-rust run-rust clippy-rust doc-rust fmt-rust publish-dry-run diagnostics-rust cpp-overload-test-ok rerun-check cpp-overload-test-fail markdown-lint markdown-style"

set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $# -eq 0 ]]; then
  set -- all
fi

for cmd in "$@"; do
  case $cmd in
    build-rust)
      cargo build --all-targets --all-features
      ;;

    test-rust)
      cargo test --all-targets --all-features
      cargo test --doc --all-features
      ;;

    run-rust)
      # Find all test crate binaries, extract the basename (no directories or extensions),
      # then run them one at a time with cargo.
      # There is no default-run binary set in Cargo.toml.
      find splat-overload-test/src/bin -name '*.rs' | \
        sed 's|.*/\([^/]*\).rs|\1|g' | \
        xargs --max-args=1 cargo run --all-features --bin
      ;;

    clippy-rust)
      cargo clippy --all-targets --all-features -- --deny warnings
      ;;

    doc-rust)
      cargo doc --all-features
      ;;

    fmt-rust)
      cargo fmt --all -- --check
      ;;

    publish-dry-run)
      cargo publish --dry-run
      ;;

    diagnostics-rust)
      "$0" fmt-rust
      export CARGO_TERM_COLOR=never
      TEST_NAMES=$(find splat-overload-diagnostics/src/bin -name '*.rs' | \
        sed 's|.*/\([^/]*\).rs|\1|g' )
      echo "testing failure diagnostics: $TEST_NAMES"
      for test_name in $TEST_NAMES; do
        echo "testing failure diagnostics: $test_name"
        # We expect cargo to fail, so don't exit the shell when it does
        set +e
        # Ignore build progress, if it's cached then the built crates change.
        # We need to minimise parallelism so diagnostic order is deterministic.
        RUSTFLAGS="-Zthreads=1" cargo build --all-features --package splat-overload-diagnostics --bin "$test_name" 2>&1 | \
          grep --invert-match -e 'Updating .* index' -e 'Downloading .*' -e 'Downloaded .*' -e 'Compiling [^ ]* .*' \
          > "/tmp/$test_name.stderr"
        CARGO_EXIT_CODE=$?
        set -e
        if [[ $CARGO_EXIT_CODE -ne 101 ]]; then
          echo "error: $test_name compilation unexpectedly returned exit code $CARGO_EXIT_CODE rather than 101"
          exit 1
        fi
        echo "comparing diagnostics for: $test_name"
        diff --unified=5 "splat-overload-diagnostics/src/bin/$test_name.stderr" /tmp/"$test_name.stderr"
      done
      ;;
    
    # Needs C++23 standard library features.
    cpp-overload-test-ok)
      echo 'Checking the crate library works on a newer platform:'
      "$0" build-rust
      "$0" clippy-rust
      "$0" test-rust
      "$0" run-rust
      echo 'Checking the C++ overload test crate builds:'
      cargo build --all-features --package cpp-overload-test --lib
      cargo clippy --all-features --package cpp-overload-test -- --deny warnings
      cargo test --all-features --package cpp-overload-test --lib
      cargo test --doc --all-features --package cpp-overload-test
      ;;

    rerun-check)
      # This script traps and resets the filesystem state on errors, so it needs to run in a
      # separate process.
      /usr/bin/env bash scripts/rerun-check.sh
      ;;

    cpp-overload-test-fail)
      echo "Checking must-fail example builds:"
      export CARGO_TERM_COLOR=never
      TEST_NAMES=$(find cpp-overload-test/examples -name '*.rs' | \
        sed 's|.*/\([^/]*\).rs|\1|g' )
      echo "testing incompatible overloads: $TEST_NAMES"
      for test_name in $TEST_NAMES; do
        echo "testing incompatible overloads: $test_name"
        # We expect cargo to fail, so don't exit the shell when it does
        set +e
        # Ignore build progress, if it's cached then the built crates change
        RUSTFLAGS="-Zthreads=1" cargo build --all-features --package cpp-overload-test --example "$test_name" 2>&1 | \
          grep --invert-match -e 'Updating .* index' -e 'Downloading .*' -e 'Downloaded .*' -e 'Compiling [^ ]* .*' \
          > "/tmp/$test_name.stderr"
        CARGO_EXIT_CODE=$?
        set -e
        if [[ $CARGO_EXIT_CODE -ne 101 ]]; then
          echo "error: $test_name compilation unexpectedly returned exit code $CARGO_EXIT_CODE rather than 101"
          exit 1
        fi
        echo "comparing incompatible overload diagnostics for: $test_name"
        diff --unified=5 "cpp-overload-test/examples/$test_name.stderr" /tmp/"$test_name.stderr"
      done
      ;;

    markdown-lint)
      # FIXME: later versions cause a lot of line length and inline HTML warnings.
      # We can fix these eventually, but they're not urgent at all.
      npx --yes markdownlint-cli@0.48.0 '**.md'
      ;;

    markdown-style)
      npx --yes prettier@3.9.10 --check '**/*.md'
      ;;

    # ADDING NEW CHECKS:
    # 1. Add the check name to the ALL_CHECKS variable.
    # 2. Implement the check above this comment.
    # 3. Add the check as a new CI job.
    # 4. Add the check name to the `all` CI job in `needs:` and `run:`.

    all)
      "$0" $ALL_CHECKS
      ;;

    *)
      echo "Unknown command: $cmd"
      echo "Usage: $0 [all | $(echo $ALL_CHECKS | sed 's/ / | /g')]"
      exit 1
      ;;
  esac
done
