#!/bin/sh
# Self-test for the oracle harness (SPEC-004). Every case asserts the exit code AND
# the `reason` text, so a case cannot pass or fail for the wrong reason, and every
# comparison is shown red against a deliberate fault next to a passing control
# (DEC-009, constraint oracles-shown-red).
#
#   oracle/selftest.sh             run every case; exit 1 on the first wrong result
#   oracle/selftest.sh baselines   print the identity and finding measurements (no asserts)
#
# Environment:
#   ORACLE_PYTHON  python used for oracle.py (default python3); with ORACLE_HOST=1 it
#                  must be a python that can import PyOpenColorIO (native mode sets it to
#                  the venv's python)
#   ORACLE_HOST    1 = development on the host's own tools; skips the interpreter pin
#                  check. The CI jobs never set it.
#   ORACLE_MODE    set by oracle/run.sh: native checks the python minor against
#                  NATIVE_PYTHON_MINORS, container (the default here, as inside the image)
#                  requires exactly PYTHON_VERSION, host skips the check (SPEC-006).
# Fixtures are generated into a temporary directory; none is committed.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
PY=${ORACLE_PYTHON:-python3}
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM

oracle() { "$PY" "$here/oracle.py" "$@"; }

fail() {
    printf 'FAIL %s\n' "$*" >&2
    exit 1
}

pass() {
    printf 'ok   %s\n' "$*"
}

# ---------------------------------------------------------------- helpers

# cmp_case NAME RC REASON ARGS...: run `compare ARGS`, assert exit code and reason.
# Leaves the summary line in LINE.
cmp_case() {
    name=$1 want_rc=$2 want_reason=$3
    shift 3
    rc=0
    LINE=$(oracle compare "$@" 2>"$T/stderr") || rc=$?
    if [ "$rc" -ne "$want_rc" ]; then
        fail "$name: exit $rc, wanted $want_rc ($LINE)"
    fi
    case $LINE in
        *" reason=$want_reason") ;;
        *) fail "$name: wanted reason=$want_reason, got: $LINE" ;;
    esac
    printf 'ok   %s: %s\n' "$name" "$LINE"
}

# field KEY: the value of KEY=... in LINE.
field() {
    printf '%s\n' "$LINE" | tr ' ' '\n' | sed -n "s/^$1=//p"
}

# in_range NAME VALUE LO HI
in_range() {
    awk -v v="$2" -v lo="$3" -v hi="$4" 'BEGIN { exit !(v + 0 >= lo + 0 && v + 0 <= hi + 0) }' ||
        fail "$1: $2 is outside [$3, $4]"
}

# expect_exit NAME RC ARGS...: run oracle ARGS, assert exit code; stderr to $T/stderr.
expect_exit() {
    name=$1 want_rc=$2
    shift 2
    rc=0
    oracle "$@" >"$T/stdout" 2>"$T/stderr" || rc=$?
    [ "$rc" -eq "$want_rc" ] || fail "$name: exit $rc, wanted $want_rc: $(cat "$T/stderr")"
}

# raise_node IN OUT SIZE DELTA: add DELTA to all three channels of node (N/2,N/2,N/2) of a
# 3D .cube by editing its text (a second code path would share bugs with the code under
# test). Red varies fastest in a .cube, so that node is data line (N/2)*(1+N+N*N)+1.
raise_node() {
    awk -v size="$3" -v d="$4" '
        BEGIN { OFS = " "; mid = int(size / 2); want = mid * (1 + size + size * size) + 1; n = 0 }
        /^[-+0-9.]/ { n++; if (n == want) { for (i = 1; i <= 3; i++) $i = sprintf("%.9f", $i + d) } }
        { print }
    ' "$1" >"$2"
}

# write_f32 OUT EXPR N: a little-endian f32 file of N values, EXPR evaluated over i.
write_f32() {
    "$PY" -c '
import struct, sys
out, expr, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
vals = [eval(expr, {"i": i}) for i in range(n)]
open(out, "wb").write(struct.pack("<%df" % n, *vals))
' "$1" "$2" "$3"
}

# trim_ood IN OUT: drop the eight out-of-domain points (12 bytes each) gen-points appends.
trim_ood() {
    nbytes=$(wc -c <"$1")
    head -c $((nbytes - 96)) "$1" >"$2"
}

# A non-affine size-2 LUT: the identity with node (1,1,0) moved to (1, 1, 0.5).
write_nonaffine() {
    cat >"$1" <<'CUBE'
LUT_3D_SIZE 2
0.0 0.0 0.0
1.0 0.0 0.0
0.0 1.0 0.0
1.0 1.0 0.5
0.0 0.0 1.0
1.0 0.0 1.0
0.0 1.0 1.0
1.0 1.0 1.0
CUBE
}

# ---------------------------------------------------------------- baselines mode

if [ "${1:-}" = baselines ]; then
    echo "# versions"
    oracle versions
    oracle gen-image --width 256 --height 256 --seed 1 --out "$T/img.rgb48"
    for size in 2 17 33; do
        oracle gen-identity --dims 3 --size "$size" --out "$T/id3-$size.cube"
        oracle gen-points --lut "$T/id3-$size.cube" --seed 1 --count 2000 --out "$T/pts.f32"
        trim_ood "$T/pts.f32" "$T/pts.in"
        for interp in linear tetrahedral; do
            oracle ocio-eval --lut "$T/id3-$size.cube" --interp $interp --points "$T/pts.f32" --out "$T/o.f32"
            trim_ood "$T/o.f32" "$T/o.in"
            printf '# ocio 3d size=%s interp=%s: ' "$size" "$interp"
            oracle compare "$T/pts.in" "$T/o.in" --kind f32 || true
        done
        for interp in trilinear tetrahedral nearest pyramid prism; do
            oracle ffmpeg-apply --filter lut3d --lut "$T/id3-$size.cube" --interp $interp \
                --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
            printf '# ffmpeg lut3d size=%s interp=%s: ' "$size" "$interp"
            oracle compare "$T/img.rgb48" "$T/f.rgb48" --kind u16 || true
        done
    done
    for size in 2 17 33 1024; do
        oracle gen-identity --dims 1 --size "$size" --out "$T/id1-$size.cube"
        oracle gen-points --lut "$T/id1-$size.cube" --seed 1 --count 2000 --out "$T/pts.f32"
        trim_ood "$T/pts.f32" "$T/pts.in"
        oracle ocio-eval --lut "$T/id1-$size.cube" --interp linear --points "$T/pts.f32" --out "$T/o.f32"
        trim_ood "$T/o.f32" "$T/o.in"
        printf '# ocio 1d size=%s interp=linear: ' "$size"
        oracle compare "$T/pts.in" "$T/o.in" --kind f32 || true
        for interp in nearest linear cosine cubic spline; do
            oracle ffmpeg-apply --filter lut1d --lut "$T/id1-$size.cube" --interp $interp \
                --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
            printf '# ffmpeg lut1d size=%s interp=%s: ' "$size" "$interp"
            oracle compare "$T/img.rgb48" "$T/f.rgb48" --kind u16 || true
        done
    done
    write_nonaffine "$T/na.cube"
    for interp in trilinear tetrahedral omit; do
        oracle ffmpeg-apply --filter lut3d --lut "$T/na.cube" --interp $interp \
            --in "$T/img.rgb48" --size 256x256 --out "$T/fna-$interp.rgb48"
    done
    printf '# ffmpeg lut3d non-affine size 2, omit vs tetrahedral: '
    oracle compare "$T/fna-omit.rgb48" "$T/fna-tetrahedral.rgb48" --kind u16 || true
    printf '# ffmpeg lut3d non-affine size 2, trilinear vs tetrahedral: '
    oracle compare "$T/fna-trilinear.rgb48" "$T/fna-tetrahedral.rgb48" --kind u16 || true
    exit 0
