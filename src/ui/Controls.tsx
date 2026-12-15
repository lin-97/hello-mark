import * as Dialog from '@radix-ui/react-dialog'
import * as Dropdown from '@radix-ui/react-dropdown-menu'
import * as Tooltip from '@radix-ui/react-tooltip'
import { Check, X, type LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'

export function IconButton({
  title,
  icon: Icon,
  onClick,
  disabled,
  active,
  className,
}: {
  title: string
  icon: LucideIcon
  onClick: () => void
  disabled?: boolean
  active?: boolean
  className?: string
}) {
  return (
    <Tooltip.Root>
      <Tooltip.Trigger asChild>
        <button
          className={['icon-button', active && 'active', className].filter(Boolean).join(' ')}
          aria-label={title}
          onClick={onClick}
          disabled={disabled}
        >
          <Icon />
        </button>
      </Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Content sideOffset={5} className="tip">
          {title}
        </Tooltip.Content>
      </Tooltip.Portal>
    </Tooltip.Root>
  )
}

export type Action = {
  name: string
  shortcut?: string
  run: () => void
  checked?: boolean
  icon?: LucideIcon
}
export function Menu({
  children,
  label,
  title,
  items,
  wide,
  compact,
}: {
  children: ReactNode
  label: string
  title?: string
  items: (Action | null)[]
  wide?: boolean
  compact?: boolean
}) {
  return (
    <Dropdown.Root>
      <Dropdown.Trigger className={wide ? 'brand' : 'icon-button'} aria-label={label} title={title}>
        {children}
      </Dropdown.Trigger>
      <Dropdown.Portal>
        <Dropdown.Content
          align={wide ? 'start' : 'end'}
          sideOffset={5}
          className={compact ? 'menu compact' : 'menu'}
          onCloseAutoFocus={(e) => e.preventDefault()}
        >
          {items.map((item, i) =>
            item ? (
              <Dropdown.Item key={item.name} onSelect={item.run}>
                <span className="menu-item-main">
                  {item.icon && <item.icon />}
                  {item.name}
                </span>
                {item.shortcut && <kbd>{item.shortcut}</kbd>}
                {item.checked && <Check />}
              </Dropdown.Item>
            ) : (
              <Dropdown.Separator key={i} />
            ),
          )}
        </Dropdown.Content>
      </Dropdown.Portal>
    </Dropdown.Root>
  )
}

export function Modal({
  title,
  children,
  onClose,
  wide = false,
}: {
  title: string
  children: ReactNode
  onClose: () => void
  wide?: boolean
}) {
  return (
    <Dialog.Root
      open
      onOpenChange={(open) => {
        if (!open) onClose()
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay className="modal-shade" />
        <Dialog.Content className={'modal' + (wide ? ' wide' : '')} aria-describedby={undefined}>
          <div className="modal-title">
            <Dialog.Title>{title}</Dialog.Title>
            <Dialog.Close className="icon-button" aria-label="关闭">
              <X />
            </Dialog.Close>
          </div>
          {children}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
