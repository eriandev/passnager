export function errorToMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error)
}
