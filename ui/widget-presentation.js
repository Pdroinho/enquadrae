(() => {
  const hosts = ['streamlabs.com', 'www.streamlabs.com', 'widgets.streamlabs.com'];
  if (!hosts.includes(location.hostname) || document.getElementById('chat-da-live-style')) return;
  const logos = PLATFORM_LOGOS;
  let behavior = CHAT_BEHAVIOR;
  const style = document.createElement('style');
  style.id = 'chat-da-live-style';
  style.textContent = `
    html, body { background: transparent !important; }
    #log { font-family: "Segoe UI Variable", "Segoe UI", "Segoe UI Emoji", sans-serif !important; }
    #log .chat-live-platform { display:inline-block; width:.95em; height:.95em; margin-right:.28em; vertical-align:-.08em; }
    #log .chat-live-platform svg { width:100%; height:100%; fill:currentColor; }
  `;
  document.head.append(style);
  const normalize = value => value?.trim().toLowerCase().replace('twitter', 'x');
  const colors = { twitch:'#caa0ff', youtube:'#ff777d', kick:'#a5ed7d', facebook:'#8bbaff', x:'#f2edf7' };

  function decorate(row) {
    const meta = row.querySelector('.meta');
    if (!meta || meta.querySelector('.chat-live-platform')) return;
    const platform = meta.querySelector('.platform, .platform-icon, .platform-name');
    if (platform?.matches('img, svg') || platform?.querySelector('svg, img')) return;
    const key = [
      row.dataset.platform, row.dataset.source, platform?.dataset.platform, platform?.textContent
    ].map(normalize).find(value => Object.hasOwn(logos, value));
    if (!key) return;
    const indicator = document.createElement('span');
    indicator.className = 'chat-live-platform';
    indicator.title = {twitch:'Twitch',youtube:'YouTube',kick:'Kick',facebook:'Facebook',x:'X'}[key];
    indicator.setAttribute('role', 'img');
    indicator.setAttribute('aria-label', indicator.title);
    indicator.style.color = colors[key];
    indicator.style.cssText += 'display:inline-block;width:.95em;height:.95em;margin-right:.28em;vertical-align:-.08em';
    const image = new DOMParser().parseFromString(logos[key], 'image/svg+xml').documentElement;
    image.setAttribute('width', '100%');
    image.setAttribute('height', '100%');
    image.setAttribute('fill', 'currentColor');
    indicator.append(document.importNode(image, true));
    if (platform && normalize(platform.textContent) === key) {
      platform.replaceWith(indicator);
    } else {
      meta.prepend(indicator);
    }
  }

  function watch() {
    const log = document.getElementById('log');
    if (!log || log.dataset.chatLiveDecorated) return false;
    log.dataset.chatLiveDecorated = '1';
    const knownUsers = new Set();
    const seenRows = new WeakSet();
    const fadeTime = matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 470;
    let lastMessage = Date.now();
    let inactivityTimer;
    let dismissTimer;
    let fadingRows = [];

    log.style.transition = `opacity ${fadeTime}ms ease-out`;

    function hideOldRows() {
      for (const row of fadingRows) row.style.setProperty('display', 'none', 'important');
      fadingRows = [];
    }

    function scheduleFade() {
      clearTimeout(inactivityTimer);
      if (!behavior.inactivity) return;
      const remaining = Math.max(0, lastMessage + behavior.inactivity * 1000 - Date.now());
      inactivityTimer = setTimeout(() => {
        fadingRows = [...log.children].filter(row => seenRows.has(row));
        log.style.opacity = '0';
        clearTimeout(dismissTimer);
        dismissTimer = setTimeout(hideOldRows, fadeTime);
      }, remaining);
    }

    function observeMessage(row, arrival) {
      decorate(row);
      const sender = row.querySelector('.name, [data-username]');
      const name = sender?.dataset.username || row.dataset.from || sender?.textContent;
      const message = row.querySelector('.message');
      if (!name?.trim() || !message || seenRows.has(row)) return false;
      seenRows.add(row);
      const platform = row.dataset.platform || row.dataset.source || row.querySelector('.chat-live-platform')?.title || '';
      const key = [platform, name.trim()].map(value => value.toLowerCase()).join(':');
      if (!knownUsers.has(key)) {
        knownUsers.add(key);
        if (knownUsers.size > 10000) knownUsers.delete(knownUsers.values().next().value);
        if (arrival && behavior.arrivals && sender) {
          const tag = document.createElement('small');
          tag.className = 'chat-live-arrival';
          tag.textContent = 'Chegou no chat';
          tag.style.cssText = 'display:inline-block;margin:0 .5em;padding:0 .35em;color:#ead9ff;background:#302344;border-radius:.25em;font-size:.65em;vertical-align:middle;text-shadow:none;white-space:nowrap';
          message.prepend(tag);
        }
      }
      return true;
    }

    for (const row of log.children) observeMessage(row, false);
    scheduleFade();
    document.addEventListener('chat-live-behavior', event => {
      behavior = event.detail;
      if (!behavior.inactivity) {
        clearTimeout(dismissTimer);
        fadingRows = [];
        log.style.opacity = '1';
      }
      if (!behavior.arrivals) log.querySelectorAll('.chat-live-arrival').forEach(tag => tag.remove());
      scheduleFade();
    });
    const observer = new MutationObserver(records => {
      let incoming = false;
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (node.nodeType !== Node.ELEMENT_NODE) continue;
          let row = node;
          while (row.parentElement && row.parentElement !== log) row = row.parentElement;
          if (row.parentElement === log && observeMessage(row, true)) incoming = true;
        }
      }
      if (incoming) {
        clearTimeout(dismissTimer);
        hideOldRows();
        lastMessage = Date.now();
        log.style.opacity = '1';
        scheduleFade();
      }
    });
    observer.observe(log, {childList:true,subtree:true});
    return true;
  }

  if (!watch()) {
    const start = new MutationObserver(() => { if (watch()) start.disconnect(); });
    start.observe(document.body, {childList:true,subtree:true});
  }
})();
