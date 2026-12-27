// Gitee 只接受预登记的回调地址。浏览器回到 CLI 时只携带一次性票据，
// 必须由发起本次登录的 CLI 出示 S256 校验值才会向 Gitee 换取令牌。
import { createHash, randomBytes } from 'node:crypto'
import { createServer } from 'node:http'
import { readFileSync } from 'node:fs'
import { createInterface } from 'node:readline/promises'
import { Writable } from 'node:stream'
import { pathToFileURL } from 'node:url'

const localOrigin = 'http://127.0.0.1:18783'
const path = '/oauth/gitee'
const nonce = () => randomBytes(32).toString('base64url')
const valid = value => /^[A-Za-z0-9_-]{43}$/.test(value ?? '')
const one = (params, key) => params.getAll(key).length === 1 ? params.get(key) : null
const active = (entry, now) => entry && entry.until > now

function reply(res, status, error) {
  res.writeHead(status, { 'Content-Type': 'application/json' })
  res.end(JSON.stringify({ error }))
}

function redirect(res, url) {
  res.writeHead(303, { Location: url.href })
  res.end()
}

function loopback(uri) {
  const match = /^http:\/\/127\.0\.0\.1:([1-9]\d{3,4})\/callback$/.exec(uri)
  return match && +match[1] >= 1024 && +match[1] <= 65535
}

async function form(req) {
  if (req.headers['content-type']?.split(';')[0] !== 'application/x-www-form-urlencoded'
    || req.headers.origin) return null
  let body = ''
  for await (const chunk of req) {
    body += chunk.toString('ascii')
    if (body.length > 2048) return null
  }
  return new URLSearchParams(body)
}

