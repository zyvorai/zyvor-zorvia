# Terraform examples

Run `zorvia dev terraform-scaffold --output ./terraform/zorvia-vm` to emit
`main.tf`, `variables.tf`, and `outputs.tf`.

See [docs/TERRAFORM.md](../docs/TERRAFORM.md).

`terraform/cloud/{aws,azure,gcp}` hold the cluster modules that `zorvia cloud create` runs (they are embedded in the binary); see [docs/guides/cloud-install.md](../docs/guides/cloud-install.md).
