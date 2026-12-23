import { useState } from 'react'
import { copyText } from '../utils/copyText'
import { generateSshKeyPair, type SshKeyPair } from '../utils/sshKeygen'

export interface GeneratedSshKey extends SshKeyPair {
  fileName: string
  /** True once the private key has been copied or downloaded. */
  saved: boolean
}

interface Props {
  vmName: string
  username: string
  generated: GeneratedSshKey | null
  onChange: (next: GeneratedSshKey, previous: GeneratedSshKey | null) => void
}

const button = 'px-3 py-1.5 rounded-lg border border-[var(--zf-hairline)] text-xs'

export default function SshKeyGenerator({ vmName, username, generated, onChange }: Props) {
  const [error, setError] = useState('')
  const [status, setStatus] = useState('')

  const generate = async () => {
    setError('')
    setStatus('')
    const base = (vmName.trim() || 'zorvia-vm').replace(/[^A-Za-z0-9._-]+/g, '-')
    try {
      const pair = await generateSshKeyPair(base)
      onChange({ ...pair, fileName: `${base}-ed25519`, saved: false }, generated)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }

  const markSaved = (how: string) => {
    if (!generated) return
    setStatus(how)
    onChange({ ...generated, saved: true }, generated)
  }

  const copy = async () => {
    if (!generated) return
    if (await copyText(generated.privateKey)) markSaved('Copied.')
    else setError('Could not copy. Use Download instead.')
  }

  const download = () => {
    if (!generated) return
    const url = URL.createObjectURL(new Blob([generated.privateKey], { type: 'application/octet-stream' }))
    const link = document.createElement('a')
    link.href = url
    link.download = generated.fileName
    link.click()
    URL.revokeObjectURL(url)
    markSaved('Downloaded.')
  }

  return (
    <div className="mt-2 space-y-2">
      <button type="button" className={button} onClick={() => void generate()}>
        {generated ? 'Generate a different key' : 'Generate a key for me'}
      </button>
      {error ? <p role="alert" className="text-xs text-[var(--zf-danger,#ff453a)]">{error}</p> : null}
      {generated ? (
        <div className="rounded-lg border border-[var(--zf-hairline)] p-3 space-y-2">
          <p className="text-xs font-semibold">Private key — shown only now</p>
          <p className="text-xs text-[var(--zf-muted)]">
            Zorvia does not keep it. Copy or download it before you create the VM.
          </p>
          <textarea
            readOnly
            aria-label="Generated private key"
            value={generated.privateKey}
            rows={4}
            onFocus={(e) => e.currentTarget.select()}
            className="w-full px-3 py-2 border border-[var(--zf-hairline)] rounded-lg text-xs font-mono"
          />
          <div className="flex items-center gap-2">
            <button type="button" className={button} onClick={() => void copy()}>Copy private key</button>
            <button type="button" className={button} onClick={download}>Download</button>
            <span role="status" className="text-xs text-[var(--zf-muted)]">{status}</span>
          </div>
          <p className="text-xs text-[var(--zf-muted)]">
            Then: <code className="font-mono">chmod 600 {generated.fileName} && ssh -i {generated.fileName} {username || 'zorvia'}@&lt;host&gt; -p &lt;port&gt;</code>
          </p>
        </div>
      ) : null}
    </div>
  )
}
