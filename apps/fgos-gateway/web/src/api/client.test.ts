import { afterEach, describe, expect, it, vi } from 'vitest'
import { createApiClient } from './client'
import { GatewayApiError, GatewayUnreachableError } from './errors'

function envelope(data: unknown) {
  return { contract: 'fgos.v1', generated_at: '2026-08-15T00:00:00Z', data_hash: 'h1', data }
}

function jsonResponse(body: unknown, init: ResponseInit = {}) {
  return new Response(JSON.stringify(body), {
    status: 200,
    headers: { 'Content-Type': 'application/json' },
    ...init,
  })
}

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('createApiClient auth + base URL', () => {
  it('attaches Authorization: Bearer <token> to every request (D13)', async () => {
    const fetchSpy = vi.fn().mockResolvedValue(jsonResponse(envelope({ ready: [] })))
    vi.stubGlobal('fetch', fetchSpy)

    const client = createApiClient({ baseUrl: 'http://localhost:4170/v1', token: 'secret-token' })
    await client.listReady()

    const [, init] = fetchSpy.mock.calls[0] as [string, RequestInit]
    const headers = new Headers(init.headers)
    expect(headers.get('Authorization')).toBe('Bearer secret-token')
  })

  it('never hardcodes a base URL -- two clients with different baseUrl hit different origins', async () => {
    const fetchSpy = vi.fn().mockImplementation(() => Promise.resolve(jsonResponse(envelope({ work: {} }))))
    vi.stubGlobal('fetch', fetchSpy)

    const clientA = createApiClient({ baseUrl: 'http://host-a:4170/v1', token: 't' })
    const clientB = createApiClient({ baseUrl: 'http://host-b:4170/v1', token: 't' })
    await clientA.listReady()
    await clientB.listReady()

    const [urlA] = fetchSpy.mock.calls[0] as [string]
    const [urlB] = fetchSpy.mock.calls[1] as [string]
    expect(urlA.startsWith('http://host-a:4170/v1')).toBe(true)
    expect(urlB.startsWith('http://host-b:4170/v1')).toBe(true)
  })
})

describe('createApiClient response shapes (fgos-gateway-api-v1.yaml)', () => {
  it('parses GET /ready as the ready row ids of the item record', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(jsonResponse(envelope({ ready: ['p-aaaaaaaaaa'] }))))

    const client = createApiClient({ baseUrl: 'http://localhost:4170/v1', token: 't' })
    const data = await client.listReady()

    expect(data.ready).toEqual(['p-aaaaaaaaaa'])
  })
})

describe('gateway-unreachable vs API error (area spec Edge Cases)', () => {
  it('throws GatewayUnreachableError on a network-level fetch failure', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')))

    const client = createApiClient({ baseUrl: 'http://localhost:4170/v1', token: 't' })
    await expect(client.listReady()).rejects.toBeInstanceOf(GatewayUnreachableError)
  })

  it('throws GatewayApiError (never GatewayUnreachableError) on an HTTP error response', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(jsonResponse({ category: 'precondition', message: 'not ready' }, { status: 412 })),
    )

    const client = createApiClient({ baseUrl: 'http://localhost:4170/v1', token: 't' })
    const err = await client.listReady().catch((e) => e)
    expect(err).toBeInstanceOf(GatewayApiError)
    expect(err).not.toBeInstanceOf(GatewayUnreachableError)
    expect((err as GatewayApiError).category).toBe('precondition')
  })
})

