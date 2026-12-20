export function sendPing(ws: WebSocket) {
  ws.send('PING');
}
