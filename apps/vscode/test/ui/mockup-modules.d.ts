declare module '*/mockup/theme.mjs' {
  export const THEMES: Record<'dark' | 'light', Record<string, string>>
}

declare module '*/seed-mockup-repo.mjs' {
  export function seedMockupRepo(dir: string): { dir: string; head: string; tips: Record<string, string> }
}
