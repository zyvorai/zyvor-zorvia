---
title: zorvia mcp
sidebar_position: 30
---

# `zorvia mcp`

MCP server for AI assistants: a stdio bridge to a Zorvia API (see docs/MCP.md)

## `zorvia mcp`

```text
MCP server for AI assistants: a stdio bridge to a Zorvia API (see docs/MCP.md)

Usage: zorvia mcp [OPTIONS] --url <URL> --token <TOKEN>

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token or key sent as `x-api-key` (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```
