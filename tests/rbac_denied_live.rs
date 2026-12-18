// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Live check that a real "Forbidden" from the Kubernetes API is explained, not flattened to
//! "Internal server error". Needs a cluster, so it is ignored by default. Run it by hand with a
//! kubeconfig for a service account that may NOT create Services in the probe namespace:
//!
//! ```text
//! ZORVIA_RBAC_PROBE_NS=zorvia-rbac-probe KUBECONFIG=/path/to/restricted.kubeconfig \
//!   cargo test --test rbac_denied_live -- --ignored --nocapture
//! ```

use zorvia::kube::expose::classify_port_forward_error;
use zorvia::kube::KubeClient;

#[tokio::test]
#[ignore = "needs a cluster and a restricted kubeconfig; see the module docs"]
async fn denied_service_create_is_classified_as_rbac_forbidden() {
    let ns = std::env::var("ZORVIA_RBAC_PROBE_NS").expect("set ZORVIA_RBAC_PROBE_NS");
    let client = KubeClient::new().await.expect("kubeconfig");

    let err = client
        .add_port_forward(&ns, "rbac-probe", 22, "tcp", None)
        .await
        .expect_err("the restricted service account must not be allowed to create a Service");
    println!("raw error chain: {err:#}");

    let failure = classify_port_forward_error(&err, &ns, 22);
    println!("classified: {failure:?}");
    assert_eq!(failure.code, "RBAC_FORBIDDEN");
    assert!(failure.message.contains("services"));
    assert!(failure.message.contains(&ns));
    assert!(
        !failure.message.contains("system:serviceaccount"),
        "the service-account name must not reach the user"
    );
}
