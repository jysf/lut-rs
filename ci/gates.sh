#!/bin/sh
# One definition per CI gate (DEC-012). The workflow jobs, the `just` recipes and
# ci/gates-selftest.sh all call this script, so a gate cannot drift from its proof.
#
#   ci/gates.sh <gate>      gates: fmt clippy test msrv nostd wasm-build wasm-test
#                                  deny zero-deps package docs agents, or `all`; and `fuzz`, which is not
#                                  part of `all` because it takes 40 minutes; `fuzz-summary`, also
#                                  not part of `all`, which judges a 24-hour run's stats records
#                                  (SPEC-025); and `bench`, also not part of `all`, which needs
#                                  BENCH_BASE (SPEC-023)
#
# Environment:
#   BENCH_BASE       the commit the `bench` gate compares the checkout against (required for
#                    `bench`; unset or not a commit, the gate fails naming it).
#   MSRV_TOOLCHAIN   toolchain the `msrv` gate runs on (default 1.90.0); the gate
#                    still insists the compiler reports exactly rustc 1.90.0.
#   FUZZ_TOOLCHAIN   toolchain the `fuzz` gate runs on (default nightly-2026-07-11, DEC-014).
#   FUZZ_SECONDS     seconds each fuzz target runs (default 600, DEC-010).
#   FUZZ_TARGETS     the fuzz targets to run (default: parse parse_structured parse_write_parse eval
#                    apply; `resample`, `compose` and `lut_from_hald` run in the second CI job, `fuzz-derived`, with
#                    FUZZ_TARGETS='resample compose lut_from_hald'); the gate self-test narrows it to show one target red.
#   FUZZ_STATS       (fuzz) a file that gets one record of key=value lines per target, written
#                    even when the target crashes; FUZZ_CHUNK (default 1) numbers the chunk of a
#                    long run it belongs to. Unset, the gate runs and prints as it always has.
#   FUZZ_STATS_DIR   (fuzz-summary) the directory holding every chunk's *.stats records, with
#                    FUZZ_CHUNKS (default 5), FUZZ_REQUIRED_SECONDS (default 86400) and FUZZ_TARGETS.
#   LUT_RS_SINGLE_ALLOC_LIMIT  bytes for memory_bound's single-allocation ceiling; unset, the
#                    gate derives it from FUZZ_MALLOC_LIMIT_MB (the gate self-test sets it lower).
#
# The other gates use the `cargo` found on PATH (rust-toolchain.toml selects stable
# when that is the rustup proxy). Each gate prints what it runs and exits non-zero
# on failure. POSIX sh; command output is captured before it is inspected.

set -eu

cd "$(dirname "$0")/.."

GATES="fmt clippy test msrv nostd wasm-build wasm-test deny zero-deps package docs agents"

# libFuzzer's -malloc_limit_mb for every fuzz target (DEC-014), and, in bytes, memory_bound's
# single-allocation ceiling: one number, so the two cannot drift apart (SPEC-013).
FUZZ_MALLOC_LIMIT_MB=2

run() {
    printf '+ %s\n' "$*"
    "$@"
}

gate_msrv() {
    toolchain=${MSRV_TOOLCHAIN:-1.90.0}
    # Put the toolchain's own bin first. Where Homebrew's rustc precedes the rustup
    # proxies, `cargo +<toolchain>` and `rustup run` pick the wrong compiler.
    if command -v rustup >/dev/null 2>&1; then
        rustc_path=$(rustup which --toolchain "$toolchain" rustc)
        # PATH is already exported by the caller's environment, so this assignment
        # reaches cargo and the rustc it spawns (shown by the msrv red cases).
        PATH=$(dirname "$rustc_path"):$PATH
    fi
    version=$(rustc --version)
    printf 'rustc: %s\n' "$version"
    case $version in
        "rustc 1.90.0 "*) ;;
        *)
            printf 'msrv: expected rustc 1.90.0, got: %s\n' "$version" >&2
            return 1
            ;;
    esac
    run cargo build --locked
    run cargo test --locked
}

gate_zero_deps() {
    # All features and all targets, so an optional or target-specific dependency
    # cannot hide from the check.
    printf '+ cargo tree --locked --all-features --target all -e normal --prefix none\n'
    tree=$(cargo tree --locked --all-features --target all -e normal --prefix none)
    printf '%s\n' "$tree"
    lines=$(printf '%s\n' "$tree" | wc -l)
    case $tree in
        "lut-rs "*) ;;
        *)
            printf 'zero-deps: first line is not the lut-rs package\n' >&2
            return 1
            ;;
    esac
    if [ "$lines" -ne 1 ]; then
        printf 'zero-deps: expected exactly one line (lut-rs), got %s\n' "$lines" >&2
        return 1
    fi
}

gate_wasm_test() {
    CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
    export CARGO_TARGET_WASM32_WASIP1_RUNNER
    printf 'runner: wasmtime %s\n' "$(wasmtime --version)"
    run cargo test --locked --target wasm32-wasip1
    # The apply digests and the resample tests also cover optimised wasm code (SPEC-019, SPEC-020, SPEC-031), and so do the canonical-bytes digest (SPEC-037) and the compare digest (SPEC-038).
    run cargo test --locked --release --target wasm32-wasip1 --test apply_f32 --test apply_int --test apply_strided --test resample --test compose --test hald --test canonical --test compare
}

