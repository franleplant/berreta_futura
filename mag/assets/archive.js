'use strict'
const shelfMotion=(()=>{
  const media=matchMedia('(prefers-reduced-motion: reduce)')
  const duration=1020
  let active,waiting=null
  function smooth(a,b,t){
    const x=Math.max(0,Math.min(1,(t-a)/(b-a)))
    return x*x*(3-2*x)
  }
  const measure=el=>el.getBoundingClientRect()
  const rects=elements=>elements.map(measure)
  const frames=sample=>Array.from({length:51},(_,i)=>sample(i/50))
  function move(el,keyframes){
    const motion=el.animate(keyframes,{duration,fill:'both'})
    active.animations.push(motion)
    return motion
  }
  function flight(el,start,end,opening,bounds){
    const width=opening?end.width:start.width
    const depth=opening?start.width:end.width
    const height=end.height
    const clearance=active.clearance
    const amount=Math.min(1,clearance/(height*.19))
    const origin=start.left+start.width/2-bounds.left
    const destination=end.left+end.width/2-bounds.left
    const hover=Math.min(0,start.top-end.top)
    const shell=document.createElement('div')
    shell.className='flight'+(opening?' arriving':' departing')
    shell.setAttribute('aria-hidden','true')
    shell.style.cssText=el.style.cssText
    shell.style.width=width+'px'
    shell.style.height=height+'px'
    shell.style.perspective=height*3.85+'px'
    shell.style.setProperty('--thickness',depth+'px')
    shell.innerHTML=`<div class="cast-shadow"></div><div class="turning-issue"><div class="paper-edge"></div>${el.innerHTML}</div>`
    active.layer.append(shell)
    el.classList.add('in-flight')
    const body=shell.querySelector('.turning-issue')
    const face=shell.querySelector('.book-front')
    const spine=shell.querySelector('.spine')
    const shade=shell.querySelector('.cast-shadow')
    const timing=t=>opening?smooth(.08,.98,t):1-smooth(0,.78,t)
    const poses=frames(t=>{
      const p=timing(t)
      const raised=Math.sin(Math.PI*p)
      const unfold=smooth(.11,.85,p)
      const angle=90*(1-unfold)
      const r=angle*Math.PI/180
      const turn=Math.sin(Math.PI*unfold)
      const projected=width*Math.cos(r)+depth*Math.sin(r)
      const corner=(width-projected)*.5+depth*Math.sin(r)
      const travel=smooth(.13,.82,t)
      const x=origin+(destination-origin)*travel-width/2
      const y=hover*(1-smooth(0,.28,t))-height*raised*amount*(opening ? .084 : .046)
      const z=height*raised*amount*(opening ? .51 : .31)
      const lean=-turn*amount*(opening?5.2:2.5)
      const roll=turn*amount*(opening?-4.6:2.2)
      return {
        shell:`translate3d(${x}px,0,0)`,
        turn:`translate3d(${corner}px,${y}px,${z}px) rotateZ(${roll}deg) rotateX(${lean}deg) rotateY(${angle}deg)`,
        shadow:`translate3d(${raised*height*.026}px,${-raised*height*.01}px,0) scaleX(${projected/width})`,
        darkness:.16+.36*raised,
        light:1-.22*(1-unfold)+turn*.08,
        dim:1-unfold*.42
      }
    })
    move(shell,poses.map(p=>({transform:p.shell})))
    move(body,poses.map(p=>({transform:p.turn})))
    move(face,poses.map(p=>({filter:`brightness(${p.light})`})))
    move(spine,poses.map(p=>({filter:`brightness(${p.dim})`})))
    move(shade,poses.map(p=>({transform:p.shadow,opacity:p.darkness})))
  }
  function finish(resume=false){
    const next=waiting
    waiting=null
    if(active){
      const {animations,layer,row}=active
      active=null
      for(const a of animations){a.onfinish=null;a.cancel()}
      layer.remove()
      row.classList.remove('shifting')
      for(const el of row.querySelectorAll('.in-flight'))el.classList.remove('in-flight')
    }
    if(resume&&next)next.select(next.id)
  }
  function defer(id,select){
    if(!active)return false
    waiting={id,select}
    for(const a of active.animations)a.updatePlaybackRate(3)
    return true
  }
  function prepare(from,to){
    if(from===to||media.matches||!Element.prototype.animate)return
    const row=document.querySelector('.bindings')
    const stage=row.parentElement
    const books=[...row.children]
    const before=rects(books)
    return ()=>{
      const bounds=measure(stage)
      const after=rects(books)
      const layer=document.createElement('div')
      layer.className='shelf-stage'
      stage.append(layer)
      row.classList.add('shifting')
      const clearance=24+parseFloat(getComputedStyle(stage.previousElementSibling).paddingBottom)
      active={layer,row,clearance,animations:[]}
      for(const [n,el] of books.entries()){
        if(n===from||n===to)continue
        const first=before[n],last=after[n],dx=first.left-last.left
        if(Math.abs(dx)<.15&&Math.abs(first.width-last.width)<.15)continue
        move(el,frames(t=>{
          const remaining=1-smooth(.13,.82,t)
          const width=1+(first.width/last.width-1)*remaining
          return {transform:`translate3d(${dx*remaining}px,0,0) scaleX(${width})`}
        }))
      }
      flight(books[from],before[from],after[from],false,bounds)
      flight(books[to],before[to],after[to],true,bounds)
      const info=stage.parentElement.querySelector('.pick-info')
      move(info,[{opacity:.1,transform:'translateY(7px)'},{opacity:1,transform:'none',offset:.37},{opacity:1,transform:'none'}])
      active.animations.at(-1).onfinish=()=>finish(true)
    }
  }
  return {prepare,defer,finish,position:current=>waiting?.id??current}
})()

