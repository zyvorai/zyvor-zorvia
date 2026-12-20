variable "name" {
  type        = string
  description = "Cluster name; the resource group is named <name>-rg."
}

variable "subscription_id" {
  type        = string
  description = "Azure subscription to create the cluster in."
}

variable "region" {
  type        = string
  default     = "eastus"
  description = "Azure region."
}

variable "kubernetes_version" {
  type        = string
  default     = null
  description = "AKS Kubernetes version. Null uses the AKS default."
}

variable "node_vm_size" {
  type        = string
  default     = "Standard_D8s_v5"
  description = "Worker VM size. It must support nested virtualization (Dv5/Dsv5 and newer do)."
}

variable "node_count" {
  type        = number
  default     = 1
  description = "Number of worker nodes."
}
