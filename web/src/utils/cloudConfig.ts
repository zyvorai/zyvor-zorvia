/** The cloud-config the server builds from the create form (see build_cloud_init_yaml), for editing. */
export function buildCloudConfig(form: { hostname: string; username: string; password: string; sshKeys: string[] }): string {
  const { hostname, username, password, sshKeys } = form
  const lines = [
    '#cloud-config',
    `hostname: ${hostname}`,
    'manage_etc_hosts: true',
    'users:',
    `  - name: ${username}`,
    '    sudo: ALL=(ALL) NOPASSWD:ALL',
    '    shell: /bin/bash',
    '    groups: sudo',
  ]
  if (sshKeys.length) lines.push('    ssh_authorized_keys:', ...sshKeys.map((k) => `      - ${k}`))
  if (password) lines.push('chpasswd:', '  list: |', `    ${username}:${password}`, '  expire: false', 'ssh_pwauth: true')
  lines.push('package_update: false')
  return lines.join('\n')
}

/** True when a cloud-config sets up no way to sign in: no SSH key and no password. */
export function cloudConfigHasNoLogin(userData: string): boolean {
  return !/(^|\s)(ssh_authorized_keys|ssh-authorized-keys|ssh_import_id|password|passwd|plain_text_passwd|hashed_passwd|chpasswd):/m.test(userData)
}
