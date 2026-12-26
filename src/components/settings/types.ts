import { useAppInfo } from '#/lib/app-info.svelte.ts'
import { useAuth } from '#/lib/auth.svelte.ts'

type UseAuthReturnType = ReturnType<typeof useAuth>
type UseAppInfoReturnType = ReturnType<typeof useAppInfo>

export interface AboutSectionProps {
  info: ReturnType<typeof useAppInfo>
}
export interface AccountSectionProps {
  auth: UseAuthReturnType
  info: UseAppInfoReturnType
}
