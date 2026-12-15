'use strict'
{
  const toolbar = document.querySelector('.read-toolbar')
  const prose = document.querySelector('.reading .prose')
  const smaller = toolbar.querySelector('[data-size="-1"]')
  const larger = toolbar.querySelector('[data-size="1"]')
  const bar = toolbar.querySelector('.progress')
  let scale = 0

  function progress() {
    const length = prose.getBoundingClientRect().bottom + scrollY - innerHeight + 80
    const fraction = Math.min(1, Math.max(0, scrollY / Math.max(1, length)))
    bar.style.transform = 'scaleX(' + fraction + ')'
  }

  function resize(delta) {
    const top = toolbar.getBoundingClientRect().bottom
    const anchor = [...prose.children].find(node => node.getBoundingClientRect().top >= top)
    const before = anchor?.getBoundingClientRect().top
    scale = Math.max(-2, Math.min(3, scale + delta))
    prose.style.setProperty('--reader-size', 'calc(var(--read) + ' + scale * .15 + 'rem)')
    if (before < innerHeight) scrollBy(0, anchor.getBoundingClientRect().top - before)
    smaller.disabled = scale === -2
    larger.disabled = scale === 3
    progress()
  }

  smaller.addEventListener('click', () => resize(-1))
  larger.addEventListener('click', () => resize(1))
  toolbar.querySelector('.size').hidden = false
  window.addEventListener('scroll', progress, { passive: true })
  window.addEventListener('resize', progress)
  new ResizeObserver(progress).observe(prose)
  progress()
}
