import type { Snippet } from 'svelte'
import type { ButtonRootProps } from 'bits-ui'
import type { IconName } from 'virtual:usesvelte/inline-svg'
import type { HTMLAnchorAttributes, HTMLInputAttributes, HTMLTextareaAttributes, SVGAttributes } from 'svelte/elements'
import type {
  EntryCategoryData,
  EntryCategoryProps,
  EntryNoteData,
  EntryNoteProps,
  EntryPasswordData,
  EntryPasswordProps,
} from '#lib/types.ts'

export interface AlertProps {
  open: boolean
  title: string
  description?: string[]
  actions: Array<{
    label: string
    disabled?: boolean
    variant?: ButtonProps['variant']
    action?: () => void
  }>
}
export interface BadgeProps {
  label: string
  shape?: 'square' | 'round'
  variant?: 'default' | 'primary' | 'secondary'
}
export type ButtonProps = ButtonRootProps & {
  variant?: 'primary' | 'secondary' | 'danger' | 'inverted' | 'outlined' | 'ghost'
}
export interface CardAction {
  title: string
  icon: IconName
  style?: 'default' | 'shiny' | 'danger'
  action?: () => void
}
export interface CardProps<T> {
  entry: T
  onupdate: (entry: T) => void
  ondelete: (id: string) => void
}
export interface CardSecretProps extends CardProps<EntryPasswordProps> {
  categories: EntryCategoryProps[]
  oncopysecret: (id: string) => Promise<void>
  oncopyusername: (username: string) => Promise<void>
}
export interface CardNoteProps extends CardProps<EntryNoteProps> {
  categories: EntryCategoryProps[]
  oncopy: (id: string) => Promise<void>
}
export interface ColorPickerProps {
  id?: string
  value?: string
}
export type ExternalLinkProps = Omit<HTMLAnchorAttributes, 'href' | 'rel' | 'target'> & {
  to: string
}
export interface IconProps extends SVGAttributes<SVGSVGElement> {
  name: IconName
  size?: number
  width?: number
  height?: number
}
export interface InputProps extends HTMLInputAttributes {
  leftSlot?: Snippet
  rightSlot?: Snippet
  containerClass?: HTMLInputAttributes['class']
}
export interface LogoProps {
  name?: string
  size?: number
  version?: string
  fullTag?: boolean
  orientation?: 'horizontal' | 'vertical'
}
export interface ModalAddCategoryProps {
  open: boolean
  onadd: (data: EntryCategoryData) => Promise<void>
}
export interface ModalAddNoteProps {
  open: boolean
  categories: EntryCategoryProps[]
  onadd: (data: EntryNoteData & { content: string }) => Promise<void>
}
export interface ModalAddPasswordProps {
  open: boolean
  categories: EntryCategoryProps[]
  onadd: (data: EntryPasswordData & { password: string }) => Promise<void>
}
export interface ModalUpdateCategoryProps {
  open: boolean
  entry: EntryCategoryProps | null
  onupdate: (id: string, data: EntryCategoryData) => Promise<void>
}
export interface ModalUpdateNoteProps {
  open: boolean
  entry: EntryNoteProps | null
  categories: EntryCategoryProps[]
  onupdate: (id: string, data: EntryNoteData) => Promise<void>
}
export interface ModalUpdatePasswordProps {
  open: boolean
  entry: EntryPasswordProps | null
  categories: EntryCategoryProps[]
  onupdate: (id: string, data: EntryPasswordData) => Promise<void>
}
export interface ModalProps {
  open: boolean
  title?: string
  description?: string
  children: Snippet
}
export interface ModalUpdateMasterPasswordProps {
  open: boolean
  onchange: (oldPassword: string, newPassword: string) => Promise<boolean>
}
export type SearchInputProps = Omit<InputProps, 'leftSlot'>
export type SecretInputProps = Omit<InputProps, 'rightSlot'>
export interface SelectProps {
  id?: string
  /**
   * `null` means "nothing selected". Not bindable on purpose: bits-ui speaks `''`
   * for the same thing, so a write-back from it would put a second empty value
   * straight back into the parent's state. The parent owns the value and this
   * component only reports changes through `onValueChange`.
   */
  value?: string | null
  items?: {
    /**
     * `''` is the one item that means "nothing selected". bits-ui needs a real
     * item to render a label for, so the option exists as a sentinel rather than
     * as something the rest of the app has to keep out of its way.
     */
    value: string
    label: string
    disabled?: boolean
  }[]
  icon?: Snippet
  placeholder?: string
  onValueChange: (v: string | null) => void
}
export interface SidebarProps {
  name: string
  version: string
  currentPath?: string
  onlock: () => void
  onnavigate: (path: string) => void
}
export interface TextareaProps extends HTMLTextareaAttributes {
  value?: string
}
