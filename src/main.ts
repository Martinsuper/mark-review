import {
  CodeBlockLanguageSelector,
  EmojiSelector,
  FootnoteTool,
  ImageResizeBar,
  ImageToolBar,
  InlineFormatToolbar,
  LinkTools,
  Muya,
  ParagraphFrontButton,
  ParagraphFrontMenu,
  ParagraphQuickInsertMenu,
  PreviewToolBar,
  TableColumnToolbar,
  TableDragBar,
  TableRowColumMenu,
  zh,
} from '@muyajs/core'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { open, save } from '@tauri-apps/plugin-dialog'
import '@muyajs/core/lib/core.css'
import './style.css'
import { closeDiagramZoom, setupDiagramZoom } from './diagram-zoom'

interface DocumentPayload {
  content: string
  file_path: string | null
  title: string | null
  request_id: string | null
}

Muya.use(EmojiSelector)
Muya.use(FootnoteTool)
Muya.use(InlineFormatToolbar)
Muya.use(ImageToolBar)
Muya.use(ImageResizeBar)
Muya.use(CodeBlockLanguageSelector)
Muya.use(LinkTools, {
  jumpClick: (linkInfo: { href?: string } | null) => {
    const href = linkInfo?.href
    if (href && /^https?:\/\//.test(href)) {
      window.open(href, '_blank', 'noopener,noreferrer')
    }
  },
})
Muya.use(ParagraphFrontButton)
Muya.use(ParagraphFrontMenu)
Muya.use(ParagraphQuickInsertMenu)
Muya.use(TableColumnToolbar)
Muya.use(TableDragBar)
Muya.use(TableRowColumMenu)
Muya.use(PreviewToolBar)

const isTauri = '__TAURI_INTERNALS__' in window

const docTitleEl = document.querySelector('#doc-title') as HTMLElement
const docDirtyEl = document.querySelector('#doc-dirty') as HTMLElement
const reviewBadgeEl = document.querySelector('#review-badge') as HTMLElement
const reviewBadgeTextEl = document.querySelector('#review-badge-text') as HTMLElement
const reviewControlsEl = document.querySelector('#review-dock') as HTMLElement
const reviewDockTitleEl = document.querySelector('#review-dock-title') as HTMLElement
const reviewCommentEl = document.querySelector('#review-comment') as HTMLTextAreaElement
const reviewHintEl = document.querySelector('#review-hint') as HTMLElement
const reviewHintTextEl = document.querySelector('#review-hint-text') as HTMLElement
const reviewToastEl = document.querySelector('#review-toast') as HTMLElement
const reviewToastTextEl = document.querySelector('#review-toast-text') as HTMLElement
const btnApprove = document.querySelector('#btn-approve') as HTMLButtonElement
const btnReject = document.querySelector('#btn-reject') as HTMLButtonElement
const btnOpen = document.querySelector('#btn-open') as HTMLButtonElement
const btnSave = document.querySelector('#btn-save') as HTMLButtonElement
const btnFullscreen = document.querySelector('#btn-fullscreen') as HTMLButtonElement

let currentFilePath: string | null = null
let currentRequestId: string | null = null
let isDirty = false
let suppressDirtyOnce = false

type ReviewTone = 'reviewing' | 'busy' | 'success' | 'changes' | 'error'

let isSubmittingReview = false
let reviewNotice: { text: string; tone: ReviewTone } | null = null
let reviewNoticeTimer: number | undefined
let reviewToastTimer: number | undefined
let reviewHintError: string | null = null

const UNTITLED_NAME = '未命名.md'

const container = document.querySelector('#editor') as HTMLElement
const muya = new Muya(container, {
  markdown: '# 你好，Mark Review\n',
  locale: zh,
  frontMatter: true,
  footnote: true,
  superSubScript: true,
  math: true,
  isGitlabCompatibilityEnabled: true,
  codeBlockLineNumbers: true,
})
muya.init()
// 图表（Mermaid / PlantUML 等）右上角放大查看。
// 注意：Muya 会在初始化时用新节点替换传入的容器，因此这里使用 muya.domNode。
setupDiagramZoom(muya.domNode)
// 暴露实例便于自动化测试与调试
;(window as any).__muya = muya

function autosizeComment() {
  reviewCommentEl.style.height = 'auto'
  reviewCommentEl.style.height = `${Math.min(reviewCommentEl.scrollHeight, 140)}px`
  reviewHintError = null
  updateReviewHint()
}

