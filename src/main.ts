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
} from '@muyajs/core'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { open, save } from '@tauri-apps/plugin-dialog'
import '@muyajs/core/lib/core.css'
import './style.css'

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
const reviewControlsEl = document.querySelector('#review-dock') as HTMLElement
const reviewDockTitleEl = document.querySelector('#review-dock-title') as HTMLElement
const reviewCommentEl = document.querySelector('#review-comment') as HTMLTextAreaElement
const btnApprove = document.querySelector('#btn-approve') as HTMLButtonElement
const btnReject = document.querySelector('#btn-reject') as HTMLButtonElement
const btnOpen = document.querySelector('#btn-open') as HTMLButtonElement
const btnSave = document.querySelector('#btn-save') as HTMLButtonElement
const btnFullscreen = document.querySelector('#btn-fullscreen') as HTMLButtonElement

let currentFilePath: string | null = null
let currentRequestId: string | null = null
let isDirty = false
let suppressDirtyOnce = false

const container = document.querySelector('#editor') as HTMLElement
const muya = new Muya(container, {
  markdown: '# Hello Mark Review\n',
  frontMatter: true,
  footnote: true,
  superSubScript: true,
  math: true,
  isGitlabCompatibilityEnabled: true,
  codeBlockLineNumbers: true,
})
muya.init()
// 暴露实例便于自动化测试与调试
;(window as any).__muya = muya

function autosizeComment() {
  reviewCommentEl.style.height = 'auto'
  reviewCommentEl.style.height = `${Math.min(reviewCommentEl.scrollHeight, 140)}px`
}

function updateToolbarUI() {
  docDirtyEl.hidden = !isDirty
  const inReview = Boolean(currentRequestId)
  reviewBadgeEl.hidden = !inReview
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
}

function loadDocument(doc: DocumentPayload) {
  currentFilePath = doc.file_path ?? null
  currentRequestId = doc.request_id ?? null
  isDirty = false
  suppressDirtyOnce = true

  const displayTitle =
    doc.title ||
    (doc.file_path ? doc.file_path.split(/[/\\]/).pop() : null) ||
    'Untitled.md'
  docTitleEl.textContent = displayTitle
  docTitleEl.title = doc.file_path ?? displayTitle
  document.title = `${displayTitle} - Mark Review`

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
    filters: [{ name: 'Markdown', extensions: ['md', 'markdown', 'mdx', 'txt'] }],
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
      defaultPath: docTitleEl.textContent || 'Untitled.md',
      filters: [{ name: 'Markdown', extensions: ['md', 'markdown'] }],
    })
    if (!picked) return
    targetPath = picked
  }
  await invoke('save_file_to_path', {
    path: targetPath,
    content: muya.getMarkdown(),
  })
  currentFilePath = targetPath
  const name = targetPath.split(/[/\\]/).pop() || 'Untitled.md'
  docTitleEl.textContent = name
  docTitleEl.title = targetPath
  isDirty = false
  updateToolbarUI()
}

async function handleReviewSubmit(status: 'approved' | 'changes_requested') {
  if (!isTauri || !currentRequestId) return
  const comment = reviewCommentEl.value.trim() || null
  await invoke('submit_review', {
    requestId: currentRequestId,
    status,
    content: muya.getMarkdown(),
    comment,
    filePath: currentFilePath,
  })
  currentRequestId = null
  if (status === 'approved') {
    isDirty = false
  }
  updateToolbarUI()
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
    void handleReviewSubmit('approved')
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
