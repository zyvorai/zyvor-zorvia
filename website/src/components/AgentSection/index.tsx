// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type {ReactNode} from 'react';
import Link from '@docusaurus/Link';
import Heading from '@theme/Heading';
import Reveal from '../Reveal';
import styles from './styles.module.css';

const points: {title: string; body: string}[] = [
  {
    title: "The caller's own token",
    body: 'Every tool call is replayed through the normal REST API with the credential the agent presents. Roles, namespaces, rate limits, audit and webhooks are unchanged; MCP adds no permissions.',
  },
  {
    title: 'Off until you turn it on',
    body: 'The endpoint returns 404 until ZORVIA_MCP_ENABLED=1. Withhold individual tools, such as delete_vm, with ZORVIA_MCP_DISABLE_TOOLS.',
  },
  {
    title: 'Scoped like any other user',
    body: 'Give an agent a viewer token confined to one namespace and it can look but not touch. Destructive tools also need an explicit confirm flag.',
  },
];

export default function AgentSection(): ReactNode {
  return (
    <section className={styles.agent} id="agents">
      <div className="container">
        <Reveal>
          <p className={styles.eyebrow}>Built for agents</p>
          <Heading as="h2" className={styles.heading}>
            Let an assistant run your VMs.
            <br />
            <span className="zv-grad-text">On a short leash.</span>
          </Heading>
        </Reveal>
        <div className={styles.grid}>
          <Reveal className={styles.cards}>
            {points.map((p) => (
              <div key={p.title} className={styles.card}>
                <Heading as="h3">{p.title}</Heading>
                <p>{p.body}</p>
              </div>
            ))}
          </Reveal>
          <Reveal delay={120} className={styles.term}>
            <div className={styles.termBar} aria-hidden="true">
              <i /><i /><i />
              <span>connect an MCP client</span>
            </div>
            <pre className={styles.code} tabIndex={0}>
              <code>
                <span className={styles.dim}># Claude Code, over HTTP</span>
                {'\n'}claude mcp add --transport http zorvia \{'\n'}
                {'  '}https://HOST:30152/api/mcp \{'\n'}
                {'  '}--header "x-api-key: $ZORVIA_TOKEN"
                {'\n\n'}
                <span className={styles.dim}># or a local stdio bridge</span>
                {'\n'}zorvia mcp --ca-cert ca.pem
              </code>
            </pre>
            <p className={styles.tools}>
              19 tools: list and inspect VMs, power them, create, snapshot, revert and delete,
              preview changes, and read events, metrics and the audit log.
            </p>
          </Reveal>
        </div>
        <p className={styles.more}>
          <Link to="/docs/MCP">Read the MCP guide →</Link>
        </p>
      </div>
    </section>
  );
}
