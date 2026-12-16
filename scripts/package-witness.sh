#!/usr/bin/env bash
# Prove that every publishable crate compiles from its packaged tarball, not just
# from the workspace checkout.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "Checking package-local contract copies..."
for contract in \
  syntax-compatibility.v1.json \
  syntax.v1.graphql \
  vocabulary.v1.graphql \
  vocabulary.v1.json \
  vocabulary.v1.schema.json
do
  if ! cmp -s "contracts/colorful/$contract" "crates/colorful-ir/contracts/$contract"; then
    printf 'contract copy is stale: crates/colorful-ir/contracts/%s\n' "$contract" >&2
    printf 'refresh it from contracts/colorful/%s before packaging\n' "$contract" >&2
    exit 1
  fi
done

fixture=quoted-mention-vs-utterance.txt
if ! cmp "crates/colorful-lexicon/fixtures/$fixture" "crates/colorful-lsp/tests/fixtures/$fixture"; then
  printf 'refresh crates/colorful-lsp/tests/fixtures/%s from the lexicon fixture before packaging\n' "$fixture" >&2
  exit 1
fi

packages=(
  colorful-core
  colorful-lexicon
  colorful-parse
  colorful-ir
  colorful-lint
  colorful-projection
  colorful-cli
  colorful-lsp
)

work="$(mktemp -d)"
trap 'rm -rf -- "${work:?}"' EXIT

target="$work/target"
pkgroot="$work/packaged-workspace"
mkdir -p "$pkgroot"

package_args=(--locked --no-verify --target-dir "$target")
if [[ "${COLORFUL_PACKAGE_ALLOW_DIRTY:-}" == "1" ]]; then
  package_args+=(--allow-dirty)
fi

internal_deps_for() {
  case "$1" in
    colorful-core)
      ;;
    colorful-lexicon)
      echo "colorful-core"
      ;;
    colorful-parse)
      echo "colorful-core colorful-lexicon"
      ;;
    colorful-ir)
      echo "colorful-core colorful-lexicon colorful-parse"
      ;;
    colorful-lint)
      echo "colorful-core colorful-lexicon colorful-parse"
      ;;
    colorful-projection)
      echo "colorful-core colorful-ir colorful-lexicon colorful-parse"
      ;;
    colorful-cli)
      echo "colorful-core colorful-lexicon colorful-parse colorful-ir colorful-lint colorful-projection colorful-lsp"
      ;;
    colorful-lsp)
      echo "colorful-core colorful-lexicon colorful-parse colorful-ir colorful-lint"
      ;;
    *)
      printf 'unknown crate %s\n' "$1" >&2
      exit 1
      ;;
  esac
}

echo "Packaging crates without verification..."
for crate in "${packages[@]}"; do
  echo "  package $crate"
  crate_args=("${package_args[@]}")
  for dep in $(internal_deps_for "$crate"); do
    crate_args+=(--config "patch.crates-io.$dep.path=\"$root/crates/$dep\"")
  done
  cargo package -p "$crate" "${crate_args[@]}" >/dev/null
done

echo "Extracting package tarballs..."
for crate in "${packages[@]}"; do
  mapfile -t crates < <(find "$target/package" -maxdepth 1 -type f -name "$crate-*.crate" | sort)
  if [[ "${#crates[@]}" -ne 1 ]]; then
    printf 'expected exactly one package tarball for %s, found %s\n' "$crate" "${#crates[@]}" >&2
    exit 1
  fi
  tar -xzf "${crates[0]}" -C "$pkgroot"
done

declare -A package_dirs
for crate in "${packages[@]}"; do
  mapfile -t dirs < <(find "$pkgroot" -maxdepth 1 -type d -name "$crate-*" | sort)
  if [[ "${#dirs[@]}" -ne 1 ]]; then
    printf 'expected exactly one extracted package for %s, found %s\n' "$crate" "${#dirs[@]}" >&2
    exit 1
  fi
  package_dirs["$crate"]="$(basename "${dirs[0]}")"
done

{
  echo "[workspace]"
  echo 'resolver = "2"'
  echo "members = ["
  for crate in "${packages[@]}"; do
    printf '  "%s",\n' "${package_dirs[$crate]}"
  done
  echo "]"
  echo
  echo "[patch.crates-io]"
  for crate in "${packages[@]}"; do
    printf '"%s" = { path = "%s" }\n' "$crate" "${package_dirs[$crate]}"
  done
} >"$pkgroot/Cargo.toml"

# The packaged crates must be checked against the dependency graph the
# repository reviewed, so the extracted workspace's lockfile has to stay
# byte-identical to the root Cargo.lock.
assert_reviewed_lockfile() {
  if ! cmp -s "$root/Cargo.lock" "$pkgroot/Cargo.lock"; then
    printf 'extracted package workspace lockfile differs from the reviewed Cargo.lock (%s)\n' "$1" >&2
    printf 'the package witness must resolve the reviewed dependency graph\n' >&2
    exit 1
  fi
}

echo "Checking extracted package workspace..."
# Seed the reviewed lockfile instead of resolving a fresh one. `--locked`
# accepts its entries for workspace members that are not packaged and rejects
# any packaged dependency the reviewed graph does not already contain.
cp "$root/Cargo.lock" "$pkgroot/Cargo.lock"
assert_reviewed_lockfile "before the locked check"
cargo check --manifest-path "$pkgroot/Cargo.toml" --workspace --all-targets --locked
cargo test --manifest-path "$pkgroot/Cargo.toml" \
  -p colorful-cli --test cross_stage_benchmark_report --locked
assert_reviewed_lockfile "after the locked check and test"

echo "PACKAGE WITNESS PASSED"
