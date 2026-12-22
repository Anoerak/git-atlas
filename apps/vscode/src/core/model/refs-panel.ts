// An explicit choice wins. Until there is one, the list gives way when the tab is too narrow to keep the graph readable.
export function refsCollapsed(choice: boolean | null, roomy: boolean): boolean {
  return choice ?? !roomy
}
