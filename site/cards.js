(() => {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");

  function attachTilt(card, maxTilt) {
    const state = {
      rx: 0,
      ry: 0,
      mx: 50,
      my: 50,
      hyp: 0,
      tx: 0,
      ty: 0,
      tmx: 50,
      tmy: 50,
      thyp: 0,
      active: false,
      raf: 0,
    };

    function apply() {
      const k = state.active ? 0.16 : 0.1;
      state.rx += (state.tx - state.rx) * k;
      state.ry += (state.ty - state.ry) * k;
      state.mx += (state.tmx - state.mx) * k;
      state.my += (state.tmy - state.my) * k;
      state.hyp += (state.thyp - state.hyp) * k;

      const sx = (-state.ry / maxTilt) * 18;
      const sy = (state.rx / maxTilt) * 18;

      card.style.setProperty("--rx", state.rx.toFixed(2) + "deg");
      card.style.setProperty("--ry", state.ry.toFixed(2) + "deg");
      card.style.setProperty("--mx", state.mx.toFixed(1) + "%");
      card.style.setProperty("--my", state.my.toFixed(1) + "%");
      card.style.setProperty("--hyp", state.hyp.toFixed(3));
      card.style.setProperty("--sx", sx.toFixed(1) + "px");
      card.style.setProperty("--sy", sy.toFixed(1) + "px");

      const done =
        Math.abs(state.rx - state.tx) < 0.05 &&
        Math.abs(state.ry - state.ty) < 0.05 &&
        Math.abs(state.hyp - state.thyp) < 0.005;

      if (done) {
        state.raf = 0;
        if (state.active) return;
        state.rx = 0;
        state.ry = 0;
        state.hyp = 0;
        card.style.setProperty("--rx", "0deg");
        card.style.setProperty("--ry", "0deg");
        card.style.setProperty("--hyp", "0");
        card.style.setProperty("--sx", "0px");
        card.style.setProperty("--sy", "0px");
        return;
      }
      state.raf = requestAnimationFrame(apply);
    }

    function kick() {
      if (!state.raf) {
        state.raf = requestAnimationFrame(apply);
      }
    }

    function updateFromPoint(clientX, clientY) {
      const rect = card.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const px = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
      const py = Math.min(1, Math.max(0, (clientY - rect.top) / rect.height));
      const dx = (px - 0.5) * 2;
      const dy = (py - 0.5) * 2;
      const flipped = card.classList.contains("is-flipped");
      state.tx = -dy * maxTilt;
      state.ty = (flipped ? -dx : dx) * maxTilt;
      state.tmx = (flipped ? 1 - px : px) * 100;
      state.tmy = py * 100;
      state.thyp = Math.min(1, Math.hypot(dx, dy));
      state.active = true;
      kick();
    }

    function reset() {
      state.tx = 0;
      state.ty = 0;
      state.tmx = 50;
      state.tmy = 50;
      state.thyp = 0;
      state.active = false;
      kick();
    }

    card.addEventListener("pointermove", (e) => {
      if (!reduced.matches && e.pointerType !== "touch") updateFromPoint(e.clientX, e.clientY);
    });
    card.addEventListener("pointerleave", reset);
    card.addEventListener("pointercancel", reset);
  }

  const heroCard = document.querySelector(".mtg-card[data-flippable]");
  const flipBtn = document.querySelector("[data-flip]");
  if (heroCard) {
    heroCard.setAttribute("role", "button");
    heroCard.tabIndex = 0;
    heroCard.setAttribute("aria-pressed", "false");
    flipBtn.hidden = false;
    if (!reduced.matches) {
      attachTilt(heroCard, 14);
      document.querySelector(".card-hint").hidden = false;
    }
    let downX = 0;
    let downY = 0;
    let flipTimer = 0;

    function toggleFlip() {
      heroCard.classList.add("is-flipping");
      clearTimeout(flipTimer);
      flipTimer = setTimeout(() => heroCard.classList.remove("is-flipping"), 700);
      const flipped = heroCard.classList.toggle("is-flipped");
      heroCard.setAttribute("aria-pressed", String(flipped));
      flipBtn.textContent = flipped ? flipBtn.dataset.front : flipBtn.dataset.back;
    }

    heroCard.addEventListener("pointerdown", (e) => {
      downX = e.clientX;
      downY = e.clientY;
    });
    heroCard.addEventListener("click", (e) => {
      if (Math.hypot(e.clientX - downX, e.clientY - downY) > 10) return;
      toggleFlip();
    });
    heroCard.addEventListener("keydown", (e) => {
      if (e.key === " " || e.key === "Enter") {
        e.preventDefault();
        toggleFlip();
      }
    });
    flipBtn.addEventListener("click", toggleFlip);
  }

  function deal(entries, observer) {
    const visible = entries.filter(entry => entry.isIntersecting && !entry.target.hidden);
    if (!visible.length || reduced.matches) return;
    const first = visible[0].boundingClientRect;
    const last = Math.max(...visible.map(entry => entry.boundingClientRect.left));
    const center = (first.left + last) / 2;
    for (const [index, entry] of visible.entries()) {
      const card = entry.target;
      observer.unobserve(card);
      const box = entry.boundingClientRect;
      const dx = center - box.left;
      card.style.setProperty("--from-x", dx + "px");
      card.style.setProperty("--from-y", first.top - box.top + "px");
      card.style.setProperty("--lean", -6 * dx / box.width + "deg");
      card.style.setProperty("--order", visible.length - index);
      card.style.setProperty("--delay", index * Math.min(85, 600 / visible.length) + "ms");
      const image = card.querySelector("img");
      if (!image.complete) {
        card.classList.add("waiting");
        const ready = () => card.classList.remove("waiting");
        image.decode().then(ready, ready);
      }
      card.classList.add("dealing");
    }
  }

  const labs = document.getElementById("labs");
  if (labs) {
    const cards = document.querySelectorAll(".card-preview");
    const tally = document.querySelector(".card-tally");
    const observer = window.IntersectionObserver && new IntersectionObserver(deal);
    for (const card of cards) {
      attachTilt(card, 11);
      card.addEventListener("animationend", event => {
        if (event.animationName === "turn") card.classList.remove("dealing");
      });
    }

    let selected;
    function filter() {
      selected = labs.value;
      observer?.disconnect();
      let count = 0;
      for (const card of cards) {
        card.classList.remove("dealing");
        card.hidden = !!selected && card.dataset.lab !== selected;
        if (card.hidden) continue;
        count += 1;
        if (!reduced.matches) observer?.observe(card);
      }
      tally.textContent = count === 1 ? tally.dataset.one : count + " " + tally.dataset.many;
    }

    labs.hidden = false;
    labs.addEventListener("change", filter);
    window.addEventListener("pageshow", () => {
      if (labs.value !== selected) filter();
    });
    reduced.addEventListener("change", filter);
    filter();
  }
})();