export function createBroker({ clientId, clientSecret, origin = localOrigin }, send = fetch, now = Date.now) {
  const base = new URL(origin)
  if (!clientId || !clientSecret || origin !== base.origin
    || (origin !== localOrigin && base.protocol !== 'https:')) {
    throw new Error('Gitee OAuth 服务配置无效')
  }
  const callback = origin + path + '/callback'
  const secure = base.protocol === 'https:' ? '; Secure' : ''
  const sessions = new Map()
  const tickets = new Map()

  function expire() {
    for (const map of [sessions, tickets]) {
      for (const [key, value] of map) if (!active(value, now())) map.delete(key)
    }
  }

  function authorize(query, res) {
    const state = one(query, 'state')
    const uri = one(query, 'redirect_uri')
    const challenge = one(query, 'code_challenge')
    if (!valid(state) || !loopback(uri) || !valid(challenge)
      || one(query, 'code_challenge_method') !== 'S256'
      || one(query, 'client_id') !== 'git-switch' || one(query, 'response_type') !== 'code') {
      return reply(res, 400, 'invalid_request')
    }
    if (sessions.size + tickets.size >= 1024) return reply(res, 429, 'temporarily_unavailable')
    const upstream = nonce()
    const cookie = nonce()
    sessions.set(upstream, { state, uri, challenge, cookie, until: now() + 300_000 })
    res.setHeader('Set-Cookie', `gits_${upstream}=${cookie}; Max-Age=300; Path=${path}/callback; HttpOnly; SameSite=Lax${secure}`)
    const url = new URL('https://gitee.com/oauth/authorize')
    url.search = new URLSearchParams({
      client_id: clientId, redirect_uri: callback, response_type: 'code',
      scope: 'user_info projects', state: upstream
    })
    redirect(res, url)
  }

  function finish(query, req, res) {
    const upstream = one(query, 'state')
    const session = sessions.get(upstream)
    if (!active(session, now()) || !req.headers.cookie?.split(/;\s*/).includes(`gits_${upstream}=${session.cookie}`)) {
      return reply(res, 400, 'invalid_state')
    }
    sessions.delete(upstream)
    res.setHeader('Set-Cookie', `gits_${upstream}=; Max-Age=0; Path=${path}/callback; HttpOnly; SameSite=Lax${secure}`)
    const url = new URL(session.uri)
    url.searchParams.set('state', session.state)
    const code = one(query, 'code')
    if (query.has('error') || !code || code.length > 1024) {
      url.searchParams.set('error', 'access_denied')
    } else {
      const ticket = nonce()
      tickets.set(ticket, { code, uri: session.uri, challenge: session.challenge, until: now() + 60_000 })
      url.searchParams.set('code', ticket)
    }
    redirect(res, url)
  }

  async function exchange(req, res) {
    const body = await form(req)
    if (!body || one(body, 'grant_type') !== 'authorization_code'
      || one(body, 'client_id') !== 'git-switch') return reply(res, 400, 'invalid_request')
    const ticket = one(body, 'code')
    const verifier = one(body, 'code_verifier')
    const grant = tickets.get(ticket)
    if (!active(grant, now()) || one(body, 'redirect_uri') !== grant.uri || !valid(verifier)
      || createHash('sha256').update(verifier).digest('base64url') !== grant.challenge) {
      return reply(res, 400, 'invalid_grant')
    }
    // 在第一次异步请求前消费，禁止并发重放或跨会话兑换。
    tickets.delete(ticket)
    const response = await send('https://gitee.com/oauth/token', {
      method: 'POST', redirect: 'error', signal: AbortSignal.timeout(15_000),
      headers: { Accept: 'application/json' },
      body: new URLSearchParams({
        grant_type: 'authorization_code', code: grant.code, redirect_uri: callback,
        client_id: clientId, client_secret: clientSecret
      })
    })
    if (!response.ok) {
      await response.body?.cancel()
      return reply(res, 502, 'exchange_failed')
    }
    const { access_token, refresh_token, expires_in } = await response.json()
    if (![access_token, refresh_token].every(token => typeof token === 'string' && /^[!-~]{1,2048}$/.test(token))
      || !Number.isSafeInteger(expires_in) || expires_in <= 0) return reply(res, 502, 'invalid_response')
    res.writeHead(200, { 'Content-Type': 'application/json' })
    res.end(JSON.stringify({ access_token, refresh_token, expires_in }))
  }

  const server = createServer({ requestTimeout: 15_000, headersTimeout: 10_000 }, (req, res) => {
    res.setHeader('Cache-Control', 'no-store')
    res.setHeader('Referrer-Policy', 'no-referrer')
    res.setHeader('X-Content-Type-Options', 'nosniff')
    res.setHeader('Content-Security-Policy', "default-src 'none'; frame-ancestors 'none'")
    if (req.headers.host !== base.host || !req.url.startsWith(path + '/')) return reply(res, 400, 'invalid_request')
    const [route] = req.url.split('?', 1)
    const query = new URL(req.url, origin).searchParams
    if (req.method === 'GET') {
      if (route === path + '/ready') return res.writeHead(204).end()
      if (route === path + '/authorize') return authorize(query, res)
      if (route === path + '/callback') return finish(query, req, res)
    } else if (req.method === 'POST' && req.url === path + '/token') {
      return exchange(req, res).catch(() => reply(res, 502, 'exchange_failed'))
    }
    reply(res, 404, 'not_found')
  })
  const timer = setInterval(expire, 30_000).unref()
  server.on('close', () => clearInterval(timer))
  return server
}

// 本机维护者可直接在终端启动，无需把密钥放入命令、历史记录或项目文件。
async function credentials() {
  let { GITEE_CLIENT_ID: clientId, GITEE_CLIENT_SECRET: clientSecret } = process.env
  if (process.argv.includes('--secret-stdin') && !process.stdin.isTTY) {
    clientSecret = readFileSync(0, 'utf8').trim()
  }
  if (process.stdin.isTTY && (!clientId || !clientSecret)) {
    const output = new Writable({ write(_chunk, _encoding, done) { done() } })
    const input = createInterface({ input: process.stdin, output, terminal: true, historySize: 0 })
    const ask = async label => {
      process.stderr.write(`Gitee 应用 ${label}（输入隐藏） > `)
      const value = await input.question('')
      process.stderr.write('\n')
      return value.trim()
    }
    try {
      clientId ||= await ask('Client ID')
      clientSecret ||= await ask('Client Secret')
    } finally {
      input.close()
    }
  }
  return { clientId, clientSecret }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const server = createBroker({
    origin: process.env.GITEE_OAUTH_ORIGIN,
    ...await credentials()
  })
  server.listen(18783, '127.0.0.1', () => console.log('git-switch · Gitee OAuth 服务已在 127.0.0.1:18783 启动'))
}
