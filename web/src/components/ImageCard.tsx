import { AlertTriangle, CheckCircle2, Clock, ImageOff, Loader2, RotateCw } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { errorMessage } from '../api/errors'
import { thumbnailUrl, type ImageItem } from '../api/images'
import { useI18n } from '../i18n'

const ICON = { queued: Clock, processing: Loader2, ready: CheckCircle2, failed: AlertTriangle } as const

/** Một ảnh trong lưới: thumbnail (chỉ khi `ready`), tên, máy ảnh và kích thước, trạng thái bằng chữ và biểu tượng, chọn, thử lại khi lỗi. */
export function ImageCard({ image, selected, onToggle, onRetry }: { image: ImageItem; selected: boolean; onToggle: () => void; onRetry: () => Promise<void> }) {
  const { t, tk, bytes } = useI18n()
  const [retrying, setRetrying] = useState(false)
  const Icon = ICON[image.status]
  const camera = [image.make, image.model].filter(Boolean).join(' ')
  const dims = image.width && image.height ? `${image.width}×${image.height}` : null
  const meta = [camera, dims, bytes(image.size_bytes)].filter(Boolean).join(' · ')
  const failure = image.status === 'failed' ? errorMessage(tk, image.error?.code ?? 'GENERIC', undefined, camera || undefined) : null

  return (
    <li className={`card${selected ? ' is-selected' : ''}`} data-status={image.status}>
      <div className="card-media">
        {image.status === 'ready' ? (
          <img src={thumbnailUrl(image.id)} alt="" loading="lazy" decoding="async" width={320} height={214} />
        ) : (
          <div className="card-placeholder">
            <ImageOff aria-hidden="true" size={28} />
            <span>{t('card.noPreview')}</span>
          </div>
        )}
        <label className="card-select">
          <input type="checkbox" checked={selected} onChange={onToggle} aria-label={t('card.select', { name: image.filename })} />
        </label>
      </div>
      <div className="card-body">
        <div className="card-name" title={image.filename}>
          {image.filename}
        </div>
        <div className="card-meta">{meta}</div>
        <div className={`badge badge-${image.status}`}>
          <Icon aria-hidden="true" size={14} className={image.status === 'processing' ? 'spin' : undefined} />
          {t(`status.${image.status}`)}
        </div>
        {image.theme ? <div className="card-theme">{t('card.theme', { theme: image.theme.id })}</div> : null}
        {image.status === 'ready' ? (
          <Link className="button card-open" to={image.revision >= 1 ? `/images/${encodeURIComponent(image.id)}/result` : `/images/${encodeURIComponent(image.id)}/theme`} aria-label={t('card.open', { name: image.filename })}>
            {t('card.openLabel')}
          </Link>
        ) : null}
        {failure ? (
          <div className="card-error">
            <p>{failure}</p>
            <button
              type="button"
              className="button"
              disabled={retrying}
              onClick={async () => {
                setRetrying(true)
                try {
                  await onRetry()
                } finally {
                  setRetrying(false)
                }
              }}
            >
              <RotateCw aria-hidden="true" size={16} />
              {t('card.retry')}
            </button>
          </div>
        ) : null}
      </div>
    </li>
  )
}
