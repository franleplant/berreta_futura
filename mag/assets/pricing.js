'use strict'
{
  const pricing = document.querySelector('.pricing')
  const inputs = [...pricing.querySelectorAll('input')]
  const status = pricing.querySelector('[role=status]')
  const rates = [...pricing.querySelectorAll('tbody tr')].map(row => ({
    output: row.cells[4],
    prices: [...row.cells].slice(1, 4).map(td =>
      /^\$\d+(\.\d+)?$/.test(td.textContent) ? Number(td.textContent.slice(1)) : NaN
    )
  }))
  const usd = new Intl.NumberFormat('en-US', {
    style: 'currency', currency: 'USD', maximumFractionDigits: 6
  })
  function estimate() {
    const valid = inputs.every(input => input.validity.valid)
    status.textContent = valid ? '' : 'Enter whole token counts between 0 and 1 trillion.'
    const counts = inputs.map(input => input.valueAsNumber)
    for (const {output, prices} of rates) {
      const total = prices.reduce((sum, price, i) =>
        counts[i] === 0 ? sum : sum + price * counts[i] / 1e6, 0)
      output.textContent = !valid ? '' : !Number.isFinite(total) ? 'N/A'
        : total > 0 && total < .000001 ? '<$0.000001' : usd.format(total)
    }
  }
  pricing.querySelectorAll('[hidden]').forEach(el => { el.hidden = false })
  pricing.addEventListener('input', estimate)
  estimate()
}
