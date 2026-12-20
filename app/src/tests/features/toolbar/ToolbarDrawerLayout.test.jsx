import { fireEvent, render, screen } from '@testing-library/react'
import { describe, expect, test, vi } from 'vite-plus/test'
import { ToolbarDrawerLayout } from '@/features/toolbar'

function renderLayout(overrides = {}) {
  const props = {
    activeTool: 'widgets',
    allocationTransitioning: false,
    controlPanel: <button type="button">Control panel action</button>,
    drawerContent: <div>Drawer content</div>,
    pinned: false,
    visible: true,
    workspace: <button type="button">Workspace action</button>,
    dismissOverlay: vi.fn(),
    selectTool: vi.fn(),
    setPinned: vi.fn(),
    handleAllocationTransitionEnd: vi.fn(),
    handleDrawerTransitionEnd: vi.fn(),
    ...overrides,
  }

  return { ...render(<ToolbarDrawerLayout {...props} />), props }
}

describe('ToolbarDrawerLayout', () => {
  test('places one unpinned backdrop above both workspace and control panel', () => {
    const { container, props } = renderLayout()
    const backdrop = container.querySelector('[data-slot="left-drawer-backdrop"]')

    expect(backdrop).toHaveClass('absolute', 'right-0', 'z-55')
    expect(backdrop).toHaveStyle({ left: '3rem' })

    fireEvent.click(backdrop)
    expect(props.dismissOverlay).toHaveBeenCalledOnce()
  })

  test('places the transition blocker above z-50 workspace controls', () => {
    const { container } = renderLayout({ allocationTransitioning: true, pinned: true })

    expect(container.querySelector('[data-slot="workspace-transition-blocker"]')).toHaveClass('z-55')
  })

  test('shows only the workspace while the chrome is hidden, without remounting it', () => {
    const { container, props, rerender } = renderLayout()
    const workspace = screen.getByRole('button', { name: 'Workspace action' })

    rerender(<ToolbarDrawerLayout {...props} chromeHidden />)

    expect(screen.getByRole('button', { name: 'Workspace action' })).toBe(workspace)
    expect(screen.queryByText('Control panel action')).not.toBeInTheDocument()
    // Every slot stays in the grid flow, so the workspace remains the third track.
    expect(container.firstChild.children[2]).toContainElement(workspace)
    expect(screen.getByText('Drawer content').closest('.overflow-hidden')).not.toBeNull()
    expect(container.querySelector('[data-slot="left-drawer-backdrop"]')).not.toBeInTheDocument()
    expect(container.firstChild).toHaveStyle({ gridTemplateColumns: '0rem 0rem minmax(0, 1fr) 0rem' })
  })

  test('animates the columns only while the drawer allocation moves', () => {
    const { container, props, rerender } = renderLayout()
    expect(container.firstChild.className).not.toContain('transition-[grid-template-columns]')

    rerender(<ToolbarDrawerLayout {...props} allocationTransitioning pinned />)
    expect(container.firstChild.className).toContain('transition-[grid-template-columns]')
  })

  test('does not render a backdrop for a pinned drawer', () => {
    const { container } = renderLayout({ pinned: true })

    expect(container.querySelector('[data-slot="left-drawer-backdrop"]')).not.toBeInTheDocument()
  })
})
