variable "name" {
  type        = string
  description = "Cluster name."
}

variable "project" {
  type        = string
  description = "Google Cloud project ID to create the cluster in."
}

variable "region" {
  type        = string
  default     = "us-central1"
  description = "Google Cloud region."
}

variable "zone" {
  type        = string
  default     = "us-central1-a"
  description = "Zone for the single-zone cluster. Must be inside the region."
}

variable "kubernetes_version" {
  type        = string
  default     = null
  description = "GKE Kubernetes version. Null uses the GKE default."
}

variable "node_machine_type" {
  type        = string
  default     = "n2-standard-8"
  description = "Worker machine type. Nested virtualization needs an Intel machine type that supports it (n2 does)."
}

variable "node_count" {
  type        = number
  default     = 1
  description = "Number of worker nodes."
}
