// Tiny helper service for the "Fetch" tab: connects to a TLS server and
// returns the certificate chain it presents (DER, base64). Browsers cannot
// read a server's certificate themselves, so the frontend asks this service.
// No dependencies: Node's built-in http, tls, dns and net only.
'use strict'

const http = require('http')
const tls = require('tls')
const dns = require('dns').promises
const net = require('net')

const TIMEOUT_MS = 8000
const MAX_CHAIN = 10

// Addresses we refuse to connect to, so the service can't be used to probe
// the network it runs in (loopback, private, link-local, CGNAT, ...).
const blocked = new net.BlockList()
for (const [addr, prefix] of [
  ['0.0.0.0', 8], ['10.0.0.0', 8], ['100.64.0.0', 10], ['127.0.0.0', 8],
  ['169.254.0.0', 16], ['172.16.0.0', 12], ['192.0.0.0', 24],
  ['192.168.0.0', 16], ['198.18.0.0', 15], ['224.0.0.0', 3]
]) blocked.addSubnet(addr, prefix, 'ipv4')
for (const [addr, prefix] of [
  // No ::ffff:0:0/96 rule here: Node's BlockList would then match every IPv4
  // address. IPv4-mapped IPv6 addresses are unwrapped in isBlocked instead.
  ['::', 128], ['::1', 128], ['64:ff9b::', 96],
  ['fc00::', 7], ['fe80::', 10], ['ff00::', 8]
]) blocked.addSubnet(addr, prefix, 'ipv6')

// Set TLS_FETCH_ALLOW_PRIVATE=1 only for local testing against own servers.
const ALLOW_PRIVATE = process.env.TLS_FETCH_ALLOW_PRIVATE === '1'

function isBlocked (address, family) {
  const mapped = /^::ffff:(?:0:)?([0-9a-f.:]+)$/i.exec(address)
  if (family === 6 && mapped) {
    // ::ffff:1.2.3.4 or ::ffff:0102:0304 -> check the embedded IPv4 address
    let v4 = mapped[1]
    if (!net.isIPv4(v4)) {
      const [hi, lo] = v4.split(':').map(h => parseInt(h, 16))
      v4 = [hi >> 8, hi & 255, lo >> 8, lo & 255].join('.')
    }
    return isBlocked(v4, 4)
  }
  return !ALLOW_PRIVATE && blocked.check(address, family === 6 ? 'ipv6' : 'ipv4')
}

// Accepts "example.com", "example.com:8443" or "https://example.com/path".
function parseTarget (input) {
  const raw = String(input || '').trim()
  if (!raw) throw new UserError('Please enter a URL.')
  let url
  try {
    url = new URL(/^[a-z][a-z0-9+.-]*:\/\//i.test(raw) ? raw : `https://${raw}`)
  } catch {
    throw new UserError('That does not look like a valid URL.')
  }
  const host = url.hostname.replace(/^\[|\]$/g, '')
  if (!host) throw new UserError('That does not look like a valid URL.')
  const port = url.port ? Number(url.port) : 443
  return { host, port }
}

class UserError extends Error {}

async function resolvePublic (host) {
  let addrs
  if (net.isIP(host)) {
    addrs = [{ address: host, family: net.isIP(host) }]
  } else {
    try {
      addrs = await dns.lookup(host, { all: true })
    } catch {
      throw new UserError(`Could not resolve ${host}.`)
    }
  }
  if (!addrs.length) throw new UserError(`Could not resolve ${host}.`)
  if (addrs.some(a => isBlocked(a.address, a.family))) {
    throw new UserError('Private and local addresses are not allowed.')
  }
  return addrs[0]
}

async function fetchChain (input) {
  const { host, port } = parseTarget(input)
  const addr = await resolvePublic(host)
  return new Promise((resolve, reject) => {
    // Connect to the address we checked (not the name again) to avoid DNS
    // rebinding; SNI still carries the host name.
    const socket = tls.connect({
      host: addr.address,
      port,
      servername: net.isIP(host) ? undefined : host,
      rejectUnauthorized: false,
      ALPNProtocols: ['http/1.1']
    })
    const fail = (msg) => { socket.destroy(); reject(new UserError(msg)) }
    socket.setTimeout(TIMEOUT_MS, () => fail(`Timed out connecting to ${host}:${port}.`))
    socket.once('error', (e) => fail(`Could not connect to ${host}:${port} (${e.code || e.message}).`))
    socket.once('secureConnect', () => {
      const chain = []
      const seen = new Set()
      let cert = socket.getPeerCertificate(true)
      while (cert && cert.raw && !seen.has(cert.fingerprint256) && chain.length < MAX_CHAIN) {
        seen.add(cert.fingerprint256)
        chain.push({
          subject: cert.subject?.CN || cert.subject?.O || '',
          issuer: cert.issuer?.CN || cert.issuer?.O || '',
          der: cert.raw.toString('base64')
        })
        cert = cert.issuerCertificate
      }
      socket.end()
      if (!chain.length) return reject(new UserError(`${host}:${port} sent no certificate.`))
      resolve({ host, port, chain })
    })
  })
}

// Request handler, also used by the Vue dev server (vue.config.js).
async function handler (req, res) {
  const send = (status, body) => {
    res.statusCode = status
    res.setHeader('Content-Type', 'application/json')
    res.setHeader('Cache-Control', 'no-store')
    res.end(JSON.stringify(body))
  }
  try {
    const query = new URL(req.url, 'http://localhost').searchParams
    send(200, await fetchChain(query.get('url')))
  } catch (e) {
    if (e instanceof UserError) send(400, { error: e.message })
    else { console.error(e); send(500, { error: 'Internal error.' }) }
  }
}

module.exports = { handler, fetchChain }

if (require.main === module) {
  const port = Number(process.env.PORT) || 8090
  http.createServer((req, res) => {
    if (req.method === 'GET' && new URL(req.url, 'http://localhost').pathname === '/api/tls-cert') {
      return handler(req, res)
    }
    res.statusCode = 404
    res.end()
  }).listen(port, () => console.log(`tls-fetch listening on ${port}`))
}
