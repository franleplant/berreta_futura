'use strict'
{
  const heading = document.querySelector('[data-headline]')
  const hero = document.querySelector('.kinetic')
  const motion = matchMedia('(prefers-reduced-motion: reduce)')
  function fitTitle() {
    const limit = innerWidth <= 760
      ? Math.min(192, Math.max(113, innerWidth * .35))
      : Math.max(277, Math.min(440, innerHeight * .414))
    heading.style.removeProperty('font-size')
    const fits = () => heading.scrollWidth <= heading.clientWidth + 1 && heading.offsetHeight <= limit
    if (fits()) return
    let low = 16, high = Math.ceil(parseFloat(getComputedStyle(heading).fontSize))
    while (low + 1 < high) {
      const mid = Math.floor((low + high) / 2)
      heading.style.fontSize = mid + 'px'
      if (fits()) low = mid
      else high = mid
    }
    heading.style.fontSize = low + 'px'
  }
  fitTitle()
  document.fonts.ready.then(fitTitle)
  window.addEventListener('resize', fitTitle)

  const stream = document.querySelector('.stream')
  const pause = stream.querySelector('[data-pause]')
  pause.addEventListener('click', () => {
    const paused = stream.classList.toggle('paused')
    pause.setAttribute('aria-label', paused ? pause.dataset.play : pause.dataset.pause)
  })
  function resetPointer() {
    hero.style.removeProperty('--px')
    hero.style.removeProperty('--py')
  }
  hero.addEventListener('pointermove', event => {
    if (event.pointerType !== 'mouse' || motion.matches) return
    const rect = hero.getBoundingClientRect()
    hero.style.setProperty('--px', ((event.clientX - rect.left) / rect.width - .5) * -18 + 'px')
    hero.style.setProperty('--py', ((event.clientY - rect.top) / rect.height - .5) * -16 + 'px')
  })
  hero.addEventListener('pointerleave', resetPointer)
  motion.addEventListener('change', () => {
    resetPointer()
    hero.style.removeProperty('--depth')
  })
  window.addEventListener('scroll', () => {
    if (!motion.matches && scrollY < innerHeight * 1.4) {
      hero.style.setProperty('--depth', Math.min(scrollY * .115, 88) + 'px')
    }
  }, {passive: true})

  const downloads = document.getElementById('downloads')
  if (downloads?.showModal) {
    document.querySelector('[data-download]').addEventListener('click', event => {
      if (event.ctrlKey || event.shiftKey || event.metaKey || event.altKey) return
      event.preventDefault()
      downloads.showModal()
    })
    downloads.addEventListener('click', event => {
      if (event.target === downloads) downloads.close()
    })
  }
}
