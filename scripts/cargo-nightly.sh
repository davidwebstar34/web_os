#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "${script_dir}/.." && pwd)"
toolchain="${RUSTUP_TOOLCHAIN:-$(awk -F'\"' '/^channel[[:space:]]*=/ { print $2; exit }' "${repo_root}/rust-toolchain.toml")}"

if [[ -z "${toolchain}" ]]; then
    echo "failed to determine toolchain from ${repo_root}/rust-toolchain.toml" >&2
    exit 1
fi

host_triple="$(rustc -vV | sed -n 's/^host: //p')"
toolchain_dir="${HOME}/.rustup/toolchains/${toolchain}-${host_triple}"

if [[ -d "${toolchain_dir}/bin" ]]; then
    toolchain_bin_dir="${toolchain_dir}/bin"
else
    toolchain_bin_dir="$(dirname "$(rustup which cargo --toolchain "${toolchain}")")"
fi

export PATH="${toolchain_bin_dir}:$PATH"
export RUSTC="${toolchain_bin_dir}/rustc"
export RUSTDOC="${toolchain_bin_dir}/rustdoc"

exec "${toolchain_bin_dir}/cargo" "$@"
