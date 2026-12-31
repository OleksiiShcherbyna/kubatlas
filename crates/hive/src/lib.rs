//! A small Kubernetes that lives in memory: nodes, pods, Deployments, Services and settings. It
//! answers as `kubectl` does, and it goes on by itself: a pod that is taken away is replaced, an
//! update goes from pod to pod. Each `tick` is one small step of that.

mod hand;
mod kubectl;
mod life;
mod model;
mod show;
mod yaml;

pub use model::{Cluster, Config, Deploy, Fault, Node, Note, Phase, Pod, Said, Service, Spot};
