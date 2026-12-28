set -euo pipefail
version='@K3S@'
if ! k3s --version 2>/dev/null | grep -qF "$version"; then
  case "$(uname -m)" in
    aarch64) file=k3s-arm64 sums=sha256sum-arm64.txt ;;
    x86_64) file=k3s sums=sha256sum-amd64.txt ;;
    *) echo "k3s has no build for $(uname -m)" >&2; exit 1 ;;
  esac
  from="https://github.com/k3s-io/k3s/releases/download/${version/+/%2B}"
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  curl -fsSL --retry 5 --retry-all-errors -o "$work/$file" "$from/$file"
  curl -fsSL --retry 5 --retry-all-errors -o "$work/sums" "$from/$sums"
  (cd "$work" && grep -E "[ *]$file\$" sums | sha256sum -c --quiet -)
  install -m 755 "$work/$file" /usr/local/bin/k3s
  ln -sf k3s /usr/local/bin/kubectl
  ln -sf k3s /usr/local/bin/crictl
  cat > /etc/systemd/system/k3s.service <<'UNIT'
[Unit]
Description=Kubernetes for practice
After=network-online.target
Wants=network-online.target
[Service]
Type=notify
ExecStartPre=-/sbin/modprobe br_netfilter
ExecStart=/usr/local/bin/k3s server --disable=traefik --disable=servicelb --write-kubeconfig-mode=644 --node-name=controlplane
KillMode=process
Delegate=yes
LimitNOFILE=1048576
TasksMax=infinity
TimeoutStartSec=0
Restart=always
RestartSec=5s
[Install]
WantedBy=multi-user.target
UNIT
  systemctl daemon-reload
fi
systemctl enable --now k3s >/dev/null 2>&1
mkdir -p /opt/course
chmod 777 /opt/course
cat > /etc/profile.d/kubatlas.sh <<'PROFILE'
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
alias k=kubectl
if [ -n "${BASH_VERSION:-}" ] && [ -t 0 ]; then
  . <(kubectl completion bash)
  complete -o default -F __start_kubectl k
fi
PROFILE
grep -q kubatlas.sh /etc/bash.bashrc || echo '. /etc/profile.d/kubatlas.sh' >> /etc/bash.bashrc
