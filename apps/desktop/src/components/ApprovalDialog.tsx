import { Modal } from './Modal'
import { Button } from './Button'
import { Badge } from './Badge'
import { Notice } from './Notice'

export interface ApprovalDetails {
  requestId: string
  agentName: string
  capability: string
  resource: string
  reason: string
}

/**
 * Explicit, one-operation approval dialog.
 *
 * Nothing is pre-selected, there is no timeout that approves, and the text
 * states exactly what becomes possible and for how long. The backend grants a
 * single use with a ten-minute expiry, scoped to this path only.
 */
export function ApprovalDialog({
  open,
  details,
  busy,
  error,
  onApprove,
  onDeny,
}: {
  open: boolean
  details: ApprovalDetails | null
  busy: boolean
  error: string | null
  onApprove: () => void
  onDeny: () => void
}) {
  if (!details) return null
  return (
    <Modal
      open={open}
      title="Approve a file access request?"
      onClose={onDeny}
      footer={
        <>
          <Button variant="ghost" onClick={onDeny} disabled={busy}>
            Deny
          </Button>
          <Button variant="solid" onClick={onApprove} loading={busy}>
            Approve one read
          </Button>
        </>
      }
    >
      <div className="stack">
        <div className="grid grid-2">
          <div>
            <div className="caption muted">Agent</div>
            <div className="small">{details.agentName}</div>
          </div>
          <div>
            <div className="caption muted">Capability</div>
            <Badge tone="brand">{details.capability}</Badge>
          </div>
        </div>
        <div>
          <div className="caption muted">Target</div>
          <div className="mono-wrap small">{details.resource}</div>
        </div>
        <div className="grid grid-2">
          <div>
            <div className="caption muted">Scope</div>
            <div className="small">This exact path only</div>
          </div>
          <div>
            <div className="caption muted">Validity</div>
            <div className="small">One read · 10 minutes</div>
          </div>
        </div>
        <div>
          <div className="caption muted">Why the agent asked</div>
          <div className="small">{details.reason || 'No reason supplied.'}</div>
        </div>
        <Notice tone="warning" title="What approval does">
          It lets this agent read this file <strong>once</strong>. The file is not modified, and the approval expires in
          ten minutes. Access outside your approved folders is never grantable from this dialog.
        </Notice>
        <div className="caption muted">Reversible: yes — denying or ignoring this request changes nothing.</div>
        {error ? <Notice tone="danger">{error}</Notice> : null}
      </div>
    </Modal>
  )
}
