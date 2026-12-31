#!/bin/sh
# Shows every CI gate red (DEC-009, DEC-012).
#
# For each case: copy the repository (without .git, target/ or .claude/) to a
# temporary directory, run the gate on the untouched copy (the control, which must
# pass), apply one deliberate violation, and run the gate again (which must fail,
# and for the stated reason). A case whose tool or target is missing prints
# "SKIP <case>" unless REQUIRE_ALL=1, in which case it counts as a failure.
#
# POSIX sh: no bashisms, and command output is captured to files before it is
# inspected rather than piped.

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
REQUIRE_ALL=${REQUIRE_ALL:-}
WORK=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-selftest.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
trap 'exit 1' INT TERM HUP

VIOLATION_ENV=
# Set to a non-empty value to skip the per-case control, when a control case has already
# shown the gate green on the unmodified copy (the fuzz cases, which are slow).
SKIP_CONTROL=
casen=0
passed=0
failed=0
skipped=0

# Print the reason a gate cannot run here, or nothing when it can.
missing_prereq() {
    case $1 in
        msrv)
            if command -v rustup >/dev/null 2>&1 &&
                rustup which --toolchain "${MSRV_TOOLCHAIN:-1.90.0}" rustc >/dev/null 2>&1; then
                return 0
            fi
            echo "toolchain ${MSRV_TOOLCHAIN:-1.90.0} not installed"
            ;;
        nostd) need_target thumbv7m-none-eabi ;;
        wasm-build) need_target wasm32-unknown-unknown ;;
        wasm-test)
            need_target wasm32-wasip1
            command -v wasmtime >/dev/null 2>&1 || echo "wasmtime not installed"
            ;;
        deny) cargo deny --version >/dev/null 2>&1 || echo "cargo-deny not installed" ;;
        fuzz)
            if ! command -v rustup >/dev/null 2>&1 ||
                ! rustup which --toolchain "${FUZZ_TOOLCHAIN:-nightly-2026-07-11}" rustc >/dev/null 2>&1; then
                echo "toolchain ${FUZZ_TOOLCHAIN:-nightly-2026-07-11} not installed"
            elif ! cargo "+${FUZZ_TOOLCHAIN:-nightly-2026-07-11}" fuzz --version >/dev/null 2>&1; then
                echo "cargo-fuzz not installed"
            fi
            ;;
        *) return 0 ;;
    esac
}

need_target() {
    libdir=$(cd "$ROOT" && rustc --print target-libdir --target "$1" 2>/dev/null) || libdir=
    if [ -z "$libdir" ] || [ ! -d "$libdir" ]; then
        echo "target $1 not installed"
    fi
}

fresh_copy() {
    mkdir "$WORK/$1"
    # Two steps through a file, so a failing first tar fails the case under set -e
    # (in a pipeline only the last command's status counts).
    (cd "$ROOT" && tar -cf "$WORK/$1.tar" --exclude=.git --exclude=target --exclude=.claude .)
    (cd "$WORK/$1" && tar -xf "$WORK/$1.tar")
}

# run_case <id> <gate> <expected-failure-pattern> <setup-function>
run_case() {
    id=$1
    gate=$2
    pattern=$3
    setup=$4

    reason=$(missing_prereq "$gate")
    if [ -n "$reason" ]; then
        if [ -n "$REQUIRE_ALL" ]; then
            echo "FAIL $id: $reason (REQUIRE_ALL=1)"
            failed=$((failed + 1))
        else
            echo "SKIP $id ($reason)"
            skipped=$((skipped + 1))
        fi
        return 0
    fi

    # A neutral directory name: the case id (and so the gate name) must not appear
    # in any path an error message echoes, or a pattern could match the path.
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen

    if [ -z "$SKIP_CONTROL" ] && ! (cd "$dir" && sh ci/gates.sh "$gate") >"$dir.control.log" 2>&1; then
        echo "FAIL $id: control did not pass on the unmodified copy"
        sed -n '1,40p' "$dir.control.log"
        failed=$((failed + 1))
        return 0
    fi

    if ! (cd "$dir" && "$setup"); then
        echo "FAIL $id: could not apply the violation"
        failed=$((failed + 1))
        return 0
    fi

    # shellcheck disable=SC2086 # VIOLATION_ENV is NAME=value words, or empty
    if (cd "$dir" && env $VIOLATION_ENV sh ci/gates.sh "$gate") >"$dir.violation.log" 2>&1; then
        echo "FAIL $id: gate '$gate' passed on the violation"
        failed=$((failed + 1))
        return 0
    fi
    if ! grep -Eqi "$pattern" "$dir.violation.log"; then
        echo "FAIL $id: gate '$gate' failed, but not for the expected reason ($pattern)"
        sed -n '1,40p' "$dir.violation.log"
        failed=$((failed + 1))
        return 0
    fi
    echo "PASS $id"
    passed=$((passed + 1))
}

# run_control <id> <gate> [<pattern> [<setup-function>]]: the gate passes on a copy, and its log
# matches the extended regular expression <pattern> (the flags a run must have used). With a setup
# function, it is applied to the copy first: a change the gate must accept, not a violation.
run_control() {
    id=$1
    gate=$2
    pattern=${3:-}
    setup=${4:-}

    reason=$(missing_prereq "$gate")
    if [ -n "$reason" ]; then
        if [ -n "$REQUIRE_ALL" ]; then
            echo "FAIL $id: $reason (REQUIRE_ALL=1)"
            failed=$((failed + 1))
        else
            echo "SKIP $id ($reason)"
            skipped=$((skipped + 1))
        fi
        return 0
    fi

    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    if [ -n "$setup" ] && ! (cd "$dir" && "$setup"); then
        echo "FAIL $id: could not apply the setup"
        failed=$((failed + 1))
        return 0
    fi
    if (cd "$dir" && sh ci/gates.sh "$gate") >"$dir.control.log" 2>&1; then
        if [ -n "$pattern" ] && ! grep -Eq -- "$pattern" "$dir.control.log"; then
            echo "FAIL $id: the log does not match ($pattern)"
            failed=$((failed + 1))
            return 0
        fi
        echo "PASS $id"
        passed=$((passed + 1))
    else
        echo "FAIL $id: gate '$gate' did not pass on the unmodified copy"
        sed -n '1,40p' "$dir.control.log"
        failed=$((failed + 1))
    fi
}

append_lib() {
    printf '\n%s\n' "$1" >>src/lib.rs
}

# Replace the whole line of Cargo.toml that starts with $1 by $2.
set_manifest_line() {
    sed "s/^$1.*/$2/" Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
}

v_lint_unsafe() { append_lib 'pub fn f() { unsafe { core::hint::unreachable_unchecked() } }'; }
v_lint_unwrap() { append_lib 'pub fn f(x: Option<u32>) -> u32 { x.unwrap() }'; }
v_lint_expect() { append_lib 'pub fn f(x: Option<u32>) -> u32 { x.expect("e") }'; }
v_lint_indexing() { append_lib 'pub fn f(x: &[u32]) -> u32 { x[0] }'; }
v_lint_panic() { append_lib 'pub fn f() { panic!("p") }'; }
v_lint_cast() { append_lib 'pub fn f(x: u32) -> u8 { x as u8 }'; }
v_lint_arithmetic() { append_lib 'pub fn f(a: u32, b: u32) -> u32 { a + b }'; }
v_format() { append_lib 'pub fn  f( )   ->u32{let x=1;x}'; }

# A tiny path crate inside the copy, then a lockfile refresh so the gate fails on the
# dependency itself and not on a stale lock (the gates pass --locked).
add_tiny_crate() {
    mkdir tiny
    printf '[package]\nname = "tiny"\nversion = "0.0.0"\nedition = "2024"\n' >tiny/Cargo.toml
    mkdir tiny/src
    : >tiny/src/lib.rs
}

refresh_lock() {
    cargo generate-lockfile --offline >/dev/null 2>&1
}

v_zero_deps() {
    add_tiny_crate
    awk '{ print } /^\[dependencies\]$/ { print "tiny = { path = \"tiny\" }" }' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    refresh_lock
}