fi

# ---------------------------------------------------------------- pins_match

pins_ok() {
    (
        # shellcheck disable=SC1090
        . "$1"
        out=$(oracle versions) || exit 1
        [ "$(printf '%s\n' "$out" | sed -n 's/^ffmpeg=//p')" = "$FFMPEG_VERSION" ] || exit 1
        [ "$(printf '%s\n' "$out" | sed -n 's/^ocio=//p')" = "$OCIO_VERSION" ] || exit 1
    )
}

pins_ok "$here/PINS" || fail "pins_match: the running tools differ from oracle/PINS"
sed 's/^FFMPEG_VERSION=.*/FFMPEG_VERSION=0.0.0/' "$here/PINS" >"$T/PINS.edited"
if pins_ok "$T/PINS.edited"; then fail "pins_match: an edited ffmpeg pin was not detected (red case)"; fi
sed 's/^OCIO_VERSION=.*/OCIO_VERSION=0.0.0/' "$here/PINS" >"$T/PINS.edited"
if pins_ok "$T/PINS.edited"; then fail "pins_match: an edited OCIO pin was not detected (red case)"; fi
# The interpreter pin depends on the mode (SPEC-006). Container: exactly PYTHON_VERSION, because
# the image's Python is the pinned one. Native: the machine's own Python, whose minor must be one
# of NATIVE_PYTHON_MINORS (the minors that have a pinned OCIO wheel hash). Host: not checked.
# run.sh sets ORACLE_MODE; the container's own `sh selftest.sh` has none, so it is the exact case.
selftest_mode=${ORACLE_MODE:-container}
if [ "${ORACLE_HOST:-}" = 1 ]; then selftest_mode=host; fi

# py_pin_ok MODE VERSION: is python VERSION (3.12.3) acceptable in MODE? Says why not.
py_pin_ok() {
    (
        # shellcheck disable=SC1091
        . "$here/PINS"
        case $1 in
            native)
                minor=${2%.*}
                case " $NATIVE_PYTHON_MINORS " in
                    *" $minor "*) exit 0 ;;
                esac
                echo "python minor $minor ($2) is not one of: $NATIVE_PYTHON_MINORS" >&2
                exit 1
                ;;
            container)
                [ "$2" = "$PYTHON_VERSION" ] && exit 0
                echo "python $2, pinned $PYTHON_VERSION" >&2
                exit 1
                ;;
        esac
        exit 1
    )
}

# The rule itself, shown red next to controls. 3.12.3 is the Ubuntu 24.04 runner's Python.
py_pin_ok native 3.12.3 || fail "pins_match: native mode rejected python 3.12.3"
py_pin_ok native 3.13.1 || fail "pins_match: native mode rejected python 3.13.1"
py_pin_ok native 3.14.4 || fail "pins_match: native mode rejected python 3.14.4"
if py_pin_ok native 3.11.9 2>"$T/stderr"; then fail "pins_match: native mode accepted python 3.11 (red case)"; fi
grep -q "minor 3.11" "$T/stderr" || fail "pins_match: the native rejection does not name the minor: $(cat "$T/stderr")"
if py_pin_ok native 3.15.0 2>/dev/null; then fail "pins_match: native mode accepted python 3.15 (red case)"; fi
py_pin_ok container 3.12.12 || fail "pins_match: container mode rejected python 3.12.12"
if py_pin_ok container 3.12.3 2>"$T/stderr"; then fail "pins_match: container mode accepted python 3.12.3 (red case)"; fi
grep -q "pinned 3.12.12" "$T/stderr" || fail "pins_match: the container rejection does not name the pin: $(cat "$T/stderr")"
# The container rule is exact: a prefix of the pin (3.12.1), the pin with more digits (3.12.123) and
# the next patch version (3.12.13) are all refused.
for near in 3.12.1 3.12.123 3.12.13 3.12.11; do
    if py_pin_ok container "$near" 2>/dev/null; then fail "pins_match: container mode accepted python $near (red case)"; fi
done

if [ "$selftest_mode" != host ]; then
    py_run=$("$PY" -c 'import platform; print(platform.python_version())')
    py_pin_ok "$selftest_mode" "$py_run" || fail "pins_match: python $py_run in $selftest_mode mode"
fi
pass "pins_match (control and both edited-pin faults, python rule for $selftest_mode mode)"

# The call site, end to end. The cases above show the rule; these run this script again with an
# ORACLE_PYTHON stub that reports a chosen python version (everything else goes to the real
# python) and stop right after the pins_match block, so they show which rule each mode applies to
# the running interpreter: no ORACLE_MODE (as inside the image) is the exact container rule, native
# checks the minor, and neither native nor container is treated as host. Skipped inside such a run.
# The stop exits 77, never 0, so a value left in a caller's environment cannot make a real run
# pass early: only nested() below accepts 77 as the answer it wants.
if [ -n "${ORACLE_SELFTEST_STOP_AFTER_PINS:-}" ]; then
    echo "selftest: stopped after pins_match: ORACLE_SELFTEST_STOP_AFTER_PINS is for the nested call-site check only" >&2
    exit 77
fi
mkdir -p "$T/pystub"
cat >"$T/pystub/python3" <<STUB
#!/bin/sh
case "\$*" in
    *platform.python_version*) echo "\$STUB_PYVER" ;;
    *) exec "$PY" "\$@" ;;
esac
STUB
chmod +x "$T/pystub/python3"

