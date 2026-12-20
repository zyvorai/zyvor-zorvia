variable "name" {
  type        = string
  description = "Cluster name; also prefixes the network and node group."
}

variable "region" {
  type        = string
  default     = "us-east-1"
  description = "AWS region."
}

variable "kubernetes_version" {
  type        = string
  default     = null
  description = "EKS Kubernetes version (for example 1.33). Null uses the EKS default."
}

variable "node_instance_type" {
  type        = string
  default     = "c5.metal"
  description = "Worker instance type. VMs need hardware virtualization, which EC2 provides on bare-metal (.metal) types."
}

variable "node_count" {
  type        = number
  default     = 1
  description = "Number of worker nodes."
}

variable "vpc_cidr" {
  type    = string
  default = "10.60.0.0/16"
}