# The fuzz targets (DEC-010, DEC-014): `parse`, `parse_structured`, `parse_write_parse` (SPEC-011),
# `eval` (SPEC-016) and `apply` (SPEC-020); `resample` (SPEC-031), `compose` (SPEC-032) and `lut_from_hald` (SPEC-033) run in the second CI job with
# FUZZ_TARGETS='resample compose lut_from_hald'. Each runs for FUZZ_SECONDS under the limits
# DEC-014 records, seeded from the tier-1 corpus, then the memory bound is measured, and last
# fuzz/Cargo.lock must be byte-identical to what it was before the gate ran.
# The names and bytes of the read-only seed corpus, as one checksum line.
tier1_checksum() {
    (cd tests/corpus/tier1 && ls && cat ./*) | cksum
}

# Fails when this script gives libFuzzer's malloc limit any value but $FUZZ_MALLOC_LIMIT_MB, so a
# second hard-coded limit cannot bypass the one number (SPEC-014). Every occurrence of the flag
# on a non-comment line must be followed by that variable, whatever digits a bypass would use.
# The flag name is spelled in two pieces here so this function does not match itself.
check_one_malloc_limit() {
    flag='-malloc_limit''_mb='
    bad=$(awk -v flag="$flag" '
        /^[ \t]*#/ { next }
        {
            rest = $0
            while ((at = index(rest, flag)) > 0) {
                rest = substr(rest, at + length(flag))
                if (index(rest, "$FUZZ_MALLOC_LIMIT_MB") != 1 && index(rest, "${FUZZ_MALLOC_LIMIT_MB}") != 1) {
                    print NR
                    break
                }
            }
        }' ci/gates.sh)
    if [ -n "$bad" ]; then
        for n in $bad; do
            printf 'fuzz: ci/gates.sh hard-codes %s on line %s instead of $FUZZ_MALLOC_LIMIT_MB\n' "$flag" "$n" >&2
        done
        return 1
    fi
}

# One fuzz target: the one definition of the command and its flags, used by the 10-minute gate and by
# every chunk of the 24-hour workflow (SPEC-025). Reads $toolchain and $seconds from gate_fuzz.
fuzz_target() {
    target=$1
    # The first corpus directory is where libFuzzer writes new inputs; the tier-1
    # corpus after it is read-only seed material.
    mkdir -p "fuzz/corpus/$target"
    run cargo "+$toolchain" fuzz run "$target" "fuzz/corpus/$target" tests/corpus/tier1 -- \
        "-max_total_time=$seconds" -max_len=65536 "-malloc_limit_mb=$FUZZ_MALLOC_LIMIT_MB" -rss_limit_mb=2048 \
        -print_final_stats=1
}

# The number of files in a target's corpus directory, as a bare integer (wc pads its count on BSD).
fuzz_corpus_files() {
    count=$(find "fuzz/corpus/$1" -type f | wc -l)
    printf '%s\n' "$((count + 0))"
}

# One fuzz target with its output kept for FUZZ_STATS: the output still streams to the log as it
# happens, and the status of the run is returned after the record is written. The fields come from
# libFuzzer's own lines (awk only; tabs and spaces both split a field, on BSD and GNU alike):
#   INFO:        0 files found in fuzz/corpus/parse      the corpus the run started from
#   Done 469489 runs in 21 second(s)                     what was fuzzed, not what was requested
#   stat::new_units_added: 5241, stat::peak_rss_mb: 587
#   ...; Test unit written to ./fuzz/artifacts/parse/crash-<hash>
fuzz_target_recorded() {
    target=$1
    record_tmp=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-fuzz.XXXXXX")
    # The subshell leaves set -e, so a crash is a status to read and not the end of the gate.
    ( set +e; fuzz_target "$target" 2>&1; echo $? >"$record_tmp/status" ) | tee "$record_tmp/log"
    status=$(cat "$record_tmp/status" 2>/dev/null) || status=
    [ -n "$status" ] || status=1
    fields=$(awk -v target="$target" '
        BEGIN { want = "fuzz/corpus/" target }
        $1 == "INFO:" && $3 == "files" && $4 == "found" && $5 == "in" && start == "" &&
            substr($6, length($6) - length(want) + 1) == want { start = $2 }
        $1 == "Done" && $3 == "runs" && $4 == "in" { runs = $2; secs = $5 }
        $1 == "stat::new_units_added:" { units = $2 }
        $1 == "stat::peak_rss_mb:" { rss = $2 }
        crash == "" && (at = index($0, "Test unit written to ")) > 0 {
            crash = substr($0, at + 21)
            sub(/[ \t].*$/, "", crash)
            sub(/^.*\//, "", crash)
        }
        END {
            printf "fuzzed_seconds=%.0f\nruns=%.0f\nnew_units=%.0f\npeak_rss_mb=%.0f\ncorpus_start=%.0f\ncrash_file=%s\n",
                secs + 0, runs + 0, units + 0, rss + 0, start + 0, crash
        }' "$record_tmp/log")
    result=clean
    if [ "$status" -ne 0 ]; then
        result=crash
    fi
    crash_file=$(printf '%s\n' "$fields" | sed -n 's/^crash_file=//p')
    if [ "$result" = crash ] && [ -z "$crash_file" ]; then
        crash_file=none
    fi
    rm -rf "$record_tmp"
    if ! {
        printf 'target=%s\nchunk=%s\nrequested_seconds=%s\n' "$target" "$chunk" "$seconds"
        printf '%s\n' "$fields" | grep -v '^crash_file='
        printf 'corpus_end=%s\nresult=%s\n' "$(fuzz_corpus_files "$target")" "$result"
        if [ "$result" = crash ]; then
            printf 'crash_file=%s\n' "$crash_file"
        fi
        printf '\n'
    } >>"$stats"; then
        printf 'fuzz: cannot write FUZZ_STATS (%s)\n' "$stats" >&2
        return 1
    fi
    if [ "$status" -ne 0 ]; then
        printf 'fuzz: %s failed (exit %s, %s); its record is in %s\n' "$target" "$status" "$crash_file" "$stats" >&2
    fi
    return "$status"
}

# `fuzz-summary` (SPEC-025): the judge of a long run. It reads every stats record under
# $FUZZ_STATS_DIR and prints one line per target in $FUZZ_TARGETS (default: all five), for a run of
# $FUZZ_CHUNKS chunks (default 5) that must have fuzzed $FUZZ_REQUIRED_SECONDS in total (default
# 86400). It fails, naming target and cause, on a crash, a missing chunk, a broken chain (a chunk
# that did not start from the corpus the one before ended with), too few seconds, a duplicate
# record or a malformed one. A crash is reported alone: the chunks after it did not run.
gate_fuzz_summary() {
    stats_dir=${FUZZ_STATS_DIR:-}
    if [ -z "$stats_dir" ] || [ ! -d "$stats_dir" ]; then
        printf 'fuzz-summary: FUZZ_STATS_DIR (%s) is not a directory\n' "$stats_dir" >&2
        return 1
    fi
    chunks=${FUZZ_CHUNKS:-5}
    required=${FUZZ_REQUIRED_SECONDS:-86400}
    for number in "$chunks" "$required"; do
        case $number in
            '' | *[!0-9]*)
                printf 'fuzz-summary: FUZZ_CHUNKS and FUZZ_REQUIRED_SECONDS must be numbers, got %s\n' "$number" >&2
                return 1
                ;;
        esac
    done
    # Every record file, one after the other: a record starts at its `target=` line.
    find "$stats_dir" -type f -name '*.stats' -exec cat {} + | awk \
        -v targets="${FUZZ_TARGETS:-parse parse_structured parse_write_parse eval apply}" \
        -v chunks="$chunks" -v required="$required" '
        function commit(   key, ok) {
            if (cur_target == "") {
                return
            }
            t = cur_target
            c = cur["chunk"]
            if (c !~ /^[0-9]+$/ || c + 0 < 1 || c + 0 > chunks + 0) {
                printf "fuzz-summary: %s UNEXPECTED chunk %s (expected 1 to %d)\n", t, c, chunks
                bad[t] = 1
                return
            }
            c = c + 0
            if ((t, c) in have) {
                printf "fuzz-summary: %s DUPLICATE record for chunk %d\n", t, c
                bad[t] = 1
                return
            }
            have[t, c] = 1
            ok = 1
            for (key in need) {
                if (!(key in cur) || cur[key] !~ /^[0-9]+$/) {
                    printf "fuzz-summary: %s MALFORMED record for chunk %d: %s\n", t, c, key
                    ok = 0
                }
            }
            if (cur["result"] != "clean" && cur["result"] != "crash") {
                printf "fuzz-summary: %s MALFORMED record for chunk %d: result\n", t, c
                ok = 0
            }
            if (!ok) {
                bad[t] = 1
                invalid[t, c] = 1
                return
            }
            for (key in need) {
                val[t, c, key] = cur[key] + 0
            }
            result[t, c] = cur["result"]
            crashfile[t, c] = cur["crash_file"]
        }
        BEGIN {
            split("fuzzed_seconds runs peak_rss_mb corpus_start corpus_end", names, " ")
            for (i in names) {
                need[names[i]] = 1
            }
            ntargets = split(targets, tlist, " ")
        }
        /^[a-z_]+=/ {
            at = index($0, "=")
            key = substr($0, 1, at - 1)
            if (key == "target") {
                commit()
                for (k in cur) {
                    delete cur[k]
                }
                cur_target = substr($0, at + 1)
            }
            cur[key] = substr($0, at + 1)
        }
        END {
            commit()
            failed = 0
            for (n = 1; n <= ntargets; n++) {
                t = tlist[n]
                fail = (t in bad)
                crash_at = 0
                for (c = 1; c <= chunks && !crash_at; c++) {
                    if (((t, c) in have) && !((t, c) in invalid) && result[t, c] == "crash") {
                        crash_at = c
                    }
                }
                if (crash_at) {
                    printf "fuzz-summary: %s CRASH in chunk %d (%s)\n", t, crash_at, crashfile[t, crash_at]
                    failed = 1
                    continue
                }
                missing = 0
                for (c = 1; c <= chunks; c++) {
                    if (!((t, c) in have)) {
                        printf "fuzz-summary: %s MISSING chunk %d of %d\n", t, c, chunks
                        missing = 1
                    }
                }
                for (c = 2; c <= chunks; c++) {
                    if (((t, c) in have) && ((t, c - 1) in have) && !((t, c) in invalid) && !((t, c - 1) in invalid) &&
                        val[t, c, "corpus_start"] != val[t, c - 1, "corpus_end"]) {
                        printf "fuzz-summary: %s CHAIN BROKEN: chunk %d starts from %d files, chunk %d ended with %d\n",
                            t, c, val[t, c, "corpus_start"], c - 1, val[t, c - 1, "corpus_end"]
                        fail = 1
                    }
                }
                seconds = 0
                runs = 0
                rss = 0
                for (c = 1; c <= chunks; c++) {
                    if ((t, c) in have && !((t, c) in invalid)) {
                        seconds += val[t, c, "fuzzed_seconds"]
                        runs += val[t, c, "runs"]
                        if (val[t, c, "peak_rss_mb"] > rss) {
                            rss = val[t, c, "peak_rss_mb"]
                        }
                    }
                }
                if (!missing && !fail && seconds < required + 0) {
                    printf "fuzz-summary: %s TOO FEW SECONDS: %.0f s fuzzed, %.0f s required\n", t, seconds, required
                    fail = 1
                }
                if (missing || fail) {
                    failed = 1
                    continue
                }
                printf "fuzz-summary: %s clean, %.0f s in %d chunks, %.0f runs, corpus %d -> %d files, peak rss %d MB\n",
                    t, seconds, chunks, runs, val[t, 1, "corpus_start"], val[t, chunks, "corpus_end"], rss
            }
            exit failed
        }'
}

gate_fuzz() {
    check_one_malloc_limit
    toolchain=${FUZZ_TOOLCHAIN:-nightly-2026-07-11}
    seconds=${FUZZ_SECONDS:-600}
    # Taken first: a checksum taken after the run could only ever equal itself.
    lock_before=$(cksum <fuzz/Cargo.lock)
    corpus_before=$(tier1_checksum)
    version=$(cargo "+$toolchain" fuzz --version)
    printf 'cargo-fuzz: %s\n' "$version"
    case $version in
        "cargo-fuzz 0.13.2") ;;
        *)
            printf 'fuzz: expected cargo-fuzz 0.13.2, got: %s\n' "$version" >&2
            return 1
            ;;
    esac
    # FUZZ_STATS (SPEC-025) names a file that gets one record per target; without it nothing below
    # differs from the 10-minute gate. The file is emptied first, so a record is always this run's.
    stats=${FUZZ_STATS:-}
    if [ -n "$stats" ]; then
        chunk=${FUZZ_CHUNK:-1}
        case $chunk in
            '' | *[!0-9]*)
                printf 'fuzz: FUZZ_CHUNK (%s) is not a number\n' "$chunk" >&2
                return 1
                ;;
        esac
        if ! mkdir -p "$(dirname "$stats")" || ! : >"$stats"; then
            printf 'fuzz: cannot write FUZZ_STATS (%s)\n' "$stats" >&2
            return 1
        fi
    fi
    # FUZZ_TARGETS narrows the list (the gate self-test uses it to reach one target).
    for target in ${FUZZ_TARGETS:-parse parse_structured parse_write_parse eval apply}; do
        if [ -n "$stats" ]; then
            fuzz_target_recorded "$target" || return $?
        else
            fuzz_target "$target"
        fi
    done
    # The ceiling in bytes, unless the caller set one (the gate self-test's `fuzz-single-alloc`).
    single_alloc_limit=${LUT_RS_SINGLE_ALLOC_LIMIT:-$((FUZZ_MALLOC_LIMIT_MB * 1048576))}
    run env "LUT_RS_SINGLE_ALLOC_LIMIT=$single_alloc_limit" cargo "+$toolchain" run --manifest-path fuzz/Cargo.toml --release --bin memory_bound
    lock_after=$(cksum <fuzz/Cargo.lock)
    if [ "$lock_before" != "$lock_after" ]; then
        printf 'fuzz: fuzz/Cargo.lock changed during the gate\n' >&2
        return 1
    fi
    # libFuzzer writes new inputs to the first corpus directory only; if the seed corpus
    # changed, the directories were given in the wrong order.
    if [ "$corpus_before" != "$(tier1_checksum)" ]; then
        printf 'fuzz: tests/corpus/tier1 changed during the gate\n' >&2
        return 1
    fi
}

# The benchmark gate (SPEC-023, DEC-010 as amended 2026-12-11): the change against its base commit,
# built and run on this one machine, so the runner's hardware drops out of the ratio. It fails if
# any path is more than 10% slower (the threshold is in bench/src/compare.rs) or any output bit
# moved. parse_65's speed is report-only (REPORT_ONLY in compare.rs, DEC-010 as amended
# 2026-12-17); its output is still gated. The number of rounds is set here and nowhere else.
BENCH_ROUNDS=5
BENCH_RESULTS=bench/results

bench_cleanup() {
    if [ -n "${bench_tmp:-}" ]; then
        # The worktree's metadata lives in .git, so remove it through git and then the directory.
        git worktree remove --force "$bench_tmp/base" >/dev/null 2>&1 || true
        git worktree prune >/dev/null 2>&1 || true
        rm -rf "$bench_tmp"
        bench_tmp=
    fi
}

gate_bench() {
    if [ -z "${BENCH_BASE:-}" ]; then
        printf 'bench: BENCH_BASE is not set; it must name the commit to compare against\n' >&2
        return 1
    fi
    if ! base=$(git rev-parse --verify --quiet "${BENCH_BASE}^{commit}"); then
        printf 'bench: BENCH_BASE (%s) is not a commit\n' "$BENCH_BASE" >&2
        return 1
    fi
    printf 'bench: base commit %s\n' "$base"

    # The bench crate's own checks first: its unit tests pin the workload digests. A failure here
    # fails the gate but does not stop it, so a change that moves an output bit is also reported by
    # the comparison below, which names the paths (the unit tests only say that a digest moved).
    checks=0
    run cargo fmt --check --manifest-path bench/Cargo.toml || checks=1
    run cargo clippy --locked --all-targets --manifest-path bench/Cargo.toml -- -D warnings || checks=1
    run cargo test --locked --release --manifest-path bench/Cargo.toml || checks=1

    # The head binary, from the checkout as it is (working-tree changes included).
    run cargo build --locked --release --manifest-path bench/Cargo.toml
    head_bin=$PWD/bench/target/release/lut-rs-bench

    # The base binary: the base commit's library with the head's bench sources, so both binaries
    # run the same workload code and the base commit needs no bench crate of its own.
    bench_tmp=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-bench.XXXXXX")
    trap bench_cleanup EXIT
    trap 'exit 1' INT TERM HUP
    run git worktree add --detach "$bench_tmp/base" "$base"
    rm -rf "$bench_tmp/base/bench"
    mkdir "$bench_tmp/base/bench"
    cp bench/Cargo.toml bench/Cargo.lock "$bench_tmp/base/bench/"
    cp -R bench/src "$bench_tmp/base/bench/src"
    # No --locked: the lock names only lut-rs, whose version may differ at the base commit.
    if ! run cargo build --release --manifest-path "$bench_tmp/base/bench/Cargo.toml"; then
        printf 'bench: the base commit %s does not build with the bench crate\n' "$base" >&2
        return 1
    fi
    base_bin=$bench_tmp/base/bench/target/release/lut-rs-bench

    # Interleaved: odd rounds run base then head, even rounds head then base, so a drift in the
    # machine's speed over the job falls on both sides alike.
    rm -rf "$BENCH_RESULTS"
    mkdir -p "$BENCH_RESULTS"
    round=1
    while [ "$round" -le "$BENCH_ROUNDS" ]; do
        if [ $((round % 2)) -eq 1 ]; then
            order='base head'
        else
            order='head base'
        fi
        for side in $order; do
            if [ "$side" = base ]; then
                bin=$base_bin
            else
                bin=$head_bin
            fi
            printf 'bench: round %s, %s\n' "$round" "$side"
            "$bin" run >"$BENCH_RESULTS/$side-$round.tsv"
        done
        round=$((round + 1))
    done

    # The comparison's exit code is the gate's: 0 pass, 1 fail, 2 malformed input.
    status=0
    run "$head_bin" compare "$BENCH_RESULTS" || status=$?
    if [ "$status" -eq 0 ] && [ "$checks" -ne 0 ]; then
        printf "bench: the comparison passed, but the bench crate's own checks failed (above)\n" >&2
        status=1
    fi
    return "$status"
}

# The package gate (SPEC-026): what `cargo publish` would upload is exactly the files in
# ci/package-files.txt, and the packaged crate builds on its own. The list is compared in full, so a
# pattern that is too broad, too narrow or unanchored (a bare `README.md` also matches every nested
# README.md) shows up as a named path, and so does a file added to the repository later that the
# `include` list lets through.
#
# `--allow-dirty` only lifts cargo's refusal to package a tree with uncommitted changes, which would
# otherwise make the gate unusable while editing; it changes nothing about which files are listed.
# The release's own dry run (`cargo publish --dry-run --locked`) never passes it.
#
# `.cargo_vcs_info.json` is written by cargo only when the checkout is a git repository, so it is
# compared on neither side; the other 29 paths are the same in a checkout and in a plain copy.
#
# The comparison above cannot see `include` lose a path that cargo adds anyway (SPEC-028): cargo
# always packages the file named by `readme`, whatever `include` says, so dropping "/README.md" from
# `include` leaves the listing unchanged. Then the next change to `readme` would drop the README
# without a gate noticing. So the gate lists the package a second time, in a copy of the tree with
# `readme = false`, where the listing follows `include` alone, and any path that only the first
# listing has is a path `include` does not name. Cargo adds the `license-file` file the same way,
# so that key is removed in the copy as well (verify round 1). This works in a copy without .git
# too, as the self-test runs it.
package_files() {
    # Two steps, so a failing cargo fails the gate (in a pipeline only the last status counts).
    cargo package --list --locked --allow-dirty >"$1/listed.raw" 2>"$1/listed.err" || {
        cat "$1/listed.err" >&2
        printf 'package: cargo package --list failed\n' >&2
        return 1
    }
    LC_ALL=C sort "$1/listed.raw" | grep -v '^\.cargo_vcs_info\.json$' >"$1/listed" || true
    LC_ALL=C sort ci/package-files.txt | grep -v '^\.cargo_vcs_info\.json$' >"$1/expected" || true
}

gate_package() {
    package_tmp=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-package.XXXXXX")
    package_status=0
    gate_package_in "$package_tmp" || package_status=$?
    rm -rf "$package_tmp"
    return "$package_status"
}

# Copies the working tree (without .git and the target directories) into the existing directory $2,
# using $1/tree.tar as the intermediate file. Shared by the `package` and `deny` gates, which both
# edit a manifest in a copy and never in the checkout.
copy_tree() {
    tar -cf "$1/tree.tar" --exclude=./.git --exclude=./target --exclude=./.claude \
        --exclude=./bench/target --exclude=./fuzz/target .
    (cd "$2" && tar -xf "$1/tree.tar")
}

# Lists the package of a copy of the working tree with `readme = false` (the second listing), into
# $1/listed-no-readme, sorted like package_files does. The copy lives under $1, so gate_package's
# rm -rf removes it.
package_files_no_readme() {
    mkdir "$1/no-readme"
    copy_tree "$1" "$1/no-readme"
    # Every `readme =` and `license-file =` line goes (cargo packages both files whatever `include`
    # says), and one `readme = false` follows `[package]`: a single line that `include` cannot be
    # blamed for, whether or not the manifest had a `readme` key.
    awk '/^(readme|license-file)[ \t]*=/ { next } { print } /^\[package\]/ { print "readme = false" }' \
        "$1/no-readme/Cargo.toml" >"$1/Cargo.toml.new"
    mv "$1/Cargo.toml.new" "$1/no-readme/Cargo.toml"
    if [ "$(grep -c '^readme = false$' "$1/no-readme/Cargo.toml" || true)" -ne 1 ]; then
        printf 'package: could not set readme = false in the copy\n' >&2
        return 1
    fi
    (cd "$1/no-readme" && cargo package --list --locked --allow-dirty) \
        >"$1/listed-no-readme.raw" 2>"$1/listed-no-readme.err" || {
        cat "$1/listed-no-readme.err" >&2
        printf 'package: cargo package --list failed with readme = false\n' >&2
        return 1
    }
    LC_ALL=C sort "$1/listed-no-readme.raw" | grep -v '^\.cargo_vcs_info\.json$' >"$1/listed-no-readme" || true
}

# Every published path is named by `include`: the listing with `readme = false` equals the real one.
package_include_check() {
    printf '+ cargo package --list --locked --allow-dirty (readme = false, in a copy)\n'
    package_files_no_readme "$1" || return 1
    comm -23 "$1/listed" "$1/listed-no-readme" >"$1/implicit"
    comm -13 "$1/listed" "$1/listed-no-readme" >"$1/only-without-readme"
    include_differs=0
    while IFS= read -r path; do
        printf 'package: published but not named by include: %s\n' "$path" >&2
        include_differs=1
    done <"$1/implicit"
    while IFS= read -r path; do
        printf 'package: listed only with readme = false: %s\n' "$path" >&2
        include_differs=1
    done <"$1/only-without-readme"
    [ "$include_differs" -eq 0 ] || return 1
    printf 'package: every published path is named by include\n'
}

# The version is stated in one place per reader (SPEC-039): the three lockfiles that pin the crate,
# the README install lines and a dated CHANGELOG heading each agree with Cargo.toml. Every matching
# README line and the lock entry named lut-rs are read, not the first of each. $1 is a scratch
# directory.
package_version_check() {
    v=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml | sed -n '1p')
    [ -n "$v" ] || { printf 'package: no version in Cargo.toml\n' >&2; return 1; }
    m=$(printf '%s\n' "$v" | sed 's/^\([0-9]*\.[0-9]*\).*/\1/')
    bad=0
    for lock in Cargo.lock bench/Cargo.lock fuzz/Cargo.lock; do
        found=$(awk 'p { if ($0 ~ /^version = /) { gsub(/^version = "|"$/, ""); print; exit } } $0 == "name = \"lut-rs\"" { p = 1 }' "$lock")
        if [ "$found" != "$v" ]; then
            printf 'package: %s pins lut-rs %s, Cargo.toml says %s\n' "$lock" "${found:-nothing}" "$v" >&2
            bad=1
        fi
    done
    readme_lines=0
    grep -n -E '^lut-rs = (\{ version = )?"' README.md >"$1/readme-versions" || true
    while IFS= read -r line; do
        n=${line%%:*}
        found=$(printf '%s\n' "$line" | sed 's/^[0-9]*:lut-rs = \({ version = \)\{0,1\}"\([^"]*\)".*/\2/')
        readme_lines=$((readme_lines + 1))
        if [ "$found" != "$m" ]; then
            printf 'package: README.md:%s says lut-rs %s, Cargo.toml says %s\n' "$n" "$found" "$m" >&2
            bad=1
        fi
    done <"$1/readme-versions"
    if [ "$readme_lines" -eq 0 ]; then
        printf 'package: README.md has no lut-rs install line\n' >&2
        bad=1
    fi
    if ! grep -q -E "^## \[$(printf '%s' "$v" | sed 's/\./\\./g')\] - [0-9]{4}-[0-9]{2}-[0-9]{2}\$" CHANGELOG.md; then
        printf 'package: CHANGELOG.md has no heading for %s\n' "$v" >&2
        bad=1
    fi
    [ "$bad" -eq 0 ] || return 1
    printf 'package: version %s stated in 3 lockfiles, %s README lines and the CHANGELOG\n' "$v" "$readme_lines"
}

gate_package_in() {
    package_version_check "$1" || return 1
    printf '+ cargo package --list --locked --allow-dirty\n'
    package_files "$1" || return 1
    comm -13 "$1/expected" "$1/listed" >"$1/unexpected"
    comm -23 "$1/expected" "$1/listed" >"$1/missing"
    differs=0
    while IFS= read -r path; do
        printf 'package: unexpected path: %s\n' "$path" >&2
        differs=1
    done <"$1/unexpected"
    while IFS= read -r path; do
        printf 'package: missing path: %s\n' "$path" >&2
        differs=1
    done <"$1/missing"
    if [ "$differs" -ne 0 ]; then
        printf 'package: the package differs from ci/package-files.txt (%s listed, %s expected)\n' \
            "$(wc -l <"$1/listed" | tr -d ' ')" "$(wc -l <"$1/expected" | tr -d ' ')" >&2
        return 1
    fi
    printf 'package: %s paths, as in ci/package-files.txt\n' "$(wc -l <"$1/listed" | tr -d ' ')"
    package_include_check "$1" || return 1
    # Builds the packaged crate on its own, from the files above and nothing else.
    run cargo package --locked --allow-dirty
}

# The docs gate (SPEC-026): rustdoc runs with warnings denied, as docs.rs does not, so a broken or
# ambiguous intra-doc link fails here instead of rendering as plain text on the published page.
# With and without --all-features, as docs.rs builds with all of them (Cargo.toml).
#
# Rustdoc cannot see one fault (SPEC-028): a repo-relative link such as `](docs/x.md)` in a `//!` or
# `///` comment works on GitHub, but on docs.rs it is a plain URL that leads nowhere, and rustdoc
# passes it even with warnings denied. So the published .rs files are scanned first; a link target
# must be an http(s) URL, a #fragment or a rustdoc path. README.md is not scanned: crates.io resolves
# its relative links against `repository`.
#
# A doc line is one whose first non-blank characters are `//!` or `///`. An inline link target runs
# from after `](` to the first `)`, `(`, space or tab, keeping a trailing `()`; a reference
# definition is `[label]:` and then the target, with or without a blank between them, after the
# comment marker. Each listed .rs file must be a readable file, and a failing awk fails the gate, so
# the check cannot pass with an empty count. /** */ blocks and #[doc] attributes are
# not scanned; the published files use neither.
docs_link_check() {
    docs_tmp=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-docs.XXXXXX")
    grep '\.rs$' ci/package-files.txt >"$docs_tmp/files" || true
    docs_files=$(wc -l <"$docs_tmp/files" | tr -d ' ')
    if [ "$docs_files" -eq 0 ]; then
        rm -rf "$docs_tmp"
        printf 'docs: ci/package-files.txt lists no .rs files\n' >&2
        return 1
    fi
    # The file names hold no blanks, so word splitting is exact.
    docs_unreadable=0
    while IFS= read -r docs_path; do
        if [ ! -f "$docs_path" ] || [ ! -r "$docs_path" ]; then
            printf 'docs: listed in ci/package-files.txt but not readable: %s\n' "$docs_path" >&2
            docs_unreadable=1
        fi
    done <"$docs_tmp/files"
    if [ "$docs_unreadable" -ne 0 ]; then
        rm -rf "$docs_tmp"
        return 1
    fi
    # shellcheck disable=SC2046
    awk '
        function check(target) {
            n++
            if (target ~ /^https?:\/\// || target ~ /^#/) return
            if (target ~ /^([a-z]+@)?[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*(<[A-Za-z0-9_:<>,]*>)?(!|\(\))?$/) return
            printf "docs: link target is neither http(s) nor a rustdoc path: %s:%d: %s\n", FILENAME, FNR, target
        }
        /^[ \t]*\/\/[\/!]/ {
            line = $0
            sub(/^[ \t]*\/\/[\/!]/, "", line)
            if (match(line, /^[ \t]*\[[^]]*\]:[ \t]*/)) {
                rest = substr(line, RSTART + RLENGTH)
                sub(/[ \t].*$/, "", rest)
                check(rest)
            }
            while (match(line, /\]\([^ \t()]*(\(\))?/)) {
                check(substr(line, RSTART + 2, RLENGTH - 2))
                line = substr(line, RSTART + RLENGTH)
            }
        }
        END { printf "LINKS %d\n", n }
    ' $(cat "$docs_tmp/files") >"$docs_tmp/out" || {
        rm -rf "$docs_tmp"
        printf 'docs: the link scan failed\n' >&2
        return 1
    }
    links=$(sed -n 's/^LINKS //p' "$docs_tmp/out")
    grep -v '^LINKS ' "$docs_tmp/out" >"$docs_tmp/bad" || true
    if [ -s "$docs_tmp/bad" ]; then
        cat "$docs_tmp/bad" >&2
        rm -rf "$docs_tmp"
        return 1
    fi
    rm -rf "$docs_tmp"
    printf 'docs: %s links in %s published .rs files, all http(s), #fragment or rustdoc paths\n' "$links" "$docs_files"
}

gate_docs() {
    docs_link_check || return 1
    RUSTDOCFLAGS="-D warnings"
    export RUSTDOCFLAGS
    run cargo doc --no-deps --locked
    run cargo doc --no-deps --locked --all-features
}

# The `deny` gate (DEC-001, SPEC-029). cargo-deny 0.19.9 does not check dev-dependencies: a copyleft
# path crate under [dev-dependencies] passes `cargo deny check licenses bans sources` (exit 0), while
# the same manifest with the header renamed to [build-dependencies] fails it (exit 4, SPEC-029's
# design probe, and SPEC-001's before it). So after the check on the checkout, the gate checks a copy
# of the tree whose dev-dependency tables are promoted to build-dependency tables, which cargo-deny
# does check. The copy is not a build: only the manifest edit matters, and `bans` and `sources` see
# the promoted tables too. cargo-deny names such a dependency as "(build)", so a failure there is
# followed by a line saying it was a dev-dependency.
#
# It fails closed on what it cannot promote: a manifest with any non-comment line that says
# build-dependencies, whatever its form (a header with a trailing comment or indentation, a dotted
# key; renaming would duplicate a table or key, which does not parse, and merging is left to the spec
# that first adds a build dependency), and any line that still says `dev-dependencies` after the
# rewrite (a dotted key or an inline table, which are valid cargo and are not headers). Comment lines
# are not looked at. The checkout itself is never edited: only the copy is.
gate_deny() {
    run cargo deny check licenses bans sources || return 1
    deny_tmp=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-deny.XXXXXX")
    deny_status=0
    gate_deny_dev "$deny_tmp" || deny_status=$?
    rm -rf "$deny_tmp"
    return "$deny_status"
}

gate_deny_dev() {
    dev_header='^\[(target\.[^]]*\.)?dev-dependencies(\.[^]]*)?\]$'
    # Any non-comment line that says build-dependencies: a header with a trailing comment or
    # indentation and a dotted key would make a second table or a duplicate key after the rename;
    # an inline table under a target need not, but is refused too, so one rule covers every form.
    if grep -v '^[[:space:]]*#' Cargo.toml | grep -q 'build-dependencies'; then
        printf 'deny: cannot check dev-dependencies: the manifest already has build-dependencies\n' >&2
        return 1
    fi
    mkdir "$1/copy"
    copy_tree "$1" "$1/copy" || return 1
    # grep -c exits 1 on a count of 0, hence the `|| true`.
    dev_tables=$(grep -Ec "$dev_header" "$1/copy/Cargo.toml" || true)
    sed -E "/$dev_header/s/dev-dependencies/build-dependencies/" "$1/copy/Cargo.toml" >"$1/Cargo.toml.new" || return 1
    mv "$1/Cargo.toml.new" "$1/copy/Cargo.toml"
    unhandled=$(grep -v '^[[:space:]]*#' "$1/copy/Cargo.toml" | grep 'dev-dependencies' | sed -n '1p' || true)
    if [ -n "$unhandled" ]; then
        printf 'deny: cannot check dev-dependencies: a form the check does not promote: %s\n' "$unhandled" >&2
        return 1
    fi
    if ! (cd "$1/copy" && run cargo deny check licenses bans sources); then
        printf 'deny: the failure above is in a dev-dependency (checked as a build-dependency in a copy, so cargo-deny shows it as "(build)")\n' >&2
        return 1
    fi
    printf 'deny: dev-dependencies checked as build-dependencies in a copy (%s tables)\n' "$dev_tables"
}

# The `agents` gate (SPEC-030, PATCH-003): a build or verify session starts from guidance/cycles/<cycle>.md
# instead of reading AGENTS.md whole, so the gate keeps that read small and named. For each cycle,
# build then verify, it fails at the first of:
#   - the cycle file is missing or unreadable;
#   - the file has no line `just agents-section N [N ...]`;
#   - the file has more than one line starting `just agents-section` in any form (a session follows
#     one, and the gate measures the first: a decoy above the real line makes them differ);
#   - that line names a section AGENTS.md lacks;
#   - AGENTS.md's §15 "During **<cycle>**" holds rules again: more than 4 non-blank lines after its
#     heading, no pointer to the cycle file, or no heading at all;
#   - the file's prose names a sections file (`target/agents-section-N-N.md`) other than the one the
#     sections line writes, or none (ci/agents-section.sh --write names it);
#   - the file's rules body, the non-blank lines under its "## <Cycle> rules (moved from AGENTS.md
#     §15, SPEC-030)" heading, has fewer than 20 lines (build has 29, verify 45): an emptied body
#     would otherwise pass, as the check on §15 only sees that the rules left it;
#   - the cycle's fixed read is over 42,000 bytes: the cycle file, the sections it names (printed by
#     ci/agents-section.sh, the same script a session runs), the toolchain brief and the constraints.
# Bytes are a proxy for tokens; the transcript probe at verify and ship measures the tokens. The
# budget is 42,000 bytes by user decision (PATCH-003, 2026-12-20): SPEC-030's ship probe measured
# 16,295 and 16,385 tokens for 36,165 and 36,693 bytes, about 2.2 bytes per token, so 42,000 bytes
# is about 19,000 tokens, under SPEC-030's bar of 20,000, with about 5 KB of headroom.
AGENTS_READ_BUDGET=42000

agents_cycle() {
    cycle=$1
    file=guidance/cycles/$cycle.md
    if [ ! -r "$file" ]; then
        printf 'agents: missing %s\n' "$file" >&2
        return 1
    fi
    line=$(grep -E '^just agents-section( [0-9]+)+$' "$file" | head -n 1 || true)
    if [ -z "$line" ]; then
        printf 'agents: %s has no "just agents-section" line\n' "$file" >&2
        return 1
    fi
    # The strict line above is the one measured; a second line of any form is one a session might
    # follow instead.
    lines=$(grep -Ec '^[[:space:]]*just agents-section' "$file" || true)
    if [ "$lines" -ne 1 ]; then
        printf 'agents: %s has %s "just agents-section" lines; a session follows one, so it must have exactly one\n' \
            "$file" "$lines" >&2
        return 1
    fi
    # shellcheck disable=SC2086 # the line is "just agents-section" and numbers; the numbers are words
    set -- ${line#just agents-section}
    for n in "$@"; do
        if ! grep -Eq "^## $n\\. " AGENTS.md; then
            printf 'agents: %s names section %s, which AGENTS.md does not have\n' "$file" "$n" >&2
            return 1
        fi
    done
    # The subsection from its heading to the next ### or ## heading: non-blank lines after the
    # heading, and whether one names the cycle file. Printed as "<found> <lines> <pointed>".
    shape=$(awk -v cycle="$cycle" -v file="$file" '
        $0 ~ "^### During \\*\\*" cycle "\\*\\*" { inside = 1; found = 1; next }
        inside && /^##/ { inside = 0 }
        inside && NF { lines++ }
        inside && index($0, file) { pointed = 1 }
        END { print found + 0, lines + 0, pointed + 0 }' AGENTS.md)
    case $shape in
        "1 "[0-4]" 1") ;;
        *)
            printf 'agents: AGENTS.md "During %s" holds rules again; they belong in %s\n' "$cycle" "$file" >&2
            return 1
            ;;
    esac
    sections_out=$(mktemp "${TMPDIR:-/tmp}/lut-rs-agents.XXXXXX")
    sh ci/agents-section.sh "$@" >"$sections_out"
    # The session reads the file `just agents-section` writes, not stdout (a shell output filter can
    # cut stdout), so that file must hold exactly the bytes measured here.
    written=$(sh ci/agents-section.sh --write "$@" | sed -n 's/^agents-section: wrote \([^ ]*\) .*/\1/p')
    if [ -z "$written" ] || ! cmp -s "$written" "$sections_out"; then
        rm -f "$sections_out"
        printf 'agents: the %s sections file is not the sections read (SPEC-030)\n' "$cycle" >&2
        return 1
    fi
    # The prose names the file the session reads: every mention must be the one the line writes.
    found=$(grep -Eo 'target/agents-section-[0-9-]*\.md' "$file" | grep -vFx "$written" | sed -n '1p' || true)
    if [ -z "$found" ] && ! grep -qF "$written" "$file"; then
        found=none
    fi
    if [ -n "$found" ]; then
        rm -f "$sections_out"
        printf 'agents: %s names %s but its sections line writes %s\n' "$file" "$found" "$written" >&2
        return 1
    fi
    # The rules moved here from AGENTS.md §15 are under one heading; an emptied body passes the check on §15.
    case $cycle in
        build) heading='## Build rules (moved from AGENTS.md §15, SPEC-030)' ;;
        *) heading='## Verify rules (moved from AGENTS.md §15, SPEC-030)' ;;
    esac
    rule_lines=$(awk -v h="$heading" '
        $0 == h { inside = 1; next }
        inside && /^## / { inside = 0 }
        inside && NF { n++ }
        END { print n + 0 }' "$file")
    if [ "$rule_lines" -lt 20 ]; then
        rm -f "$sections_out"
        printf 'agents: %s has %s rule lines under its rules heading; at least 20 (the rules moved from AGENTS.md §15)\n' \
            "$file" "$rule_lines" >&2
        return 1
    fi
    total=0
    for f in "$file" "$sections_out" guidance/toolchain-brief.md guidance/constraints.yaml; do
        size=$(wc -c <"$f" | tr -d ' ')
        total=$((total + size))
    done
    rm -f "$sections_out"
    if [ "$total" -gt "$AGENTS_READ_BUDGET" ]; then
        printf 'agents: the %s cold read is %s bytes, over its %s-byte budget (SPEC-030)\n' \
            "$cycle" "$total" "$AGENTS_READ_BUDGET" >&2
        return 1
    fi
    agents_bytes=$total
}