# Only reachable behind a feature: `cargo tree` needs --all-features to see it.
v_zero_deps_optional() {
    add_tiny_crate
    awk '{ print } /^\[dependencies\]$/ { print "tiny = { path = \"tiny\", optional = true }" }' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    refresh_lock
}

# Only reachable on one target: `cargo tree` needs --target all to see it.
v_zero_deps_target() {
    add_tiny_crate
    printf '\n[target.%s.dependencies]\ntiny = { path = "tiny" }\n' "'cfg(target_arch = \"wasm32\")'" >>Cargo.toml
    refresh_lock
}

v_licence() { set_manifest_line 'license = ' 'license = "GPL-3.0-only"'; }

# SPEC-029: a path crate with a licence and a version (`bans` treats a path crate without a version as
# a wildcard). add_tiny_crate makes an unlicensed, unversioned one and is left as it is.
# add_licensed_crate <name> <licence>
add_licensed_crate() {
    mkdir "$1"
    printf '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2024"\nlicense = "%s"\n' "$1" "$2" >"$1/Cargo.toml"
    mkdir "$1/src"
    : >"$1/src/lib.rs"
}

# A copyleft dev-dependency in each header form the `deny` gate promotes (SPEC-029).
v_licence_dev() {
    add_licensed_crate copyleft GPL-3.0-only
    printf '\n[dev-dependencies]\ncopyleft = { path = "copyleft", version = "0.0.0" }\n' >>Cargo.toml
    refresh_lock
}

v_licence_dev_target() {
    add_licensed_crate copyleft GPL-3.0-only
    printf '\n[target.%s.dev-dependencies]\ncopyleft = { path = "copyleft", version = "0.0.0" }\n' "'cfg(unix)'" >>Cargo.toml
    refresh_lock
}

v_licence_dev_dotted() {
    add_licensed_crate copyleft GPL-3.0-only
    printf '\n[dev-dependencies.copyleft]\npath = "copyleft"\nversion = "0.0.0"\n' >>Cargo.toml
    refresh_lock
}

# A build dependency already exists, so the gate cannot promote without a second table.
v_deny_dev_with_build_deps() {
    add_licensed_crate permissive MIT
    add_licensed_crate copyleft GPL-3.0-only
    printf '\n[build-dependencies]\npermissive = { path = "permissive", version = "0.0.0" }\n' >>Cargo.toml
    printf '\n[dev-dependencies]\ncopyleft = { path = "copyleft", version = "0.0.0" }\n' >>Cargo.toml
    refresh_lock
}

# A dotted key in the root table, above [package]: valid cargo, and not a header.
v_deny_dev_unhandled_form() {
    add_licensed_crate copyleft GPL-3.0-only
    {
        printf 'dev-dependencies.copyleft = { path = "copyleft", version = "0.0.0" }\n'
        cat Cargo.toml
    } >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    refresh_lock
}

# Round 2 (verify round 1 punch list). A build-dependencies table whose header is not the bare form.
v_deny_dev_build_header_comment() {
    add_licensed_crate permissive MIT
    add_licensed_crate other MIT
    printf '\n[build-dependencies] # for build.rs\npermissive = { path = "permissive", version = "0.0.0" }\n' >>Cargo.toml
    printf '\n[dev-dependencies]\nother = { path = "other", version = "0.0.0" }\n' >>Cargo.toml
    refresh_lock
}

# A build-dependencies dotted key in the root table, above [package].
v_deny_dev_build_dotted_key() {
    add_licensed_crate permissive MIT
    add_licensed_crate other MIT
    {
        printf 'build-dependencies.permissive = { path = "permissive", version = "0.0.0" }\n'
        cat Cargo.toml
    } >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    printf '\n[dev-dependencies]\nother = { path = "other", version = "0.0.0" }\n' >>Cargo.toml
    refresh_lock
}

# Two dev-dependency tables: a rewrite that renames only the first would hide the copyleft crate.
v_licence_dev_two_tables() {
    add_licensed_crate permissive MIT
    add_licensed_crate copyleft GPL-3.0-only
    printf '\n[dev-dependencies]\npermissive = { path = "permissive", version = "0.0.0" }\n' >>Cargo.toml
    printf '\n[target.%s.dev-dependencies]\ncopyleft = { path = "copyleft", version = "0.0.0" }\n' "'cfg(unix)'" >>Cargo.toml
    refresh_lock
}

# A permissive dev-dependency, which the gate must accept.
v_deny_dev_permissive() {
    add_licensed_crate permissive MIT
    printf '\n[dev-dependencies]\npermissive = { path = "permissive", version = "0.0.0" }\n' >>Cargo.toml
    refresh_lock
}
v_msrv() { set_manifest_line 'rust-version = ' 'rust-version = "1.99"'; }
# Accepted on the host, rejected on a bare-metal target (E0463): only the
# --target flag lets the gate tell the difference.
v_nostd() { append_lib 'extern crate std;'; }
# Pinned to the browser target: wasm32-wasip1 has target_os = "wasi" and must not fail it.
v_wasm_build() { append_lib '#[cfg(all(target_arch = "wasm32", target_os = "unknown"))] compile_error!("x");'; }

# A failing test: only a gate that really runs the tests can fail on it.
v_failing_test() {
    printf '#[test]\nfn deliberately_failing() {\n    assert_eq!(1, 2);\n}\n' >tests/deliberate_failure.rs
}

# The same, but only compiled with the std feature, so only the gate's
# `--features std` run can fail on it.
v_failing_test_std() {
    printf '#[cfg(feature = "std")]\n#[test]\nfn deliberately_failing_with_std() {\n    assert_eq!(1, 2);\n}\n' >tests/deliberate_failure_std.rs
}

# The mirror image: compiled only without the std feature, so only the gate's default
# and `--no-default-features` runs can fail on it.
v_failing_test_nostd() {
    printf '#[cfg(not(feature = "std"))]\n#[test]\nfn deliberately_failing_without_std() {\n    assert_eq!(1, 2);\n}\n' >tests/deliberate_failure_nostd.rs
}

# The pinned hardware digest of the exhaustive binary16 test (SPEC-022) is wrong by one bit. The
# debug runs skip that test, so only the release library run of the `test` gate can fail on it.
v_f16_digest() {
    sed 's/0xE063_384D_A55E_2325/0xE063_384D_A55E_2326/' src/gpu.rs >src/gpu.rs.new
    mv src/gpu.rs.new src/gpu.rs
    grep -q '0xE063_384D_A55E_2326' src/gpu.rs
}

# The corpus count of the every-input u8 test (SPEC-034) is wrong by one. That test is release
# only, so the gate fails on it only if the `test` gate's release line still names
# `--test apply_u8_exhaustive`. The count check runs before any pixel, so the case is quick.
v_u8_corpus_count() {
    sed 's/(58, 5, 48, 5),/(58, 5, 48, 6),/' tests/apply_u8_exhaustive.rs >tests/apply_u8_exhaustive.rs.new
    mv tests/apply_u8_exhaustive.rs.new tests/apply_u8_exhaustive.rs
    grep -q '(58, 5, 48, 6),' tests/apply_u8_exhaustive.rs
}

# The corpus count of the u16 whole-pixel test (SPEC-035) is wrong by one. Like the u8 test it is
# release only, so the gate fails on it only if the `test` gate's release line names
# `--test apply_u16_corpus`. The count check runs before any pixel, so the case is quick.
v_u16_corpus_count() {
    sed 's/(58, 5, 48, 5),/(58, 5, 48, 6),/' tests/apply_u16_corpus.rs >tests/apply_u16_corpus.rs.new
    mv tests/apply_u16_corpus.rs.new tests/apply_u16_corpus.rs
    grep -q '(58, 5, 48, 6),' tests/apply_u16_corpus.rs
}

