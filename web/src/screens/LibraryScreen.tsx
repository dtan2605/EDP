import { AlertCircle, Download, Trash2, WifiOff } from 'lucide-react'
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react'
import { Link } from 'react-router'
import { apiErrorMessage } from '../api/errors'
import { uploadFile } from '../api/images'
import { AppShell } from '../components/AppShell'
import { ConfirmDialog } from '../components/ConfirmDialog'
import { EmptyState } from '../components/EmptyState'
import { ImageCard } from '../components/ImageCard'
import { UploadList } from '../components/UploadList'
import { UploadZone } from '../components/UploadZone'
import { useI18n } from '../i18n'
import { useAuth } from '../state/AuthContext'
import { useToast } from '../state/Toast'
import { UploadQueue } from '../state/uploadQueue'
import { usePageTitle } from '../state/usePageTitle'
import { useLibrary } from '../state/useLibrary'

/** Thư viện (bước ① của quy trình): tải lên, lưới ảnh, chọn và xóa có xác nhận, thử lại ảnh lỗi (UC-002, UC-010). */
export function LibraryScreen() {
  const { t, tn, tk } = useI18n()
  const { state } = useAuth()
  const notify = useToast()
  const lib = useLibrary()
  usePageTitle(t('library.page'))

  // Hàng đợi tải lên tạo một lần; ảnh nhận được đi vào thư viện qua tham chiếu mới nhất của `addImage`.
  const addImage = useRef(lib.addImage)
  addImage.current = lib.addImage
  const queue = useMemo(() => new UploadQueue(uploadFile, (img) => addImage.current(img)), [])
  const uploads = useSyncExternalStore(queue.subscribe, queue.getSnapshot)

  const [confirming, setConfirming] = useState(false)
  const [deleting, setDeleting] = useState(false)
  const wasOffline = useRef(false)
  useEffect(() => {
    if (wasOffline.current && !lib.offline) notify(t('net.back'), 'success')
    wasOffline.current = lib.offline
  }, [lib.offline, notify, t])

  const email = state.status === 'authed' ? state.user.email : ''
  const ids = Array.from(lib.selected)

  const doDelete = async () => {
    setDeleting(true)
    const r = await lib.remove(ids)
    setDeleting(false)
    setConfirming(false)
    notify(t('delete.done', { ok: r.ok, total: ids.length }) + (r.failed.length ? ` ${t('delete.failed', { n: r.failed.length })}` : ''), r.failed.length ? 'error' : 'success')
    // nút "Delete" vừa biến mất: đưa focus về vùng nội dung để người dùng bàn phím không bị mất vị trí
    document.getElementById('main')?.focus()
  }

  return (
    <AppShell email={email} current={1}>
      <div className="page-head">
        <h1 className="page-title">{t('library.title')}</h1>
        {lib.status === 'ready' && lib.items.length > 0 ? (
          <span className="page-count">
            {tn('library.count', lib.items.length)}
            {lib.hasMore ? '+' : ''}
          </span>
        ) : null}
      </div>

      {lib.offline ? (
        <div className="banner banner-warn" role="status">
          <WifiOff aria-hidden="true" size={16} />
          {t('net.offline')}
        </div>
      ) : null}

      <UploadZone onFiles={(files) => queue.add(files)} />
      <UploadList entries={uploads} onClear={() => queue.clearFinished()} />

      {lib.status === 'loading' ? <p role="status">{t('common.loading')}</p> : null}

      {lib.status === 'error' ? (
        <div className="banner banner-error" role="alert">
          <AlertCircle aria-hidden="true" size={16} />
          <span>{apiErrorMessage(tk, lib.loadError)}</span>
          <button type="button" className="button" onClick={() => void lib.load()}>
            {t('common.retry')}
          </button>
        </div>
      ) : null}

      {lib.status === 'ready' && lib.items.length === 0 ? <EmptyState /> : null}

      {lib.status === 'ready' && lib.items.length > 0 ? (
        <>
          <div className="selection-bar">
            <label className="select-all">
              <input
                type="checkbox"
                checked={lib.selected.size === lib.items.length}
                ref={(el) => {
                  if (el) el.indeterminate = lib.selected.size > 0 && lib.selected.size < lib.items.length
                }}
                onChange={() => (lib.selected.size === lib.items.length ? lib.clearSelection() : lib.selectAll())}
              />
              {t('selection.all')}
            </label>
            {ids.length > 0 ? (
              <div className="selection-actions">
                <span aria-live="polite">{tn('selection.count', ids.length)}</span>
                <button type="button" className="button button-quiet" onClick={lib.clearSelection}>
                  {t('selection.clear')}
                </button>
                <Link className="button button-primary" to={`/export?${ids.map((i) => `image=${encodeURIComponent(i)}`).join('&')}`}>
                  <Download aria-hidden="true" size={16} />
                  {t('selection.export', { n: ids.length })}
                </Link>
                <button type="button" className="button button-danger" onClick={() => setConfirming(true)}>
                  <Trash2 aria-hidden="true" size={16} />
                  {t('selection.delete', { n: ids.length })}
                </button>
              </div>
            ) : null}
          </div>
          <ul className="grid" aria-label={t('library.grid')}>
            {lib.items.map((img) => (
              <ImageCard key={img.id} image={img} selected={lib.selected.has(img.id)} onToggle={() => lib.toggle(img.id)} onRetry={() => lib.retry(img.id).catch((e: unknown) => notify(apiErrorMessage(tk, e), 'error'))} />
            ))}
          </ul>
          {lib.hasMore ? (
            <div className="more">
              <button type="button" className="button" disabled={lib.loadingMore} onClick={() => void lib.loadMore()}>
                {lib.loadingMore ? t('common.loading') : t('more.load')}
              </button>
            </div>
          ) : null}
        </>
      ) : null}

      <ConfirmDialog open={confirming} title={t('delete.title')} confirmLabel={t('delete.confirm')} cancelLabel={t('common.cancel')} busy={deleting} onConfirm={() => void doDelete()} onCancel={() => setConfirming(false)}>
        <p>{tn('delete.body', ids.length)}</p>
      </ConfirmDialog>
    </AppShell>
  )
}