function hasReviewComment() {
  return reviewCommentEl.value.trim().length > 0
}

function setReviewHint(text: string, tone: 'approve' | 'changes' | 'busy' | 'error') {
  reviewHintTextEl.textContent = text
  reviewHintEl.dataset.tone = tone
}

function updateReviewHint() {
  if (isSubmittingReview) {
    setReviewHint('正在提交审阅结果，请稍候…', 'busy')
    return
  }
  if (reviewHintError) {
    setReviewHint(reviewHintError, 'error')
    return
  }
  const willRequestChanges = hasReviewComment()
  setReviewHint(
    willRequestChanges
      ? '提交 · 结果：提出修改（已填写批注）'
      : '提交 · 结果：确认通过（批注为空）',
    willRequestChanges ? 'changes' : 'approve',
  )
}

function renderReviewStatus() {
  let tone: ReviewTone = 'reviewing'
  let text = '待你审阅'
  let visible = Boolean(currentRequestId)

  if (isSubmittingReview) {
    tone = 'busy'
    text = '正在提交…'
    visible = true
  } else if (reviewNotice) {
    tone = reviewNotice.tone
    text = reviewNotice.text
    visible = true
  }

  reviewBadgeEl.hidden = !visible
  reviewBadgeEl.dataset.tone = tone
  reviewBadgeTextEl.textContent = text
}

function flashReviewStatus(text: string, tone: ReviewTone, duration = 6000) {
  reviewNotice = { text, tone }
  window.clearTimeout(reviewNoticeTimer)
  reviewNoticeTimer = window.setTimeout(() => {
    reviewNotice = null
    renderReviewStatus()
  }, duration)
  renderReviewStatus()
}

function clearReviewStatus() {
  window.clearTimeout(reviewNoticeTimer)
  reviewNotice = null
  renderReviewStatus()
}

function showReviewToast(text: string, tone: ReviewTone, duration = 5000) {
  reviewToastTextEl.textContent = text
  reviewToastEl.dataset.tone = tone
  reviewToastEl.hidden = false
  reviewToastEl.classList.remove('mr-toast-enter')
  void reviewToastEl.offsetWidth
  reviewToastEl.classList.add('mr-toast-enter')
  window.clearTimeout(reviewToastTimer)
  reviewToastTimer = window.setTimeout(() => {
    reviewToastEl.hidden = true
  }, duration)
}

function setReviewBusy(busy: boolean) {
  isSubmittingReview = busy
  btnApprove.disabled = busy
  btnReject.disabled = busy
  reviewCommentEl.disabled = busy
}

function updateToolbarUI() {
  docDirtyEl.hidden = !isDirty
  const inReview = Boolean(currentRequestId)
  reviewControlsEl.hidden = !inReview
  document.body.classList.toggle('review-mode', inReview)
  if (inReview) {
    reviewDockTitleEl.textContent = currentFilePath
      ? `AI 审阅请求 · ${currentFilePath.split(/[/\\]/).pop()}`
      : 'AI 审阅请求'
    reviewControlsEl.classList.remove('mr-review-dock-enter')
    void reviewControlsEl.offsetWidth
    reviewControlsEl.classList.add('mr-review-dock-enter')
  } else {
    reviewCommentEl.value = ''
    reviewCommentEl.style.height = ''
  }
  updateReviewHint()
  renderReviewStatus()
}

function loadDocument(doc: DocumentPayload) {
  currentFilePath = doc.file_path ?? null
  currentRequestId = doc.request_id ?? null
  isDirty = false
  suppressDirtyOnce = true
  reviewHintError = null
  clearReviewStatus()

  const displayTitle =
    doc.title ||
    (doc.file_path ? doc.file_path.split(/[/\\]/).pop() : null) ||
    UNTITLED_NAME
  docTitleEl.textContent = displayTitle
  docTitleEl.title = doc.file_path ?? displayTitle
  document.title = `${displayTitle} - Mark Review`

  closeDiagramZoom()
  muya.setContent(doc.content, false)
  updateToolbarUI()
}

muya.on('json-change', () => {
  if (suppressDirtyOnce) {
    suppressDirtyOnce = false
    return
  }
  if (!isDirty) {
    isDirty = true
    updateToolbarUI()
  }
})

