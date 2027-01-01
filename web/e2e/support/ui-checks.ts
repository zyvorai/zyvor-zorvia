// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// The layout and style rules every console page has to pass (see ui-audit.spec.ts).

import AxeBuilder from '@axe-core/playwright'
import type { Page } from '@playwright/test'
import { ALLOW } from './ui-allowlist'

/** Runs in the page: overlaps, clipping, button styles, selected states and the sticky header. */
function inspect(): string[] {
  const out: string[] = []
  const vw = document.documentElement.clientWidth

  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 1
  const ctx = canvas.getContext('2d', { willReadFrequently: true })!
  const rgba = (color: string): [number, number, number, number] => {
    ctx.clearRect(0, 0, 1, 1)
    ctx.fillStyle = '#000'
    ctx.fillStyle = color
    ctx.fillRect(0, 0, 1, 1)
    const d = ctx.getImageData(0, 0, 1, 1).data
    return [d[0], d[1], d[2], d[3] / 255]
  }
  const near = (c: number[], ref: number[], slack = 14) => ref.every((v, i) => Math.abs(c[i] - v) <= slack)
  const isBlue = (c: number[]) => c[3] > 0.02 && c[2] > 150 && c[2] - c[0] > 70
  const isRed = (c: number[]) => c[3] > 0.02 && c[0] > 150 && c[0] - c[1] > 90

  const name = (el: Element) => {
    const text = (el.textContent || el.getAttribute('aria-label') || el.getAttribute('placeholder') || '').trim().replace(/\s+/g, ' ')
    const cls = typeof el.className === 'string' ? el.className.split(' ').slice(0, 3).join('.') : ''
    return `${el.tagName.toLowerCase()}${cls ? '.' + cls : ''} "${text.slice(0, 40)}"`
  }
  const shown = (el: Element) => {
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false
    const r = el.getBoundingClientRect()
    return r.width > 1 && r.height > 1
  }
  // While a dialog is open only the dialog counts: what is behind its backdrop is not being read.
  const dialogs = [...document.querySelectorAll('[role=dialog], [role=alertdialog]')].filter(shown)
  const root: Element = dialogs[dialogs.length - 1] ?? document.body

  /** The floating surface an element is painted on; only things on the same surface can collide. */
  const layer = (el: Element): Element | null => {
    for (let e: Element | null = el; e && e !== document.body; e = e.parentElement) {
      const s = getComputedStyle(e)
      if (s.position === 'fixed' || s.position === 'sticky') return e
      if (s.position === 'absolute' && rgba(s.backgroundColor)[3] > 0.5 && e.getBoundingClientRect().width > 80) return e
    }
    return null
  }
  /** The part of a box that is really visible after clipping ancestors, or null. */
  const clip = (el: Element, r: { left: number; right: number; top: number; bottom: number }) => {
    const box = { left: r.left, right: r.right, top: r.top, bottom: r.bottom }
    for (let e: Element | null = el; e && e !== document.body; e = e.parentElement) {
      const s = getComputedStyle(e)
      if (s.overflowX === 'visible' && s.overflowY === 'visible') continue
      const p = e.getBoundingClientRect()
      box.left = Math.max(box.left, p.left)
      box.right = Math.min(box.right, p.right)
      box.top = Math.max(box.top, p.top)
      box.bottom = Math.min(box.bottom, p.bottom)
    }
    return box.right - box.left > 1 && box.bottom - box.top > 1 ? box : null
  }

  type Item = { el: Element; kind: 'text' | 'icon'; box: NonNullable<ReturnType<typeof clip>>; node: Node; on: Element | null }
  const items: Item[] = []
  const skip = 'select, option, .xterm, .sr-only, svg text, .recharts-wrapper, noscript, style'
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const el = node.parentElement
    if (!el || !node.textContent?.trim() || el.closest(skip) || !shown(el)) continue
    const range = document.createRange()
    range.selectNodeContents(node)
    const size = parseFloat(getComputedStyle(el).fontSize)
    for (const r of range.getClientRects()) {
      // Use the glyph band, not the line box: tight headlines have overlapping line boxes by design.
      const mid = (r.top + r.bottom) / 2
      const box = clip(el, { left: r.left, right: r.right, top: mid - size * 0.36, bottom: mid + size * 0.36 })
      if (box) items.push({ el, kind: 'text', box, node, on: layer(el) })
    }
  }
  for (const el of root.querySelectorAll('svg, img')) {
    if (el.parentElement?.closest('svg') || el.closest(skip) || !shown(el)) continue
    const r = el.getBoundingClientRect()
    if (r.width > 48 || r.height > 48) continue
    const box = clip(el.parentElement!, r)
    if (box) items.push({ el, kind: 'icon', box, node: el, on: layer(el) })
  }

  for (let i = 0; i < items.length; i++) {
    for (let j = i + 1; j < items.length; j++) {
      const a = items[i]
      const b = items[j]
      if (a.node === b.node || a.on !== b.on || (a.kind === 'icon' && b.kind === 'icon')) continue
      const x = Math.min(a.box.right, b.box.right) - Math.max(a.box.left, b.box.left)
      const y = Math.min(a.box.bottom, b.box.bottom) - Math.max(a.box.top, b.box.top)
      if (x > 2 && y > 2) out.push(`overlap: ${name(a.el)} and ${name(b.el)}`)
    }
  }

  // Icons and buttons inside a field must not sit on the typed text or placeholder.
  for (const field of root.querySelectorAll('input:not([type=checkbox]):not([type=radio]):not([type=range]):not([type=file]):not([type=hidden]), textarea')) {
    if (!shown(field) || field.closest('.xterm')) continue
    const r = field.getBoundingClientRect()
    const s = getComputedStyle(field)
    const left = r.left + parseFloat(s.paddingLeft) + parseFloat(s.borderLeftWidth)
    const right = r.right - parseFloat(s.paddingRight) - parseFloat(s.borderRightWidth)
    for (const icon of field.parentElement?.querySelectorAll(':scope > svg, :scope > button, :scope > span > svg') ?? []) {
      if (!shown(icon)) continue
      const b = icon.getBoundingClientRect()
      const x = Math.min(b.right, right) - Math.max(b.left, left)
      const y = Math.min(b.bottom, r.bottom) - Math.max(b.top, r.top)
      if (x > 2 && y > 2) out.push(`field: ${name(icon)} covers the text of ${name(field)}`)
    }
  }

  // No sideways page scroll, and nothing cut off at the edge unless it sits in a scrolling box.
  const over = document.documentElement.scrollWidth - vw
  if (over > 1) out.push(`hscroll: page is ${over}px wider than the window`)
  const scrolls = (el: Element) => {
    for (let e = el.parentElement; e && e !== document.body && !e.matches('.console-main, main'); e = e.parentElement) {
      const s = getComputedStyle(e)
      if (/auto|scroll/.test(s.overflowX)) return true
      // A truncating box (ellipsis) is a deliberate cut.
      if (s.textOverflow === 'ellipsis') return true
    }
    return false
  }
  for (const el of root.querySelectorAll('button, a[href], input, select, textarea, h1, h2, h3, p, th, td, label')) {
    if (!shown(el) || scrolls(el) || el.closest('.sr-only, .xterm')) continue
    const r = el.getBoundingClientRect()
    if (r.right > vw + 1 && r.left < vw) out.push(`clipped: ${name(el)} runs ${Math.round(r.right - vw)}px past the right edge`)
    let box: Element | null = el.parentElement
    while (box && getComputedStyle(box).overflowX === 'visible') box = box.parentElement
    if (box && box !== document.body && getComputedStyle(box).overflowX !== 'visible') {
      const p = box.getBoundingClientRect()
      if (r.right > p.right + 2 && r.left < p.right && getComputedStyle(el).textOverflow !== 'ellipsis') {
        out.push(`clipped: ${name(el)} is cut off by ${name(box)}`)
      }
    }
  }

  // Buttons are apple.com buttons: filled blue with white text, blue outline or text, or red.
  const exempt =
    'nav, [role=tablist], [role=tab], [role=menu], [role=menuitem], [role=listbox], [role=option], [role=switch], ' +
    '.console-topbar, .mkt-nav, .mkt-localnav, .vm-tabs, th, .zf-terminal, .zf-terminal-titlebar, .zp-pop, .zv-seg, .zb-seg, .wizard-steps'
  const stateful = '[aria-pressed], [aria-selected], [aria-current], [aria-checked]'
  for (const el of root.querySelectorAll('button, a[href], [role=button], input[type=submit], input[type=button]')) {
    if (!shown(el) || el.matches(':disabled, [aria-disabled=true]') || el.closest(exempt) || el.matches(stateful)) continue
    const label = (el.textContent || (el as HTMLInputElement).value || '').trim()
    if (!label) continue
    const s = getComputedStyle(el)
    const bg = rgba(s.backgroundColor)
    const fg = rgba(s.color)
    const bordered = parseFloat(s.borderTopWidth) > 0 && s.borderTopStyle !== 'none' && rgba(s.borderTopColor)[3] > 0.02
    const styled = el.matches('[class*=btn]') || bg[3] > 0.02 || bordered
    // Plain text links and tall selection cards are not buttons.
    if (!styled || el.getBoundingClientRect().height > 64) continue
    const primary = bg[3] > 0.9 && (near(bg, [0, 113, 227]) || near(bg, [0, 104, 209])) && near(fg, [255, 255, 255])
    const secondary = bg[3] < 0.25 && (near(fg, [0, 102, 204], 24) || near(fg, [41, 151, 255], 24))
    const destructive = (bg[3] > 0.9 && isRed(bg) && near(fg, [255, 255, 255])) || (bg[3] < 0.25 && isRed(fg))
    if (!primary && !secondary && !destructive) {
      out.push(`button: ${name(el)} is not apple style (background ${s.backgroundColor}, text ${s.color})`)
    }
  }

  // A selected chip or toggle is marked in blue.
  for (const el of root.querySelectorAll('[aria-pressed=true], [aria-selected=true], [aria-checked=true], button[aria-current]:not([aria-current=false])')) {
    if (!shown(el) || el.matches('input, [role=switch]') || el.closest('nav, .zv-seg, .zb-seg, .zp-pop, [role=listbox], [role=menu], .zf-terminal, .zf-terminal-titlebar, .mkt-highlight-tabs')) continue
    const s = getComputedStyle(el)
    if (![s.backgroundColor, s.color, s.borderTopColor, s.borderBottomColor].some((c) => isBlue(rgba(c)))) {
      out.push(`selected: ${name(el)} is not marked in blue (background ${s.backgroundColor}, text ${s.color})`)
    }
  }

  // A see-through sticky header has to blur what scrolls under it, and stay on top of it.
  for (const bar of document.querySelectorAll('.console-topbar, .mkt-nav, .mkt-localnav')) {
    if (!shown(bar)) continue
    const s = getComputedStyle(bar)
    const alpha = rgba(s.backgroundColor)[3]
    // The blur may sit on the bar itself or on its ::before layer.
    if (alpha < 0.98 && !/blur\(/.test(s.backdropFilter + getComputedStyle(bar, '::before').backdropFilter)) {
      out.push(`header: ${name(bar)} is ${Math.round(alpha * 100)}% opaque with no blur, so the page shows through it`)
    }
    if (dialogs.length) continue
    for (const el of bar.querySelectorAll('a, button')) {
      if (!shown(el)) continue
      const r = el.getBoundingClientRect()
      const top = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)
      if (top && !bar.contains(top) && !top.closest('.console-navlinks, .console-mega-panel')) {
        out.push(`header: ${name(top)} is painted over ${name(el)}`)
      }
    }
  }
  return [...new Set(out)]
}

async function contrast(page: Page): Promise<string[]> {
  const result = await new AxeBuilder({ page }).withRules(['color-contrast']).exclude('.xterm').exclude('button:disabled').analyze()
  return result.violations.flatMap((v) =>
    v.nodes.map((n) => {
      const d = n.any[0]?.data as { contrastRatio?: number; fgColor?: string; bgColor?: string } | undefined
      return `contrast: ${n.target.join(' ')} is ${d?.contrastRatio}:1 (${d?.fgColor} on ${d?.bgColor})`
    }),
  )
}

export async function uiProblems(page: Page): Promise<string[]> {
  await page.evaluate(async () => {
    await document.fonts.ready
    // Finish entry animations so nothing is measured half faded in.
    for (const a of document.getAnimations()) if (a.effect?.getTiming().iterations !== Infinity) a.finish()
  })
  const found = [...(await page.evaluate(inspect)), ...(await contrast(page))]
  return found.filter((p) => !ALLOW.some((a) => a.match.test(p)))
}
