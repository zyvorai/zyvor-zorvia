import type {SidebarsConfig} from '@docusaurus/plugin-content-docs';

// Curated by task. Internal and research documents are excluded in
// docusaurus.config.ts (docs.exclude) rather than moved, so GitHub links keep working.
const sidebars: SidebarsConfig = {
  docsSidebar: [
    {
      type: 'category',
      label: 'Get started',
      collapsed: false,
      items: [
        'guides/install',
        'guides/first-sign-in',
        'guides/create-first-vm',
        'getting-started',
      ],
    },
    {
      type: 'category',
      label: 'Administer',
      items: ['guides/admin-basics', 'UPGRADE', 'TLS_ROTATION', 'OIDC', 'SAML', 'TENANCY', 'HA', 'POSTGRES', 'adopt-existing-kubevirt-cluster'],
    },
    {
      type: 'category',
      label: 'Operate',
      items: ['SNAPSHOTS', 'DISK_MANAGEMENT', 'NETWORK_MANAGEMENT', 'VM_IMPORT', 'OFFCLUSTER_BACKUP', 'MAINTENANCE'],
    },
    {
      type: 'category',
      label: 'Integrate',
      items: ['TERRAFORM', 'MCP', 'AI', 'ASSISTANT'],
    },
    {
      type: 'category',
      label: 'Reference',
      items: ['FEATURE_MATURITY', 'SUPPORT_MATRIX', 'SUPPORT_SCOPE', 'LAB'],
    },
    'guides/troubleshooting',
  ],
};

export default sidebars;
