//! The small cluster behaves as a large one does.
#![allow(clippy::expect_used)]

use kubatlas_hive::{Cluster, Fault, Phase};

fn cluster(more: &[&str]) -> Cluster {
    let nodes = ["@node node-1 2000", "@node node-2 2000"];
    Cluster::begin(nodes.into_iter().chain(more.iter().copied())).expect("a cluster")
}

const SHOP: &str = "kubectl create deployment shop --image=shop:1.0 --replicas=3";
const VISITOR: &str = "kubectl run visitor --image=curlimages/curl -- sleep infinity";

#[test]
fn a_pod_that_is_taken_away_is_replaced() {
    let mut it = cluster(&[SHOP]);
    assert_eq!(it.ready("shop"), 3);
    let before = it.clone();
    let name = it.pods[0].name.clone();
    assert!(it.run(&format!("kubectl delete pod {name}")).ok);
    assert!(it.moves());
    it.settle();
    assert!(it.pod(&name).is_none());
    assert!(it.like(&before) && !it.same(&before));
}

#[test]
fn an_update_never_leaves_the_visitors_alone() {
    let mut it = cluster(&[SHOP]);
    assert!(it.run("kubectl set image deployment shop shop=shop:2.0").ok);
    while it.tick() {
        assert!(it.ready("shop") >= 3, "{:?}", it.pods);
        assert!(it.pods.len() <= 5);
    }
    assert!(it.pods.iter().all(|p| p.template.image == "shop:2.0"));
    // A version that does not exist stops at its first pod.
    it.run("kubectl set image deployment shop shop=shop:9.9");
    assert!(!it.run("kubectl rollout status deployment shop").ok);
    it.settle();
    assert_eq!(it.ready("shop"), 3);
    assert_eq!(it.pods.len(), 4);
    assert!(
        it.pods
            .iter()
            .any(|p| p.phase == Phase::Backing(Fault::Image))
    );
    it.run("kubectl rollout undo deployment shop");
    it.settle();
    assert_eq!((it.ready("shop"), it.pods.len()), (3, 3));
}

#[test]
fn a_service_finds_its_pods_by_labels_and_port() {
    let mut it = cluster(&[SHOP, VISITOR]);
    let call = "kubectl exec visitor -- curl -s http://shop";
    assert!(it.run(call).lines[0].contains("(6)"));
    it.run("kubectl expose deployment shop --port=80");
    assert!(it.run(call).lines[0].contains("(7)"));
    it.run(r#"kubectl patch service shop -p '{"spec":{"ports":[{"port":80,"targetPort":8080}]}}'"#);
    assert_eq!(it.run(call).lines, ["shop 1.0: open for business"]);
    it.run("kubectl set selector service shop app=store");
    assert!(!it.run(call).ok);
}

#[test]
fn a_closed_node_takes_no_pods() {
    let mut it = cluster(&[SHOP]);
    assert!(it.run("kubectl drain node-1 --ignore-daemonsets").ok);
    it.settle();
    assert!(it.pods.iter().all(|p| p.node.as_deref() == Some("node-2")));
    it.run("kubectl cordon node-2");
    it.run("kubectl scale deploy/shop --replicas=4");
    it.settle();
    assert!(it.pods.iter().any(|p| p.phase == Phase::Waiting));
    it.run("kubectl uncordon node-1");
    it.settle();
    assert_eq!(it.ready("shop"), 4);
}

#[test]
fn what_is_missing_is_waited_for() {
    let text = "@file shop.yaml apiVersion: apps/v1\\nkind: Deployment\\nmetadata:\\n  name: shop\\nspec:\\n  replicas: 1\\n  selector:\\n    matchLabels:\\n      app: shop\\n  template:\\n    metadata:\\n      labels:\\n        app: shop\\n    spec:\\n      containers:\\n      - name: shop\\n        image: shop:2.1\\n        envFrom:\\n        - configMapRef:\\n            name: shop-settings\\n        readinessProbe:\\n          httpGet:\\n            path: /health\\n            port: 8080";
    let mut it = cluster(&[text, "kubectl apply -f shop.yaml"]);
    assert!(matches!(it.pods[0].phase, Phase::Backing(Fault::Config(_))));
    it.run("kubectl create configmap shop-settings --from-literal=MENU=soup");
    it.settle();
    assert_eq!(it.pods[0].phase, Phase::Running);
    assert!(!it.pods[0].ready);
    let told = it.run("kubectl describe pod -l app=shop").lines.join("\n");
    assert!(told.contains("statuscode: 404"), "{told}");
    it.run("sed -i 's|/health|/|' shop.yaml");
    it.run("kubectl apply -f shop.yaml");
    it.settle();
    assert_eq!(it.ready("shop"), 1);
}

#[test]
fn memory_and_processors_have_their_limits() {
    let mut it = cluster(&[SHOP]);
    it.run("kubectl set resources deployment shop --limits=memory=32Mi");
    it.settle();
    assert!(
        it.pods
            .iter()
            .any(|p| p.phase == Phase::Backing(Fault::Memory))
    );
    it.run("kubectl set resources deployment shop --limits=memory=96Mi --requests=cpu=3");
    it.settle();
    let waits = it
        .pods
        .iter()
        .find(|p| p.phase == Phase::Waiting)
        .expect("one waits");
    let line = format!("kubectl describe pod {}", waits.name);
    let told = it.run(&line).lines.join("\n");
    assert!(
        told.contains("0/2 nodes are available: 2 Insufficient cpu"),
        "{told}"
    );
}
