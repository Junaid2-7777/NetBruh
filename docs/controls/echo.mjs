// Optional operator example for a Node HTTPS server's raw request listener.
// This module opens no ports. Import it as a handler at an authorized origin.
// Configure TLS, timeouts, request limits, rate limits and log policy there.
export default async function echo(request, response) {
  const reject = (status) => {
    response.writeHead(status, {
      'Cache-Control': 'no-store',
      'Content-Length': '0',
      Connection: 'close',
    })
    response.end()
  }
  if (!request.socket.encrypted || request.url !== '/netbruh/v1/echo') {
    return reject(404)
  }
  if (request.method !== 'POST') return reject(405)
  const headers = request.headers
  if (headers['content-length'] !== '32' || headers['transfer-encoding'] ||
      headers['content-encoding'] || headers['content-type'] !== 'text/plain') {
    return reject(400)
  }

  const challenge = Buffer.alloc(32)
  let used = 0
  try {
    for await (const part of request) {
      if (!Buffer.isBuffer(part) || used + part.length > 32) return reject(400)
      used += part.copy(challenge, used)
    }
  } catch {
    response.destroy()
    return
  }
  if (used !== 32 || !/^[0-9a-f]{32}$/.test(challenge.toString('latin1'))) {
    return reject(400)
  }
  response.writeHead(200, {
    'Content-Type': 'text/plain',
    'Content-Length': '32',
    'Cache-Control': 'no-store',
    'X-Content-Type-Options': 'nosniff',
    Connection: 'close',
  })
  response.end(challenge)
}