# nested NAME WANT_RC MODE_ASSIGNMENT PYVER: MODE_ASSIGNMENT is ORACLE_MODE=x, ORACLE_HOST=1 or none.
nested() {
    n_name=$1 n_want=$2 n_assign=$3 n_ver=$4
    n_rc=0
    # shellcheck disable=SC2086 # n_assign is one NAME=value word, or none
    env -u ORACLE_MODE -u ORACLE_HOST $n_assign ORACLE_PYTHON="$T/pystub/python3" STUB_PYVER="$n_ver" \
        ORACLE_SELFTEST_STOP_AFTER_PINS=1 sh "$here/selftest.sh" >"$T/nested.out" 2>&1 || n_rc=$?
    # A passing pins block ends the nested run with 77 (the hook above); a failing one with 1.
    n_ok=0
    if [ "$n_want" -eq 0 ]; then n_ok=1; n_want=77; fi
    [ "$n_rc" -eq "$n_want" ] || fail "pins_match call site, $n_name: exit $n_rc, wanted $n_want: $(tail -n 2 "$T/nested.out")"
    if [ "$n_ok" -eq 0 ]; then
        grep -q "pins_match: python $n_ver" "$T/nested.out" || fail "pins_match call site, $n_name: no python message: $(tail -n 2 "$T/nested.out")"
    else
        # Exit 77 alone is not proof the pins block passed: only the hook's own line is.
        grep -q '^selftest: stopped after pins_match: ' "$T/nested.out" || fail "pins_match call site, $n_name: exit 77 without the hook's line: $(tail -n 2 "$T/nested.out")"
    fi
}
nested default_exact_ok 0 "" 3.12.12
nested default_exact_red 1 "" 3.12.3
nested default_is_not_native 1 "" 3.13.1
nested container_exact_red 1 ORACLE_MODE=container 3.12.3
nested native_minor_ok 0 ORACLE_MODE=native 3.12.3
nested native_newer_minor_ok 0 ORACLE_MODE=native 3.14.4
nested native_red 1 ORACLE_MODE=native 3.11.4
nested native_not_host 1 ORACLE_MODE=native 3.15.0
nested host_skips_ok 0 ORACLE_MODE=host 3.11.4
nested host_alias_skips_ok 0 ORACLE_HOST=1 3.11.4
# A caller-set hook is not a passing short run: it exits 77 with a message that names it, and
# nothing that reads "all cases passed" or exits 0 comes out of it.
n_rc=0
env -u ORACLE_MODE -u ORACLE_HOST ORACLE_PYTHON="$T/pystub/python3" STUB_PYVER=3.12.12 \
    ORACLE_SELFTEST_STOP_AFTER_PINS=1 sh "$here/selftest.sh" >"$T/nested.out" 2>&1 || n_rc=$?
[ "$n_rc" -ne 0 ] || fail "pins_match hook: a caller-set ORACLE_SELFTEST_STOP_AFTER_PINS gave exit 0"
[ "$n_rc" -eq 77 ] || fail "pins_match hook: exit $n_rc, wanted 77"
grep -q "for the nested call-site check only" "$T/nested.out" || fail "pins_match hook: no message: $(tail -n 2 "$T/nested.out")"
if grep -q "all cases passed" "$T/nested.out"; then fail "pins_match hook: the short run claims all cases passed"; fi
pass "pins_match call site (default is container-exact, native checks the running interpreter, host skips)"

# ---------------------------------------------------------------- p99_definition

# a = 0, b = i/1000 for i = 0..199, so the absolute errors are i/1000.
write_f32 "$T/p99-a.f32" "0.0" 200
write_f32 "$T/p99-b.f32" "i / 1000.0" 200
cmp_case p99_definition 0 ok "$T/p99-a.f32" "$T/p99-b.f32" --kind f32
[ "$(field p99)" = 0.197 ] || fail "p99_definition: p99=$(field p99), wanted 0.197 (nearest rank)"
[ "$(field max)" = 0.199 ] || fail "p99_definition: max=$(field max), wanted 0.199"
[ "$(field n)" = 200 ] || fail "p99_definition: n=$(field n), wanted 200"

# ---------------------------------------------------------------- compare_exit_codes

cmp_case compare_equal 0 ok "$T/p99-a.f32" "$T/p99-a.f32" --kind f32
[ "$(field exact)" = 1.0 ] || fail "compare_equal: exact=$(field exact), wanted 1.0"
write_f32 "$T/short.f32" "0.0" 199
cmp_case compare_length 2 length "$T/p99-a.f32" "$T/short.f32" --kind f32
write_f32 "$T/nan.f32" "float('nan') if i == 7 else 0.0" 200
cmp_case compare_nan_in_b 1 nonfinite "$T/p99-a.f32" "$T/nan.f32" --kind f32
cmp_case compare_nan_in_a 1 nonfinite "$T/nan.f32" "$T/p99-a.f32" --kind f32
write_f32 "$T/inf.f32" "float('inf') if i == 7 else 0.0" 200
cmp_case compare_inf 1 nonfinite "$T/p99-a.f32" "$T/inf.f32" --kind f32
cmp_case compare_unreadable 2 unreadable "$T/does-not-exist.f32" "$T/p99-a.f32" --kind f32
# A missing tolerance flag means that bound is not checked: a large error still passes.
cmp_case compare_unchecked 0 ok "$T/p99-a.f32" "$T/p99-b.f32" --kind f32
# Bounds: the same files fail max_abs at 0.19, pass at 0.2, and fail min_exact.
cmp_case compare_max_abs_red 1 max_abs "$T/p99-a.f32" "$T/p99-b.f32" --kind f32 --max-abs 0.19
cmp_case compare_max_abs_control 0 ok "$T/p99-a.f32" "$T/p99-b.f32" --kind f32 --max-abs 0.2
cmp_case compare_min_exact_red 1 min_exact "$T/p99-a.f32" "$T/p99-b.f32" --kind f32 --min-exact 0.999
# Boundaries: a value exactly at the bound passes (">" and "<", never ">=" or "<=").
# 0.5 and 0.995 (= 199/200) are exact bounds here: one error of 0.5 among 200 values.
write_f32 "$T/edge-b.f32" "0.5 if i == 0 else 0.0" 200
cmp_case compare_max_abs_at_bound 0 ok "$T/p99-a.f32" "$T/edge-b.f32" --kind f32 --max-abs 0.5
cmp_case compare_min_exact_at_bound 0 ok "$T/p99-a.f32" "$T/edge-b.f32" --kind f32 --min-exact 0.995
[ "$(field exact)" = 0.995 ] || fail "compare_min_exact_at_bound: exact=$(field exact), wanted 0.995"
# Just over the bound by the smallest step a double can take (0.5 and 0.995 are the values
# above): an added slack of any size, down to 1e-16, turns these two cases green, and the
# slack mutants below show that they then fail the self-test (SPEC-005, from SPEC-004 verify).
# One variable each, shared by the case and its slack mutant below, so loosening a margin
# loosens both and the mutant goes red (SPEC-005 rework).
MAX_ABS_JUST_OVER=0.49999999999999994
MIN_EXACT_JUST_OVER=0.9950000000000001
cmp_case compare_max_abs_just_over 1 max_abs "$T/p99-a.f32" "$T/edge-b.f32" --kind f32 --max-abs "$MAX_ABS_JUST_OVER"
cmp_case compare_min_exact_just_over 1 min_exact "$T/p99-a.f32" "$T/edge-b.f32" --kind f32 --min-exact "$MIN_EXACT_JUST_OVER"
# The OCIO bound is 1e-6 for the identity checks and 1e-5 for node faults, so the slack that
# matters is 1e-6 on a bound of 1e-6. One error of exactly the f32 below 1e-6 (9.99999997e-7) and
# one of the next f32 up (1.00000011e-6, just over): the first passes at 1e-6, the second fails
# at 1e-6 and passes at its own value.
write_f32 "$T/ocio-below.f32" "__import__('struct').unpack('<f', __import__('struct').pack('<I', 0x358637BD))[0] if i == 0 else 0.0" 200
write_f32 "$T/ocio-over.f32" "__import__('struct').unpack('<f', __import__('struct').pack('<I', 0x358637BE))[0] if i == 0 else 0.0" 200
cmp_case compare_max_abs_1e6_below 0 ok "$T/p99-a.f32" "$T/ocio-below.f32" --kind f32 --max-abs 1e-6
cmp_case compare_max_abs_1e6_just_over 1 max_abs "$T/p99-a.f32" "$T/ocio-over.f32" --kind f32 --max-abs 1e-6
cmp_case compare_max_abs_1e6_at_bound 0 ok "$T/p99-a.f32" "$T/ocio-over.f32" --kind f32 --max-abs 1.0000001111620804e-06

