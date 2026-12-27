import test from 'node:test'
import assert from 'node:assert/strict'
import { request } from 'node:http'
import { createHash } from 'node:crypto'
import { createBroker } from '../services/gitee-oauth/server.mjs'

const origin = 'http://127.0.0.1:18783'
const path = '/oauth/gitee'
const redirect = 'http://127.0.0.1:45207/callback'
const config = { clientId: 'public-app-id', clientSecret: 'fixture-secret' }
const verifier = 'v'.repeat(43)
const challenge = createHash('sha256').update(verifier).digest('base64url')
const state = 's'.repeat(43)
const login = new URLSearchParams({
  client_id: 'git-switch', response_type: 'code', state, redirect_uri: redirect,
  code_challenge_method: 'S256', code_challenge: challenge
})
const grant = (code, extra) => new URLSearchParams({
  grant_type: 'authorization_code', client_id: 'git-switch', redirect_uri: redirect,
  code_verifier: verifier, code, ...extra
})

async function fixture(t, send, options = config) {
  const calls = []
  let now = 12_345
  const server = createBroker(options, async (url, init) => {
    calls.push({ url, ...init })
    if (send) return send()
    return Response.json({
      access_token: 'test-access', refresh_token: 'test-refresh', expires_in: 86400,
      secret: 'never-forward'
    })
  }, () => now)
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
  t.after(() => server.close())
  const http = (route, body, headers = {}) => new Promise((resolve, reject) => {
    const req = request({
      host: '127.0.0.1', port: server.address().port, path: path + route,
      method: body ? 'POST' : 'GET',
      headers: { Host: new URL(options.origin || origin).host, 'Content-Type': 'application/x-www-form-urlencoded', ...headers }
    }, res => {
      let data = ''
      res.setEncoding('utf8')
      res.on('data', chunk => { data += chunk })
      res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, data }))
    })
    req.on('error', reject)
    req.end(body?.toString())
  })
  async function start() {
    const r = await http('/authorize?' + login)
    assert.equal(r.status, 303)
    const url = new URL(r.headers.location)
    assert.equal(url.origin + url.pathname, 'https://gitee.com/oauth/authorize')
    assert.equal(url.searchParams.get('scope'), 'user_info projects')
    assert.equal(url.searchParams.get('redirect_uri'), (options.origin || origin) + path + '/callback')
    assert.equal(url.searchParams.get('client_id'), config.clientId)
    assert.equal(url.href.includes(config.clientSecret), false)
    assert.equal(url.href.includes(redirect), false)
    const upstream = url.searchParams.get('state')
    assert.notEqual(upstream, state)
    const cookie = r.headers['set-cookie'][0]
    assert.match(cookie, /HttpOnly; SameSite=Lax/)
    if (options.origin?.startsWith('https:')) assert.match(cookie, /; Secure/)
    return { route: '/callback?state=' + upstream, headers: { cookie: cookie.split(';')[0] } }
  }
  async function callback() {
    const { route, headers } = await start()
    const r = await http(route + '&code=upstream-code', null, headers)
    assert.equal(r.status, 303)
    const url = new URL(r.headers.location)
    assert.equal(url.origin + url.pathname, redirect)
    assert.equal(url.searchParams.get('state'), state)
    assert.ok(!url.href.includes('upstream-code'))
    return url.searchParams.get('code')
  }
  return { calls, start, callback, http, advance: ms => { now += ms } }
}