# An arithmetic lint (denied; a helper fn, because #[test] fns themselves are exempt)
# that lives only in an integration-test target: it is linted only under `clippy --all-targets`.
v_lint_tests_target() {
    printf 'fn sum(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[test]\nfn uses_sum() {\n    assert_eq!(sum(1, 1), 2);\n}\n' >tests/deliberate_lint.rs
}

v_wasm_test() {
    sed 's/0x3E99_999A/0x3E99_9999/' tests/platform_canary.rs >tests/platform_canary.rs.new
    mv tests/platform_canary.rs.new tests/platform_canary.rs
}

# A new dependency edge in the fuzz crate: cargo rewrites fuzz/Cargo.lock during the run, and
# only a checksum taken before the run sees it.
v_fuzz_lock() {
    awk '{ print } /^lut-rs = / { print "cfg-if = \"=1.0.5\"" }' fuzz/Cargo.toml >fuzz/Cargo.toml.new
    mv fuzz/Cargo.toml.new fuzz/Cargo.toml
}

# The corpus directories in the wrong order: libFuzzer would write new inputs into the
# read-only seed corpus.
v_fuzz_corpus_order() {
    sed 's|"fuzz/corpus/$target" tests/corpus/tier1 --|tests/corpus/tier1 "fuzz/corpus/$target" --|' ci/gates.sh >ci/gates.sh.new
    mv ci/gates.sh.new ci/gates.sh
}

# The gate stops handing memory_bound its ceiling: memory_bound has no default of its own, so it
# must refuse to run (exit 2) rather than measure against a number the gate does not control.
v_fuzz_no_ceiling() {
    sed 's|run env "LUT_RS_SINGLE_ALLOC_LIMIT=$single_alloc_limit" cargo|run env -u LUT_RS_SINGLE_ALLOC_LIMIT cargo|' ci/gates.sh >ci/gates.sh.new
    mv ci/gates.sh.new ci/gates.sh
    grep -q 'env -u LUT_RS_SINGLE_ALLOC_LIMIT cargo' ci/gates.sh
}

# A second, hard-coded -malloc_limit_mb in the fuzz command (SPEC-014): the gate must fail on the
# line, whatever number the bypass uses. $1 is the number.
add_second_limit() {
    sed "s/ -rss_limit_mb=2048 \\\\$/ -malloc_limit_mb=$1 -rss_limit_mb=2048 \\\\/" ci/gates.sh >ci/gates.sh.new
    mv ci/gates.sh.new ci/gates.sh
    grep -q -- "-malloc_limit_mb=$1 -rss_limit_mb=2048" ci/gates.sh
}
v_fuzz_limit_literal() { add_second_limit 2; }
v_fuzz_limit_literal_other() { add_second_limit 64; }

# The `include` list is the whole of what is published (SPEC-026). Each violation edits the copy's
# Cargo.toml, never the real one, and the gate must name the path it objects to.
v_package_extra_file() {
    sed 's|^include = \[|include = ["/tests/**", |' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    grep -q '^include = \["/tests/\*\*", ' Cargo.toml
}
v_package_missing_file() {
    sed '/^ *"\/LICENSE-MIT",$/d' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    ! grep -q '"/LICENSE-MIT"' Cargo.toml
}
# Without the leading slash the pattern matches a README.md at every depth.
v_package_unanchored() {
    sed 's|"/README.md"|"README.md"|' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    grep -q '"README.md"' Cargo.toml
}
# A link rustdoc cannot resolve, in a doc comment on a public item.
v_docs_broken_link() {
    append_lib '/// See [`no_such_item_anywhere`].
pub fn documented() {}'
}

# `include` must name every published path (SPEC-028). Cargo adds the `readme` file whatever
# `include` says, so dropping "/README.md" changes nothing in the listing, and so does dropping
# the `readme` key (cargo then finds README.md by default).
v_package_readme_not_included() {
    sed '/^ *"\/README.md",$/d' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    ! grep -q '"/README.md"' Cargo.toml
}
v_package_readme_key_removed() {
    sed -e '/^ *"\/README.md",$/d' -e '/^readme = /d' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    ! grep -q '"/README.md"' Cargo.toml && ! grep -q '^readme' Cargo.toml
}

# Links in crate doc comments work on docs.rs only as http(s) URLs, #fragments and rustdoc paths
# (SPEC-028). Rustdoc passes a repo-relative link, so only the docs gate's own check catches these.
v_docs_relative_link() {
    append_lib '/// See [the guide](docs/benchmarks.md).
pub fn documented_a() {}'
}
v_docs_relative_no_slash() {
    append_lib '/// See [the log](CHANGELOG.md#unreleased).
pub fn documented_b() {}'
}
# A reference-style link in `//!` lines, which are only valid above every item.
v_docs_relative_reference() {
    {
        printf '//! See [the guide].\n//! [the guide]: ../README.md\n'
        cat src/lib.rs
    } >src/lib.rs.new
    mv src/lib.rs.new src/lib.rs
}
v_docs_relative_example() {
    {
        printf '//! See [the docs](docs/x.md).\n'
        cat examples/raw_video.rs
    } >examples/raw_video.rs.new
    mv examples/raw_video.rs.new examples/raw_video.rs
}
# One link of each allowed form; every target resolves, so the two `cargo doc` runs stay green.
v_docs_valid_links() {
    append_lib '/// Links: [a](https://example.com/a.md), [b](#errors), [c](crate::parse),
/// [d](Lut3d::table()), [e](fn@crate::parse), [f](core::write!).
pub fn documented_c() {}'
}

# Round-1 punch list (HANDOFF-077). Cargo also adds the `license-file` file whatever `include`
# says, so the override must drop that key too.
v_package_license_file_not_included() {
    sed -e 's|^license = .*|license-file = "LICENSE-MIT"|' -e '/^ *"\/LICENSE-MIT",$/d' \
        Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    grep -q '^license-file = "LICENSE-MIT"$' Cargo.toml && ! grep -q '"/LICENSE-MIT"' Cargo.toml
}
# A bad link after a good one on the same line is still found.
v_docs_second_link_same_line() {
    append_lib '/// [a](crate::parse) and [b](docs/two.md).
pub fn documented_d() {}'
}
# CommonMark needs no blank after the colon of a reference definition.
v_docs_reference_no_blank() {
    {
        printf '//! [r3]:docs/r3.md\n'
        cat src/lib.rs
    } >src/lib.rs.new
    mv src/lib.rs.new src/lib.rs
}
# A listed .rs file that is gone must fail the gate, not pass with an empty count.
v_docs_listed_file_missing() {
    rm examples/raw_video.rs
}

# The gate must not change the checkout it runs in: the promotion happens in a copy only.
run_deny_dev_checkout_untouched() {
    id=deny-dev-checkout-untouched
    reason=$(missing_prereq deny)
    if [ -n "$reason" ]; then
        if [ -n "$REQUIRE_ALL" ]; then
            echo "FAIL $id: $reason (REQUIRE_ALL=1)"
            failed=$((failed + 1))
        else
            echo "SKIP $id ($reason)"
            skipped=$((skipped + 1))
        fi
        return 0
    fi
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    if ! (cd "$dir" && v_deny_dev_permissive); then
        echo "FAIL $id: could not apply the setup"
        failed=$((failed + 1))
        return 0
    fi
    cp "$dir/Cargo.toml" "$dir.Cargo.toml.saved"
    if ! (cd "$dir" && sh ci/gates.sh deny) >"$dir.control.log" 2>&1; then
        echo "FAIL $id: gate 'deny' did not pass on a permissive dev-dependency"
        sed -n '1,40p' "$dir.control.log"
        failed=$((failed + 1))
        return 0
    fi
    if ! cmp -s "$dir/Cargo.toml" "$dir.Cargo.toml.saved"; then
        echo "FAIL $id: the gate changed the checkout's Cargo.toml"
        failed=$((failed + 1))
        return 0
    fi
    echo "PASS $id"
    passed=$((passed + 1))
}