# Slack mutants: the comparison with an added slack must make a just-over case give the wrong
# answer (exit 0 where the real code exits 1), so the case has teeth at that margin. Each mutant
# is a sed edit of a copy of oracle.py; a text comparison first proves the edit applied.
mutant_survives() {
    name=$1 expr=$2
    shift 2
    sed "$expr" "$here/oracle.py" >"$T/mutant.py"
    if [ "$(cat "$here/oracle.py")" = "$(cat "$T/mutant.py")" ]; then fail "$name: the mutant edit did not apply"; fi
    rc=0
    "$PY" "$T/mutant.py" compare "$@" >/dev/null 2>"$T/stderr" || rc=$?
    [ "$rc" -eq 0 ] || fail "$name: the mutant still exits $rc; the just-over case cannot see this slack"
    pass "$name (mutant exits 0 where the case wants 1)"
}
mutant_survives mutant_max_abs_slack_1e-5 's/max_err > args.max_abs:/max_err > args.max_abs + 1e-5:/' \
    "$T/p99-a.f32" "$T/edge-b.f32" --kind f32 --max-abs "$MAX_ABS_JUST_OVER"
mutant_survives mutant_max_abs_slack_1e-6_at_1e-6 's/max_err > args.max_abs:/max_err > args.max_abs + 1e-6:/' \
    "$T/p99-a.f32" "$T/ocio-over.f32" --kind f32 --max-abs 1e-6
mutant_survives mutant_min_exact_slack_1e-5 's/exact < args.min_exact:/exact < args.min_exact - 1e-5:/' \
    "$T/p99-a.f32" "$T/edge-b.f32" --kind f32 --min-exact "$MIN_EXACT_JUST_OVER"
# Kind and bound must agree.
expect_exit compare_wrong_bound_for_kind 2 compare "$T/p99-a.f32" "$T/p99-a.f32" --kind f32 --max-codes 1
pass compare_wrong_bound_for_kind

# ---------------------------------------------------------------- compare --max-rel (SPEC-017)

# write_vals OUT V...: a little-endian f32 file of the given values (Python float syntax, so
# nan, inf and -inf work).
write_vals() {
    out=$1
    shift
    "$PY" -c '
import struct, sys
vals = [float(v) for v in sys.argv[2:]]
open(sys.argv[1], "wb").write(struct.pack("<%df" % len(vals), *vals))
' "$out" "$@"
}

# The metric is e = |a - o| / max(1, |o|): relative above magnitude 1, absolute below. a is
# lut-rs, o is OCIO. 1000.0005 and 0.0010005 are 5e-7 from 1000 and 0.001 (after the f32 rounding).
write_vals "$T/rf-a.f32" 1000.0005 0.0010005
write_vals "$T/rf-o.f32" 1000 0.001
cmp_case compare_rel_floor 0 ok "$T/rf-a.f32" "$T/rf-o.f32" --kind f32 --max-rel 1e-6
in_range "compare_rel_floor max" "$(field max)" 4.8e-7 5.1e-7
[ "$(field exact)" = 0.0 ] || fail "compare_rel_floor: exact=$(field exact), wanted 0.0"
[ "$(field slack_used)" = 0 ] || fail "compare_rel_floor: slack_used=$(field slack_used), wanted 0"
# Red: an absolute reading of the same pair is 4.9e-4 and fails.
cmp_case compare_rel_floor_abs_red 1 max_abs "$T/rf-a.f32" "$T/rf-o.f32" --kind f32 --max-abs 1e-6
# Red: a bound below the error fails with max_rel.
cmp_case compare_rel_red 1 max_rel "$T/rf-a.f32" "$T/rf-o.f32" --kind f32 --max-rel 4e-7
# Small o: 0.0010005 against 0.001 is 5e-7 under the floor (relative to |o| alone it would be 5e-4).
write_vals "$T/nf-a.f32" 0.0010005
write_vals "$T/nf-o.f32" 0.001
cmp_case compare_rel_floor_small_o 0 ok "$T/nf-a.f32" "$T/nf-o.f32" --kind f32 --max-rel 1e-6
# At the bound: o = 1, a = 1 + 2^-20 gives e = 2^-20 = 9.5367431640625e-07 exactly.
write_vals "$T/at-a.f32" 1.00000095367431640625
write_vals "$T/at-o.f32" 1
cmp_case compare_rel_at_bound 0 ok "$T/at-a.f32" "$T/at-o.f32" --kind f32 --max-rel 9.5367431640625e-07
cmp_case compare_rel_just_over 1 max_rel "$T/at-a.f32" "$T/at-o.f32" --kind f32 --max-rel 9.536743164062e-07

# The floor is on o, not a: a = 1000 against o = 0.5 is 999.5 (max(1, |o|) = 1) and fails at 1;
# with max(1, |a|) it would be 0.9995 and pass. The converse: a = 0.5 against o = 1000 is
# 0.9995 and passes at 1, and with max(1, |a|) it would be 999.5 and fail.
write_vals "$T/fs-a.f32" 1000
write_vals "$T/fs-o.f32" 0.5
cmp_case compare_rel_floor_side 1 max_rel "$T/fs-a.f32" "$T/fs-o.f32" --kind f32 --max-rel 1
in_range "compare_rel_floor_side max" "$(field max)" 999.4 999.6
write_vals "$T/fs2-a.f32" 0.5
write_vals "$T/fs2-o.f32" 1000
cmp_case compare_rel_floor_side_converse 0 ok "$T/fs2-a.f32" "$T/fs2-o.f32" --kind f32 --max-rel 1
in_range "compare_rel_floor_side_converse max" "$(field max)" 0.9994 0.9996

# p99 and max are of e, with the same nearest-rank definition (a = 0, o = i/1000, so e = i/1000).
cmp_case compare_rel_p99 0 ok "$T/p99-a.f32" "$T/p99-b.f32" --kind f32 --max-rel 0.2
[ "$(field p99)" = 0.197 ] || fail "compare_rel_p99: p99=$(field p99), wanted 0.197"
[ "$(field max)" = 0.199 ] || fail "compare_rel_p99: max=$(field max), wanted 0.199"
[ "$(field exact)" = 0.005 ] || fail "compare_rel_p99: exact=$(field exact), wanted 0.005"
cmp_case compare_rel_p99_red 1 max_rel "$T/p99-a.f32" "$T/p99-b.f32" --kind f32 --max-rel 0.19

