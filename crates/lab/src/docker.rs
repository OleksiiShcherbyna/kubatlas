//! Docker beside the cluster, for the tasks about images and containers.
//!
//! It comes from the archive of Ubuntu the first time a task asks for it: most people who train
//! for an exam never need it, and so the lab stays small for them.

/// Installs Docker if it is not there. One that is there may be in use and is left alone.
pub(crate) const GET: &str = r#"set -e
exec 9>/run/kubatlas-docker.lock; flock 9
if ! command -v docker >/dev/null; then
  export DEBIAN_FRONTEND=noninteractive NEEDRESTART_SUSPEND=1
  install -d /etc/docker
  # Docker would otherwise close the ways the pods take.
  echo '{"ip-forward-no-drop": true, "log-opts": {"max-size": "5m"}}' > /etc/docker/daemon.json
  apt-get -q -o DPkg::Lock::Timeout=120 update >/dev/null
  apt-get -q -y -o DPkg::Lock::Timeout=120 install --no-install-recommends \
    docker.io docker-buildx docker-compose-v2 >/dev/null
  got=1
fi
"#;

/// After [`GET`] when no task is waiting: a Docker that has just come sleeps until one asks.
pub(crate) const REST: &str = "[ -z \"${got:-}\" ] || systemctl stop docker.socket docker\n";

/// Starts the Docker that is there and leaves only the image of the tasks in it. The cluster has
/// its own containerd and does not notice.
pub(crate) const READY: &str = r#"systemctl start docker
for user in $(getent group sudo | cut -d: -f4 | tr , ' '); do usermod -aG docker "$user"; done
for i in $(seq 30); do docker info >/dev/null 2>&1 && break; sleep 1; done
{ docker ps -aq | xargs -r docker rm -f; docker volume ls -q | xargs -r docker volume rm -f
  docker network prune -f; docker images -q | sort -u | xargs -r docker rmi -f; } >/dev/null 2>&1 || true
k3s ctr images export --platform "linux/$(dpkg --print-architecture)" /run/kubatlas-busybox.tar docker.io/library/busybox:1.37
docker load -q -i /run/kubatlas-busybox.tar >/dev/null
rm -f /run/kubatlas-busybox.tar
docker image inspect busybox:1.37 >/dev/null
"#;

/// With the next reset: nobody pays for a Docker that is not in use.
pub(crate) const GONE: &str = "docker ps -aq | xargs -r docker rm -f\n\
    systemctl stop docker.socket docker\n";
