import * as Context from '@radix-ui/react-context-menu'
import type { ReactElement } from 'react'
import type { Action } from './Controls'
export function ContextMenu({ items, children }: { items: Action[]; children: ReactElement }) {
  if (!items.length) return children
  return (
    <Context.Root>
      <Context.Trigger asChild>{children}</Context.Trigger>
      <Context.Portal>
        <Context.Content
          className="menu"
          collisionPadding={6}
          onCloseAutoFocus={(event) => event.preventDefault()}
        >
          {items.map((item) => (
            <Context.Item key={item.name} onSelect={item.run}>
              <span className="menu-item-main">
                {item.icon && <item.icon />}
                {item.name}
              </span>
              {item.shortcut && <kbd>{item.shortcut}</kbd>}
            </Context.Item>
          ))}
        </Context.Content>
      </Context.Portal>
    </Context.Root>
  )
}