# Exactness is bit for bit: -0.0 against 0.0 passes with e = 0 but is not exact.
write_vals "$T/nz-a.f32" -0.0
write_vals "$T/nz-o.f32" 0.0
cmp_case compare_rel_negative_zero 0 ok "$T/nz-a.f32" "$T/nz-o.f32" --kind f32 --max-rel 1e-6
[ "$(field exact)" = 0.0 ] || fail "compare_rel_negative_zero: exact=$(field exact), wanted 0.0"

# Non-finite values: the same NaN, or the same infinity, on both sides passes; one side alone or
# opposite infinities fail with nonfinite (the specials class depends on both halves).
write_vals "$T/nn-a.f32" nan 1
write_vals "$T/nn-o.f32" nan 1
cmp_case compare_nan_both 0 ok "$T/nn-a.f32" "$T/nn-o.f32" --kind f32 --max-rel 1e-6
[ "$(field exact)" = 1.0 ] || fail "compare_nan_both: exact=$(field exact), wanted 1.0"
write_vals "$T/nz0-o.f32" 0 1
cmp_case compare_nan_in_a_only 1 nonfinite "$T/nn-a.f32" "$T/nz0-o.f32" --kind f32 --max-rel 1e-6
cmp_case compare_nan_in_o_only 1 nonfinite "$T/nz0-o.f32" "$T/nn-a.f32" --kind f32 --max-rel 1e-6
write_vals "$T/pi.f32" inf 1
write_vals "$T/ni.f32" -inf 1
cmp_case compare_inf_same 0 ok "$T/pi.f32" "$T/pi.f32" --kind f32 --max-rel 1e-6
cmp_case compare_inf_opposite 1 nonfinite "$T/pi.f32" "$T/ni.f32" --kind f32 --max-rel 1e-6
cmp_case compare_inf_against_finite 1 nonfinite "$T/pi.f32" "$T/nz0-o.f32" --kind f32 --max-rel 1e-6
cmp_case compare_nan_against_inf 1 nonfinite "$T/nn-a.f32" "$T/pi.f32" --kind f32 --max-rel 1e-6

# The slack: |a - o| <= slack + 2 ulp(o). o = 0.5 (ulp 2^-24), a = o + 2^-18, so the difference is
# d = 2^-18 and e = d (about 3.8e-6, outside 1e-6). The slack covers it when slack >= d - 2 ulp.
# The second component is inside max_rel already, with a large slack: it must not be counted.
write_vals "$T/sl-a.f32" 0.5000038146972656 2
write_vals "$T/sl-o.f32" 0.5 2
write_vals "$T/sl-in.f32" 0.000003814697265625 0.001
write_vals "$T/sl-at.f32" 3.6954879760742188e-06 0.001
write_vals "$T/sl-out.f32" 3.635883331298828e-06 0.001
cmp_case compare_slack_red_without 1 max_rel "$T/sl-a.f32" "$T/sl-o.f32" --kind f32 --max-rel 1e-6
cmp_case compare_slack 0 ok "$T/sl-a.f32" "$T/sl-o.f32" --kind f32 --max-rel 1e-6 --slack "$T/sl-in.f32"
[ "$(field slack_used)" = 1 ] || fail "compare_slack: slack_used=$(field slack_used), wanted 1"
# The metric still reports e, not the slack-reduced figure.
in_range "compare_slack max" "$(field max)" 3.8e-6 3.9e-6
# At the bound: slack = d - 2 ulp(o) passes exactly, and one ulp less fails.
cmp_case compare_slack_at_bound 0 ok "$T/sl-a.f32" "$T/sl-o.f32" --kind f32 --max-rel 1e-6 --slack "$T/sl-at.f32"
[ "$(field slack_used)" = 1 ] || fail "compare_slack_at_bound: slack_used=$(field slack_used), wanted 1"
cmp_case compare_slack_just_outside 1 max_rel "$T/sl-a.f32" "$T/sl-o.f32" --kind f32 --max-rel 1e-6 --slack "$T/sl-out.f32"
# A zero slack still allows 2 ulp of o and nothing more: 0.5 + 2 ulp passes, 0.5 + 3 ulp fails
# (e is 1.2e-7 and 1.8e-7 here, so a bound of 1e-8 makes both depend on the slack rule).
write_vals "$T/u2-a.f32" 0.5000001192092896
write_vals "$T/u3-a.f32" 0.5000001788139343
write_vals "$T/u-o.f32" 0.5
write_vals "$T/u-zero.f32" 0
cmp_case compare_slack_two_ulp 0 ok "$T/u2-a.f32" "$T/u-o.f32" --kind f32 --max-rel 1e-8 --slack "$T/u-zero.f32"
[ "$(field slack_used)" = 1 ] || fail "compare_slack_two_ulp: slack_used=$(field slack_used), wanted 1"
cmp_case compare_slack_three_ulp 1 max_rel "$T/u3-a.f32" "$T/u-o.f32" --kind f32 --max-rel 1e-8 --slack "$T/u-zero.f32"
# The ulp is the one of o, not of a: o = 1 - 2^-24 (gap 2^-24 to the next f32), a = 1 + 2^-23 (gap
# 2^-23). The difference is 1.5 * 2^-23, over 2 ulp(o) = 2^-23 and under 2 ulp(a) = 2^-22.
write_vals "$T/ul-a.f32" 1.00000011920928955
write_vals "$T/ul-o.f32" 0.99999994039535522
cmp_case compare_slack_ulp_of_o 1 max_rel "$T/ul-a.f32" "$T/ul-o.f32" --kind f32 --max-rel 1e-8 --slack "$T/u-zero.f32"
# A negative slack is a bad file.
write_vals "$T/sl-neg.f32" -1
expect_exit compare_slack_negative 2 compare "$T/u2-a.f32" "$T/u-o.f32" --kind f32 --max-rel 1e-8 --slack "$T/sl-neg.f32"
pass compare_slack_negative
# A slack file never rescues a non-finite mismatch.
write_vals "$T/sl-big.f32" 1e30 1e30
write_vals "$T/sl-zero2.f32" 0 0
write_vals "$T/nf2-a.f32" nan 2
write_vals "$T/nf2-o.f32" 0.5 2
cmp_case compare_slack_not_for_nonfinite 1 nonfinite "$T/nf2-a.f32" "$T/nf2-o.f32" --kind f32 --max-rel 1e-6 --slack "$T/sl-big.f32"
# A file with both a non-finite mismatch and a component over the bound reports nonfinite.
write_vals "$T/both-a.f32" nan 1.0001
write_vals "$T/both-o.f32" 0.5 1
cmp_case compare_nonfinite_wins 1 nonfinite "$T/both-a.f32" "$T/both-o.f32" --kind f32 --max-rel 1e-6
write_vals "$T/over-a.f32" 0.5 1.0001
write_vals "$T/over-o.f32" 0.5 1
cmp_case compare_over_alone 1 max_rel "$T/over-a.f32" "$T/over-o.f32" --kind f32 --max-rel 1e-6 --slack "$T/sl-zero2.f32"

