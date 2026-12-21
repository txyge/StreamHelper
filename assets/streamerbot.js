function connectStreamerBot(address, password, onPacket, onStatus = () => {},
  twitchEvents = ['ChatMessage', 'ChatMessageDeleted', 'SharedChatMessageDeleted', 'ChatCleared']) {
  let socket;
  let stopped = false;
  let retry;
  let delay = 1000;
  const requests = { subscribe: 'efir-subscribe', authenticate: 'efir-authenticate' };

  async function digest(text) {
    const hash = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
    return btoa(String.fromCharCode(...new Uint8Array(hash)));
  }

  function open() {
    onStatus('loading', 'Подключение…');
    try { socket = new WebSocket(address); }
    catch { onStatus('error', 'Проверьте WebSocket-адрес'); return; }
    const ws = socket;
    let rejected = false;
    let sentSubscription = false;
    let helloTimer;
    const alive = () => !stopped && socket === ws && ws.readyState === WebSocket.OPEN;
    const send = (payload) => { if (alive()) ws.send(JSON.stringify(payload)); };
    const handshakeTimeout = setTimeout(() => ws.close(), 9000);
    function reject(reason) {
      rejected = true;
      onStatus('error', reason);
      ws.close();
    }

    function subscribe() {
      if (sentSubscription) return;
      sentSubscription = true;
      send({ request: 'Subscribe', id: requests.subscribe, events: { Twitch: twitchEvents } });
    }

    ws.addEventListener('open', () => { helloTimer = setTimeout(subscribe, 1000); });
    ws.addEventListener('message', async ({ data }) => {
      if (!alive()) return;
      let packet;
      try { packet = JSON.parse(data); } catch { return; }
      if (!packet || typeof packet !== 'object') return;
      if (packet.request === 'Hello') {
        clearTimeout(helloTimer);
        if (password && packet.authentication) {
          try {
            const { salt, challenge } = packet.authentication;
            const secret = await digest(password + salt);
            send({ request: 'Authenticate', id: requests.authenticate, authentication: await digest(secret + challenge) });
          } catch { if (alive()) reject('Не удалось выполнить авторизацию'); }
        } else subscribe();
        return;
      }
      if (packet.id === requests.authenticate) {
        if (packet.status === 'ok') subscribe();
        else reject('Проверьте пароль WebSocket');
        return;
      }
      if (packet.id === requests.subscribe) {
        if (packet.status !== 'ok') return reject('Подписка отклонена. Проверьте пароль и настройки сервера');
        clearTimeout(handshakeTimeout);
        delay = 1000;
        onStatus('online', 'Подключено');
      }
      if (packet.event) onPacket(packet);
    });
    ws.addEventListener('close', () => {
      clearTimeout(helloTimer);
      clearTimeout(handshakeTimeout);
      if (stopped || rejected) return;
      onStatus('error', 'Нет связи · повтор…');
      retry = setTimeout(open, delay);
      delay = Math.min(delay * 2, 12000);
    });
  }

  open();
  return () => { stopped = true; clearTimeout(retry); socket?.close(); };
}