# The package gate edits a manifest in a copy (`readme = false`): the checkout's Cargo.toml must be
# byte-identical after it ran. Modelled on run_deny_dev_checkout_untouched.
run_package_checkout_untouched() {
    id=package-checkout-untouched
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    cp "$dir/Cargo.toml" "$dir.Cargo.toml.saved"
    if ! (cd "$dir" && sh ci/gates.sh package) >"$dir.control.log" 2>&1; then
        echo "FAIL $id: gate 'package' did not pass on the unmodified copy"
        sed -n '1,40p' "$dir.control.log"
        failed=$((failed + 1))
        return 0
    fi
    if ! cmp -s "$dir/Cargo.toml" "$dir.Cargo.toml.saved"; then
        echo "FAIL $id: the gate changed the checkout's Cargo.toml"
        failed=$((failed + 1))
        return 0
    fi
    echo "PASS $id"
    passed=$((passed + 1))
}

# No source change: the violation is the environment (see VIOLATION_ENV below).
v_none() { :; }

# SPEC-039: the stated version. A lockfile, a README install line or the CHANGELOG heading left
# behind. The lockfile case edits the lut-rs entry (not the first package in the file) and the
# README case the last of the install lines, so a check that reads only the first of either passes.
v_package_lock_version() {
    awk 'p && /^version = / { print "version = \"0.0.9\""; p = 0; next }
        $0 == "name = \"lut-rs\"" { p = 1 }
        { print }' fuzz/Cargo.lock >fuzz/Cargo.lock.new
    mv fuzz/Cargo.lock.new fuzz/Cargo.lock
    test "$(grep -c '^version = "0\.0\.9"$' fuzz/Cargo.lock)" -eq 1
}

v_package_readme_version() {
    sed 's/^\(lut-rs = { version = \)"[^"]*"\(, features = \["std"\] }\)/\1"0.0"\2/' README.md >README.md.new
    mv README.md.new README.md
    test "$(grep -c '^lut-rs = { version = "0\.0", features' README.md)" -eq 1
}

v_package_changelog_version() {
    v=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml | sed -n '1p')
    sed "s/^## \[$v\] - /## [$v-rc] - /" CHANGELOG.md >CHANGELOG.md.new
    mv CHANGELOG.md.new CHANGELOG.md
    grep -q "^## \[$v-rc\] - " CHANGELOG.md
}

run_case lint-unsafe clippy 'unsafe.code' v_lint_unsafe
run_case lint-unwrap clippy 'unwrap.used' v_lint_unwrap
run_case lint-expect clippy 'expect.used' v_lint_expect
run_case lint-indexing clippy 'indexing.slicing' v_lint_indexing
run_case lint-panic clippy 'clippy::panic' v_lint_panic
run_case lint-arithmetic clippy 'arithmetic.side.effects' v_lint_arithmetic
# A warn-level lint only fails because of -D warnings.
run_case lint-cast clippy 'cast.possible.truncation' v_lint_cast
run_case lint-tests-target clippy 'arithmetic.side.effects' v_lint_tests_target
run_case format fmt 'Diff in' v_format
run_case test-fails test 'deliberately_failing' v_failing_test
run_case test-fails-std test 'deliberately_failing_with_std' v_failing_test_std
run_case test-fails-nostd test 'deliberately_failing_without_std' v_failing_test_nostd
# The `... FAILED` suffix matters: the debug runs print `f16_exhaustive ... ignored`.
run_case test-f16-exhaustive test 'f16_exhaustive \.\.\. FAILED' v_f16_digest
run_case test-u8-exhaustive test 'u8_every_input_every_corpus_table \.\.\. FAILED' v_u8_corpus_count
run_case test-u16-corpus test 'u16_every_value_every_corpus_table \.\.\. FAILED' v_u16_corpus_count
run_case zero-deps zero-deps 'expected exactly one line' v_zero_deps
run_case zero-deps-optional zero-deps 'expected exactly one line' v_zero_deps_optional
run_case zero-deps-target zero-deps 'expected exactly one line' v_zero_deps_target
run_case licence deny 'GPL-3.0' v_licence
# SPEC-029: the deny gate also checks dev-dependencies (a promoted copy; cargo-deny alone does not).
run_case licence-dev deny 'deny: the failure above is in a dev-dependency' v_licence_dev
run_case licence-dev-target deny 'deny: the failure above is in a dev-dependency' v_licence_dev_target
run_case licence-dev-dotted deny 'deny: the failure above is in a dev-dependency' v_licence_dev_dotted
run_case deny-dev-with-build-deps deny 'deny: cannot check dev-dependencies: the manifest already has build-dependencies' v_deny_dev_with_build_deps
run_case deny-dev-unhandled-form deny 'deny: cannot check dev-dependencies: a form the check does not promote' v_deny_dev_unhandled_form
run_control deny-dev-control deny '^deny: dev-dependencies checked as build-dependencies in a copy \(0 tables\)$'
run_control deny-dev-permissive deny '\(1 tables\)$' v_deny_dev_permissive
run_case deny-dev-build-header-comment deny 'deny: cannot check dev-dependencies: the manifest already has build-dependencies' v_deny_dev_build_header_comment
run_case deny-dev-build-dotted-key deny 'deny: cannot check dev-dependencies: the manifest already has build-dependencies' v_deny_dev_build_dotted_key
run_case licence-dev-two-tables deny 'deny: the failure above is in a dev-dependency' v_licence_dev_two_tables
run_deny_dev_checkout_untouched
run_case msrv msrv '1\.99' v_msrv
run_case nostd nostd 'E0463' v_nostd
run_case wasm-build wasm-build 'error: x' v_wasm_build
run_case wasm-test wasm-test 'failed to run main module' v_wasm_test

run_case package-extra-file package 'package: unexpected path: tests/' v_package_extra_file
run_case package-missing-file package 'package: missing path: LICENSE-MIT' v_package_missing_file
# A nested README.md is named, whichever of the repository's READMEs the copy lists first.
run_case package-unanchored package 'package: unexpected path: (guidance/agents|tests/corpus)/README\.md' v_package_unanchored
run_case docs-broken-link docs 'unresolved link to .no_such_item_anywhere.' v_docs_broken_link
run_case package-readme-not-included package 'package: published but not named by include: README\.md' v_package_readme_not_included
run_case package-readme-key-removed package 'package: published but not named by include: README\.md' v_package_readme_key_removed
run_control package-include-control package '^package: every published path is named by include$'
run_case package-lock-version package 'package: fuzz/Cargo\.lock pins lut-rs 0\.0\.9' v_package_lock_version
run_case package-readme-version package 'package: README\.md:[0-9]+ says lut-rs 0\.0' v_package_readme_version
run_case package-changelog-version package 'package: CHANGELOG\.md has no heading for' v_package_changelog_version
run_package_checkout_untouched
run_case docs-relative-link docs 'docs: link target is neither http\(s\) nor a rustdoc path: src/lib\.rs:[0-9]+: docs/benchmarks\.md' v_docs_relative_link
run_case docs-relative-no-slash docs 'docs: link target is neither http\(s\) nor a rustdoc path: src/lib\.rs:[0-9]+: CHANGELOG\.md#unreleased' v_docs_relative_no_slash
run_case docs-relative-reference docs 'docs: link target is neither http\(s\) nor a rustdoc path: src/lib\.rs:[0-9]+: \.\./README\.md' v_docs_relative_reference
run_case docs-relative-example docs 'docs: link target is neither http\(s\) nor a rustdoc path: examples/raw_video\.rs:[0-9]+: docs/x\.md' v_docs_relative_example
run_control docs-valid-links docs '^docs: [1-9][0-9]* links in [1-9][0-9]* published \.rs files' v_docs_valid_links
run_case package-license-file-not-included package 'package: published but not named by include: LICENSE-MIT' v_package_license_file_not_included
run_case docs-second-link-same-line docs 'docs: link target is neither http\(s\) nor a rustdoc path: src/lib\.rs:[0-9]+: docs/two\.md' v_docs_second_link_same_line
run_case docs-reference-no-blank docs 'docs: link target is neither http\(s\) nor a rustdoc path: src/lib\.rs:[0-9]+: docs/r3\.md' v_docs_reference_no_blank
run_case docs-listed-file-missing docs 'docs: listed in ci/package-files\.txt but not readable: examples/raw_video\.rs' v_docs_listed_file_missing

