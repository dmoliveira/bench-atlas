// Search the rendered cards; this also works when the guide is opened from disk.
(() => {
  const $ = id => document.getElementById(id);
  const fields = ['island', 'task', 'domain', 'level', 'access'];
  const cards = Array.from(document.querySelectorAll('.card'), card => ({
    card,
    text: `${card.textContent} ${card.dataset.keywords}`.toLowerCase(),
    access: card.dataset.access.split(' ')
  }));
  const ports = document.querySelectorAll('.port');
  const clear = document.querySelector('.reset');

  function render() {
    const words = $('q').value.toLowerCase().trim().split(/\s+/);
    const active = fields.filter(key => $(key).value);
    let count = 0;
    for (const {card, text, access} of cards) {
      card.hidden = active.some(key => key === 'access'
        ? !access.includes($(key).value) : card.dataset[key] !== $(key).value)
        || words.some(word => !text.includes(word));
      if (!card.hidden) count++;
    }
    for (const port of ports) {
      if (port.hash === `#island-${$('island').value}`) port.setAttribute('aria-current', 'true');
      else port.removeAttribute('aria-current');
    }
    $('count').textContent = `${count} of ${cards.length} datasets`;
    $('empty').hidden = count !== 0;
    clear.hidden = !active.length && !$('q').value;
  }

  function browse(hash) {
    const link = Array.from(ports).find(port => port.hash === hash);
    if (!link && hash !== '#catalogue') return;
    $('filters').reset();
    if (link) $('island').value = hash.slice('#island-'.length);
    render();
    $('catalogue').focus({preventScroll: true});
    $('catalogue').scrollIntoView();
  }

  // Island fragments are shareable. With JavaScript off they jump to static
  // headings above the same groups of reports.
  window.addEventListener('hashchange', () => {
    if (location.hash) browse(location.hash);
    else {
      $('filters').reset();
      render();
    }
  });
  for (const link of document.querySelectorAll('.port, a[href$="#catalogue"]')) {
    link.addEventListener('click', event => {
      if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      if (location.hash !== link.hash) history.pushState(null, '', link.hash);
      browse(link.hash);
    });
  }
  $('filters').oninput = event => {
    if (event.target === $('island')) {
      const slug = $('island').value;
      history.replaceState(null, '', slug ? `#island-${slug}` : '#catalogue');
    }
    render();
  };
  $('filters').onsubmit = event => event.preventDefault();
  clear.onclick = event => {
    event.preventDefault();
    $('filters').reset();
    history.replaceState(null, '', '#catalogue');
    render();
    $('q').focus({preventScroll: true});
  };
  $('filters').hidden = false;
  render();
  browse(location.hash);
  window.addEventListener('pageshow', event => { if (event.persisted) render(); });
})();