gate_agents() {
    # Sessions run the recipe; a recipe that prints the sections puts them through the output filter.
    if ! grep -qx '    sh ci/agents-section.sh --write {{SECTIONS}}' app.just; then
        echo 'agents: the agents-section recipe does not write the sections to a file (SPEC-030)' >&2
        return 1
    fi
    agents_cycle build || return 1
    build_bytes=$agents_bytes
    agents_cycle verify || return 1
    printf 'agents: build cold read %s bytes in 4 files; verify cold read %s bytes in 4 files\n' \
        "$build_bytes" "$agents_bytes"
}

run_gate() {
    case $1 in
        fmt) run cargo fmt --check ;;
        clippy) run cargo clippy --locked --all-targets -- -D warnings ;;
        test)
            run cargo test --locked
            run cargo test --locked --no-default-features
            run cargo test --locked --features std
            # The evaluation and apply digests also cover optimised code (SPEC-016, SPEC-018, SPEC-019, SPEC-020).
            # The exhaustive binary16 test (SPEC-022), the every-input u8 test (SPEC-034), the u16 corpus tests (SPEC-035) and the strided u16 table test (SPEC-036) are ignored in debug, so they run here, on every runner.
            run cargo test --locked --release --lib
            run cargo test --locked --release --test eval_1d --test eval_3d --test eval_tetra --test apply_f32 --test apply_int --test apply_u8_exhaustive --test apply_u16_corpus --test apply_strided
            ;;
        msrv) gate_msrv ;;
        nostd) run cargo check --locked --no-default-features --target thumbv7m-none-eabi ;;
        wasm-build) run cargo build --locked --target wasm32-unknown-unknown --release ;;
        wasm-test) gate_wasm_test ;;
        deny) gate_deny ;;
        zero-deps) gate_zero_deps ;;
        package) gate_package ;;
        docs) gate_docs ;;
        agents) gate_agents ;;
        fuzz) gate_fuzz ;;
        fuzz-summary) gate_fuzz_summary ;;
        bench) gate_bench ;;
        *)
            printf 'usage: ci/gates.sh <%s|all|fuzz|fuzz-summary|bench>\n' "$(printf '%s' "$GATES" | tr ' ' '|')" >&2
            return 2
            ;;
    esac
}

if [ $# -ne 1 ]; then
    run_gate usage
    exit 2
fi

if [ "$1" = all ]; then
    for gate in $GATES; do
        printf '== %s ==\n' "$gate"
        # A subshell, so the msrv gate's PATH change does not leak into later gates.
        (run_gate "$gate")
    done
else
    run_gate "$1"
fi