# The agents gate (SPEC-030): the build and verify sessions' cold read stays small and named.
# A cycle file is gone: the verify file.
v_agents_missing_cycle_file() {
    rm guidance/cycles/verify.md
}

# The build file's sections line names no section.
v_agents_no_sections_line() {
    sed 's/^just agents-section .*$/just agents-section/' guidance/cycles/build.md >guidance/cycles/build.md.new
    mv guidance/cycles/build.md.new guidance/cycles/build.md
    grep -qx 'just agents-section' guidance/cycles/build.md
}

# The verify file's sections line also names section 99, which AGENTS.md does not have.
v_agents_unknown_section() {
    sed 's/^\(just agents-section [0-9 ]*\)$/\1 99/' guidance/cycles/verify.md >guidance/cycles/verify.md.new
    mv guidance/cycles/verify.md.new guidance/cycles/verify.md
    grep -Eq '^just agents-section( [0-9]+)* 99$' guidance/cycles/verify.md
}

# Two rule lines come back under AGENTS.md's "During build" pointer, which stays in place: the
# pointer's three lines plus two make five, one over the limit of four.
v_agents_rules_regrown() {
    awk '
        /^### During \*\*build\*\*/ { inbuild = 1; print; next }
        inbuild && !done && text && /^$/ {
            for (i = 0; i < 2; i++) print "- a rule"
            done = 1
        }
        inbuild && !done && NF { text = 1 }
        { print }' AGENTS.md >AGENTS.md.new
    mv AGENTS.md.new AGENTS.md
    test "$(grep -c '^- a rule$' AGENTS.md)" -eq 2
}

# The pointer line stays but names no path: "During build" no longer says where the rules are.
v_agents_pointer_removed() {
    sed 's|^\(The rules for this cycle are in \)`guidance/cycles/build\.md`|\1the cycle file|' AGENTS.md >AGENTS.md.new
    mv AGENTS.md.new AGENTS.md
    if grep -q 'rules for this cycle are in `guidance/cycles/build\.md`' AGENTS.md; then
        return 1
    fi
    grep -q '^The rules for this cycle are in the cycle file;' AGENTS.md
}

# The toolchain brief, which both cycles read, grows by exactly the bytes that take the larger cold
# read to 42,001: one byte over the budget, so a limit one byte higher would pass. The sizes come
# from the gate's own pass line on the unchanged tree.
v_agents_over_budget() {
    sh ci/gates.sh agents >agents-sizes.log
    larger=$(sed -n 's/^agents: build cold read \([0-9]*\) bytes in 4 files; verify cold read \([0-9]*\) bytes in 4 files$/\1 \2/p' agents-sizes.log |
        awk '{ print ($1 > $2 ? $1 : $2) }')
    rm agents-sizes.log
    test -n "$larger"
    pad=$((42001 - larger))
    test "$pad" -gt 0
    awk -v n="$pad" 'BEGIN { for (i = 0; i < n; i++) printf "x" }' >>guidance/toolchain-brief.md
}

# The build file gets a second sections line above the real one, indented so that the strict form
# `^just agents-section( [0-9]+)+$` does not match it: a session could follow it while the gate
# measures the real line, and a gate that counted only the strict form would see one line.
v_agents_decoy_line() {
    awk '/^just agents-section( [0-9]+)+$/ && !done { print "  just agents-section 6"; done = 1 } { print }' \
        guidance/cycles/build.md >guidance/cycles/build.md.new
    mv guidance/cycles/build.md.new guidance/cycles/build.md
    test "$(grep -Ec '^[[:space:]]*just agents-section' guidance/cycles/build.md)" -eq 2 &&
        test "$(grep -Ec '^just agents-section( [0-9]+)+$' guidance/cycles/build.md)" -eq 1
}

# The verify file's prose names another sections file than its sections line writes, and names the
# real one nowhere.
v_agents_stale_file_name() {
    sed 's|target/agents-section-6-9-11-12-13-16\.md|target/agents-section-6-12-13.md|' guidance/cycles/verify.md >guidance/cycles/verify.md.new
    mv guidance/cycles/verify.md.new guidance/cycles/verify.md
    grep -q 'target/agents-section-6-12-13\.md' guidance/cycles/verify.md &&
        ! grep -q 'target/agents-section-6-9-11-12-13-16\.md' guidance/cycles/verify.md
}

# The verify file keeps the real name and gains a second, stale one: every mention must be the file
# the sections line writes, not only one of them (PATCH-003 verify punch item).
v_agents_stale_file_name_extra() {
    printf '\nIf it is missing, read `target/agents-section-6-12-13.md` from the last run.\n' >>guidance/cycles/verify.md
    grep -q 'target/agents-section-6-12-13\.md' guidance/cycles/verify.md &&
        grep -q 'target/agents-section-6-9-11-12-13-16\.md' guidance/cycles/verify.md
}

# The build file's rules body is cut to exactly 19 non-blank lines, one under the floor of 20.
v_agents_rules_body_short() {
    awk '
        $0 == "## Build rules (moved from AGENTS.md §15, SPEC-030)" { inside = 1; print; next }
        inside && /^## / { inside = 0 }
        inside && NF { kept++ }
        inside && kept > 19 { next }
        { print }' guidance/cycles/build.md >guidance/cycles/build.md.new
    mv guidance/cycles/build.md.new guidance/cycles/build.md
    test "$(awk '
        $0 == "## Build rules (moved from AGENTS.md §15, SPEC-030)" { inside = 1; next }
        inside && /^## / { inside = 0 }
        inside && NF { n++ }
        END { print n + 0 }' guidance/cycles/build.md)" -eq 19
}

# The twin of v_agents_pointer_removed for the verify pointer.
v_agents_pointer_removed_verify() {
    sed 's|^\(The rules for this cycle are in \)`guidance/cycles/verify\.md`|\1the cycle file|' AGENTS.md >AGENTS.md.new
    mv AGENTS.md.new AGENTS.md
    if grep -q 'rules for this cycle are in `guidance/cycles/verify\.md`' AGENTS.md; then
        return 1
    fi
    grep -q '^The rules for this cycle are in the cycle file;' AGENTS.md
}

# The toolchain brief grows by exactly the bytes that take the larger cold read to 42,000: the
# budget itself, which must pass (a gate that fails on equal would survive the over-budget case).
v_agents_at_budget() {
    sh ci/gates.sh agents >agents-sizes.log
    larger=$(sed -n 's/^agents: build cold read \([0-9]*\) bytes in 4 files; verify cold read \([0-9]*\) bytes in 4 files$/\1 \2/p' agents-sizes.log |
        awk '{ print ($1 > $2 ? $1 : $2) }')
    rm agents-sizes.log
    test -n "$larger"
    pad=$((42000 - larger))
    test "$pad" -gt 0
    awk -v n="$pad" 'BEGIN { for (i = 0; i < n; i++) printf "x" }' >>guidance/toolchain-brief.md
}