# Option rules: --max-rel and --max-abs are exclusive, the slack file must match the outputs, and
# --slack and --max-rel need the f32 kind and each other.
expect_exit compare_rel_and_abs 2 compare "$T/rf-a.f32" "$T/rf-o.f32" --kind f32 --max-rel 1e-6 --max-abs 1e-6
pass compare_rel_and_abs
write_vals "$T/sl-short.f32" 0.000003814697265625
cmp_case compare_slack_length 2 length "$T/sl-a.f32" "$T/sl-o.f32" --kind f32 --max-rel 1e-6 --slack "$T/sl-short.f32"
expect_exit compare_slack_without_max_rel 2 compare "$T/sl-a.f32" "$T/sl-o.f32" --kind f32 --slack "$T/sl-in.f32"
pass compare_slack_without_max_rel
expect_exit compare_max_rel_for_u16 2 compare "$T/rf-a.f32" "$T/rf-o.f32" --kind u16 --max-rel 1e-6
pass compare_max_rel_for_u16
# The existing path prints no slack_used field: callers that read the line are unchanged.
cmp_case compare_old_line_unchanged 0 ok "$T/p99-a.f32" "$T/p99-b.f32" --kind f32
case $LINE in
    *slack_used*) fail "compare_old_line_unchanged: the old path prints slack_used: $LINE" ;;
esac

