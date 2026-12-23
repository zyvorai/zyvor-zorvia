import { useState } from 'react'
import { copyText } from '../utils/copyText'

const button = 'px-3 py-1.5 rounded-lg border border-[var(--zf-hairline)] text-xs'

export function SuggestButton({ label, onClick }: { label: string; onClick: () => void }) {
  return <button type="button" className={`mt-2 ${button}`} onClick={onClick}>{label}</button>
}

/** Fills a hidden field with a random value and shows it, so it can be copied. */
export function GenerateSecret({ label, value, make, onChange }: {
  label: string
  value: string
  make: () => string
  onChange: (next: string) => void
}) {
  const [generated, setGenerated] = useState('')
  const [status, setStatus] = useState('')
  return (
    <div className="mt-2 space-y-1">
      <button type="button" className={button} onClick={() => { const next = make(); setGenerated(next); setStatus(''); onChange(next) }}>
        {label}
      </button>
      {generated && generated === value ? (
        <div className="flex flex-wrap items-center gap-2">
          <code className="text-xs font-mono break-all select-all">{generated}</code>
          <button type="button" className={button} onClick={async () => setStatus((await copyText(generated)) ? 'Copied.' : 'Could not copy.')}>Copy</button>
          <span role="status" className="text-xs text-[var(--zf-muted)]">{status}</span>
        </div>
      ) : null}
    </div>
  )
}
