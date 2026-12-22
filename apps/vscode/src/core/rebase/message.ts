// A commit message as the subject and the description the editor shows apart.
export interface MessageParts {
  subject: string
  description: string
}

export function splitMessage(text: string): MessageParts {
  const [subject = '', ...rest] = text.trim().split('\n')
  return { subject, description: rest.join('\n').trim() }
}

// An empty subject takes the fallback, so a description alone does not leave a commit without a title.
export function composeMessage(parts: MessageParts, fallbackSubject: string): string {
  const subject = parts.subject.trim() || fallbackSubject
  const description = parts.description.trim()
  return description === '' ? subject : `${subject}\n\n${description}`
}