# The header reader (gen-points reads it): the keywords match in any case, a UTF-8 comment is not an
# error, and a Latin-1 line-break byte (0x85) inside a comment does not start a new line. Each file
# is a size-2 LUT, so gen-points --count 0 writes 8 nodes, 3 centres and 8 out-of-domain points.
header_points() {
    printf '%b' "$1" >"$T/hdr.cube"
    oracle gen-points --lut "$T/hdr.cube" --seed 1 --count 0 --out "$T/hdr.pts"
    wc -c <"$T/hdr.pts" | tr -d ' '
}
ROWS='0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n'
[ "$(header_points "LUT_3D_SIZE 2\n$ROWS")" = 228 ] || fail "header_reader: the upper-case control is not 228 bytes"
[ "$(header_points "lut_3d_size 2\n$ROWS")" = 228 ] || fail "header_reader: a lower-case keyword was not read"
[ "$(header_points "# caf\0303\0251 \0342\0200\0246\nLUT_3D_SIZE 2\n$ROWS")" = 228 ] || fail "header_reader: a UTF-8 comment was not read"
[ "$(header_points "LUT_3D_SIZE 2\n# a\0205LUT_3D_SIZE 7\n$ROWS")" = 228 ] || fail "header_reader: a 0x85 byte in a comment started a line"
[ "$(header_points "LUT_3D_INPUT_RANGE 0 1\nLUT_3D_SIZE 2\n$ROWS")" = 228 ] || fail "header_reader: an input range was read as a size"
pass header_reader

# The size keywords of a shaped file in either order (SPEC-018): LUT_3D_SIZE before LUT_1D_SIZE is
# still a 3D file, so gen-points writes the same 228 bytes as for the other order. The reader once
# kept the last keyword it saw and called the first order a 1D file.
SHAPER_ROWS='0 0 0\n1 1 1\n'
[ "$(header_points "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n$SHAPER_ROWS$ROWS")" = 228 ] || fail "header_reader_order: the 1D-then-3D control is not 228 bytes"
[ "$(header_points "LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n$SHAPER_ROWS$ROWS")" = 228 ] || fail "header_reader_order: 3D before 1D was not read as 3D"
pass header_reader_order

# ---------------------------------------------------------------- OCIO

oracle gen-identity --dims 3 --size 17 --out "$T/id17.cube"
oracle gen-points --lut "$T/id17.cube" --seed 7 --count 2000 --out "$T/id17.pts"
trim_ood "$T/id17.pts" "$T/id17.in"

for interp in linear tetrahedral; do
    oracle ocio-eval --lut "$T/id17.cube" --interp $interp --points "$T/id17.pts" --out "$T/o.f32"
    trim_ood "$T/o.f32" "$T/o.in"
    cmp_case "ocio_identity_f32 ($interp)" 0 ok "$T/id17.in" "$T/o.in" --kind f32 --max-abs 1e-6
done

# Node fault: node (8,8,8) raised by 2e-5 fails max_abs 1e-5; 5e-6 passes.
for interp in linear tetrahedral; do
    raise_node "$T/id17.cube" "$T/fault.cube" 17 0.00002
    oracle ocio-eval --lut "$T/fault.cube" --interp $interp --points "$T/id17.pts" --out "$T/o.f32"
    trim_ood "$T/o.f32" "$T/o.in"
    cmp_case "ocio_node_fault_red ($interp)" 1 max_abs "$T/id17.in" "$T/o.in" --kind f32 --max-abs 1e-5
    in_range "ocio_node_fault_red max" "$(field max)" 0.0000190 0.0000210

    raise_node "$T/id17.cube" "$T/control.cube" 17 0.000005
    oracle ocio-eval --lut "$T/control.cube" --interp $interp --points "$T/id17.pts" --out "$T/o.f32"
    trim_ood "$T/o.f32" "$T/o.in"
    cmp_case "ocio_node_fault_control ($interp)" 0 ok "$T/id17.in" "$T/o.in" --kind f32 --max-abs 1e-5
    in_range "ocio_node_fault_control max" "$(field max)" 0.0000040 0.0000060
done

# Out-of-domain inputs: the two interpolations must agree with each other (the identity
# checks above drop these points on purpose; FINDINGS.md records what OCIO does with them).
oracle ocio-eval --lut "$T/id17.cube" --interp linear --points "$T/id17.pts" --out "$T/ood-lin.f32"
oracle ocio-eval --lut "$T/id17.cube" --interp tetrahedral --points "$T/id17.pts" --out "$T/ood-tet.f32"
cmp_case ocio_ood_linear_vs_tetrahedral 0 ok "$T/ood-lin.f32" "$T/ood-tet.f32" --kind f32 --max-abs 1e-6

# Interpolation distinguished on the non-affine size-2 LUT.
write_nonaffine "$T/na.cube"
"$PY" -c '
import struct, sys
t = sys.argv[1]
open(t + "/probe1.f32", "wb").write(struct.pack("<3f", 0.25, 0.5, 0.75))
open(t + "/probe3.f32", "wb").write(struct.pack("<9f", 0.25, 0.5, 0.75, 0.7, 0.2, 0.4, 0.2, 0.7, 0.9))
' "$T"
for interp in linear tetrahedral default best; do
    oracle ocio-eval --lut "$T/na.cube" --interp $interp --points "$T/probe1.f32" --out "$T/na-$interp.f32"
done
cmp_case ocio_interp_distinguished 1 max_abs "$T/na-linear.f32" "$T/na-tetrahedral.f32" --kind f32 --max-abs 1e-5
in_range "ocio_interp_distinguished max" "$(field max)" 0.0155 0.0158
cmp_case ocio_interp_control 0 ok "$T/na-linear.f32" "$T/na-linear.f32" --kind f32 --max-abs 1e-5
cmp_case ocio_default_is_linear 0 ok "$T/na-default.f32" "$T/na-linear.f32" --kind f32 --max-abs 1e-7
cmp_case ocio_default_is_not_tetrahedral 1 max_abs "$T/na-default.f32" "$T/na-tetrahedral.f32" --kind f32 --max-abs 1e-5
cmp_case ocio_best_is_tetrahedral 0 ok "$T/na-best.f32" "$T/na-tetrahedral.f32" --kind f32 --max-abs 1e-7
cmp_case ocio_best_is_not_linear 1 max_abs "$T/na-best.f32" "$T/na-linear.f32" --kind f32 --max-abs 1e-5

# The other probe points: the blue values recorded at design time (trilinear / tetrahedral).
oracle ocio-eval --lut "$T/na.cube" --interp linear --points "$T/probe3.f32" --out "$T/na3-lin.f32"
oracle ocio-eval --lut "$T/na.cube" --interp tetrahedral --points "$T/probe3.f32" --out "$T/na3-tet.f32"
"$PY" -c '
import struct, sys
t = sys.argv[1]
def blue(path):
    v = struct.unpack("<9f", open(path, "rb").read())
    return [v[2], v[5], v[8]]
lin, tet = blue(t + "/na3-lin.f32"), blue(t + "/na3-tet.f32")
for got, want, name in [(lin, [0.765625, 0.442, 0.907], "linear"), (tet, [0.75, 0.4, 0.9], "tetrahedral")]:
    for g, w in zip(got, want):
        assert abs(g - w) < 1e-6, (name, got, want)
' "$T" || fail "ocio_interp_distinguished: probe-point blue values differ from the recorded probe"
pass "ocio_interp_distinguished (probe point values)"

# Unknown interpolation: usage error, never a silent fallback.
expect_exit ocio_unknown_interp 2 ocio-eval --lut "$T/na.cube" --interp cubic --points "$T/probe1.f32" --out "$T/x.f32"
grep -qi "unknown interpolation" "$T/stderr" || fail "ocio_unknown_interp: no usage message: $(cat "$T/stderr")"
[ ! -e "$T/x.f32" ] || fail "ocio_unknown_interp: an output was written"
pass ocio_unknown_interp
# OCIO itself would warn and substitute an interpolation for a 1D LUT; the harness refuses.
oracle gen-identity --dims 1 --size 17 --out "$T/id1-17.cube"
expect_exit ocio_1d_tetrahedral_refused 2 ocio-eval --lut "$T/id1-17.cube" --interp tetrahedral \
    --points "$T/probe1.f32" --out "$T/x.f32"
grep -qi "unknown interpolation" "$T/stderr" || fail "ocio_1d_tetrahedral_refused: no usage message"
oracle ocio-eval --lut "$T/id1-17.cube" --interp linear --points "$T/probe1.f32" --out "$T/x.f32"
pass ocio_1d_tetrahedral_refused

# Explicit selection is observable without comparing values: ocio-eval reads the
# interpolation back from the transform it built (the pinned defaults give the same
# numbers as linear and tetrahedral, so outputs alone cannot show it was set).
for pair in linear:INTERP_LINEAR tetrahedral:INTERP_TETRAHEDRAL default:INTERP_DEFAULT best:INTERP_BEST; do
    interp=${pair%%:*} want=${pair##*:}
    oracle ocio-eval --lut "$T/na.cube" --interp "$interp" --points "$T/probe1.f32" --out "$T/x.f32" >"$T/stdout"
    [ "$(cat "$T/stdout")" = "ocio-interp=$want" ] ||
        fail "ocio_interp_selected ($interp): stdout $(cat "$T/stdout"), wanted ocio-interp=$want"
done
pass ocio_interp_selected

# A tool failure is exit 2 with the tool's message, and a stale output cannot mask it.
printf 'LUT_3D_SIZE 2\nthis is not a number\n' >"$T/bad.cube"
head -c 36 /dev/zero >"$T/stale.f32"
expect_exit ocio_tool_failure 2 ocio-eval --lut "$T/bad.cube" --interp linear --points "$T/probe3.f32" --out "$T/stale.f32"
grep -q "OCIO failed" "$T/stderr" || fail "ocio_tool_failure: no OCIO message: $(cat "$T/stderr")"
[ ! -e "$T/stale.f32" ] || fail "ocio_tool_failure: the stale output was left in place"
pass ocio_tool_failure

# ---------------------------------------------------------------- ffmpeg

oracle gen-image --width 256 --height 256 --seed 3 --out "$T/img.rgb48"

# Identity: 3D sizes 17 and 33 and a 1D identity, each interpolation in turn.
for size in 17 33; do
    oracle gen-identity --dims 3 --size "$size" --out "$T/fid$size.cube"
    for interp in trilinear tetrahedral; do
        oracle ffmpeg-apply --filter lut3d --lut "$T/fid$size.cube" --interp $interp \
            --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
        cmp_case "ffmpeg_identity_u16 (3d $size $interp)" 0 ok "$T/img.rgb48" "$T/f.rgb48" \
            --kind u16 --max-codes 1 --min-exact 0.97
    done
done
# lut1d: only `linear` is an identity at the spec's bound (1 code, 0.97 exact), and only at
# sizes 17 and 33. Sizes of 1024 and the other four interpolations are NOT within it;
# those measurements are pinned below as findings and raised in guidance/questions.yaml.
for size in 17 33; do
    oracle gen-identity --dims 1 --size "$size" --out "$T/fid1-$size.cube"
    oracle ffmpeg-apply --filter lut1d --lut "$T/fid1-$size.cube" --interp linear \
        --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
    cmp_case "ffmpeg_identity_u16 (1d $size linear)" 0 ok "$T/img.rgb48" "$T/f.rgb48" \
        --kind u16 --max-codes 1 --min-exact 0.97
done
oracle gen-identity --dims 1 --size 1024 --out "$T/fid1-1024.cube"
oracle ffmpeg-apply --filter lut1d --lut "$T/fid1-1024.cube" --interp linear \
    --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
cmp_case ffmpeg_1d_1024_identity_finding 1 min_exact "$T/img.rgb48" "$T/f.rgb48" \
    --kind u16 --max-codes 1 --min-exact 0.97
oracle ffmpeg-apply --filter lut1d --lut "$T/fid1-17.cube" --interp cubic \
    --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
cmp_case ffmpeg_1d_cubic_identity_finding 1 max_codes "$T/img.rgb48" "$T/f.rgb48" \
    --kind u16 --max-codes 1 --min-exact 0.97

# Node fault: N = 16 puts node 8 on integer code 34952; moving it by 2 codes fails
# max_codes 1 with max=2, moving it by 1 code passes with max=1.
oracle gen-identity --dims 3 --size 16 --out "$T/id16.cube"
oracle gen-image --width 256 --height 256 --seed 3 --nodes 16 --out "$T/img16.rgb48"
for interp in trilinear tetrahedral; do
    oracle ffmpeg-apply --filter lut3d --lut "$T/id16.cube" --interp $interp \
        --in "$T/img16.rgb48" --size 256x256 --out "$T/f-base.rgb48"
    raise_node "$T/id16.cube" "$T/fault2.cube" 16 "$(awk 'BEGIN { printf "%.12f", 2 / 65535 }')"
    oracle ffmpeg-apply --filter lut3d --lut "$T/fault2.cube" --interp $interp \
        --in "$T/img16.rgb48" --size 256x256 --out "$T/f-fault2.rgb48"
    cmp_case "ffmpeg_node_fault_red ($interp)" 1 max_codes "$T/f-base.rgb48" "$T/f-fault2.rgb48" \
        --kind u16 --max-codes 1
    [ "$(field max)" = 2 ] || fail "ffmpeg_node_fault_red ($interp): max=$(field max), wanted 2"
    raise_node "$T/id16.cube" "$T/fault1.cube" 16 "$(awk 'BEGIN { printf "%.12f", 1 / 65535 }')"
    oracle ffmpeg-apply --filter lut3d --lut "$T/fault1.cube" --interp $interp \
        --in "$T/img16.rgb48" --size 256x256 --out "$T/f-fault1.rgb48"
    cmp_case "ffmpeg_node_fault_control ($interp)" 0 ok "$T/f-base.rgb48" "$T/f-fault1.rgb48" \
        --kind u16 --max-codes 1
    [ "$(field max)" = 1 ] || fail "ffmpeg_node_fault_control ($interp): max=$(field max), wanted 1"
done

# Interpolation distinguished, and ffmpeg's default (the option omitted) is tetrahedral.
for interp in trilinear tetrahedral omit; do
    oracle ffmpeg-apply --filter lut3d --lut "$T/na.cube" --interp $interp \
        --in "$T/img.rgb48" --size 256x256 --out "$T/fna-$interp.rgb48"
done
cmp_case ffmpeg_interp_distinguished 1 max_codes "$T/fna-trilinear.rgb48" "$T/fna-tetrahedral.rgb48" \
    --kind u16 --max-codes 1
cmp_case ffmpeg_interp_control 0 ok "$T/fna-tetrahedral.rgb48" "$T/fna-tetrahedral.rgb48" --kind u16 --max-codes 1
cmp_case ffmpeg_default_is_tetrahedral 0 ok "$T/fna-omit.rgb48" "$T/fna-tetrahedral.rgb48" --kind u16 --max-codes 0
[ "$(field max)" = 0 ] || fail "ffmpeg_default_is_tetrahedral: max=$(field max), wanted 0"
cmp_case ffmpeg_default_is_not_trilinear 1 max_codes "$T/fna-omit.rgb48" "$T/fna-trilinear.rgb48" --kind u16 --max-codes 1

# DEC-009's 99.9% exact cannot hold even for the identity (measured fact, questions.yaml).
oracle ffmpeg-apply --filter lut3d --lut "$T/fid17.cube" --interp tetrahedral \
    --in "$T/img.rgb48" --size 256x256 --out "$T/f.rgb48"
cmp_case ffmpeg_exact_fraction_finding 1 min_exact "$T/img.rgb48" "$T/f.rgb48" --kind u16 --min-exact 0.999
cmp_case ffmpeg_exact_fraction_control 0 ok "$T/img.rgb48" "$T/f.rgb48" --kind u16 --min-exact 0.97

# Unknown interpolation: usage error, never a fallback.
rm -f "$T/x.rgb48"
expect_exit ffmpeg_unknown_interp_3d 2 ffmpeg-apply --filter lut3d --lut "$T/na.cube" --interp cubic \
    --in "$T/img.rgb48" --size 256x256 --out "$T/x.rgb48"
grep -qi "unknown interpolation" "$T/stderr" || fail "ffmpeg_unknown_interp: no usage message: $(cat "$T/stderr")"
expect_exit ffmpeg_unknown_interp_1d 2 ffmpeg-apply --filter lut1d --lut "$T/fid1-17.cube" --interp trilinear \
    --in "$T/img.rgb48" --size 256x256 --out "$T/x.rgb48"
[ ! -e "$T/x.rgb48" ] || fail "ffmpeg_unknown_interp: an output was written"
pass ffmpeg_unknown_interp

# Explicit selection is observable: the filter graph passed to ffmpeg names the interp for
# every documented name (the 9.0.2 defaults would hide a dropped option), and `omit` has none.
for name in nearest trilinear tetrahedral pyramid prism; do
    oracle ffmpeg-apply --filter lut3d --lut "$T/fid17.cube" --interp $name \
        --in "$T/img.rgb48" --size 256x256 --out "$T/x.rgb48" >"$T/stdout"
    grep -q "^ffmpeg-graph=.*lut3d=file=[^:]*:interp=$name,format=rgb48le\$" "$T/stdout" ||
        fail "ffmpeg_interp_in_graph (lut3d $name): $(cat "$T/stdout")"
done
for name in nearest linear cosine cubic spline; do
    oracle ffmpeg-apply --filter lut1d --lut "$T/fid1-17.cube" --interp $name \
        --in "$T/img.rgb48" --size 256x256 --out "$T/x.rgb48" >"$T/stdout"
    grep -q "^ffmpeg-graph=.*lut1d=file=[^:]*:interp=$name,format=rgb48le\$" "$T/stdout" ||
        fail "ffmpeg_interp_in_graph (lut1d $name): $(cat "$T/stdout")"
done
oracle ffmpeg-apply --filter lut3d --lut "$T/fid17.cube" --interp omit \
    --in "$T/img.rgb48" --size 256x256 --out "$T/x.rgb48" >"$T/stdout"
if grep -q "interp=" "$T/stdout"; then fail "ffmpeg_interp_in_graph: omit still names an interp"; fi
pass ffmpeg_interp_in_graph

# ffmpeg failing on a malformed LUT is exit 2 with ffmpeg's own message, even when a stale
# output of exactly the right size is already in place.
head -c 393216 /dev/zero >"$T/stale.rgb48"
expect_exit ffmpeg_tool_failure 2 ffmpeg-apply --filter lut3d --lut "$T/bad.cube" --interp trilinear \
    --in "$T/img.rgb48" --size 256x256 --out "$T/stale.rgb48"
grep -q "ffmpeg failed" "$T/stderr" || fail "ffmpeg_tool_failure: no ffmpeg message: $(cat "$T/stderr")"
[ ! -e "$T/stale.rgb48" ] || fail "ffmpeg_tool_failure: the stale output was left in place"
pass ffmpeg_tool_failure

echo "oracle selftest: all cases passed"