run_case agents-missing-cycle-file agents 'agents: missing guidance/cycles/verify\.md' v_agents_missing_cycle_file
run_case agents-no-sections-line agents 'has no "just agents-section" line' v_agents_no_sections_line
run_case agents-unknown-section agents 'names section 99, which AGENTS\.md does not have' v_agents_unknown_section
run_case agents-rules-regrown agents '"During build" holds rules again' v_agents_rules_regrown
run_case agents-pointer-removed agents '"During build" holds rules again' v_agents_pointer_removed
run_case agents-over-budget agents 'cold read is [0-9]+ bytes, over its 42000-byte budget' v_agents_over_budget
run_case agents-decoy-line agents 'has 2 "just agents-section" lines' v_agents_decoy_line
run_case agents-stale-file-name agents 'names target/agents-section-6-12-13\.md but its sections line writes' v_agents_stale_file_name
run_case agents-stale-file-name-extra agents 'names target/agents-section-6-12-13\.md but its sections line writes' v_agents_stale_file_name_extra
run_case agents-rules-body-short agents 'has 19 rule lines under its rules heading' v_agents_rules_body_short
run_case agents-pointer-removed-verify agents '"During verify" holds rules again' v_agents_pointer_removed_verify
run_control agents-at-budget agents '^agents: (build|verify) cold read [0-9]+ bytes in 4 files; (build|verify) cold read [0-9]+ bytes in 4 files$' v_agents_at_budget
v_agents_recipe_prints() {
    sed 's|^    sh ci/agents-section.sh --write {{SECTIONS}}$|    sh ci/agents-section.sh {{SECTIONS}}|' app.just >app.just.new
    mv app.just.new app.just
    ! grep -q -- '--write {{SECTIONS}}' app.just
}
v_agents_write_differs() {
    # The written file drops its last line; stdout is unchanged.
    sed 's|^    if ! sh ci/agents-section.sh "\$@" >"\$out"; then$|    if ! sh ci/agents-section.sh "$@" \| sed '"'"'$d'"'"' >"$out"; then|' ci/agents-section.sh >ci/agents-section.sh.new
    mv ci/agents-section.sh.new ci/agents-section.sh
    grep -q "sed '\$d'" ci/agents-section.sh
}
run_case agents-recipe-prints agents 'the agents-section recipe does not write the sections to a file' v_agents_recipe_prints
run_case agents-write-differs agents 'the build sections file is not the sections read' v_agents_write_differs
run_control agents-control agents '^agents: build cold read [0-9]+ bytes in 4 files; verify cold read [0-9]+ bytes in 4 files$'

# The gate pins its own compiler and asserts it is exactly 1.90.0; pointing it at
# another toolchain must fail it. The control runs without the override.
VIOLATION_ENV='MSRV_TOOLCHAIN=stable'
run_case msrv-wrong-compiler msrv 'expected rustc 1\.90\.0' v_none
VIOLATION_ENV=

# The fuzz gate (DEC-014): a control, then three red cases, each run for 10 seconds per
# target. The control runs once; the red cases skip their own. The gate runs the fuzz
# targets under libFuzzer, so each red case fails for libFuzzer's own reason: a panic is a
# `deadly signal`, a 4 MiB allocation under -malloc_limit_mb=2 is an `out-of-memory`, and a
# memory ratio of 1 is a breach reported by the memory_bound bin.
FUZZ_SECONDS=10
export FUZZ_SECONDS
# The control also shows the flags the gate ran with: the time per target, and DEC-014's limits.
run_control fuzz-control fuzz \
    'fuzz run parse fuzz/corpus/parse tests/corpus/tier1 -- -max_total_time=10 -max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048'
SKIP_CONTROL=1
VIOLATION_ENV='LUT_RS_FUZZ_FAULT=panic'
run_case fuzz-panic fuzz 'deadly signal' v_none
VIOLATION_ENV='LUT_RS_FUZZ_FAULT=alloc'
run_case fuzz-alloc fuzz 'out-of-memory \(malloc\(4194304\)' v_none
# The writer's target (SPEC-011): the hook changes one byte of the written text before it is
# read back, so W1 must fire. The other two targets ignore this value and run clean first.
VIOLATION_ENV='LUT_RS_FUZZ_FAULT=write'
run_case fuzz-write fuzz 'write property failed: W1' v_none
# The apply target (SPEC-020), run alone: the same two hooks as every target, and `apply`, which
# flips one bit of a `u16` output, so the target's own property (equal to apply_f32 then quantise)
# must fire. fuzz-control above runs the target clean.
VIOLATION_ENV='FUZZ_TARGETS=apply LUT_RS_FUZZ_FAULT=panic'
run_case fuzz-apply-panic fuzz 'deadly signal' v_none
VIOLATION_ENV='FUZZ_TARGETS=apply LUT_RS_FUZZ_FAULT=alloc'
run_case fuzz-apply-alloc fuzz 'out-of-memory \(malloc\(4194304\)' v_none
VIOLATION_ENV='FUZZ_TARGETS=apply LUT_RS_FUZZ_FAULT=apply'
run_case fuzz-apply-property fuzz 'apply property failed' v_none
VIOLATION_ENV='LUT_RS_MEMORY_RATIO=1'
run_case fuzz-memory fuzz 'memory_bound: BREACH' v_none
# A single-allocation ceiling below the 1.5 MiB the max_len worst case needs.
VIOLATION_ENV='LUT_RS_SINGLE_ALLOC_LIMIT=1000000'
run_case fuzz-single-alloc fuzz 'single allocation of [0-9]+ bytes reaches the ceiling' v_none
VIOLATION_ENV=
# More reds for the gate's own guards (not DEC-014's three): a lock file that changes
# during the run, a seed corpus that is written to, and a ceiling the gate does not pass.
run_case fuzz-lock fuzz 'fuzz/Cargo.lock changed during the gate' v_fuzz_lock
run_case fuzz-corpus-order fuzz 'tests/corpus/tier1 changed during the gate' v_fuzz_corpus_order
# SPEC-013: the ceiling comes from the gate's one number; memory_bound has no default (exit 2).
run_case fuzz-ceiling-unset fuzz 'LUT_RS_SINGLE_ALLOC_LIMIT is not set' v_fuzz_no_ceiling
# SPEC-014: a second hard-coded -malloc_limit_mb fails the gate, naming its line; the control is
# the unmodified script (fuzz-control above). The second number is not `2`, so a check that only
# looks for `=2` is red too.
run_case fuzz-limit-literal fuzz 'ci/gates.sh hard-codes -malloc_limit_mb= on line [0-9]+ instead of' v_fuzz_limit_literal
run_case fuzz-limit-literal-other fuzz 'ci/gates.sh hard-codes -malloc_limit_mb= on line [0-9]+ instead of' v_fuzz_limit_literal_other
SKIP_CONTROL=

# The 24-hour workflow (SPEC-025): chunks of the fuzz gate that write stats records, and a summary
# gate that reads them. Each case runs real chunks of the `parse` target (FUZZ_SECONDS each, from the
# same copy) and then the summary, once as the control and once on the violation, and checks that the
# summary failed for the case's own cause and for no other. No stats file is written by hand.
#
# long_begin <id>: set $dir to a fresh copy; return 1 (the case is over) when it cannot run here.
long_begin() {
    reason=$(missing_prereq fuzz)
    if [ -n "$reason" ]; then
        if [ -n "$REQUIRE_ALL" ]; then
            echo "FAIL $1: $reason (REQUIRE_ALL=1)"
            failed=$((failed + 1))
        else
            echo "SKIP $1 ($reason)"
            skipped=$((skipped + 1))
        fi
        return 1
    fi
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
}

long_fail() {
    echo "FAIL $1: $2"
    [ -z "${3:-}" ] || sed -n '1,40p' "$3"
    failed=$((failed + 1))
}

# long_chunk <id> <chunk> <stats-dir> [NAME=value ...]: one chunk of the gate on $dir, one target,
# writing <stats-dir>/parse-<chunk>.stats; the log is <stats-dir>/chunk-<chunk>.log. The exit status
# is the gate's (the caller decides whether a failure is the point).
long_chunk() {
    chunk=$2
    stats_dir=$3
    shift 3
    mkdir -p "$stats_dir"
    (cd "$dir" && env FUZZ_TARGETS=parse FUZZ_SECONDS="${FUZZ_SECONDS:-10}" FUZZ_CHUNK="$chunk" \
        FUZZ_STATS="$stats_dir/parse-$chunk.stats" "$@" sh ci/gates.sh fuzz) >"$stats_dir/chunk-$chunk.log" 2>&1
}

