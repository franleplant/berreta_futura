'use strict'
{
  const header = document.getElementById('masthead')
  const button = header.querySelector('.menu')
  function toggle(open) {
    header.classList.toggle('menu-open', open)
    button.setAttribute('aria-expanded', String(open))
  }
  header.classList.add('interactive')
  button.addEventListener('click', () => toggle(!header.classList.contains('menu-open')))
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && header.classList.contains('menu-open')) {
      toggle(false)
      button.focus()
    }
  })
  document.addEventListener('click', event => {
    if (!header.contains(event.target)) toggle(false)
  })
  header.addEventListener('focusout', event => {
    if (event.relatedTarget && !header.contains(event.relatedTarget)) toggle(false)
  })
}
