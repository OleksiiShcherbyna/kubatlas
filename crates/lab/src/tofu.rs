//! OpenTofu beside the cluster, for the tasks about infrastructure in files.
//!
//! It comes the first time a task asks for it, together with the two providers that the tasks use,
//! and is checked against the checksums that are written down here. After that `tofu init` works
//! without the internet.

/// Puts OpenTofu in its place if this version is not there yet.
pub(crate) const READY: &str = r#"set -e
exec 9>/run/kubatlas-tofu.lock; flock 9
version=1.13.14 local=2.9.1 kubernetes=3.6.0
case $(uname -m) in
  aarch64) arch=arm64
    sum=e266cf6a58b8e03c4ea49c1a8e56b764864f95ce2235cfbd56bf67478bf112fa
    local_sum=1127941790dbded1031144cd3617ecb44cdac28dbb4fd32b231f9b9f5f3c957c
    kubernetes_sum=8f99dde953cd2f08af356bb0864cf4f21eae5b25a0d9e9f606e12432a3ec246d;;
  x86_64) arch=amd64
    sum=6edc1135bf241ebed97821e0e818fdc0ce4e374e1650af6591002811b3a8b09c
    local_sum=5f25e3e5e58d516e3c81ef1ba712bdab3a40e45028bbb62c7ec98659a6dab65f
    kubernetes_sum=b4166b0d00a41cd86e84ef6ef9c9979b401f7d0cdf328f846d28b285dd1d0b45;;
  *) echo "no OpenTofu for $(uname -m)" >&2; exit 1;;
esac
at=/opt/kubatlas/tofu
if [ "$(cat $at/version 2>/dev/null)" != "$version $local $kubernetes" ]; then
  # fetch FILE CHECKSUM ADDRESS
  fetch() {
    mkdir -p "$(dirname "$1")"
    curl -fsSL --retry 3 --max-time 400 -o "$1" "$3"
    echo "$2  $1" | sha256sum -c --quiet
  }
  rm -rf $at; mkdir -p $at
  from=https://github.com/opentofu
  fetch $at/tofu.tgz $sum $from/opentofu/releases/download/v$version/tofu_${version}_linux_$arch.tar.gz
  tar -xzf $at/tofu.tgz -C $at tofu; rm $at/tofu.tgz
  for p in local kubernetes; do
    v=${!p} s=${p}_sum f=terraform-provider-${p}_${!p}_linux_$arch.zip
    fetch $at/providers/registry.opentofu.org/hashicorp/$p/$f ${!s} $from/terraform-provider-$p/releases/download/v$v/$f
  done
  # What is there is taken from the disk, all else from the internet as usual.
  cat > $at/rc <<END
provider_installation {
  filesystem_mirror {
    path    = "$at/providers"
    include = ["registry.opentofu.org/hashicorp/local", "registry.opentofu.org/hashicorp/kubernetes"]
  }
  direct {
    exclude = ["registry.opentofu.org/hashicorp/local", "registry.opentofu.org/hashicorp/kubernetes"]
  }
}
END
  # A check has no home of its own.
  printf '%s\n' '#!/bin/sh' "export HOME=\"\${HOME:-/root}\" TF_CLI_CONFIG_FILE=\"\${TF_CLI_CONFIG_FILE:-$at/rc}\" CHECKPOINT_DISABLE=1" \
    "exec $at/tofu \"\$@\"" > /usr/local/bin/tofu
  chmod 755 /usr/local/bin/tofu $at/tofu; chmod -R a+rX $at
  echo "$version $local $kubernetes" > $at/version
fi
tofu version >/dev/null
"#;