# long_clean_chunk <id> <chunk> <stats-dir>: a chunk that must pass and write a clean record.
long_clean_chunk() {
    if ! long_chunk "$1" "$2" "$3"; then
        long_fail "$1" "chunk $2 did not pass on the unmodified copy" "$3/chunk-$2.log"
        return 1
    fi
    if [ ! -f "$3/parse-$2.stats" ]; then
        long_fail "$1" "chunk $2 passed, but FUZZ_STATS wrote no record"
        return 1
    fi
    if ! grep -q '^result=clean$' "$3/parse-$2.stats"; then
        long_fail "$1" "chunk $2 passed, but its record does not say result=clean" "$3/parse-$2.stats"
        return 1
    fi
}

# long_summary <stats-dir> <log> [NAME=value ...]: the summary gate on $dir; its status is the gate's.
long_summary() {
    summary_stats=$1
    summary_log=$2
    shift 2
    (cd "$dir" && env FUZZ_TARGETS=parse FUZZ_STATS_DIR="$summary_stats" "$@" sh ci/gates.sh fuzz-summary) >"$summary_log" 2>&1
}

# long_summary_green <id> <stats-dir> <chunks> [NAME=value ...]: the control. The summary passes and
# its line says clean over <chunks> chunks.
long_summary_green() {
    green_id=$1
    green_stats=$2
    green_chunks=$3
    shift 3
    if ! long_summary "$green_stats" "$green_stats.control.log" FUZZ_CHUNKS="$green_chunks" "$@"; then
        long_fail "$green_id" "the control summary failed" "$green_stats.control.log"
        return 1
    fi
    if ! grep -Eq "^fuzz-summary: parse clean, [0-9]+ s in $green_chunks chunks, [0-9]+ runs, corpus [0-9]+ -> [0-9]+ files, peak rss [0-9]+ MB\$" "$green_stats.control.log"; then
        long_fail "$green_id" "the control summary passed, but without its clean line for parse" "$green_stats.control.log"
        return 1
    fi
}

# long_summary_red <id> <stats-dir> <cause> <pattern> [NAME=value ...]: the violation. The summary
# fails, its log matches <pattern>, and it names no other cause: <cause> is one of CRASH, MISSING,
# CHAIN BROKEN and TOO FEW SECONDS, so a case cannot pass because another check fired.
long_summary_red() {
    red_id=$1
    red_stats=$2
    red_cause=$3
    red_pattern=$4
    shift 4
    if long_summary "$red_stats" "$red_stats.violation.log" "$@"; then
        long_fail "$red_id" "the summary passed on the violation" "$red_stats.violation.log"
        return 1
    fi
    if ! grep -Eq -- "$red_pattern" "$red_stats.violation.log"; then
        long_fail "$red_id" "the summary failed, but not for the expected reason ($red_pattern)" "$red_stats.violation.log"
        return 1
    fi
    for other in 'CRASH' 'MISSING' 'CHAIN BROKEN' 'TOO FEW SECONDS' 'parse clean'; do
        if [ "$other" != "$red_cause" ] && grep -Fq -- "$other" "$red_stats.violation.log"; then
            long_fail "$red_id" "the summary also reports '$other'" "$red_stats.violation.log"
            return 1
        fi
    done
}

# A panic planted in the parse target (the existing LUT_RS_FUZZ_FAULT=panic variant) in chunk 1: the
# chunk fails as the gate does today, its record says result=crash, and the summary names the crash
# although a second chunk was expected and never ran (it must not read as clean). The control is two
# clean chunks.
long_case_crash() {
    id=fuzz-long-crash
    long_begin "$id" || return 0
    long_clean_chunk "$id" 1 "$dir.ok" || return 0
    long_clean_chunk "$id" 2 "$dir.ok" || return 0
    long_summary_green "$id" "$dir.ok" 2 FUZZ_REQUIRED_SECONDS=1 || return 0
    if long_chunk "$id" 1 "$dir.bad" LUT_RS_FUZZ_FAULT=panic; then
        long_fail "$id" "the planted panic did not fail the chunk" "$dir.bad/chunk-1.log"
        return 0
    fi
    if ! grep -q 'deadly signal' "$dir.bad/chunk-1.log"; then
        long_fail "$id" "the chunk failed, but not on the planted panic" "$dir.bad/chunk-1.log"
        return 0
    fi
    if ! grep -q '^result=crash$' "$dir.bad/parse-1.stats"; then
        long_fail "$id" "the crashed chunk's record does not say result=crash" "$dir.bad/parse-1.stats"
        return 0
    fi
    long_summary_red "$id" "$dir.bad" CRASH '^fuzz-summary: parse CRASH in chunk 1 \((crash|oom|timeout)-[0-9a-f]+\)$' \
        FUZZ_CHUNKS=2 FUZZ_REQUIRED_SECONDS=1 || return 0
    echo "PASS $id"
    passed=$((passed + 1))
}

# Two chunks, with fuzz/corpus/parse emptied between them: chunk 2 starts from nothing, so it does not
# start from what chunk 1 ended with. The control carries the corpus (nothing is touched), and the
# violation reuses the control's chunk 1 record.
long_case_chain_broken() {
    id=fuzz-long-chain-broken
    long_begin "$id" || return 0
    long_clean_chunk "$id" 1 "$dir.ok" || return 0
    long_clean_chunk "$id" 2 "$dir.ok" || return 0
    long_summary_green "$id" "$dir.ok" 2 FUZZ_REQUIRED_SECONDS=1 || return 0
    rm -rf "$dir/fuzz/corpus/parse"
    long_clean_chunk "$id" 2 "$dir.bad" || return 0
    cp "$dir.ok/parse-1.stats" "$dir.bad/parse-1.stats"
    long_summary_red "$id" "$dir.bad" 'CHAIN BROKEN' \
        '^fuzz-summary: parse CHAIN BROKEN: chunk 2 starts from 0 files, chunk 1 ended with [1-9][0-9]*$' \
        FUZZ_CHUNKS=2 FUZZ_REQUIRED_SECONDS=1 || return 0
    echo "PASS $id"
    passed=$((passed + 1))
}

# Two chunks run, three expected. The control expects two.
long_case_missing_chunk() {
    id=fuzz-long-missing-chunk
    long_begin "$id" || return 0
    long_clean_chunk "$id" 1 "$dir.ok" || return 0
    long_clean_chunk "$id" 2 "$dir.ok" || return 0
    long_summary_green "$id" "$dir.ok" 2 FUZZ_REQUIRED_SECONDS=1 || return 0
    long_summary_red "$id" "$dir.ok" MISSING '^fuzz-summary: parse MISSING chunk 3 of 3$' \
        FUZZ_CHUNKS=3 FUZZ_REQUIRED_SECONDS=1 || return 0
    echo "PASS $id"
    passed=$((passed + 1))
}

# Two chunks whose reported seconds add to S, and a requirement of S + 1. The control requires S.
long_case_short() {
    id=fuzz-long-short
    long_begin "$id" || return 0
    long_clean_chunk "$id" 1 "$dir.ok" || return 0
    long_clean_chunk "$id" 2 "$dir.ok" || return 0
    # The seconds libFuzzer itself reported ("Done N runs in S second(s)"), which exceed the 10
    # requested, so a record or a summary that used the request would be short of them.
    reported=0
    for k in 1 2; do
        done_seconds=$(sed -n 's/^Done [0-9]* runs in \([0-9]*\) second.*$/\1/p' "$dir.ok/chunk-$k.log")
        record_seconds=$(sed -n 's/^fuzzed_seconds=//p' "$dir.ok/parse-$k.stats")
        if [ -z "$done_seconds" ] || [ "$done_seconds" != "$record_seconds" ]; then
            long_fail "$id" "chunk $k: the record says $record_seconds s fuzzed, libFuzzer's log says '$done_seconds'" "$dir.ok/parse-$k.stats"
            return 0
        fi
        reported=$((reported + done_seconds))
    done
    long_summary_green "$id" "$dir.ok" 2 FUZZ_REQUIRED_SECONDS="$reported" || return 0
    long_summary_red "$id" "$dir.ok" 'TOO FEW SECONDS' \
        "^fuzz-summary: parse TOO FEW SECONDS: $reported s fuzzed, $((reported + 1)) s required\$" \
        FUZZ_CHUNKS=2 FUZZ_REQUIRED_SECONDS=$((reported + 1)) || return 0
    echo "PASS $id"
    passed=$((passed + 1))
}

