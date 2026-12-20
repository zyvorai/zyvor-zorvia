resource "google_container_cluster" "this" {
  name     = var.name
  location = var.zone

  min_master_version = var.kubernetes_version

  # The node pool below replaces the default one so its machine settings can be controlled.
  remove_default_node_pool = true
  initial_node_count       = 1

  # `zorvia cloud delete` must be able to remove the cluster.
  deletion_protection = false
}

resource "google_container_node_pool" "virt" {
  name       = "virt"
  location   = var.zone
  cluster    = google_container_cluster.this.name
  node_count = var.node_count

  node_config {
    machine_type = var.node_machine_type
    # Nested virtualization is supported on Ubuntu nodes.
    image_type   = "UBUNTU_CONTAINERD"
    disk_size_gb = 100
    oauth_scopes = ["https://www.googleapis.com/auth/cloud-platform"]

    advanced_machine_features {
      threads_per_core             = 2
      enable_nested_virtualization = true
    }
  }
}
