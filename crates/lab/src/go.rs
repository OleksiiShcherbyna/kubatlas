//! The Go toolchain beside the cluster, for the tasks about the language.
//!
//! It comes from go.dev the first time a task asks for it, and is checked against the checksum
//! that is written down here. After that everything works without the internet: the tasks need
//! nothing but the standard library.

/// Puts Go in its place if this version is not there yet.
pub(crate) const READY: &str = r#"set -e
exec 9>/run/kubatlas-go.lock; flock 9
version=1.27.5
case $(uname -m) in
  aarch64) arch=arm64 sum=6646f0fca41f88090aef3ebbfc2b93a80b33c329f16f8a140302809eea0ebbdb;;
  x86_64) arch=amd64 sum=174b28eaedab04ef98bf14ee72d24122d14f66fcde618c76028b61d9f88fff91;;
  *) echo "no Go for $(uname -m)" >&2; exit 1;;
esac
if ! grep -qx "go$version" /usr/local/go/VERSION 2>/dev/null; then
  got=/run/kubatlas-go.tar.gz
  curl -fsSL --retry 3 --max-time 400 -o $got "https://go.dev/dl/go$version.linux-$arch.tar.gz"
  echo "$sum  $got" | sha256sum -c --quiet
  rm -rf /usr/local/go; tar -C /usr/local --exclude='go/test' --exclude='go/api' -xzf $got; rm -f $got
  # A check has no home, and Go wants one for its cache. No other version is to be fetched.
  printf '%s\n' '#!/bin/sh' 'export HOME="${HOME:-/root}" GOTOOLCHAIN=local GOTELEMETRY=off' \
    'exec /usr/local/go/bin/go "$@"' > /usr/local/bin/go
  chmod +x /usr/local/bin/go
  ln -sf /usr/local/go/bin/gofmt /usr/local/bin/gofmt
  # Built once now, so that nobody waits for it in the middle of a task.
  cd /; HOME=/root go build net/http encoding/json testing/synctest net/http/httptest
  HOME=/root go vet fmt >/dev/null 2>&1 || true
  for user in $(getent group sudo | cut -d: -f4 | tr , ' '); do
    home=$(getent passwd "$user" | cut -d: -f6); [ -d "$home" ] || continue
    install -d -o "$user" "$home/.cache"; rm -rf "$home/.cache/go-build"
    cp -r /root/.cache/go-build "$home/.cache/"; chown -R "$user" "$home/.cache/go-build"
  done
fi
go version >/dev/null
"#;