test('回调只带短效票据，S256、回调地址、单次兑换均生效', async t => {
  const { calls, callback, http } = await fixture(t)
  const code = await callback()
  assert.match(code, /^[\w-]{43}$/)
  for (const extra of [{ code_verifier: state }, { redirect_uri: redirect + '/' }, { client_id: 'other' }]) {
    assert.equal((await http('/token', grant(code, extra))).status, 400)
  }
  assert.equal(calls.length, 0)
  const responses = await Promise.all([http('/token', grant(code)), http('/token', grant(code))])
  assert.deepEqual(responses.map(r => r.status).sort(), [200, 400])
  const r = responses.find(r => r.status === 200)
  assert.equal(r.headers['cache-control'], 'no-store')
  assert.equal(r.headers['referrer-policy'], 'no-referrer')
  assert.deepEqual(JSON.parse(r.data), { access_token: 'test-access', refresh_token: 'test-refresh', expires_in: 86400 })
  assert.equal(calls.length, 1)
  const call = calls[0]
  assert.equal(call.url, 'https://gitee.com/oauth/token')
  assert.equal(call.method, 'POST')
  assert.equal(call.redirect, 'error')
  assert.deepEqual(Object.fromEntries(call.body), {
    grant_type: 'authorization_code', client_id: config.clientId, client_secret: config.clientSecret,
    redirect_uri: origin + path + '/callback', code: 'upstream-code'
  })
})

test('浏览器会话绑定独立 state 和 Cookie，拒绝串号与重放，拒绝授权不换令牌', async t => {
  const { calls, start, http } = await fixture(t, null, { ...config, origin: 'https://login.example.org' })
  const a = await start()
  const b = await start()
  for (const [route, headers] of [[a.route, {}], [a.route, b.headers], [b.route, a.headers], [a.route + '&state=extra', a.headers]]) {
    assert.equal((await http(route + '&code=foo', null, headers)).status, 400)
  }
  const r = await http(a.route + '&error=access_denied&code=ignored', null, a.headers)
  assert.equal(r.status, 303)
  assert.equal(r.headers.location, redirect + '?state=' + state + '&error=access_denied')
  assert.equal((await http(a.route + '&code=foo', null, a.headers)).status, 400)
  assert.equal(calls.length, 0)
})

test('禁止外部重定向、错误主机、非 S256、重复字段和跨源兑换', async t => {
  const { http, calls } = await fixture(t)
  for (const uri of ['https://evil.test', 'http://127.0.0.1:65536/callback',
    'http://localhost:4500/callback', 'http://127.0.0.1:80/callback', redirect + '?next=evil', redirect + '/..']) {
    const q = new URLSearchParams(login)
    q.set('redirect_uri', uri)
    assert.equal((await http('/authorize?' + q)).status, 400)
  }
  for (const q of [login + '&state=x', login.toString().replace('S256', 'plain'), '']) {
    assert.equal((await http('/authorize?' + q)).status, 400)
  }
  assert.equal((await http('/ready', null, { Host: 'elsewhere.test' })).status, 400)
  assert.equal((await http('/ready')).status, 204)
  assert.equal((await http('/token', grant('fake'), { Origin: 'https://example.org' })).status, 400)
  assert.equal((await http('/token', 'x'.repeat(4096))).status, 400)
  assert.equal(calls.length, 0)
})

test('过期的回调与票据不会触发上游请求', async t => {
  const { start, callback, http, calls, advance } = await fixture(t)
  const { route, headers } = await start()
  const code = await callback()
  advance(60_001)
  assert.equal((await http('/token', grant(code))).status, 400)
  advance(240_000)
  assert.equal((await http(route + '&code=foo', null, headers)).status, 400)
  assert.equal(calls.length, 0)
})

test('上游异常、拒绝或缺失令牌时不转发响应和敏感错误', async t => {
  for (const send of [
    () => { throw new Error(config.clientSecret) },
    () => new Response(config.clientSecret, { status: 401 }),
    () => Response.json({ access_token: config.clientSecret, expires_in: 123 })
  ]) {
    const { callback, http } = await fixture(t, send)
    const r = await http('/token', grant(await callback()))
    assert.equal(r.status, 502)
    assert.equal(r.data.includes(config.clientSecret), false)
  }
})

test('服务端拒绝配置不安全的回调来源', () => {
  for (const origin of ['http://public.example.com', 'https://user@example.com', 'https://example.com/redirect', 'https://example.com?token=bad']) {
    assert.throws(() => createBroker({ ...config, origin }))
  }
  assert.throws(() => createBroker({ clientId: 'missing-secret' }))
})
