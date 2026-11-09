export function getSettledValue<T>(
  result: PromiseSettledResult<T>,
  { fallback, onerror }: { fallback: T; onerror?: (reason: PromiseRejectedResult['reason']) => void },
): T {
  if (result.status === 'fulfilled') return result.value

  onerror?.(result.reason)
  return fallback
}
