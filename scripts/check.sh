#! /usr/bin/env bash

# Check Rust and Markdown files in the repository. Mainly used for CI.
# Takes a list of checks on the command line, and runs each check.

set -euo pipefail
cd "$(dirname "$0")/.."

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
      cargo fmt --package splat-overload-diagnostics -- --check
      export CARGO_TERM_COLOR=never
      # FIXME: redundant
      set -o pipefail
      TEST_NAMES=$(find splat-overload-diagnostics/src/bin -name '*.rs' | \
        sed 's|.*/\([^/]*\).rs|\1|g' )
      echo "testing failure diagnostics: $TEST_NAMES"
      for test_name in $TEST_NAMES; do
        echo "testing failure diagnostics: $test_name"
        # We expect cargo to fail, so don't exit the shell when it does
        set +e
        # Ignore build progress, if it's cached then the built crates change
        cargo build --all-features --package splat-overload-diagnostics --bin "$test_name" 2>&1 | \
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
      echo 'Checking the crate library builds on a newer platform:'
      cargo build --all-targets --all-features
      cargo clippy --all-targets --all-features -- --deny warnings
      cargo test --all-targets --all-features
      cargo test --doc --all-features
      echo 'Checking the C++ overload test crate builds:'
      cargo build --all-features --package cpp-overload-test --lib
      cargo clippy --all-features --package cpp-overload-test -- --deny warnings
      cargo test --all-features --package cpp-overload-test --lib
      cargo test --doc --all-features --package cpp-overload-test
      cargo fmt --package cpp-overload-test -- --check
      ;;

    rerun-check)
      # FIXME: inline this script or move it into scripts/
      /usr/bin/env bash cpp-overload-test/rerun-check.sh
      ;;

    cpp-overload-test-fail)
      echo "Checking must-fail example builds:"
      export CARGO_TERM_COLOR=never
      set -o pipefail
      TEST_NAMES=$(find cpp-overload-test/examples -name '*.rs' | \
        sed 's|.*/\([^/]*\).rs|\1|g' )
      echo "testing incompatible overloads: $TEST_NAMES"
      for test_name in $TEST_NAMES; do
        echo "testing incompatible overloads: $test_name"
        # We expect cargo to fail, so don't exit the shell when it does
        set +e
        # Ignore build progress, if it's cached then the built crates change
        cargo build --all-features --package cpp-overload-test --example "$test_name" 2>&1 | \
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
      npx --yes markdownlint-cli@0.43.0 '**.md'
      ;;

    markdown-style)
      # The version available on macOS homebrew
      npx --yes prettier@3.9.6 --check '**/*.md'
      ;;

    *)
      echo "Unknown command: $cmd"
      exit 1
      ;;
  esac
done