{
  const shelf = document.querySelector('.library')
  const row = shelf.querySelector('.bindings')
  const books = [...row.children]
  const pick = shelf.querySelector('.shelf-pick')
  const grid = document.getElementById('issue-index')
  let index = 0

  function centerShelf() {
    const book = books[index]
    row.scrollLeft = book.offsetLeft + (book.offsetWidth - row.clientWidth) / 2
  }
  function choose(id) {
    const next = (id + books.length) % books.length
    if (shelfMotion.defer(next, choose)) return
    if (next === index) return
    const play = shelfMotion.prepare(index, next)
    const book = books[next]
    const focused = row.contains(document.activeElement)
    books[index].setAttribute('aria-pressed', 'false')
    book.setAttribute('aria-pressed', 'true')
    index = next
    centerShelf()
    if (focused) book.focus({preventScroll: true})
    pick.querySelector('.mono').textContent = book.dataset.meta
    pick.querySelector('h2').textContent = book.querySelector('.spine span').textContent
    pick.querySelector('a').href = book.dataset.url
    if (play) play()
  }
  function advance(n) {
    choose(shelfMotion.position(index) + n)
  }
  row.addEventListener('click', event => {
    const book = event.target.closest('.binding')
    if (book) choose(books.indexOf(book))
  })
  for (const button of shelf.querySelectorAll('[data-advance]')) {
    button.addEventListener('click', () => advance(Number(button.dataset.advance)))
  }
  shelf.querySelector('[data-surprise]').addEventListener('click', () => {
    advance(1 + Math.floor(Math.random() * (books.length - 1)))
  })
  document.addEventListener('keydown', event => {
    if (event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) return
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
    if (grid.getBoundingClientRect().top < innerHeight * .5 || document.querySelector('.menu-open')) return
    event.preventDefault()
    advance(event.key === 'ArrowLeft' ? -1 : 1)
  })
  window.addEventListener('resize', () => {
    shelfMotion.finish()
    centerShelf()
  })
  for (const event of ['wheel', 'touchmove']) {
    row.addEventListener(event, () => shelfMotion.finish(), {passive: true})
  }
  matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change', () => shelfMotion.finish())
  shelf.hidden = false
  centerShelf()
}
