import * as vscode from 'vscode'
import { authProviderId } from '../../core/pr/github/endpoints.ts'

const SCOPES = ['repo']
const RENEW_DETAIL = 'GitHub needs to authorise this sign-in for your organization (single sign-on).'

export type SessionMode = 'silent' | 'create' | 'renew'

// 'renew' discards the current session and runs the sign-in flow again, which is when GitHub asks for single sign-on.
export async function getGithubSession(host: string, mode: SessionMode): Promise<vscode.AuthenticationSession | undefined> {
  const provider = authProviderId(host)
  if (mode === 'renew') return vscode.authentication.getSession(provider, SCOPES, { forceNewSession: { detail: RENEW_DETAIL } })
  return vscode.authentication.getSession(provider, SCOPES, { createIfNone: mode === 'create' })
}

export function isGithubProvider(providerId: string): boolean {
  return providerId === 'github' || providerId === 'github-enterprise'
}