long_case_crash
long_case_chain_broken
long_case_missing_chunk
long_case_short

# The bench gate (SPEC-023, DEC-010) compares the checkout with a base commit, so these cases run in
# a git repository: the copy is committed untouched as commit A, the violation is committed as B on
# top of A, and the gate runs on B with BENCH_BASE=A. The control commits nothing as B (an empty
# commit) and must pass. The violation is its own commit so a gate that builds the base from the head
# tree, or from HEAD instead of BENCH_BASE, sees no difference and passes: the case shows that red.
# Neither case needs the network or the container: they run on the host and in CI.

# Every apply path is slower in the report and parse_65, which the violation does not touch, is not.
check_bench_slowdown() {
    for path in tetrahedral_u16_rgb tetrahedral_u8_rgb tetrahedral_f32_rgb \
        trilinear_u16_rgb trilinear_u8_rgb trilinear_f32_rgb; do
        if ! grep -Eq "^$path .*FAIL slower" "$1"; then
            echo "no 'FAIL slower' row for $path"
            return 1
        fi
    done
    if grep -Eq '^parse_65 .*FAIL' "$1"; then
        echo 'parse_65 failed, and the violation does not touch it'
        return 1
    fi
    grep -Fq 'bench: FAIL (6 paths)' "$1"
}

# Output changed for the two u16 apply paths, and the gate failed. The path count is not checked:
# on a noisy runner another path can dip under 0.90 as well, which is not what this case tests.
check_bench_bit_moved() {
    for path in tetrahedral_u16_rgb trilinear_u16_rgb; do
        if ! grep -Eq "^$path .*FAIL output changed" "$1"; then
            echo "no 'FAIL output changed' row for $path"
            return 1
        fi
    done
    if ! grep -Eq '^bench: FAIL' "$1"; then
        echo "no 'bench: FAIL' line"
        return 1
    fi
}

# The bench crate's own pinned tests fail while the comparison passes: both sides run the head's
# bench sources, so a wrong workload moves the same bits on both and only the unit tests see it.
# The gate must still fail, after the comparison, and say why (SPEC-023 verify, punch-list item 1).
check_bench_check_fails() {
    if ! grep -Fq 'test workload::tests::workload_outputs_pinned ... FAILED' "$1"; then
        echo 'the pinned-output unit test did not fail'
        return 1
    fi
    if ! grep -Fq 'bench: PASS' "$1"; then
        echo 'the comparison did not pass, so the check-failure path was not reached'
        return 1
    fi
    grep -Fq "bench: the comparison passed, but the bench crate's own checks failed" "$1"
}

# Each pixel goes through apply_pixel twice, the first time on a copy whose result is passed
# through black_box and discarded: the work doubles and no output bit moves. `apply_u8` has its
# own pixel loop (`src/fast_u8.rs`, SPEC-034), so its per-pixel lookup is doubled the same way.
v_bench_slowdown() {
    awk '
        /self\.apply_pixel\(chunk, bgr, / {
            twice = $0
            sub(/chunk,/, "first.as_mut_slice(),", twice)
            print "                    let mut first = [chunk[0], chunk[1], chunk[2]];"
            print twice
            print "                    core::hint::black_box(&first);"
        }
        { print }' src/apply.rs >src/apply.rs.new
    mv src/apply.rs.new src/apply.rs
    test "$(grep -c 'first.as_mut_slice()' src/apply.rs)" -eq 2 || return 1
    awk '
        /^    let \[out_r, out_g, out_b\] = pixel\(\[\*r, \*c1, \*b\], s\);$/ {
            print "    core::hint::black_box(pixel(core::hint::black_box([*r, *c1, *b]), s));"
        }
        { print }' src/fast_u8.rs >src/fast_u8.rs.new
    mv src/fast_u8.rs.new src/fast_u8.rs
    test "$(grep -c 'core::hint::black_box(pixel(' src/fast_u8.rs)" -eq 1
}

# Every u16 result code below 65535 is one higher: the speed is the same and the u16 output moves.
v_bench_bit_moved() {
    awk '
        /^        u16::try_from\(quantise\(y, 65535\.0\)\)\.unwrap_or\(u16::MAX\)$/ {
            print "        let code = u16::try_from(quantise(y, 65535.0)).unwrap_or(u16::MAX);"
            print "        if code < u16::MAX { code + 1 } else { code }"
            next
        }
        { print }' src/apply.rs >src/apply.rs.new
    mv src/apply.rs.new src/apply.rs
    grep -q 'if code < u16::MAX' src/apply.rs
}

# The workload applies with Layout::Rgba in place of Layout::Rgb: a wrong workload that the pinned
# output digests catch and the A/B comparison cannot (both sides run it).
v_bench_check_fails() {
    sed 's/^            Layout::Rgb,$/            Layout::Rgba,/' bench/src/workload.rs >bench/src/workload.rs.new
    mv bench/src/workload.rs.new bench/src/workload.rs
    grep -q '^            Layout::Rgba,$' bench/src/workload.rs
}

# run_bench_case <id> <setup-function> <check-function>
run_bench_case() {
    id=$1
    setup=$2
    check=$3
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    commit="git -c user.name=selftest -c user.email=selftest@invalid commit -q"

    if ! (cd "$dir" && git init -q && git add -A && $commit -m a) >"$dir.git.log" 2>&1; then
        echo "FAIL $id: could not commit the copy"
        sed -n '1,40p' "$dir.git.log"
        failed=$((failed + 1))
        return 0
    fi
    base=$(git -C "$dir" rev-parse HEAD)

    # The control: commit B is empty, so the two sides are the same code.
    if ! (cd "$dir" && $commit --allow-empty -m b && BENCH_BASE=$base sh ci/gates.sh bench) >"$dir.control.log" 2>&1; then
        echo "FAIL $id: control did not pass with an empty commit B"
        sed -n '1,60p' "$dir.control.log"
        failed=$((failed + 1))
        return 0
    fi

    # The control's ratios, so a CI log shows how steady the runner was (SPEC-023, STOP rule).
    echo "  $id control report:"
    grep -E '^(path|[a-z0-9_]+) +(unit|MP/s|MB/s) ' "$dir.control.log" | sed 's/^/    /'

    # The violation, as its own commit B on top of A.
    if ! (cd "$dir" && git reset -q --hard "$base" && "$setup" && git add -A && $commit -m b) >"$dir.git.log" 2>&1; then
        echo "FAIL $id: could not commit the violation"
        sed -n '1,40p' "$dir.git.log"
        failed=$((failed + 1))
        return 0
    fi
    if (cd "$dir" && BENCH_BASE=$base sh ci/gates.sh bench) >"$dir.violation.log" 2>&1; then
        echo "FAIL $id: gate 'bench' passed on the violation"
        failed=$((failed + 1))
        return 0
    fi
    if ! reason=$($check "$dir.violation.log"); then
        echo "FAIL $id: gate 'bench' failed, but not for the expected reason: $reason"
        # The comparison table (path header row through the bench: line), as the passing branch prints it.
        grep -E '^(path|[a-z0-9_]+) +(unit|MP/s|MB/s) |^bench: ' "$dir.violation.log" | sed 's/^/    /'
        tail -n 5 "$dir.violation.log"
        failed=$((failed + 1))
        return 0
    fi
    echo "  $id violation report:"
    grep -E '^(path|[a-z0-9_]+) +(unit|MP/s|MB/s) |^bench: ' "$dir.violation.log" | sed 's/^/    /'
    echo "PASS $id"
    passed=$((passed + 1))
}

run_bench_case bench-slowdown v_bench_slowdown check_bench_slowdown
run_bench_case bench-bit-moved v_bench_bit_moved check_bench_bit_moved
run_bench_case bench-check-fails v_bench_check_fails check_bench_check_fails

echo "gates-selftest: $passed passed, $failed failed, $skipped skipped"
[ "$failed" -eq 0 ]
