'use strict'
{
  const dialog = document.getElementById('downloads')
  const link = document.querySelector('[data-download]')
  if (dialog?.showModal && link) {
    const formats = document.getElementById('get')
    if (!dialog.contains(formats)) dialog.append(formats)
    link.addEventListener('click', event => {
      if (event.ctrlKey || event.shiftKey || event.metaKey || event.altKey) return
      event.preventDefault()
      dialog.showModal()
    })
    dialog.addEventListener('click', event => {
      if (event.target === dialog) dialog.close()
    })
    function openDownloads() {
      if (location.hash === '#get' && !dialog.open) dialog.showModal()
    }
    dialog.addEventListener('close', () => {
      if (location.hash === '#get') history.replaceState(null, '', location.pathname + location.search)
    })
    window.addEventListener('hashchange', openDownloads)
    openDownloads()
  }
}