async function handleOpenFile() {
  if (!isTauri) return
  const picked = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'Markdown 文件', extensions: ['md', 'markdown', 'mdx', 'txt'] }],
  })
  if (typeof picked !== 'string') return
  const doc = await invoke<DocumentPayload>('open_file_from_path', { path: picked })
  loadDocument(doc)
}

function updateFullscreenButton(fullscreen: boolean) {
  btnFullscreen.classList.toggle('is-fullscreen', fullscreen)
  btnFullscreen.classList.toggle('is-active', fullscreen)
}

async function handleToggleFullscreen() {
  if (isTauri) {
    const next = await invoke<boolean>('toggle_fullscreen')
    updateFullscreenButton(next)
    return
  }
  if (!document.fullscreenElement) {
    await document.documentElement.requestFullscreen()
    updateFullscreenButton(true)
  } else {
    await document.exitFullscreen()
    updateFullscreenButton(false)
  }
}

async function handleSaveFile() {
  if (!isTauri) return
  let targetPath = currentFilePath
  if (!targetPath) {
    const picked = await save({
      defaultPath: docTitleEl.textContent || UNTITLED_NAME,
      filters: [{ name: 'Markdown 文件', extensions: ['md', 'markdown'] }],
    })
    if (!picked) return
    targetPath = picked
  }
  await invoke('save_file_to_path', {
    path: targetPath,
    content: muya.getMarkdown(),
  })
  currentFilePath = targetPath
  const name = targetPath.split(/[/\\]/).pop() || UNTITLED_NAME
  docTitleEl.textContent = name
  docTitleEl.title = targetPath
  isDirty = false
  updateToolbarUI()
}

async function handleReviewSubmit(status: 'approved' | 'changes_requested') {
  if (!isTauri || !currentRequestId || isSubmittingReview) return
  const requestId = currentRequestId
  const comment = reviewCommentEl.value.trim() || null
  const hadFilePath = Boolean(currentFilePath)

  reviewHintError = null
  setReviewBusy(true)
  updateReviewHint()
  renderReviewStatus()

  try {
    await invoke('submit_review', {
      requestId,
      status,
      content: muya.getMarkdown(),
      comment,
      filePath: currentFilePath,
    })

    currentRequestId = null
    if (status === 'approved') {
      isDirty = false
    }
    setReviewBusy(false)

    if (status === 'approved') {
      flashReviewStatus(hadFilePath ? '已通过 · 改动已保存' : '已通过 · 结果已回传', 'success')
      showReviewToast(
        hadFilePath ? '已确认通过，修改已保存到原文件' : '已确认通过，审阅结果已回传 Agent',
        'success',
      )
    } else {
      flashReviewStatus('已提出修改 · 结果已回传', 'changes')
      showReviewToast('已提出修改，批注与最新内容已回传 Agent', 'changes')
    }
    updateToolbarUI()
  } catch (error) {
    setReviewBusy(false)
    const message = error instanceof Error ? error.message : String(error)
    reviewHintError = `提交失败：${message}`
    flashReviewStatus('提交失败 · 可重试', 'error', 8000)
    updateReviewHint()
    renderReviewStatus()
  }
}

btnOpen.addEventListener('click', () => {
  void handleOpenFile()
})

btnSave.addEventListener('click', () => {
  void handleSaveFile()
})

btnFullscreen.addEventListener('click', () => {
  void handleToggleFullscreen()
})

btnApprove.addEventListener('click', () => {
  void handleReviewSubmit('approved')
})

btnReject.addEventListener('click', () => {
  void handleReviewSubmit('changes_requested')
})

reviewCommentEl.addEventListener('input', autosizeComment)

reviewCommentEl.addEventListener('keydown', (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
    e.preventDefault()
    // 批注为空视为确认通过；填写了批注则按「提出修改」提交
    void handleReviewSubmit(hasReviewComment() ? 'changes_requested' : 'approved')
  }
})

window.addEventListener('keydown', (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 's') {
    e.preventDefault()
    void handleSaveFile()
  } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'o') {
    e.preventDefault()
    void handleOpenFile()
  }
})

if (isTauri) {
  void invoke<DocumentPayload | null>('get_initial_document').then((doc) => {
    if (doc) {
      loadDocument(doc)
    }
  })

  void invoke<boolean>('is_fullscreen').then((fullscreen) => {
    updateFullscreenButton(fullscreen)
  })

  void listen<DocumentPayload>('open-document', (event) => {
    loadDocument(event.payload)
  })
}
